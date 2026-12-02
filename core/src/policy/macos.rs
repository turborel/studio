//! The managed policy on macOS (RULES.md D84): the managed preferences of
//! the domain `com.turborel.studio`, as a configuration profile forces
//! them, read through Core Foundation's preferences, never written.
//!
//! `CFPreferencesCopyAppValue` gives each key's value as the preferences
//! resolve it, of the computer's profile or the user's, and
//! `CFPreferencesAppValueIsForced` whether a profile forces it: only a
//! forced value is the policy's, so a value the user sets themselves, as by
//! `defaults write`, locks nothing. Each key is read by its name alone, so
//! no key Studio does not know is read, and nothing of a file is held
//! (R-SAFE-3).
//!
//! What the preferences hold is read into `Preference` on macOS alone; the
//! policy made of it, by `of_preferences`, on any platform, so its tests run
//! everywhere (R-PLAT-4).

use super::{Lock, Managed, Setting};

/// Studio's domain of preferences, its bundle's identifier.
pub const DOMAIN: &str = "com.turborel.studio";

/// A key of the domain, as the preferences give it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Preference {
    /// No value, or one no profile forces: the user's own.
    Unforced,
    /// A value a profile forces, as the policy reads it.
    Forced(Setting),
}

/// The policy of `preferences`, each a key's lock and what the preferences
/// give of it: a forced value its key's, an unforced one nothing; a forced
/// value not true or false told and ignored.
pub fn of_preferences(preferences: impl IntoIterator<Item = (Lock, Preference)>) -> Managed {
    let forced = preferences.into_iter().filter_map(|(lock, preference)| match preference {
        Preference::Forced(setting) => Some((lock.key().to_owned(), setting)),
        Preference::Unforced => None,
    });
    Managed::of_entries(&format!("the managed preferences of {DOMAIN}"), forced)
}

/// The machine's policy: each key of the domain the preferences force.
#[cfg(target_os = "macos")]
pub fn machine() -> Managed {
    use objc2_core_foundation::{CFBoolean, CFPreferencesAppValueIsForced, CFPreferencesCopyAppValue, CFString};
    let domain = CFString::from_str(DOMAIN);
    of_preferences(Lock::ALL.into_iter().map(|lock| {
        let key = CFString::from_str(lock.key());
        if !CFPreferencesAppValueIsForced(&key, &domain) {
            return (lock, Preference::Unforced);
        }
        let setting = match CFPreferencesCopyAppValue(&key, &domain) {
            Some(value) => value
                .downcast_ref::<CFBoolean>()
                .map_or_else(|| Setting::Other("neither true nor false".to_owned()), |b| Setting::Switch(b.as_bool())),
            None => return (lock, Preference::Unforced),
        };
        (lock, Preference::Forced(setting))
    }))
}

#[cfg(test)]
mod tests;
