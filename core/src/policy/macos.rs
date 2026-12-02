//! The managed policy on macOS (RULES.md D84): the managed preferences of
//! the domain `com.turborel.studio`, as a configuration profile installs
//! them, read of the property lists macOS keeps of them, never written.
//!
//! A profile installed for the computer writes its forced values to
//! `/Library/Managed Preferences/com.turborel.studio.plist`; one installed
//! for a user, to `/Library/Managed Preferences/<user>/` and the same name.
//! Both are read, and a feature either locks off is locked. The user's
//! folder is found by the login name the session gives (`USER`). Each value
//! is a property list's true or false; a profile's own keys, `Payload` and
//! a name, describe the payload and are passed over; each file at most
//! `MAX_POLICY_BYTES` (R-SAFE-3).

use std::io::{Cursor, Read as _};
use std::path::{Path, PathBuf};

use super::{MAX_POLICY_BYTES, Managed, Setting};

/// The folder of the managed preferences configuration profiles install.
pub const MANAGED_PREFERENCES: &str = "/Library/Managed Preferences";
/// The managed preferences' file of Studio's domain, `com.turborel.studio`.
pub const DOMAIN_FILE: &str = "com.turborel.studio.plist";
/// What a profile's own keys begin with, `PayloadType` and the others,
/// which describe its payload and are no key of the policy.
const PAYLOAD_PREFIX: &str = "Payload";
/// The variable that names the session's login.
const USER_VARIABLE: &str = "USER";

/// The files of the managed preferences under `folder` for the login
/// `user`, if one: the computer's, then the user's.
pub fn files(folder: &Path, user: Option<&str>) -> Vec<PathBuf> {
    let mut files = vec![folder.join(DOMAIN_FILE)];
    // A login of a path's parts would name another folder: none such is read.
    if let Some(user) = user.filter(|u| !u.is_empty() && !u.contains(['/', '\0']) && *u != "." && *u != "..") {
        files.push(folder.join(user).join(DOMAIN_FILE));
    }
    files
}

/// The machine's policy: the managed preferences of the computer and of
/// the session's user, both read.
pub fn machine() -> Managed {
    let user = std::env::var(USER_VARIABLE).ok();
    files(Path::new(MANAGED_PREFERENCES), user.as_deref()).iter().map(|f| read_plist(f)).fold(Managed::default(), Managed::and)
}

/// The policy of the property list `path`: none if there is no file; at
/// most `MAX_POLICY_BYTES` of a dictionary, its keys the policy's; else
/// one that cannot be read.
pub fn read_plist(path: &Path) -> Managed {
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
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_POLICY_BYTES {
        return Managed::unreadable(&source, &format!("longer than {MAX_POLICY_BYTES} bytes"));
    }
    match plist::Value::from_reader(Cursor::new(bytes)) {
        Ok(plist::Value::Dictionary(dictionary)) => Managed::of_entries(
            &source,
            dictionary.into_iter().filter(|(key, _)| !key.starts_with(PAYLOAD_PREFIX)).map(|(key, value)| (key, setting(&value))),
        ),
        Ok(_) => Managed::unreadable(&source, "not a dictionary"),
        Err(e) => Managed::unreadable(&source, &e.to_string()),
    }
}

/// The setting of the property list's value `value`.
fn setting(value: &plist::Value) -> Setting {
    match value {
        plist::Value::Boolean(b) => Setting::Switch(*b),
        plist::Value::Integer(_) | plist::Value::Real(_) => Setting::Other("a number".to_owned()),
        plist::Value::String(_) => Setting::Other("text".to_owned()),
        plist::Value::Array(_) => Setting::Other("a list".to_owned()),
        plist::Value::Dictionary(_) => Setting::Other("a dictionary".to_owned()),
        _ => Setting::Other("neither true nor false".to_owned()),
    }
}

#[cfg(test)]
mod tests;
