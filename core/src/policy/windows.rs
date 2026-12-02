//! The managed policy on Windows (RULES.md D84): the registry's key
//! `HKLM\SOFTWARE\Policies\Turborel\Studio`, as Group Policy or a `.reg`
//! file writes it, read and never written. Each value is a DWORD of the
//! key's name, 0 locking its feature off and 1 allowing it.
//!
//! What the registry holds is read into `Registered` on Windows alone; the
//! policy made of it, by `of_registry`, on any platform, so its tests run
//! everywhere (R-PLAT-4).

use super::{Managed, Setting};

/// The policy's key, under `HKEY_LOCAL_MACHINE`.
pub const POLICY_KEY: &str = r"SOFTWARE\Policies\Turborel\Studio";
/// The policy's key as the failures' log names it.
const SOURCE: &str = r"HKLM\SOFTWARE\Policies\Turborel\Studio";
/// The most values of the key read: a policy is a handful (R-SAFE-3).
pub const MAX_VALUES: usize = 64;

/// A value of the registry, as the policy reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Registered {
    /// A DWORD, `REG_DWORD`.
    Dword(u32),
    /// A value of another type, by what it is.
    Other(String),
}

/// The policy of `values`, each a value's name and what it holds: a DWORD
/// of 0 or 1 its key's false or true, any other told and ignored; past
/// `MAX_VALUES`, none read, and the policy cannot be read.
pub fn of_registry(values: impl IntoIterator<Item = (String, Registered)>) -> Managed {
    let values: Vec<(String, Registered)> = values.into_iter().take(MAX_VALUES.saturating_add(1)).collect();
    if values.len() > MAX_VALUES {
        return Managed::unreadable(SOURCE, &format!("more than {MAX_VALUES} values"));
    }
    Managed::of_entries(
        SOURCE,
        values.into_iter().map(|(name, value)| {
            let setting = match value {
                Registered::Dword(0) => Setting::Switch(false),
                Registered::Dword(1) => Setting::Switch(true),
                Registered::Dword(_) => Setting::Other("a DWORD of neither 0 nor 1".to_owned()),
                Registered::Other(what) => Setting::Other(what),
            };
            (name, setting)
        }),
    )
}

/// The machine's policy: the values of `POLICY_KEY` under
/// `HKEY_LOCAL_MACHINE`; none if there is no such key.
#[cfg(windows)]
pub fn machine() -> Managed {
    /// `HRESULT_FROM_WIN32(ERROR_FILE_NOT_FOUND)`: the key is not there.
    const NOT_FOUND: i32 = -2_147_024_894;
    let key = match windows_registry::LOCAL_MACHINE.open(POLICY_KEY) {
        Ok(key) => key,
        Err(e) if e.code().0 == NOT_FOUND => return Managed::default(),
        Err(e) => return Managed::unreadable(SOURCE, &e.to_string()),
    };
    match key.values() {
        Ok(values) => of_registry(values.map(|(name, value)| {
            let registered = match value.ty() {
                windows_registry::Type::U32 => u32::try_from(value).map_or_else(|e| Registered::Other(e.to_string()), Registered::Dword),
                other => Registered::Other(format!("a value of type {other:?}, not a DWORD")),
            };
            (name, registered)
        })),
        Err(e) => Managed::unreadable(SOURCE, &e.to_string()),
    }
}

#[cfg(test)]
mod tests;
