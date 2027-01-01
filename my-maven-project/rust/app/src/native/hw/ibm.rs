//! IBM Quantum Platform (Qiskit Runtime REST API, `quantum.cloud.ibm.com/api/v1`).
//!
//! The API key is exchanged for a one-hour IAM bearer token; every call then carries the
//! token, the instance CRN and an `IBM-API-Version` header. A job is a `sampler` primitive
//! with one PUB holding the OpenQASM 3 circuit (already written for physical qubits and the
//! device's native gates) and the shot count.

use std::collections::BTreeMap;

use super::super::json::Json;
use super::config::{self, Provider};
use super::http::{self, Request, Response};
use super::{DeviceInfo, HwResult, JobState, Origin, Spec, Status};

const API_VERSION: &str = "2026-04-15";

fn base() -> String {
    if let Ok(u) = std::env::var("CLIQ_IBM_URL") {
        return u.trim_end_matches('/').to_string();
    }
    match config::value(Provider::Ibm, "region").as_deref() {
        Some("eu-de") | Some("eu") => "https://eu-de.quantum.cloud.ibm.com/api/v1".to_string(),
        _ => "https://quantum.cloud.ibm.com/api/v1".to_string(),
    }
}

fn iam_url() -> String {
    std::env::var("CLIQ_IBM_IAM_URL")
        .unwrap_or_else(|_| "https://iam.cloud.ibm.com/identity/token".to_string())
}

fn need(key: &str) -> Result<String, String> {
    config::value(Provider::Ibm, key).ok_or_else(|| super::missing_message(Provider::Ibm))
}

/// An IAM bearer token for the API key.
fn token() -> Result<String, String> {
    let key = need("api_key")?;
    let body = format!(
        "grant_type=urn:ibm:params:oauth:grant-type:apikey&apikey={}",
        form_encode(&key)
    );
    let mut req = Request::post(iam_url(), body)
        .with("Content-Type", "application/x-www-form-urlencoded")
        .with("Accept", "application/json");
    req.idempotent = true;
    let resp = http::send(&req)?;
    if !resp.ok() {
        return Err(format!(
            "IBM rejected the API key (HTTP {}): {}. Check CLIQ_IBM_API_KEY (or `cliq login ibm`)",
            resp.status,
            http::reason(&resp.body)
        ));
    }
    let j = Json::parse(&resp.body).map_err(|_| "IBM's token service sent an unreadable answer")?;
    j.get("access_token")
        .and_then(Json::str)
        .map(String::from)
        .ok_or_else(|| "IBM's token service sent no access_token".to_string())
}

fn form_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn authed(req: Request, token: &str) -> Result<Request, String> {
    Ok(req
        .with("Authorization", &format!("Bearer {token}"))
        .with("Service-CRN", &need("crn")?)
        .with(
            "IBM-API-Version",
            &std::env::var("CLIQ_IBM_API_VERSION").unwrap_or_else(|_| API_VERSION.to_string()),
        )
        .with("Accept", "application/json"))
}

fn call(req: Request, token: &str) -> Result<Response, String> {
    let resp = http::send(&authed(req, token)?)?;
    explain(resp)
}

fn explain(resp: Response) -> Result<Response, String> {
    match resp.status {
        200..=299 => Ok(resp),
        401 => Err(format!(
            "IBM refused the token (HTTP 401): {}",
            http::reason(&resp.body)
        )),
        403 => Err(format!(
            "IBM says this instance may not do that (HTTP 403): {}. Check CLIQ_IBM_CRN and your plan",
            http::reason(&resp.body)
        )),
        404 => Err(format!(
            "IBM does not know that device or job (HTTP 404): {}",
            http::reason(&resp.body)
        )),
        429 => Err(
            "IBM is rate limiting this account (HTTP 429): at most 5 jobs a minute; wait and retry"
                .to_string(),
        ),
        s => Err(format!(
            "IBM answered HTTP {s}: {}",
            http::reason(&resp.body)
        )),
    }
}

fn parse(resp: &Response) -> Result<Json, String> {
    Json::parse(&resp.body).map_err(|_| "IBM sent an answer that is not JSON".to_string())
}

pub fn devices() -> Result<Vec<DeviceInfo>, String> {
    let t = token()?;
    let resp = call(Request::get(format!("{}/backends", base())), &t)?;
    let j = parse(&resp)?;
    let list = j.get("devices").and_then(Json::arr).unwrap_or(&[]);
    let mut out = Vec::new();
    for d in list {
        let Some(name) = d.get("name").and_then(Json::str) else {
            continue;
        };
        let status = d
            .path(&["status", "name"])
            .and_then(Json::str)
            .unwrap_or("unknown");
        out.push(DeviceInfo {
            provider: Provider::Ibm,
            name: name.to_string(),
            status: status.to_string(),
            online: status == "online",
            qubits: d.get("qubits").and_then(Json::num).map(|n| n as usize),
            queue: d.get("queue_length").and_then(Json::num).map(|n| n as u64),
            simulator: d.get("is_simulator") == Some(&Json::Bool(true)),
            note: d
                .path(&["status", "reason"])
                .and_then(Json::str)
                .unwrap_or("")
                .to_string(),
        });
    }
    Ok(out)
}

/// The device's configuration: qubits, basis gates, coupling map and shot limit.
pub fn spec(name: &str) -> Result<Spec, String> {
    let t = token()?;
    let resp = call(
        Request::get(format!("{}/backends/{name}/configuration", base())),
        &t,
    )?;
    let j = parse(&resp)?;
    let qubits = j.get("n_qubits").and_then(Json::num).map(|n| n as usize);
    let basis: Vec<String> = j
        .get("basis_gates")
        .and_then(Json::arr)
        .unwrap_or(&[])
        .iter()
        .filter_map(|g| g.str().map(String::from))
        .collect();
    let mut edges = Vec::new();
    if let Some(list) = j.get("coupling_map").and_then(Json::arr) {
        for e in list {
            if let Some([a, b]) = e.arr().map(|v| [v.first(), v.get(1)])
                && let (Some(a), Some(b)) = (a.and_then(Json::num), b.and_then(Json::num))
            {
                edges.push((a as usize, b as usize));
            }
        }
    }
    let has = |g: &str| basis.iter().any(|b| b == g);
    if !basis.is_empty() && !has("cz") && !has("cx") {
        return Err(format!(
            "{name} has the native two-qubit gate set {basis:?}; CLIQ writes for CZ or CX devices (the Heron family, such as ibm_fez and ibm_torino)"
        ));
    }
    Ok(Spec {
        provider: Provider::Ibm,
        name: name.to_string(),
        qubits,
        edges: if edges.is_empty() { None } else { Some(edges) },
        cz: has("cz") || !has("cx"),
        basis,
        max_shots: j.get("max_shots").and_then(Json::num).map(|n| n as u64),
        simulator: j.get("simulator") == Some(&Json::Bool(true)),
        origin: Origin::Live,
    })
}

/// The device's calibration, as IBM's properties answer has it.
pub fn properties(name: &str) -> Result<String, String> {
    let t = token()?;
    let resp = call(
        Request::get(format!("{}/backends/{name}/properties", base())),
        &t,
    )?;
    Ok(resp.body)
}

/// How many jobs are queued on the device.
pub fn queue_length(name: &str) -> Result<u64, String> {
    let t = token()?;
    let resp = call(
        Request::get(format!("{}/backends/{name}/status", base())),
        &t,
    )?;
    let j = parse(&resp)?;
    Ok(j.get("length_queue").and_then(Json::num).unwrap_or(0.0) as u64)
}

/// The path and JSON body of the submit call (no credentials in them).
pub fn payload(device: &str, qasm: &str, shots: u64) -> (String, String, String) {
    let body = Json::obj([
        ("program_id", Json::s("sampler")),
        ("backend", Json::s(device)),
        (
            "params",
            Json::obj([
                (
                    "pubs",
                    Json::Arr(vec![Json::Arr(vec![
                        Json::s(qasm),
                        Json::Null,
                        Json::Num(shots as f64),
                    ])]),
                ),
                ("version", Json::Num(2.0)),
            ]),
        ),
    ]);
    (
        "POST".to_string(),
        format!("{}/jobs", base()),
        body.to_string_compact(),
    )
}

pub fn submit(device: &str, qasm: &str, shots: u64) -> Result<String, String> {
    let t = token()?;
    let (_, url, body) = payload(device, qasm, shots);
    let req = Request::post(url, body).with("Content-Type", "application/json");
    let resp = call(req, &t)?;
    let j = parse(&resp)?;
    j.get("id")
        .and_then(Json::str)
        .map(String::from)
        .ok_or_else(|| "IBM accepted the job but sent no id".to_string())
}

pub fn status(id: &str) -> Result<Status, String> {
    let t = token()?;
    let resp = call(Request::get(format!("{}/jobs/{id}", base())), &t)?;
    let j = parse(&resp)?;
    let word = j
        .path(&["state", "status"])
        .or_else(|| j.get("status"))
        .and_then(Json::str)
        .unwrap_or("Unknown");
    let reason = j
        .path(&["state", "reason"])
        .and_then(Json::str)
        .unwrap_or("")
        .to_string();
    let state = match word {
        "Queued" => JobState::Queued,
        "Running" => JobState::Running,
        "Completed" => JobState::Done,
        "Cancelled" => JobState::Cancelled,
        "Failed" => JobState::Failed(if reason.is_empty() {
            "no reason given".to_string()
        } else {
            reason.clone()
        }),
        other => {
            return Err(format!(
                "IBM reports the job state '{other}', which CLIQ does not know"
            ));
        }
    };
    let device = j
        .get("backend")
        .and_then(Json::str)
        .unwrap_or("")
        .to_string();
    let mut detail = String::new();
    if state == JobState::Queued
        && !device.is_empty()
        && let Ok(n) = queue_length(&device)
    {
        detail = format!("{n} jobs queued on {device}");
    }
    if let Some(s) = j.get("estimated_running_time_seconds").and_then(Json::num) {
        if !detail.is_empty() {
            detail.push_str(", ");
        }
        detail.push_str(&format!("about {s:.0} s on the QPU"));
    }
    Ok(Status {
        state,
        detail,
        device,
    })
}

/// Counts from the sampler result: the first PUB's first classical register.
pub fn results(id: &str, measured: &[usize]) -> Result<HwResult, String> {
    let t = token()?;
    let resp = call(Request::get(format!("{}/jobs/{id}/results", base())), &t)?;
    if resp.status == 204 {
        return Err("IBM has no result for this job yet".to_string());
    }
    let j = parse(&resp)?;
    let data = j
        .path(&["results"])
        .and_then(Json::arr)
        .and_then(|a| a.first())
        .and_then(|r| r.get("data"))
        .ok_or("the IBM result has no results[0].data (a result format CLIQ does not read)")?;
    let Json::Obj(regs) = data else {
        return Err("the IBM result's data is not an object".to_string());
    };
    let samples = regs
        .iter()
        .find_map(|(_, v)| v.get("samples").and_then(Json::arr))
        .ok_or(
            "the IBM result has no 'samples' (CLIQ reads the Sampler's classical register samples)",
        )?;
    let bits = measured.len();
    let mut counts: BTreeMap<String, u64> = BTreeMap::new();
    for s in samples {
        let Some(h) = s.str() else { continue };
        let v = u128::from_str_radix(h.trim_start_matches("0x").trim_start_matches("0X"), 16)
            .map_err(|_| format!("the IBM result has a sample '{h}' that is not hexadecimal"))?;
        // Qiskit order: classical bit 0 is the least significant bit; CLIQ prints bit 0 first
        let key: String = (0..bits)
            .map(|b| if (v >> b) & 1 == 1 { '1' } else { '0' })
            .collect();
        *counts.entry(key).or_insert(0) += 1;
    }
    let shots = samples.len() as u64;
    Ok(HwResult {
        counts: counts.into_iter().collect(),
        shots,
        approx: false,
    })
}

pub fn cancel(id: &str) -> Result<(), String> {
    let t = token()?;
    call(
        Request::post(format!("{}/jobs/{id}/cancel", base()), "")
            .with("Content-Type", "application/json"),
        &t,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn form_values_are_percent_encoded() {
        assert_eq!(form_encode("ab-_.~09"), "ab-_.~09");
        assert_eq!(form_encode("a b&c=d/+"), "a%20b%26c%3Dd%2F%2B");
    }

    #[test]
    fn the_payload_is_a_sampler_pub_with_the_shots() {
        let (m, url, body) = payload("ibm_fez", "OPENQASM 3.0;\nx $0;\n", 500);
        assert_eq!(m, "POST");
        assert!(url.ends_with("/jobs"));
        let j = Json::parse(&body).unwrap();
        assert_eq!(j.get("program_id").and_then(Json::str), Some("sampler"));
        assert_eq!(j.get("backend").and_then(Json::str), Some("ibm_fez"));
        let pub0 = j.path(&["params", "pubs"]).and_then(Json::arr).unwrap()[0]
            .arr()
            .unwrap();
        assert_eq!(pub0[0].str(), Some("OPENQASM 3.0;\nx $0;\n"));
        assert_eq!(pub0[1], Json::Null);
        assert_eq!(pub0[2].num(), Some(500.0));
        assert!(!body.contains("Bearer"));
    }
}
