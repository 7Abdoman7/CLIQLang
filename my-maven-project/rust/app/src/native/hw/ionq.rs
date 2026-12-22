//! IonQ Quantum Cloud (API v0.4, `api.ionq.co/v0.4`).
//!
//! A job is `ionq.qasm3.v1` with the OpenQASM 3 program in `input.data`; IonQ compiles it to
//! its native gates. Results come back as probabilities keyed by the state's number (qubit 0
//! is the least significant bit), which CLIQ turns into counts for the shots asked for.

use std::collections::BTreeMap;

use super::super::json::Json;
use super::config::{self, Provider};
use super::http::{self, Request, Response};
use super::{DeviceInfo, HwResult, JobState, Origin, Spec, Status};

fn base() -> String {
    std::env::var("CLIQ_IONQ_URL")
        .map(|u| u.trim_end_matches('/').to_string())
        .unwrap_or_else(|_| "https://api.ionq.co/v0.4".to_string())
}

fn key() -> Result<String, String> {
    config::value(Provider::Ionq, "api_key").ok_or_else(|| super::missing_message(Provider::Ionq))
}

fn call(req: Request) -> Result<Response, String> {
    let req = req
        .with("Authorization", &format!("apiKey {}", key()?))
        .with("Accept", "application/json");
    let resp = http::send(&req)?;
    match resp.status {
        200..=299 => Ok(resp),
        401 | 403 => Err(format!(
            "IonQ rejected the API key (HTTP {}): {}. Check IONQ_API_KEY (or `cliq login ionq`)",
            resp.status,
            http::reason(&resp.body)
        )),
        404 => Err(format!(
            "IonQ does not know that job or backend (HTTP 404): {}",
            http::reason(&resp.body)
        )),
        429 => Err("IonQ is rate limiting this key (HTTP 429); wait and retry".to_string()),
        s => Err(format!(
            "IonQ answered HTTP {s}: {}",
            http::reason(&resp.body)
        )),
    }
}

fn parse(resp: &Response) -> Result<Json, String> {
    Json::parse(&resp.body).map_err(|_| "IonQ sent an answer that is not JSON".to_string())
}

pub fn devices() -> Result<Vec<DeviceInfo>, String> {
    let resp = call(Request::get(format!("{}/backends", base())))?;
    let j = parse(&resp)?;
    let list: &[Json] = match &j {
        Json::Arr(a) => a,
        _ => j.get("backends").and_then(Json::arr).unwrap_or(&[]),
    };
    let mut out = Vec::new();
    for d in list {
        let Some(name) = d
            .get("backend")
            .or_else(|| d.get("name"))
            .and_then(Json::str)
        else {
            continue;
        };
        let status = d.get("status").and_then(Json::str).unwrap_or("unknown");
        let degraded = d.get("degraded") == Some(&Json::Bool(true));
        out.push(DeviceInfo {
            provider: Provider::Ionq,
            name: name.to_string(),
            status: status.to_string(),
            online: status == "available",
            qubits: d.get("qubits").and_then(Json::num).map(|n| n as usize),
            queue: None,
            simulator: name == "simulator" || name.starts_with("simulator"),
            note: {
                let mut n = String::new();
                if degraded {
                    n.push_str("degraded; ");
                }
                if let Some(ms) = d.get("average_queue_time").and_then(Json::num) {
                    n.push_str(&format!(
                        "average wait {}",
                        super::fmt_duration(ms / 1000.0)
                    ));
                }
                n
            },
        });
    }
    Ok(out)
}

pub fn spec(name: &str) -> Result<Spec, String> {
    let list = devices()?;
    let d = list
        .iter()
        .find(|d| d.name == name)
        .ok_or_else(|| format!("IonQ has no backend called '{name}' (try: cliq devices ionq)"))?;
    Ok(Spec {
        provider: Provider::Ionq,
        name: name.to_string(),
        qubits: d.qubits,
        edges: None,
        cz: false,
        basis: Vec::new(),
        max_shots: None,
        simulator: d.simulator,
        origin: Origin::Live,
    })
}

pub fn payload(device: &str, qasm: &str, shots: u64, name: &str) -> (String, String, String) {
    let body = Json::obj([
        ("type", Json::s("ionq.qasm3.v1")),
        ("name", Json::s(name)),
        ("backend", Json::s(device)),
        ("shots", Json::Num(shots as f64)),
        ("input", Json::obj([("data", Json::s(qasm))])),
    ]);
    (
        "POST".to_string(),
        format!("{}/jobs", base()),
        body.to_string_compact(),
    )
}

pub fn submit(device: &str, qasm: &str, shots: u64, name: &str) -> Result<String, String> {
    let (_, url, body) = payload(device, qasm, shots, name);
    let resp = call(Request::post(url, body).with("Content-Type", "application/json"))?;
    let j = parse(&resp)?;
    j.get("id")
        .and_then(Json::str)
        .map(String::from)
        .ok_or_else(|| "IonQ accepted the job but sent no id".to_string())
}

pub fn status(id: &str) -> Result<Status, String> {
    let resp = call(Request::get(format!("{}/jobs/{id}", base())))?;
    let j = parse(&resp)?;
    let word = j.get("status").and_then(Json::str).unwrap_or("unknown");
    let state = match word {
        "submitted" | "ready" => JobState::Queued,
        "started" | "running" => JobState::Running,
        "completed" => JobState::Done,
        "canceled" | "cancelled" => JobState::Cancelled,
        "failed" => {
            let why = j
                .path(&["failure", "error"])
                .or_else(|| j.path(&["failure", "message"]))
                .or_else(|| j.get("failure"))
                .and_then(Json::str)
                .unwrap_or("no reason given");
            JobState::Failed(why.to_string())
        }
        other => {
            return Err(format!(
                "IonQ reports the job status '{other}', which CLIQ does not know"
            ));
        }
    };
    let mut detail = String::new();
    if let Some(ms) = j.get("predicted_wait_time_ms").and_then(Json::num) {
        detail = format!("predicted wait {}", super::fmt_duration(ms / 1000.0));
    }
    Ok(Status {
        state,
        detail,
        device: j
            .get("backend")
            .and_then(Json::str)
            .unwrap_or("")
            .to_string(),
    })
}

/// Counts from the probabilities: `shots` shots split by the largest-remainder rule, so they
/// add up to exactly `shots`.
pub fn results(
    id: &str,
    measured: &[usize],
    qubits: usize,
    shots: u64,
) -> Result<HwResult, String> {
    let resp = call(Request::get(format!(
        "{}/jobs/{id}/results/probabilities",
        base()
    )))?;
    let j = parse(&resp)?;
    let Json::Obj(kv) = &j else {
        return Err("the IonQ result is not an object of probabilities".to_string());
    };
    probabilities_to_counts(kv, measured, qubits, shots)
}

pub fn probabilities_to_counts(
    kv: &[(String, Json)],
    measured: &[usize],
    qubits: usize,
    shots: u64,
) -> Result<HwResult, String> {
    let mut by_key: BTreeMap<String, f64> = BTreeMap::new();
    for (k, v) in kv {
        let idx: u128 = k
            .parse()
            .map_err(|_| format!("the IonQ result has a state '{k}' that is not a number"))?;
        let p = v
            .num()
            .ok_or("the IonQ result has a probability that is not a number")?;
        if qubits < 100 && (idx >> qubits) != 0 {
            return Err(format!(
                "the IonQ result names state {idx}, outside {qubits} qubits"
            ));
        }
        let key: String = measured
            .iter()
            .map(|&q| if (idx >> q) & 1 == 1 { '1' } else { '0' })
            .collect();
        *by_key.entry(key).or_insert(0.0) += p;
    }
    let total: f64 = by_key.values().sum();
    if total <= 0.0 {
        return Err("the IonQ result has no probability mass".to_string());
    }
    let mut rows: Vec<(String, u64, f64)> = by_key
        .into_iter()
        .map(|(k, p)| {
            let exact = p / total * shots as f64;
            (k, exact.floor() as u64, exact - exact.floor())
        })
        .collect();
    let given: u64 = rows.iter().map(|r| r.1).sum();
    let mut order: Vec<usize> = (0..rows.len()).collect();
    order.sort_by(|&a, &b| {
        rows[b]
            .2
            .partial_cmp(&rows[a].2)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    for &i in order.iter().take((shots - given) as usize) {
        rows[i].1 += 1;
    }
    Ok(HwResult {
        counts: rows
            .into_iter()
            .filter(|r| r.1 > 0)
            .map(|r| (r.0, r.1))
            .collect(),
        shots,
        approx: true,
    })
}

pub fn cancel(id: &str) -> Result<(), String> {
    call(Request::get(format!("{}/jobs/{id}/status/cancel", base())).method("PUT"))?;
    Ok(())
}

/// IonQ's own estimate for a job of this size: `(cost, unit, run seconds, queue seconds)`.
pub fn estimate(
    device: &str,
    qubits: usize,
    shots: u64,
    one_q: usize,
    two_q: usize,
) -> Result<(f64, String, f64, f64), String> {
    let url = format!(
        "{}/jobs/estimate?backend={device}&qubits={qubits}&shots={shots}&1q_gates={one_q}&2q_gates={two_q}",
        base()
    );
    let resp = call(Request::get(url))?;
    let j = parse(&resp)?;
    let cost = j
        .get("estimated_total_cost")
        .and_then(Json::num)
        .ok_or("IonQ's estimate has no cost")?;
    let unit = j
        .get("estimated_unit")
        .and_then(Json::str)
        .unwrap_or("")
        .to_string();
    let run = j
        .get("estimated_execution_time")
        .and_then(Json::num)
        .unwrap_or(0.0)
        / 1000.0;
    let queue = j
        .get("current_predicted_queue_time")
        .and_then(Json::num)
        .unwrap_or(0.0)
        / 1000.0;
    Ok((cost, unit, run, queue))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn probs(pairs: &[(&str, f64)]) -> Vec<(String, Json)> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), Json::Num(*v)))
            .collect()
    }

    #[test]
    fn counts_add_up_to_the_shots() {
        let r = probabilities_to_counts(
            &probs(&[("0", 1.0 / 3.0), ("3", 2.0 / 3.0)]),
            &[0, 1],
            2,
            100,
        )
        .unwrap();
        let total: u64 = r.counts.iter().map(|c| c.1).sum();
        assert_eq!(total, 100);
        assert_eq!(
            r.counts,
            vec![("00".to_string(), 33), ("11".to_string(), 67)]
        );
        assert!(r.approx);
    }

    #[test]
    fn qubit_zero_is_the_low_bit_and_prints_first() {
        // state number 1 = qubit 0 set: the string is "10" with qubit 0 leftmost
        let r = probabilities_to_counts(&probs(&[("1", 1.0)]), &[0, 1], 2, 10).unwrap();
        assert_eq!(r.counts, vec![("10".to_string(), 10)]);
    }

    #[test]
    fn unmeasured_qubits_are_summed_out() {
        let r = probabilities_to_counts(
            &probs(&[("0", 0.25), ("1", 0.25), ("2", 0.25), ("3", 0.25)]),
            &[1],
            2,
            8,
        )
        .unwrap();
        assert_eq!(r.counts, vec![("0".to_string(), 4), ("1".to_string(), 4)]);
    }

    #[test]
    fn the_payload_is_a_qasm3_job() {
        let (_, url, body) = payload("simulator", "OPENQASM 3.0;\n", 100, "cliq: bell");
        assert!(url.ends_with("/jobs"));
        let j = Json::parse(&body).unwrap();
        assert_eq!(j.get("type").and_then(Json::str), Some("ionq.qasm3.v1"));
        assert_eq!(
            j.path(&["input", "data"]).and_then(Json::str),
            Some("OPENQASM 3.0;\n")
        );
        assert_eq!(j.get("shots").and_then(Json::num), Some(100.0));
    }

    #[test]
    fn bad_states_are_errors() {
        assert!(probabilities_to_counts(&probs(&[("x", 1.0)]), &[0], 1, 4).is_err());
        assert!(probabilities_to_counts(&probs(&[("0", 0.0)]), &[0], 1, 4).is_err());
    }
}
