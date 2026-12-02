//! The managed policy on macOS's tests (RULES.md D84, R-PLAT-4): the
//! policy made of the preferences, on any platform; the preferences
//! themselves read on macOS alone, of no profile here.

use super::{Preference, of_preferences};
use crate::policy::{Lock, Managed, Policy, Setting};

/// [DESIGN] D84 [STUDIO macOS]: a value a profile forces false locks its
/// feature, one forced true allows it, and one not forced, the user's own
/// or absent, locks nothing.
#[test]
fn only_forced_values_lock() {
    let read = of_preferences([
        (Lock::AdminActs, Preference::Forced(Setting::Switch(false))),
        (Lock::Assistant, Preference::Forced(Setting::Switch(true))),
        (Lock::ResultExport, Preference::Unforced),
        (Lock::ProductionWrites, Preference::Forced(Setting::Switch(false))),
    ]);
    assert_eq!(read, Managed { policy: Policy { admin_acts: false, production_writes: false, ..Policy::default() }, ..Managed::default() });
    assert_eq!(of_preferences(Lock::ALL.map(|lock| (lock, Preference::Unforced))), Managed::default());
}

/// The values the manual's profile forces: each key of the policy its
/// payload names, and the true or false after it.
fn manual_forced() -> Vec<(Lock, Preference)> {
    let text = crate::testing::manual_block("appendix/e-policy.md", "macOS", "xml");
    assert!(text.contains("<key>PayloadType</key>\n      <string>com.turborel.studio</string>"));
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    lines
        .windows(2)
        .filter_map(|pair| {
            let key = pair.first()?.strip_prefix("<key>")?.strip_suffix("</key>")?;
            let switch = match *pair.get(1)? {
                "<true/>" => true,
                "<false/>" => false,
                _ => return None,
            };
            Some((Lock::of_key(key)?, Preference::Forced(Setting::Switch(switch))))
        })
        .collect()
}

/// [DESIGN] D84 [RULE] R-FMT-2 [STUDIO macOS]: the manual's profile,
/// whose payload's type is Studio's domain, forces the keys it sets false,
/// and locks them.
#[test]
fn the_manuals_profile_locks_what_it_forces() {
    let expected = Policy { admin_acts: false, result_export: false, assistant: false, production_writes: false, ..Policy::default() };
    let forced = manual_forced();
    assert_eq!(forced.len(), 4);
    assert_eq!(of_preferences(forced), Managed { policy: expected, ..Managed::default() });
}

/// [DESIGN] D84 [DESIGN] D49: a forced value that is neither true nor
/// false is told and ignored, the others read.
#[test]
fn a_forced_value_not_true_or_false_is_told() {
    let read = of_preferences([
        (Lock::AdminActs, Preference::Forced(Setting::Other("neither true nor false".to_owned()))),
        (Lock::ConnectLinks, Preference::Forced(Setting::Switch(false))),
    ]);
    assert_eq!(read.policy, Policy { connect_links: false, ..Policy::default() });
    assert_eq!(read.logged.len(), 1);
    assert!(read.logged.iter().all(|l| l.contains("com.turborel.studio") && l.contains("adminActs")), "{:?}", read.logged);
}

/// [DESIGN] D84: the preferences are read through Core Foundation, each
/// key by its name, and tell nothing of a value they do not force; this
/// machine has no profile of Studio's domain.
#[cfg(target_os = "macos")]
#[test]
fn the_preferences_are_read() {
    let read = super::machine();
    assert_eq!(read.unreadable, None);
    assert!(read.logged.is_empty(), "{:?}", read.logged);
}

/// The variable that runs the test of a policy forced on this machine, set
/// and not empty: `cargo xtask managed-policy` sets it, having written the
/// policy as root, as CI's macOS runner may.
#[cfg(target_os = "macos")]
const FORCED_VARIABLE: &str = "STUDIO_TEST_MANAGED_POLICY";

/// [DESIGN] D84 [STUDIO macOS]: the managed preferences `cargo xtask
/// managed-policy` writes are forced, and read through Core Foundation as
/// the policy: adminActs and productionWrites forced false lock, assistant
/// forced true allows, the keys not written lock nothing. Skipped, saying
/// so, unless `STUDIO_TEST_MANAGED_POLICY` is set.
#[cfg(target_os = "macos")]
#[test]
fn a_forced_policy_is_read() {
    if std::env::var(FORCED_VARIABLE).map_or(true, |set| set.is_empty()) {
        println!("skipped: {FORCED_VARIABLE} is not set, so no policy is forced here");
        return;
    }
    let read = super::machine();
    assert_eq!(read, Managed { policy: Policy { admin_acts: false, production_writes: false, ..Policy::default() }, ..Managed::default() });
}
