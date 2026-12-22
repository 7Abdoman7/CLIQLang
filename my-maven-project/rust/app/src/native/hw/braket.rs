//! Amazon Braket (the Braket REST API, signed with AWS Signature V4 by curl).
//!
//! A job is a quantum task whose `action` is an `braket.ir.openqasm.program`. Braket writes the
//! result to the S3 bucket named in the task, so reading a result is one more signed GET (the
//! bucket must be in the configuration). Braket compiles and routes the circuit for each
//! device itself, so CLIQ sends the logical circuit.

use std::collections::BTreeMap;

use super::super::json::Json;
use super::config::{self, Provider};
use super::http::{self, Request, Response};
use super::{DeviceInfo, HwResult, JobState, Origin, Spec, Status};

const DEFAULT_REGION: &str = "us-east-1";

/// The regions that host Braket devices.
const REGIONS: [&str; 4] = ["us-east-1", "us-west-1", "us-west-2", "eu-north-1"];

pub fn region() -> String {
    config::value(Provider::Braket, "region").unwrap_or_else(|| DEFAULT_REGION.to_string())
}

/// The short names for the on-demand simulators.
pub fn expand(name: &str) -> String {
    match name.to_ascii_lowercase().as_str() {
        "sv1" => "arn:aws:braket:::device/quantum-simulator/amazon/sv1".to_string(),
        "dm1" => "arn:aws:braket:::device/quantum-simulator/amazon/dm1".to_string(),
        "tn1" => "arn:aws:braket:::device/quantum-simulator/amazon/tn1".to_string(),
        _ => name.to_string(),
    }
}

/// The region an ARN names (`arn:aws:braket:us-west-1::device/...`), or the configured one.
pub fn arn_region(arn: &str) -> String {
    arn.split(':')
        .nth(3)
        .filter(|r| !r.is_empty())
        .map(String::from)
        .unwrap_or_else(region)
}

fn endpoint(region: &str) -> String {
    std::env::var("CLIQ_BRAKET_URL")
        .map(|u| u.trim_end_matches('/').to_string())
        .unwrap_or_else(|_| format!("https://braket.{region}.amazonaws.com"))
}

fn creds() -> Result<(String, String, Option<String>), String> {
    let id = config::value(Provider::Braket, "access_key_id");
    let secret = config::value(Provider::Braket, "secret_access_key");
    match (id, secret) {
        (Some(i), Some(s)) => Ok((i, s, config::value(Provider::Braket, "session_token"))),
        _ => Err(super::missing_message(Provider::Braket)),
    }
}

fn signed(mut req: Request, region: &str, service: &str) -> Result<Request, String> {
    let (id, secret, token) = creds()?;
    req.sigv4 = Some((id, secret, region.to_string(), service.to_string()));
    if let Some(t) = token {
        req = req.with("x-amz-security-token", &t);
    }
    Ok(req)
}

fn explain(resp: Response, what: &str) -> Result<Response, String> {
    match resp.status {
        200..=299 => Ok(resp),
        401 | 403 => Err(format!(
            "AWS refused the request (HTTP {}): {}. Check the AWS keys and that the account may use Braket{}",
            resp.status,
            http::reason(&resp.body),
            if what == "result" {
                " and read the results bucket"
            } else {
                ""
            }
        )),
        404 => Err(format!(
            "Braket does not know that {what} (HTTP 404): {}",
            http::reason(&resp.body)
        )),
        429 => Err("AWS is throttling this account (HTTP 429); wait and retry".to_string()),
        s => Err(format!(
            "Braket answered HTTP {s}: {}",
            http::reason(&resp.body)
        )),
    }
}

fn api(req: Request, region: &str, what: &str) -> Result<Response, String> {
    let req = signed(req.with("Accept", "application/json"), region, "braket")?;
    explain(http::send(&req)?, what)
}

fn parse(resp: &Response) -> Result<Json, String> {
    Json::parse(&resp.body).map_err(|_| "Braket sent an answer that is not JSON".to_string())
}

/// URL-encodes everything but unreserved characters, as an ARN goes into a path.
fn encode(s: &str) -> String {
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

pub fn devices() -> Result<Vec<DeviceInfo>, String> {
    let overridden = std::env::var("CLIQ_BRAKET_URL").is_ok();
    let regions: Vec<String> = if overridden {
        vec![region()]
    } else {
        REGIONS.iter().map(|r| r.to_string()).collect()
    };
    let mut out: Vec<DeviceInfo> = Vec::new();
    let mut last_err = None;
    for r in &regions {
        let body = "{\"filters\":[],\"maxResults\":100}";
        let req = Request::post(format!("{}/devices", endpoint(r)), body)
            .with("Content-Type", "application/json");
        let resp = match api(req, r, "device list") {
            Ok(x) => x,
            Err(e) => {
                last_err = Some(e);
                continue;
            }
        };
        let j = parse(&resp)?;
        for d in j.get("devices").and_then(Json::arr).unwrap_or(&[]) {
            let (Some(arn), Some(name)) = (
                d.get("deviceArn").and_then(Json::str),
                d.get("deviceName").and_then(Json::str),
            ) else {
                continue;
            };
            if out.iter().any(|o| o.name == arn) {
                continue;
            }
            let status = d
                .get("deviceStatus")
                .and_then(Json::str)
                .unwrap_or("UNKNOWN");
            let kind = d.get("deviceType").and_then(Json::str).unwrap_or("");
            out.push(DeviceInfo {
                provider: Provider::Braket,
                name: arn.to_string(),
                status: status.to_ascii_lowercase(),
                online: status == "ONLINE",
                qubits: None,
                queue: None,
                simulator: kind == "SIMULATOR",
                note: format!(
                    "{} {name}",
                    d.get("providerName").and_then(Json::str).unwrap_or("")
                ),
            });
        }
    }
    if out.is_empty()
        && let Some(e) = last_err
    {
        return Err(e);
    }
    Ok(out)
}

pub fn spec(arn: &str) -> Result<Spec, String> {
    let arn = expand(arn);
    let r = arn_region(&arn);
    let resp = api(
        Request::get(format!("{}/device/{}", endpoint(&r), encode(&arn))),
        &r,
        "device",
    )?;
    let j = parse(&resp)?;
    let caps = j
        .get("deviceCapabilities")
        .and_then(Json::str)
        .and_then(|s| Json::parse(s).ok())
        .unwrap_or(Json::Null);
    let qubits = caps
        .path(&["paradigm", "qubitCount"])
        .and_then(Json::num)
        .map(|n| n as usize);
    let max_shots = caps
        .path(&["service", "shotsRange"])
        .and_then(Json::arr)
        .and_then(|a| a.get(1))
        .and_then(Json::num)
        .map(|n| n as u64);
    let simulator = j.get("deviceType").and_then(Json::str) == Some("SIMULATOR");
    Ok(Spec {
        provider: Provider::Braket,
        name: arn,
        qubits,
        edges: None,
        cz: false,
        basis: Vec::new(),
        max_shots,
        simulator,
        origin: Origin::Live,
    })
}

pub fn bucket() -> Result<String, String> {
    config::value(Provider::Braket, "s3_bucket")
        .ok_or_else(|| super::missing_message(Provider::Braket))
}

fn prefix() -> String {
    config::value(Provider::Braket, "s3_prefix").unwrap_or_else(|| "cliq".to_string())
}

/// The `action` string: a Braket OpenQASM program.
pub fn action(qasm: &str) -> String {
    Json::obj([
        (
            "braketSchemaHeader",
            Json::obj([
                ("name", Json::s("braket.ir.openqasm.program")),
                ("version", Json::s("1")),
            ]),
        ),
        ("source", Json::s(qasm)),
    ])
    .to_string_compact()
}

pub fn payload(
    arn: &str,
    qasm: &str,
    shots: u64,
    bucket: &str,
    token: &str,
) -> (String, String, String) {
    let r = arn_region(arn);
    let body = Json::obj([
        ("action", Json::s(action(qasm))),
        ("clientToken", Json::s(token)),
        ("deviceArn", Json::s(arn)),
        ("outputS3Bucket", Json::s(bucket)),
        ("outputS3KeyPrefix", Json::s(prefix())),
        ("shots", Json::Num(shots as f64)),
    ]);
    (
        "POST".to_string(),
        format!("{}/quantum-task", endpoint(&r)),
        body.to_string_compact(),
    )
}

/// A fresh 32-character token that makes a repeated create request idempotent.
pub fn client_token() -> String {
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1);
    let a = super::super::tools::splitmix(t ^ u64::from(std::process::id()));
    let b = super::super::tools::splitmix(a);
    format!("{a:016x}{b:016x}")
}

pub fn submit(arn: &str, qasm: &str, shots: u64) -> Result<String, String> {
    let arn = expand(arn);
    let r = arn_region(&arn);
    let (_, url, body) = payload(&arn, qasm, shots, &bucket()?, &client_token());
    let resp = api(
        Request::post(url, body).with("Content-Type", "application/json"),
        &r,
        "device",
    )?;
    let j = parse(&resp)?;
    j.get("quantumTaskArn")
        .and_then(Json::str)
        .map(String::from)
        .ok_or_else(|| "Braket accepted the task but sent no quantumTaskArn".to_string())
}

fn task(arn: &str) -> Result<Json, String> {
    let r = arn_region(arn);
    let url = format!(
        "{}/quantum-task/{}?additionalAttributeNames=QueueInfo",
        endpoint(&r),
        encode(arn)
    );
    let resp = api(Request::get(url), &r, "task")?;
    parse(&resp)
}

pub fn status(arn: &str) -> Result<Status, String> {
    let j = task(arn)?;
    let word = j.get("status").and_then(Json::str).unwrap_or("UNKNOWN");
    let state = match word {
        "CREATED" | "QUEUED" => JobState::Queued,
        "RUNNING" => JobState::Running,
        "COMPLETED" => JobState::Done,
        "CANCELLED" => JobState::Cancelled,
        "CANCELLING" => JobState::Running,
        "FAILED" => JobState::Failed(
            j.get("failureReason")
                .and_then(Json::str)
                .unwrap_or("no reason given")
                .to_string(),
        ),
        other => {
            return Err(format!(
                "Braket reports the task status '{other}', which CLIQ does not know"
            ));
        }
    };
    let mut detail = String::new();
    if let Some(p) = j.path(&["queueInfo", "position"]).and_then(Json::str)
        && p != "None"
    {
        detail = format!("queue position {p}");
    }
    Ok(Status {
        state,
        detail,
        device: j
            .get("deviceArn")
            .and_then(Json::str)
            .unwrap_or("")
            .to_string(),
    })
}

pub fn results(arn: &str, measured: &[usize]) -> Result<HwResult, String> {
    let j = task(arn)?;
    let bucket_name = j
        .get("outputS3Bucket")
        .and_then(Json::str)
        .map(String::from)
        .or_else(|| bucket().ok())
        .ok_or(
            "Braket did not say where the result is; set the S3 bucket (CLIQ_BRAKET_S3_BUCKET)",
        )?;
    let dir = j
        .get("outputS3Directory")
        .and_then(Json::str)
        .ok_or("Braket has not written the result yet (no outputS3Directory)")?;
    let r = arn_region(arn);
    let key = format!("{}/results.json", dir.trim_matches('/'));
    let url = match std::env::var("CLIQ_BRAKET_S3_URL") {
        Ok(base) => format!("{}/{bucket_name}/{key}", base.trim_end_matches('/')),
        Err(_) => format!("https://{bucket_name}.s3.{r}.amazonaws.com/{key}"),
    };
    let req = signed(Request::get(url), &r, "s3")?;
    let resp = explain(http::send(&req)?, "result")?;
    let res = parse(&resp)?;
    counts_from(&res, measured)
}

pub fn counts_from(res: &Json, measured: &[usize]) -> Result<HwResult, String> {
    let Some(Json::Obj(counts)) = res.get("measurementCounts") else {
        return Err(
            "the Braket result has no measurementCounts (CLIQ reads gate-model results)"
                .to_string(),
        );
    };
    // bit k of a key is the qubit measuredQubits[k]; ours are in `measured` order
    let qs: Vec<usize> = res
        .get("measuredQubits")
        .and_then(Json::arr)
        .map(|a| {
            a.iter()
                .filter_map(|x| x.num().map(|n| n as usize))
                .collect()
        })
        .unwrap_or_else(|| {
            let mut s = measured.to_vec();
            s.sort_unstable();
            s
        });
    let pos: Vec<usize> = measured
        .iter()
        .map(|q| {
            qs.iter()
                .position(|x| x == q)
                .ok_or_else(|| format!("the Braket result did not measure qubit {q}"))
        })
        .collect::<Result<_, _>>()?;
    let mut out: BTreeMap<String, u64> = BTreeMap::new();
    let mut shots = 0u64;
    for (k, v) in counts {
        let n = v
            .num()
            .ok_or("the Braket result has a count that is not a number")? as u64;
        let bits: Vec<char> = k.chars().collect();
        let key: String = pos
            .iter()
            .map(|&p| bits.get(p).copied().unwrap_or('0'))
            .collect();
        *out.entry(key).or_insert(0) += n;
        shots += n;
    }
    Ok(HwResult {
        counts: out.into_iter().collect(),
        shots,
        approx: false,
    })
}

pub fn cancel(arn: &str) -> Result<(), String> {
    let r = arn_region(arn);
    let url = format!("{}/quantum-task/{}/cancel", endpoint(&r), encode(arn));
    let body = Json::obj([("clientToken", Json::s(client_token()))]).to_string_compact();
    api(
        Request::post(url, body)
            .method("PUT")
            .with("Content-Type", "application/json"),
        &r,
        "task",
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arns_give_their_region_and_encode_into_paths() {
        assert_eq!(
            arn_region("arn:aws:braket:us-west-1::device/qpu/rigetti/Cepheus-1-108Q"),
            "us-west-1"
        );
        assert_eq!(
            encode("arn:aws:braket:us-east-1:123:quantum-task/ab-1"),
            "arn%3Aaws%3Abraket%3Aus-east-1%3A123%3Aquantum-task%2Fab-1"
        );
        assert!(expand("SV1").ends_with("sv1"));
        assert_eq!(expand("arn:x"), "arn:x");
    }

    #[test]
    fn the_action_is_an_openqasm_program() {
        let a = Json::parse(&action("OPENQASM 3;\nh q[0];\n")).unwrap();
        assert_eq!(
            a.path(&["braketSchemaHeader", "name"]).and_then(Json::str),
            Some("braket.ir.openqasm.program")
        );
        assert_eq!(
            a.get("source").and_then(Json::str),
            Some("OPENQASM 3;\nh q[0];\n")
        );
    }

    #[test]
    fn the_payload_carries_the_bucket_and_token_but_no_keys() {
        let (m, url, body) = payload(
            "arn:aws:braket:::device/quantum-simulator/amazon/sv1",
            "OPENQASM 3;\n",
            50,
            "amazon-braket-x",
            "tok",
        );
        assert_eq!(m, "POST");
        assert!(url.ends_with("/quantum-task"));
        let j = Json::parse(&body).unwrap();
        assert_eq!(
            j.get("outputS3Bucket").and_then(Json::str),
            Some("amazon-braket-x")
        );
        assert_eq!(j.get("shots").and_then(Json::num), Some(50.0));
        assert!(j.get("action").and_then(Json::str).is_some());
    }

    #[test]
    fn counts_are_reordered_to_the_measured_qubits() {
        let res =
            Json::parse("{\"measurementCounts\":{\"01\":3,\"10\":7},\"measuredQubits\":[1,0]}")
                .unwrap();
        // bit 0 of a key is qubit 1, bit 1 is qubit 0; we ask for qubit 0 then qubit 1
        let r = counts_from(&res, &[0, 1]).unwrap();
        assert_eq!(r.counts, vec![("01".to_string(), 7), ("10".to_string(), 3)]);
        assert_eq!(r.shots, 10);
    }

    #[test]
    fn client_tokens_are_32_hex_characters_and_differ() {
        let a = client_token();
        assert_eq!(a.len(), 32);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        std::thread::sleep(std::time::Duration::from_millis(2));
        assert_ne!(a, client_token());
    }
}
