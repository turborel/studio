//! A client certificate and its key held in memory, never in a file of
//! Studio's (RULES.md D85, R-SEC-1): kept in the keychain, or given for a
//! time by a credential helper, an external command the user names, and
//! presented through turborel-client's `Credentials`
//! (`[CLIENT A certificate held in memory]`). What the certificate says,
//! its subject and when it holds, is all the window is told of it
//! (`[CLIENT What the certificate says]`).

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use turborel_client::tls::Described;
use turborel_client::tls::identity::Identity;

use crate::error::{Result, StudioError};
use crate::secret::Secret;

mod kept;
pub use kept::{Helpers, Presented, RENEW_BEFORE_S};

/// The most bytes of a certificate chain and key Studio reads, of a file or
/// a helper's answer: room for a long chain.
pub const MAX_IDENTITY_BYTES: usize = 64 * 1024;
/// The most a credential helper is given to answer, so a connection never
/// waits on one that hangs: 30 seconds, a connection's own connect timeout.
pub const HELPER_WITHIN: Duration = Duration::from_secs(30);
/// How often a running helper is looked at, until it ends or its time is up.
const HELPER_LOOKED: Duration = Duration::from_millis(20);
/// The most characters of a helper's error output told, its first line,
/// which a helper must not write a secret to.
const MAX_TOLD_CHARS: usize = 300;
/// The longest command line of a helper, in bytes.
pub const MAX_COMMAND_BYTES: usize = 4096;
/// What begins a PEM private key's block, the line a chain and key kept
/// together are told apart by.
const KEY_BEGINS: &str = "-----BEGIN";
/// The word every PEM key's label holds, and no certificate's.
const KEY_LABEL: &str = "PRIVATE KEY-----";

/// Where a saved connection's client certificate and key come from, when
/// not from the files its settings name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "from", deny_unknown_fields)]
pub enum IdentitySource {
    /// The keychain, where they were imported from files once.
    Keychain,
    /// A credential helper: a command run as the connection is made, that
    /// prints JSON of the user, the certificate, the key, the URI and when
    /// they expire.
    Helper {
        /// The command and its arguments, as a shell would split them,
        /// run with no shell.
        command: String,
    },
}

/// What a certificate held in memory says, as the window shows it: never
/// its key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IdentityView {
    /// The subject, as RFC 4514 writes a name, as `CN=ann,O=Example`.
    pub subject: String,
    /// The user it signs in, its one common name, if it has one.
    pub common_name: Option<String>,
    /// The first second it holds, in Greenwich Mean Time.
    pub not_before: String,
    /// The last second it holds, in Greenwich Mean Time.
    pub not_after: String,
    /// The last second it holds, in seconds from the Unix epoch.
    pub not_after_unix: i64,
}

impl From<&Described> for IdentityView {
    fn from(d: &Described) -> IdentityView {
        IdentityView {
            subject: d.subject.clone(),
            common_name: d.common_name.clone(),
            not_before: d.not_before.to_string(),
            not_after: d.not_after.to_string(),
            not_after_unix: d.not_after.unix_seconds(),
        }
    }
}

/// What a credential helper prints, as JSON. Each field but the
/// certificate and key may be left out.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Answer {
    /// The user to connect as.
    user: Option<String>,
    /// The certificate chain, PEM, the client's own first.
    certificate: String,
    /// The private key, PEM.
    key: String,
    /// A connection URI, `turborel://…`, to connect by.
    url: Option<String>,
    /// When they expire: RFC 3339 in UTC, as `2026-12-05T10:00:00Z`, or
    /// seconds from the Unix epoch.
    expires: Option<serde_json::Value>,
}

/// What a credential helper gave: the identity, and where and as whom it
/// connects, and until when it holds.
pub struct Helped {
    /// The certificate and key, loaded.
    pub identity: Identity,
    /// The user it named, if any.
    pub user: Option<String>,
    /// The URI it named, if any.
    pub url: Option<String>,
    /// When it expires, in seconds from the Unix epoch: the sooner of its
    /// `expires` and the certificate's last second.
    pub expires: i64,
}

impl std::fmt::Debug for Helped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Helped").field("user", &self.user).field("url", &self.url).field("expires", &self.expires).finish_non_exhaustive()
    }
}

/// The refusal of a client identity, SQLSTATE 08001, as turborel-client
/// refuses one it cannot present.
fn refused(message: impl Into<String>) -> StudioError {
    StudioError::new(crate::error::CONNECTION_SQLCODE, crate::error::UNABLE_TO_CONNECT, message)
}

/// The identity of `pem`, a chain and its key kept together, the chain's
/// blocks first.
///
/// # Errors
///
/// SQLSTATE 08001 of a chain or key that cannot be read, or a key not the
/// certificate's.
pub fn of_pem(pem: &Secret) -> Result<Identity> {
    let text = pem.expose();
    let key_at = key_block(text).ok_or_else(|| refused("[DESIGN] the client identity kept holds no private key"))?;
    let (chain, key) = text.split_at(key_at);
    Ok(Identity::from_pem(chain.as_bytes(), key.as_bytes())?)
}

/// Where the first PEM private key's block of `text` begins.
fn key_block(text: &str) -> Option<usize> {
    text.match_indices(KEY_BEGINS)
        .map(|(at, _)| at)
        .find(|at| text.get(*at..).and_then(|t| t.lines().next()).is_some_and(|l| l.ends_with(KEY_LABEL)))
}

/// The chain of the file `certificate` and the key of the file `key`,
/// checked to be one identity, kept together as one secret: what the
/// keychain keeps, and what its certificate says.
///
/// # Errors
///
/// SQLCODE -910 of a file that cannot be read or is too long; SQLSTATE
/// 08001 of one that is not an identity.
pub fn imported(certificate: &std::path::Path, key: &std::path::Path) -> Result<(Secret, IdentityView)> {
    let read = |path: &std::path::Path| -> Result<String> {
        let bytes = std::fs::read(path).map_err(|e| StudioError::misuse(format!("[DESIGN] {} cannot be read: {e}", path.display())))?;
        if bytes.len() > MAX_IDENTITY_BYTES {
            return Err(StudioError::misuse(format!("[DESIGN] {} is longer than {MAX_IDENTITY_BYTES} bytes", path.display())));
        }
        String::from_utf8(bytes).map_err(|_| StudioError::misuse(format!("[DESIGN] {} is not PEM text", path.display())))
    };
    let (chain, key) = (read(certificate)?, Secret::new(read(key)?));
    let identity = Identity::from_pem(chain.as_bytes(), key.expose().as_bytes())?;
    let view = IdentityView::from(identity.certificate());
    Ok((Secret::new(format!("{}\n{}", chain.trim_end(), key.expose())), view))
}

/// `command` split into its words as a shell splits them, of no shell:
/// spaces part words, and double or single quotes keep spaces in one.
///
/// # Errors
///
/// SQLCODE -910 of no command, a quote not closed, a NUL, or a command
/// longer than `MAX_COMMAND_BYTES`.
pub fn words(command: &str) -> Result<Vec<String>> {
    if command.len() > MAX_COMMAND_BYTES || command.contains('\0') {
        return Err(StudioError::misuse(format!(
            "[DESIGN] a credential helper's command is at most {MAX_COMMAND_BYTES} bytes, with no NUL"
        )));
    }
    let (mut out, mut word, mut quote, mut begun) = (Vec::new(), String::new(), None::<char>, false);
    for c in command.chars() {
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some(_), _) => word.push(c),
            (None, '"' | '\'') => (quote, begun) = (Some(c), true),
            (None, _) if c.is_whitespace() => {
                if begun {
                    out.push(std::mem::take(&mut word));
                    begun = false;
                }
            }
            (None, _) => (word, begun) = (word + &c.to_string(), true),
        }
    }
    if quote.is_some() {
        return Err(StudioError::misuse("[DESIGN] a credential helper's command has a quote not closed"));
    }
    if begun {
        out.push(word);
    }
    if out.is_empty() { Err(StudioError::misuse("[DESIGN] a credential helper names no command")) } else { Ok(out) }
}

/// Runs the credential helper `command`, of no shell, its input empty,
/// and reads its answer: at most `MAX_IDENTITY_BYTES`, within `within`,
/// else it is ended. Its error output is told only of a helper that
/// fails, its first line.
///
/// # Errors
///
/// SQLCODE -910 of a command that cannot be run; SQLSTATE 08001 of a
/// helper that fails, takes too long, says too much or prints no
/// identity Studio can read.
pub fn run_helper(command: &str, within: Duration) -> Result<Helped> {
    let words = words(command)?;
    let (program, args) = words.split_first().ok_or_else(|| StudioError::misuse("[DESIGN] a credential helper names no command"))?;
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| StudioError::misuse(format!("[DESIGN] the credential helper {program} cannot be run: {e}")))?;
    let began = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|e| refused(format!("[DESIGN] the credential helper {program} failed: {e}")))? {
            break status;
        }
        if began.elapsed() >= within {
            let _ = child.kill(); // It is refused whether or not the kill lands.
            let _ = child.wait();
            return Err(refused(format!("[DESIGN] the credential helper {program} gave no answer within {} seconds", within.as_secs())));
        }
        std::thread::sleep(HELPER_LOOKED);
    };
    let mut out = Vec::new();
    if let Some(stdout) = child.stdout.take() {
        let limit = u64::try_from(MAX_IDENTITY_BYTES).unwrap_or(u64::MAX).saturating_add(1);
        stdout
            .take(limit)
            .read_to_end(&mut out)
            .map_err(|e| refused(format!("[DESIGN] the credential helper's answer cannot be read: {e}")))?;
    }
    if !status.success() {
        return Err(refused(format!("[DESIGN] the credential helper {program} failed, {status}{}", told(child.stderr.take()))));
    }
    answered(&Secret::new(String::from_utf8(out).map_err(|_| refused("[DESIGN] the credential helper's answer is not UTF-8"))?))
}

/// The first line of a failed helper's error output, as told: at most
/// `MAX_TOLD_CHARS` of it.
fn told(stderr: Option<std::process::ChildStderr>) -> String {
    let mut text = String::new();
    if let Some(mut stderr) = stderr {
        let _ = stderr.read_to_string(&mut text); // What it said is a courtesy; its failure is the one told.
    }
    let first: String = text.lines().next().unwrap_or_default().chars().take(MAX_TOLD_CHARS).collect();
    if first.is_empty() { String::new() } else { format!(": {first}") }
}

/// The identity of a helper's answer `json`, and where, as whom and until
/// when it connects.
///
/// # Errors
///
/// SQLSTATE 08001 of an answer too long, not of the form, of a time that
/// cannot be read, or of no identity Studio can read.
pub fn answered(json: &Secret) -> Result<Helped> {
    if json.expose().len() > MAX_IDENTITY_BYTES {
        return Err(refused(format!("[DESIGN] the credential helper's answer is longer than {MAX_IDENTITY_BYTES} bytes")));
    }
    // A failure of the JSON may quote it, and it holds a key, so it is not said.
    let answer: Answer = serde_json::from_str(json.expose())
        .map_err(|_| refused("[DESIGN] the credential helper's answer is not JSON of user, certificate, key, url and expires"))?;
    let key = Secret::new(answer.key);
    let identity = Identity::from_pem(answer.certificate.as_bytes(), key.expose().as_bytes())?;
    let last = identity.certificate().not_after.unix_seconds();
    let expires = match answer.expires.as_ref() {
        None => last,
        Some(value) => seconds(value)?.min(last),
    };
    Ok(Helped { identity, user: answer.user.filter(|u| !u.is_empty()), url: answer.url.filter(|u| !u.is_empty()), expires })
}

/// `value`, seconds from the Unix epoch or RFC 3339 in UTC, as seconds.
///
/// # Errors
///
/// SQLSTATE 08001 of a time that cannot be read.
fn seconds(value: &serde_json::Value) -> Result<i64> {
    let bad = || refused("[DESIGN] the credential helper's expires is neither seconds from the Unix epoch nor RFC 3339 in UTC");
    if let Some(n) = value.as_i64() {
        return Ok(n);
    }
    let text = value.as_str().ok_or_else(bad)?;
    rfc3339(text).ok_or_else(bad)
}

/// The seconds from the Unix epoch of `text`, `YYYY-MM-DDTHH:MM:SS` and a
/// `Z` or `+00:00` [RFC 3339 §5.6], its fraction of a second dropped.
fn rfc3339(text: &str) -> Option<i64> {
    let text = text.strip_suffix('Z').or_else(|| text.strip_suffix("+00:00"))?;
    let (date, time) = text.split_once(['T', 't', ' '])?;
    let time = time.split('.').next()?;
    let number = |s: &str| s.parse::<i64>().ok();
    let mut d = date.splitn(3, '-').map(number);
    let (year, month, day) = (d.next()??, d.next()??, d.next()??);
    let mut t = time.splitn(3, ':').map(number);
    let (hour, minute, second) = (t.next()??, t.next()??, t.next()??);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    let days = days_from_civil(year, month, day)?;
    days.checked_mul(86_400)?.checked_add(hour.checked_mul(3_600)?)?.checked_add(minute.checked_mul(60)?)?.checked_add(second)
}

/// The days from 1970-01-01 to the date `year`-`month`-`day` of the
/// proleptic Gregorian calendar, as Howard Hinnant's algorithm counts them.
fn days_from_civil(year: i64, month: i64, day: i64) -> Option<i64> {
    let y = if month <= 2 { year.checked_sub(1)? } else { year };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let shifted = if month > 2 { month.checked_sub(3)? } else { month.checked_add(9)? };
    let doy = shifted.checked_mul(153)?.checked_add(2)?.checked_div(5)?.checked_add(day)?.checked_sub(1)?;
    let doe = yoe.checked_mul(365)?.checked_add(yoe.checked_div(4)?)?.checked_sub(yoe.checked_div(100)?)?.checked_add(doy)?;
    era.checked_mul(146_097)?.checked_add(doe)?.checked_sub(719_468)
}

/// What connection `connection` presents at `now`, in seconds from the
/// Unix epoch: its settings, with the user and URI a credential helper
/// named over its own, and the credentials of its identity kept in
/// `saved`'s keychain or given by its helper, `run` running it; none of a
/// connection whose identity is its files'.
///
/// # Errors
///
/// The keychain's; SQLSTATE 08001 of a keychain that keeps no identity of
/// it, or one it cannot read; the helper's, as `Helpers::presented`.
pub fn presenting(
    (saved, helpers): (&crate::saved::SavedConnections, &Helpers),
    connection: &crate::saved::SavedConnection,
    now: i64,
    run: impl FnOnce(&str) -> Result<Helped>,
) -> Result<(crate::connections::spec::ConnectionSpec, Option<turborel_client::tls::identity::Credentials>)> {
    let mut spec = connection.spec.clone();
    match &connection.identity {
        None => Ok((spec, None)),
        Some(IdentitySource::Keychain) => {
            let pem = saved
                .identity(&connection.id)?
                .ok_or_else(|| refused("[DESIGN] the keychain keeps no client certificate of this connection: import one"))?;
            Ok((spec, Some(turborel_client::tls::identity::Credentials::new(of_pem(&pem)?))))
        }
        Some(IdentitySource::Helper { command }) => {
            let presented = helpers.presented(command, now, run)?;
            if let Some(url) = presented.url {
                spec.uri = Some(url);
            }
            if let Some(user) = presented.user {
                spec.user = Some(user);
            }
            Ok((spec, Some(presented.credentials)))
        }
    }
}

/// `at` in seconds from the Unix epoch, before it negative.
pub fn unix(at: SystemTime) -> i64 {
    match at.duration_since(UNIX_EPOCH) {
        Ok(d) => i64::try_from(d.as_secs()).unwrap_or(i64::MAX),
        Err(e) => i64::try_from(e.duration().as_secs()).map_or(i64::MIN, i64::saturating_neg),
    }
}

#[cfg(test)]
mod tests;
