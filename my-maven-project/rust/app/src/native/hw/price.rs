//! Estimates of a hardware run's time and price. Everything here is an estimate: the rates are
//! the providers' published list prices as of December 2026 (they change, and contracts
//! differ), and the run times are rules of thumb. Where a provider's API gives its own
//! estimate (IonQ) `cliq estimate --online` asks for it instead.

use super::config::Provider;
use super::lower::Counts;

/// The date the built-in rates were read from the providers' pages.
pub const RATES_AS_OF: &str = "December 2026";

#[derive(Clone, Debug)]
pub struct Estimate {
    /// Seconds the job is expected to run.
    pub run_s: f64,
    /// Seconds in the queue, when known.
    pub queue_s: Option<f64>,
    /// US dollars, when the provider charges per job.
    pub cost_usd: Option<f64>,
    /// What the figures rest on, one line.
    pub basis: String,
    /// Where the figures came from: "built-in rates" or the provider's API.
    pub live: bool,
}

/// IBM Quantum pay-as-you-go, dollars per QPU second ($96 a minute).
pub const IBM_PAYG_PER_S: f64 = 1.60;
/// Amazon Braket's fee per task on a QPU.
pub const BRAKET_TASK_FEE: f64 = 0.30;

/// Braket's per-shot price by device (matched on the ARN), as listed in December 2026.
pub fn braket_shot_rate(arn: &str) -> Option<f64> {
    let a = arn.to_ascii_lowercase();
    Some(if a.contains("/ionq/") {
        0.08
    } else if a.contains("garnet") {
        0.00145
    } else if a.contains("emerald") {
        0.0016
    } else if a.contains("cepheus") {
        0.000425
    } else if a.contains("ankaa") {
        0.0009
    } else if a.contains("/aqt/") {
        0.0235
    } else if a.contains("quera") {
        0.01
    } else {
        return None;
    })
}

/// Braket's per-minute price of the on-demand simulators.
fn braket_sim_per_min(arn: &str) -> Option<f64> {
    let a = arn.to_ascii_lowercase();
    if a.ends_with("/sv1") || a.ends_with("/dm1") {
        Some(0.075)
    } else if a.ends_with("/tn1") {
        Some(0.275)
    } else {
        None
    }
}

/// Seconds of QPU time per shot on the device kind, from its name.
fn shot_seconds(provider: Provider, device: &str, c: &Counts) -> f64 {
    match provider {
        // repetition delay 250 us, plus gates and readout
        Provider::Ibm => 250e-6 + c.depth as f64 * 0.1e-6 + 1.5e-6,
        Provider::Ionq => {
            if device.starts_with("simulator") {
                0.0005
            } else {
                0.1
            }
        }
        Provider::Braket => {
            let d = device.to_ascii_lowercase();
            if d.contains("/ionq/") {
                0.1
            } else if d.contains("quantum-simulator") {
                0.001
            } else {
                300e-6
            }
        }
    }
}

/// The offline estimate: from the circuit's size, the shot count and the built-in rates.
pub fn offline(provider: Provider, device: &str, shots: u64, c: &Counts) -> Estimate {
    let run = shots as f64 * shot_seconds(provider, device, c);
    match provider {
        Provider::Ibm => {
            // each job also pays a second or so of setup on the QPU
            let run_s = run + 1.0;
            Estimate {
                run_s,
                queue_s: None,
                cost_usd: Some(run_s * IBM_PAYG_PER_S),
                basis: format!(
                    "{} shots at about 250 microseconds each plus 1 s of setup; priced at the pay-as-you-go rate of $96 per QPU minute (the Open plan includes 10 free minutes per 28 days)",
                    shots
                ),
                live: false,
            }
        }
        Provider::Ionq => {
            if device.starts_with("simulator") {
                return Estimate {
                    run_s: run + 1.0,
                    queue_s: None,
                    cost_usd: Some(0.0),
                    basis: "IonQ's cloud simulator is free".to_string(),
                    live: false,
                };
            }
            Estimate {
                run_s: run,
                queue_s: None,
                cost_usd: Some(BRAKET_TASK_FEE + shots as f64 * 0.08),
                basis: "about 0.1 s per shot; priced at Amazon Braket's published IonQ Forte rate ($0.30 per task + $0.08 per shot) as a reference. IonQ's own price depends on your plan: use --online for the figure from IonQ's API".to_string(),
                live: false,
            }
        }
        Provider::Braket => {
            if let Some(per_min) = braket_sim_per_min(device) {
                let secs = (run + 3.0).max(3.0);
                return Estimate {
                    run_s: secs,
                    queue_s: None,
                    cost_usd: Some(secs / 60.0 * per_min),
                    basis: format!(
                        "the simulator is billed by the minute (${per_min} per minute, 3 second minimum); a circuit this small takes the minimum"
                    ),
                    live: false,
                };
            }
            match braket_shot_rate(device) {
                Some(rate) => Estimate {
                    run_s: run,
                    queue_s: None,
                    cost_usd: Some(BRAKET_TASK_FEE + shots as f64 * rate),
                    basis: format!("$0.30 per task + ${rate} per shot (Braket's list prices)"),
                    live: false,
                },
                None => Estimate {
                    run_s: run,
                    queue_s: None,
                    cost_usd: None,
                    basis: "this device is not in CLIQ's price list (Braket charges $0.30 per task plus a per-shot rate): see aws.amazon.com/braket/pricing".to_string(),
                    live: false,
                },
            }
        }
    }
}

pub fn dollars(x: f64) -> String {
    if x == 0.0 {
        "$0.00".to_string()
    } else if x < 0.01 {
        format!("${x:.4}")
    } else {
        format!("${x:.2}")
    }
}

impl Estimate {
    pub fn line(&self) -> String {
        let mut s = format!("about {} of run time", super::fmt_duration(self.run_s));
        if let Some(q) = self.queue_s {
            s.push_str(&format!(", {} in the queue", super::fmt_duration(q)));
        }
        if let Some(c) = self.cost_usd {
            s.push_str(&format!(", costing about {}", dollars(c)));
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counts() -> Counts {
        Counts {
            one: 10,
            two: 4,
            measure: 3,
            depth: 12,
        }
    }

    #[test]
    fn braket_prices_are_a_task_fee_plus_shots() {
        let e = offline(
            Provider::Braket,
            "arn:aws:braket:us-west-1::device/qpu/rigetti/Cepheus-1-108Q",
            1000,
            &counts(),
        );
        assert!((e.cost_usd.unwrap() - (0.30 + 1000.0 * 0.000425)).abs() < 1e-9);
        let e = offline(
            Provider::Braket,
            "arn:aws:braket:us-east-1::device/qpu/ionq/Forte-1",
            100,
            &counts(),
        );
        assert!((e.cost_usd.unwrap() - 8.30).abs() < 1e-9);
    }

    #[test]
    fn simulators_cost_little_or_nothing() {
        let e = offline(Provider::Ionq, "simulator", 1000, &counts());
        assert_eq!(e.cost_usd, Some(0.0));
        let e = offline(
            Provider::Braket,
            "arn:aws:braket:::device/quantum-simulator/amazon/sv1",
            100,
            &counts(),
        );
        assert!(e.cost_usd.unwrap() < 0.01);
    }

    #[test]
    fn ibm_is_priced_by_the_qpu_second() {
        let e = offline(Provider::Ibm, "ibm_fez", 4000, &counts());
        assert!(e.run_s > 1.0 && e.run_s < 5.0, "{}", e.run_s);
        assert!((e.cost_usd.unwrap() - e.run_s * 1.6).abs() < 1e-9);
    }

    #[test]
    fn unknown_devices_have_no_price() {
        let e = offline(
            Provider::Braket,
            "arn:aws:braket:::device/qpu/new/Thing",
            10,
            &counts(),
        );
        assert!(e.cost_usd.is_none());
    }

    #[test]
    fn dollars_show_small_amounts() {
        assert_eq!(dollars(0.0), "$0.00");
        assert_eq!(dollars(0.0042), "$0.0042");
        assert_eq!(dollars(8.3), "$8.30");
    }
}
