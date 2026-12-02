//! The managed policy (RULES.md D84): the features a machine's
//! administrator locks off for everyone on it, read once as Studio starts,
//! of the platform's own place, and never written. Each key is true or
//! absent to allow its feature, false to lock it. A key Studio does not know
//! is told in the failures' log (D49) and ignored; a policy that cannot be
//! read is told, and locks nothing. The server stays the only security
//! boundary: a lock takes from what the window offers, never from what the
//! server allows.
//!
//! Each platform's reader is chosen by `cfg` (R-PLAT-2), every one of them
//! of at most `MAX_POLICY_BYTES` (R-SAFE-3): Linux and the other Unix
//! systems read `/etc/turborel-studio/policy.json`, of format 1 (R-FMT-1);
//! macOS the managed preferences of `com.turborel.studio` a configuration
//! profile installs (`macos`); Windows the registry's
//! `HKLM\SOFTWARE\Policies\Turborel\Studio` (`windows`).

use std::io::Read as _;
use std::path::Path;

use serde::Serialize;

use crate::error::{Result, StudioError};
use crate::guard::policy::Guards;
use crate::saved::Environment;
use crate::store::{FORMAT, FORMAT_KEY};

/// The policy's file on Linux and the other Unix systems (D84).
pub const POLICY_FILE: &str = "/etc/turborel-studio/policy.json";
/// The longest policy read, in bytes: a policy is a handful of keys, so
/// one longer is no policy (R-SAFE-3).
pub const MAX_POLICY_BYTES: u64 = 64 * 1024;
/// The longest key named in the failures' log, in characters.
const MAX_KEY_TOLD: usize = 100;
/// What a lock says where it stands (D84).
pub const LOCKED: &str = "Turned off by your organisation";

/// A feature the policy may lock off, by its key (D84).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lock {
    /// `adminActs`: the administration acts (D57).
    AdminActs,
    /// `resultExport`: exporting and copying a result's rows (D39).
    ResultExport,
    /// `activityRecordings`: saving an activity recording.
    ActivityRecordings,
    /// `assistant`: the assistant (D55).
    Assistant,
    /// `connectLinks`: connection links (D75), refused as they are read.
    ConnectLinks,
    /// `productionWrites`: a write on a production connection (R-SEC-7).
    ProductionWrites,
}

impl Lock {
    /// Every lock, in the order the manual lists them.
    pub const ALL: [Lock; 6] =
        [Lock::AdminActs, Lock::ResultExport, Lock::ActivityRecordings, Lock::Assistant, Lock::ConnectLinks, Lock::ProductionWrites];

    /// Its key, as each platform's policy names it.
    pub fn key(self) -> &'static str {
        match self {
            Lock::AdminActs => "adminActs",
            Lock::ResultExport => "resultExport",
            Lock::ActivityRecordings => "activityRecordings",
            Lock::Assistant => "assistant",
            Lock::ConnectLinks => "connectLinks",
            Lock::ProductionWrites => "productionWrites",
        }
    }

    /// The lock of `key`, if Studio knows it.
    pub fn of_key(key: &str) -> Option<Lock> {
        Lock::ALL.into_iter().find(|lock| lock.key() == key)
    }
}

/// What the policy allows: each feature true unless a lock turned it off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[expect(clippy::struct_excessive_bools, reason = "D84: the policy is six switches, each named as its key")]
pub struct Policy {
    /// Whether the administration acts are offered.
    pub admin_acts: bool,
    /// Whether a result's rows may be exported and copied.
    pub result_export: bool,
    /// Whether an activity recording may be saved.
    pub activity_recordings: bool,
    /// Whether the assistant may be asked.
    pub assistant: bool,
    /// Whether connection links may be opened.
    pub connect_links: bool,
    /// Whether a production connection may write.
    pub production_writes: bool,
}

impl Default for Policy {
    /// No policy: everything allowed.
    fn default() -> Policy {
        Policy {
            admin_acts: true,
            result_export: true,
            activity_recordings: true,
            assistant: true,
            connect_links: true,
            production_writes: true,
        }
    }
}

impl Policy {
    /// Whether `lock`'s feature is allowed.
    pub fn allows(self, lock: Lock) -> bool {
        match lock {
            Lock::AdminActs => self.admin_acts,
            Lock::ResultExport => self.result_export,
            Lock::ActivityRecordings => self.activity_recordings,
            Lock::Assistant => self.assistant,
            Lock::ConnectLinks => self.connect_links,
            Lock::ProductionWrites => self.production_writes,
        }
    }

    /// Sets whether `lock`'s feature is allowed.
    fn set(&mut self, lock: Lock, allowed: bool) {
        let switch = match lock {
            Lock::AdminActs => &mut self.admin_acts,
            Lock::ResultExport => &mut self.result_export,
            Lock::ActivityRecordings => &mut self.activity_recordings,
            Lock::Assistant => &mut self.assistant,
            Lock::ConnectLinks => &mut self.connect_links,
            Lock::ProductionWrites => &mut self.production_writes,
        };
        *switch = allowed;
    }

    /// Nothing, if `lock`'s feature is allowed; else its refusal, `what`
    /// naming the feature.
    ///
    /// # Errors
    ///
    /// SQLCODE -910, the feature turned off by the policy.
    pub fn check(self, lock: Lock, what: &str) -> Result<()> {
        if self.allows(lock) {
            return Ok(());
        }
        Err(StudioError::misuse(format!("[DESIGN] D84: {what}: {LOCKED} (the managed policy's {})", lock.key())))
    }

    /// `guards` under the policy: a production connection's made read-only,
    /// each transaction begun READ ONLY (R-SEC-7, D29), if production writes
    /// are locked off; else as they are.
    pub fn guards(self, guards: Guards) -> Guards {
        if self.production_writes || guards.environment != Environment::Production {
            return guards;
        }
        Guards { read_only: true, locked: true, ..guards }
    }
}

/// A value of the policy, as its platform holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Setting {
    /// True or false.
    Switch(bool),
    /// Anything else, by what it is, as "a number".
    Other(String),
}

/// The policy as it was read: what it allows, what to tell the window, and
/// what to keep in the failures' log.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Managed {
    /// What it allows.
    pub policy: Policy,
    /// Why it could not be read, if it could not, which the window tells.
    pub unreadable: Option<String>,
    /// What the failures' log is told of it: its keys not known, its
    /// values not true or false, why it could not be read.
    #[serde(skip)]
    pub logged: Vec<String>,
}

impl Managed {
    /// The policy of `entries`, each a key and its value, of `source`: a
    /// key known locks its feature off if false; one unknown, or a value
    /// not true or false, told in the log and ignored.
    pub fn of_entries(source: &str, entries: impl IntoIterator<Item = (String, Setting)>) -> Managed {
        let mut managed = Managed::default();
        for (key, value) in entries {
            let told: String = key.chars().take(MAX_KEY_TOLD).collect();
            match (Lock::of_key(&key), value) {
                (Some(lock), Setting::Switch(allowed)) => managed.policy.set(lock, allowed),
                (Some(_), Setting::Other(what)) => {
                    managed.logged.push(format!("[DESIGN] D84: {source}: {told} is {what}, not true or false, so it is ignored"));
                }
                (None, _) => managed.logged.push(format!("[DESIGN] D84: {source}: {told} is no key Studio knows, so it is ignored")),
            }
        }
        managed
    }

    /// This policy and `other`, both read: a feature allowed only where
    /// both allow it, what either tells told.
    #[must_use]
    pub fn and(self, other: Managed) -> Managed {
        let mut policy = self.policy;
        for lock in Lock::ALL {
            policy.set(lock, self.policy.allows(lock) && other.policy.allows(lock));
        }
        let unreadable = match (self.unreadable, other.unreadable) {
            (Some(first), Some(second)) => Some(format!("{first} {second}")),
            (first, second) => first.or(second),
        };
        Managed { policy, unreadable, logged: [self.logged, other.logged].concat() }
    }

    /// No policy, as `source` could not be read, `why`: it locks nothing,
    /// and is told.
    pub fn unreadable(source: &str, why: &str) -> Managed {
        let told = format!("The managed policy, {source}, could not be read, so it locks nothing: {why}");
        Managed { policy: Policy::default(), unreadable: Some(told.clone()), logged: vec![format!("[DESIGN] D84: {told}")] }
    }
}

/// The policy of the JSON file `path`, as Linux and the other Unix systems
/// keep it: none if there is no file; at most `MAX_POLICY_BYTES` of an
/// object of format 1, whose other keys are the policy's. The file is only
/// read, never set aside nor written.
pub fn read_file(path: &Path) -> Managed {
    let source = path.display().to_string();
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Managed::default(),
        Err(e) => return Managed::unreadable(&source, &e.to_string()),
    };
    let mut bytes = Vec::new();
    if let Err(e) = file.take(MAX_POLICY_BYTES.saturating_add(1)).read_to_end(&mut bytes) {
        return Managed::unreadable(&source, &e.to_string());
    }
    match of_json(&bytes) {
        Ok(entries) => Managed::of_entries(&source, entries),
        Err(why) => Managed::unreadable(&source, &why),
    }
}

/// The entries of the policy `bytes` hold, if they are one: at most
/// `MAX_POLICY_BYTES` of a JSON object of format 1; else why not.
fn of_json(bytes: &[u8]) -> std::result::Result<Vec<(String, Setting)>, String> {
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_POLICY_BYTES {
        return Err(format!("longer than {MAX_POLICY_BYTES} bytes"));
    }
    let json: serde_json::Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let serde_json::Value::Object(object) = json else { return Err("not a JSON object".to_owned()) };
    let format = object.get(FORMAT_KEY).and_then(serde_json::Value::as_u64);
    if format != Some(u64::from(FORMAT)) {
        return Err(format!("of format {format:?}, where Studio reads format {FORMAT} alone"));
    }
    Ok(object.into_iter().filter(|(key, _)| key != FORMAT_KEY).map(|(key, value)| (key, json_setting(&value))).collect())
}

/// The setting of the JSON value `value`.
fn json_setting(value: &serde_json::Value) -> Setting {
    match value {
        serde_json::Value::Bool(b) => Setting::Switch(*b),
        serde_json::Value::Null => Setting::Other("null".to_owned()),
        serde_json::Value::Number(_) => Setting::Other("a number".to_owned()),
        serde_json::Value::String(_) => Setting::Other("text".to_owned()),
        serde_json::Value::Array(_) => Setting::Other("a list".to_owned()),
        serde_json::Value::Object(_) => Setting::Other("an object".to_owned()),
    }
}

/// The machine's policy, of its platform's place (D84, R-PLAT-2): on Linux
/// and the other Unix systems, `POLICY_FILE`.
#[cfg(all(unix, not(target_os = "macos")))]
pub fn machine() -> Managed {
    read_file(Path::new(POLICY_FILE))
}

/// The machine's policy, of its platform's place (D84, R-PLAT-2): on
/// macOS, the managed preferences a configuration profile installs.
#[cfg(target_os = "macos")]
pub fn machine() -> Managed {
    macos::machine()
}

/// The machine's policy, of its platform's place (D84, R-PLAT-2): on
/// Windows, the registry's policy key.
#[cfg(windows)]
pub fn machine() -> Managed {
    windows::machine()
}

/// The machine's policy on a platform of no policy's place D84 names,
/// neither Unix nor Windows: none, which locks nothing.
#[cfg(not(any(unix, windows)))]
pub fn machine() -> Managed {
    Managed::default()
}

#[cfg(target_os = "macos")]
pub mod macos;
pub mod windows;

#[cfg(test)]
mod tests;
