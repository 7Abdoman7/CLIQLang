//! Credentials, the settings folder, and the local job history.
//!
//! Where a credential comes from, in this order: the environment (the variable each provider's
//! own tools use, or a `CLIQ_` one), then `credentials.json` in the settings folder, which
//! `cliq login` writes with owner-only permissions. Nothing here is ever printed or logged:
//! messages go through [`redact`] and show a credential only as [`mask`].

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::super::json::Json;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Provider {
    Ibm,
    Ionq,
    Braket,
}

pub const ALL: [Provider; 3] = [Provider::Ibm, Provider::Ionq, Provider::Braket];

impl Provider {
    pub fn parse(s: &str) -> Option<Provider> {
        match s.to_ascii_lowercase().as_str() {
            "ibm" | "ibmq" | "ibm-quantum" | "qiskit" => Some(Provider::Ibm),
            "ionq" => Some(Provider::Ionq),
            "braket" | "aws" | "amazon" | "amazon-braket" => Some(Provider::Braket),
            _ => None,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Provider::Ibm => "ibm",
            Provider::Ionq => "ionq",
            Provider::Braket => "braket",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Provider::Ibm => "IBM Quantum",
            Provider::Ionq => "IonQ",
            Provider::Braket => "Amazon Braket",
        }
    }

    /// The credentials the provider needs: `(key, required, what it is, environment variables)`.
    pub fn fields(self) -> &'static [(&'static str, bool, &'static str, &'static [&'static str])] {
        match self {
            Provider::Ibm => &[
                (
                    "api_key",
                    true,
                    "IBM Cloud API key (44 characters, from the IBM Quantum Platform dashboard)",
                    &["CLIQ_IBM_API_KEY", "IQP_API_TOKEN", "QISKIT_IBM_TOKEN"],
                ),
                (
                    "crn",
                    true,
                    "instance CRN (the 'crn:v1:...' of your instance, on the Instances page)",
                    &["CLIQ_IBM_CRN", "QISKIT_IBM_INSTANCE"],
                ),
                (
                    "region",
                    false,
                    "'us' (default) or 'eu-de'",
                    &["CLIQ_IBM_REGION"],
                ),
            ],
            Provider::Ionq => &[(
                "api_key",
                true,
                "IonQ API key (from cloud.ionq.com, API keys)",
                &["IONQ_API_KEY", "CLIQ_IONQ_API_KEY"],
            )],
            Provider::Braket => &[
                (
                    "access_key_id",
                    true,
                    "AWS access key id",
                    &["AWS_ACCESS_KEY_ID", "CLIQ_AWS_ACCESS_KEY_ID"],
                ),
                (
                    "secret_access_key",
                    true,
                    "AWS secret access key",
                    &["AWS_SECRET_ACCESS_KEY", "CLIQ_AWS_SECRET_ACCESS_KEY"],
                ),
                (
                    "session_token",
                    false,
                    "AWS session token (only for temporary credentials)",
                    &["AWS_SESSION_TOKEN", "CLIQ_AWS_SESSION_TOKEN"],
                ),
                (
                    "region",
                    false,
                    "AWS region (default us-east-1; the device's own region wins)",
                    &["AWS_REGION", "AWS_DEFAULT_REGION", "CLIQ_BRAKET_REGION"],
                ),
                (
                    "s3_bucket",
                    true,
                    "S3 bucket for results (Braket writes every task's result there; its name starts with 'amazon-braket-')",
                    &["CLIQ_BRAKET_S3_BUCKET", "AWS_BRAKET_S3_BUCKET"],
                ),
                (
                    "s3_prefix",
                    false,
                    "S3 key prefix (default 'cliq')",
                    &["CLIQ_BRAKET_S3_PREFIX"],
                ),
            ],
        }
    }
}

/// The settings folder: `CLIQ_CONFIG_DIR`, else `$XDG_CONFIG_HOME/cliq`, `%APPDATA%\cliq` or
/// `~/.config/cliq`.
pub fn dir() -> PathBuf {
    if let Some(d) = std::env::var_os("CLIQ_CONFIG_DIR").filter(|d| !d.is_empty()) {
        return PathBuf::from(d);
    }
    if let Some(d) = std::env::var_os("XDG_CONFIG_HOME").filter(|d| !d.is_empty()) {
        return PathBuf::from(d).join("cliq");
    }
    if cfg!(windows)
        && let Some(d) = std::env::var_os("APPDATA").filter(|d| !d.is_empty())
    {
        return PathBuf::from(d).join("cliq");
    }
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_default();
    home.join(".config").join("cliq")
}

pub fn credentials_path() -> PathBuf {
    dir().join("credentials.json")
}

#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    Env(&'static str),
    File,
}

impl Source {
    pub fn describe(&self) -> String {
        match self {
            Source::Env(n) => format!("environment variable {n}"),
            Source::File => format!("{}", credentials_path().display()),
        }
    }
}

fn file_values(p: Provider) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let Ok(text) = std::fs::read_to_string(credentials_path()) else {
        return out;
    };
    if let Ok(Json::Obj(top)) = Json::parse(&text)
        && let Some((_, Json::Obj(kv))) = top.iter().find(|(k, _)| k == p.id())
    {
        for (k, v) in kv {
            if let Json::Str(s) = v {
                out.insert(k.clone(), s.clone());
            }
        }
    }
    out
}

/// One credential and where it came from.
pub fn get(p: Provider, key: &str) -> Option<(String, Source)> {
    let (_, _, _, envs) = p.fields().iter().find(|f| f.0 == key)?;
    for e in *envs {
        if let Ok(v) = std::env::var(e)
            && !v.trim().is_empty()
        {
            return Some((v.trim().to_string(), Source::Env(e)));
        }
    }
    file_values(p)
        .remove(key)
        .filter(|v| !v.trim().is_empty())
        .map(|v| (v.trim().to_string(), Source::File))
}

pub fn value(p: Provider, key: &str) -> Option<String> {
    get(p, key).map(|(v, _)| v)
}

/// The required credentials that are missing.
pub fn missing(p: Provider) -> Vec<&'static str> {
    p.fields()
        .iter()
        .filter(|f| f.1 && get(p, f.0).is_none())
        .map(|f| f.0)
        .collect()
}

/// Every credential value of every provider, for [`redact`].
pub fn secrets() -> Vec<String> {
    let mut v = Vec::new();
    for p in ALL {
        for f in p.fields() {
            if f.0 != "region"
                && f.0 != "s3_bucket"
                && f.0 != "s3_prefix"
                && f.0 != "crn"
                && let Some(s) = value(p, f.0)
            {
                v.push(s);
            }
        }
    }
    v
}

/// `text` with every credential replaced by `***`.
pub fn redact(text: &str) -> String {
    redact_with(text, &secrets())
}

pub fn redact_with(text: &str, secrets: &[String]) -> String {
    let mut out = text.to_string();
    for s in secrets {
        if s.len() >= 4 {
            out = out.replace(s.as_str(), "***");
        }
    }
    out
}

/// A credential as it may be shown: its length and last four characters.
pub fn mask(s: &str) -> String {
    let n = s.chars().count();
    if n <= 8 {
        "****".to_string()
    } else {
        let tail: String = s.chars().skip(n - 4).collect();
        format!("****{tail} ({n} characters)")
    }
}

/// Writes one provider's credentials, keeping the others. The file is readable by its owner only.
pub fn save(p: Provider, values: &[(String, String)]) -> Result<PathBuf, String> {
    let path = credentials_path();
    let mut top: Vec<(String, Json)> = match std::fs::read_to_string(&path)
        .ok()
        .and_then(|t| Json::parse(&t).ok())
    {
        Some(Json::Obj(kv)) => kv,
        _ => Vec::new(),
    };
    top.retain(|(k, _)| k != p.id());
    if !values.is_empty() {
        top.push((
            p.id().to_string(),
            Json::Obj(
                values
                    .iter()
                    .map(|(k, v)| (k.clone(), Json::s(v.clone())))
                    .collect(),
            ),
        ));
    }
    let mut text = String::new();
    Json::Obj(top).write(&mut text);
    text.push('\n');
    write_private(&path, &text)?;
    Ok(path)
}

/// Writes a file only its owner can read (on Unix; Windows keeps the profile folder's access).
pub fn write_private(path: &std::path::Path, text: &str) -> Result<(), String> {
    use std::io::Write as _;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
    }
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opts.mode(0o600);
    }
    let mut f = opts
        .open(path)
        .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let _ = f.set_permissions(std::fs::Permissions::from_mode(0o600));
    }
    f.write_all(text.as_bytes())
        .map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// Whether the credentials file can be read by other users (Unix only).
pub fn file_too_open() -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        if let Ok(m) = std::fs::metadata(credentials_path()) {
            return m.permissions().mode() & 0o077 != 0;
        }
    }
    false
}

// ---- Job history --------------------------------------------------------------------------------

fn history_path() -> PathBuf {
    dir().join("jobs.jsonl")
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub id: String,
    pub device: String,
    pub shots: u64,
    pub submitted: u64,
    pub file: String,
    /// The qubit each classical bit read, and the circuit's width: what turns a result back
    /// into the circuit's bitstrings.
    pub measured: Vec<usize>,
    pub qubits: usize,
}

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Remembers a submitted job (`provider:id`, the device, the shot count: nothing secret).
pub fn record(e: &Entry) {
    use std::io::Write as _;
    let line = Json::obj([
        ("id", Json::s(e.id.clone())),
        ("device", Json::s(e.device.clone())),
        ("shots", Json::Num(e.shots as f64)),
        ("submitted", Json::Num(e.submitted as f64)),
        ("file", Json::s(e.file.clone())),
        (
            "measured",
            Json::Arr(e.measured.iter().map(|&q| Json::n(q)).collect()),
        ),
        ("qubits", Json::n(e.qubits)),
    ])
    .to_string_compact();
    let path = history_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = writeln!(f, "{line}");
    }
}

/// The recorded jobs, oldest first.
pub fn history() -> Vec<Entry> {
    let Ok(text) = std::fs::read_to_string(history_path()) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|l| Json::parse(l).ok())
        .filter_map(|j| {
            Some(Entry {
                id: j.get("id")?.str()?.to_string(),
                device: j.get("device")?.str()?.to_string(),
                shots: j.get("shots")?.num()? as u64,
                submitted: j.get("submitted")?.num()? as u64,
                file: j.get("file").and_then(Json::str).unwrap_or("").to_string(),
                measured: j
                    .get("measured")
                    .and_then(Json::arr)
                    .map(|a| {
                        a.iter()
                            .filter_map(|x| x.num().map(|n| n as usize))
                            .collect()
                    })
                    .unwrap_or_default(),
                qubits: j.get("qubits").and_then(Json::num).unwrap_or(0.0) as usize,
            })
        })
        .collect()
}

/// `2026-12-12 19:56:35 UTC` from Unix seconds.
pub fn utc(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    // civil-from-days (H. Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02} UTC",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_formats_known_dates() {
        assert_eq!(utc(0), "1970-01-01 00:00:00 UTC");
        assert_eq!(utc(1_781_294_195), "2026-06-12 19:56:35 UTC");
        assert_eq!(utc(951_782_400), "2000-02-29 00:00:00 UTC");
    }

    #[test]
    fn masks_show_only_the_end() {
        assert_eq!(mask("abc"), "****");
        assert_eq!(mask("abcdefghijklmnop"), "****mnop (16 characters)");
        assert!(!mask("sk-very-secret-key-1234").contains("very"));
    }

    #[test]
    fn redaction_replaces_every_copy() {
        let s = vec!["tok-12345".to_string(), "ab".to_string()];
        assert_eq!(
            redact_with("bad tok-12345 and tok-12345 ab", &s),
            "bad *** and *** ab"
        );
    }

    #[test]
    fn providers_parse_by_their_usual_names() {
        assert_eq!(Provider::parse("IBM"), Some(Provider::Ibm));
        assert_eq!(Provider::parse("aws"), Some(Provider::Braket));
        assert_eq!(Provider::parse("ionq"), Some(Provider::Ionq));
        assert_eq!(Provider::parse("rigetti"), None);
    }
}
