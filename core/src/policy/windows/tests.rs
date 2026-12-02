//! The managed policy on Windows's tests (RULES.md D84, R-PLAT-4): the
//! policy made of the registry's values, on any platform; the registry
//! itself is read on Windows alone.

use super::{MAX_VALUES, Registered, of_registry};
use crate::policy::{Managed, Policy};

/// The values the manual's `.reg` example writes: each `"name"=dword:`
/// line's name and DWORD.
fn manual_values() -> Vec<(String, Registered)> {
    let text = crate::testing::manual_block("appendix/e-policy.md", "Windows", "reg");
    assert!(text.contains(r"[HKEY_LOCAL_MACHINE\SOFTWARE\Policies\Turborel\Studio]"));
    text.lines()
        .filter_map(|line| line.split_once("=dword:"))
        .map(|(name, dword)| (name.trim_matches('"').to_owned(), Registered::Dword(u32::from_str_radix(dword, 16).unwrap())))
        .collect()
}

/// [DESIGN] D84 [RULE] R-FMT-2 [STUDIO Windows]: the manual's `.reg`
/// example's values lock what each sets 0, nothing told.
#[test]
fn the_manuals_reg_file_is_read() {
    let expected = Policy { admin_acts: false, result_export: false, assistant: false, production_writes: false, ..Policy::default() };
    assert_eq!(of_registry(manual_values()), Managed { policy: expected, unreadable: None, logged: Vec::new() });
}

/// [DESIGN] D84 [DESIGN] D49: a DWORD of 1 allows; one of another number,
/// a value of another type, and a name Studio does not know, are told and
/// ignored; no value locks nothing.
#[test]
fn values_not_of_the_policy_are_told() {
    assert_eq!(of_registry(Vec::new()), Managed::default());
    let read = of_registry([
        ("adminActs".to_owned(), Registered::Dword(1)),
        ("assistant".to_owned(), Registered::Dword(2)),
        ("resultExport".to_owned(), Registered::Other("a value of type String, not a DWORD".to_owned())),
        ("exportRows".to_owned(), Registered::Dword(0)),
        ("connectLinks".to_owned(), Registered::Dword(0)),
    ]);
    assert_eq!(read.policy, Policy { connect_links: false, ..Policy::default() });
    assert_eq!(read.logged.len(), 3, "{:?}", read.logged);
    assert!(read.logged.iter().any(|l| l.contains("assistant is a DWORD of neither 0 nor 1")));
}

/// [RULE] R-SAFE-3 [DESIGN] D84: a key of more values than a policy holds
/// is not read, and locks nothing.
#[test]
fn a_key_past_its_bound_locks_nothing() {
    let many = (0..=MAX_VALUES).map(|i| (format!("v{i}"), Registered::Dword(0)));
    let read = of_registry(many.chain([("adminActs".to_owned(), Registered::Dword(0))]));
    assert_eq!(read.policy, Policy::default());
    assert!(read.unreadable.is_some_and(|t| t.contains(&format!("more than {MAX_VALUES} values"))));
}

/// The variable that runs the test of the registry's policy on this
/// machine, set and not empty: `cargo xtask managed-policy` sets it, having
/// written the policy's key as an administrator, as CI's Windows runner may.
#[cfg(windows)]
const FORCED_VARIABLE: &str = "STUDIO_TEST_MANAGED_POLICY";

/// [DESIGN] D84 [STUDIO Windows]: the registry's policy `cargo xtask
/// managed-policy` writes is read as the policy: adminActs and
/// productionWrites, DWORDs of 0, lock; assistant, of the wrong type, is
/// told and ignored; the values not written lock nothing. Skipped, saying
/// so, unless `STUDIO_TEST_MANAGED_POLICY` is set.
#[cfg(windows)]
#[test]
fn a_forced_policy_is_read() {
    if std::env::var(FORCED_VARIABLE).map_or(true, |set| set.is_empty()) {
        println!("skipped: {FORCED_VARIABLE} is not set, so no policy is written here");
        return;
    }
    let read = super::machine();
    assert_eq!(read.policy, Policy { admin_acts: false, production_writes: false, ..Policy::default() });
    assert_eq!(read.unreadable, None);
    assert_eq!(read.logged.len(), 1, "{:?}", read.logged);
    assert!(read.logged.iter().all(|l| l.contains("assistant") && l.contains("not a DWORD")), "{:?}", read.logged);
}
