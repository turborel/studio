//! The managed policy on macOS's tests (RULES.md D84): property lists in
//! a scratch folder, as a configuration profile leaves them.

use std::path::Path;

use super::{DOMAIN_FILE, files, read_plist};
use crate::policy::{MAX_POLICY_BYTES, Managed, Policy};

/// The payload of the manual's profile: its first content's dictionary.
fn manual_payload() -> plist::Dictionary {
    let text = crate::testing::manual_block("appendix/e-policy.md", "macOS", "xml");
    let profile = plist::Value::from_reader_xml(text.as_bytes()).unwrap();
    let content = profile.as_dictionary().unwrap().get("PayloadContent").unwrap().as_array().unwrap();
    content.first().unwrap().as_dictionary().unwrap().clone()
}

/// [DESIGN] D84 [RULE] R-FMT-2 [STUDIO macOS]: the manual's profile's
/// payload, as macOS keeps it, in XML and binary alike, locks what it sets
/// false, its own `Payload` keys passed over, nothing told.
#[test]
fn the_manuals_profile_is_read() {
    let dir = crate::testing::scratch("policy/macos/manual");
    let expected = Policy { admin_acts: false, result_export: false, assistant: false, production_writes: false, ..Policy::default() };
    let payload = plist::Value::Dictionary(manual_payload());
    payload.to_file_xml(dir.join("xml.plist")).unwrap();
    payload.to_file_binary(dir.join("binary.plist")).unwrap();
    for name in ["xml.plist", "binary.plist"] {
        assert_eq!(read_plist(&dir.join(name)), Managed { policy: expected, unreadable: None, logged: Vec::new() }, "{name}");
    }
}

/// [DESIGN] D84: the computer's file and the user's are read, the user's
/// of a login alone; a feature either locks off is locked, and no file
/// locks nothing.
#[test]
fn the_computers_and_the_users_are_both_read() {
    let dir = crate::testing::scratch("policy/macos/both");
    assert_eq!(files(&dir, Some("ann")), [dir.join(DOMAIN_FILE), dir.join("ann").join(DOMAIN_FILE)]);
    for bad in [None, Some(""), Some(".."), Some("a/b")] {
        assert_eq!(files(&dir, bad), [dir.join(DOMAIN_FILE)], "{bad:?}");
    }
    std::fs::create_dir_all(dir.join("ann")).unwrap();
    let mut computer = plist::Dictionary::new();
    computer.insert("adminActs".into(), plist::Value::Boolean(false));
    computer.insert("assistant".into(), plist::Value::Boolean(true));
    plist::Value::Dictionary(computer).to_file_xml(dir.join(DOMAIN_FILE)).unwrap();
    let mut user = plist::Dictionary::new();
    user.insert("adminActs".into(), plist::Value::Boolean(true));
    user.insert("assistant".into(), plist::Value::Boolean(false));
    plist::Value::Dictionary(user).to_file_xml(dir.join("ann").join(DOMAIN_FILE)).unwrap();
    let read = files(&dir, Some("ann")).iter().map(|f| read_plist(f)).fold(Managed::default(), Managed::and);
    assert_eq!(read.policy, Policy { admin_acts: false, assistant: false, ..Policy::default() });
    assert_eq!(read_plist(&dir.join("none").join(DOMAIN_FILE)), Managed::default());
}

/// [DESIGN] D84 [DESIGN] D49: a key Studio does not know, and a value not
/// true or false, are told and ignored.
#[test]
fn unknown_keys_and_values_are_told() {
    let path = crate::testing::scratch("policy/macos/unknown").join(DOMAIN_FILE);
    let mut keys = plist::Dictionary::new();
    keys.insert("exportRows".into(), plist::Value::Boolean(false));
    keys.insert("assistant".into(), plist::Value::Integer(0.into()));
    keys.insert("resultExport".into(), plist::Value::String("no".into()));
    keys.insert("adminActs".into(), plist::Value::Data(vec![0]));
    keys.insert("connectLinks".into(), plist::Value::Boolean(false));
    plist::Value::Dictionary(keys).to_file_xml(&path).unwrap();
    let read = read_plist(&path);
    assert_eq!(read.policy, Policy { connect_links: false, ..Policy::default() });
    assert_eq!(read.logged.len(), 4, "{:?}", read.logged);
    assert!(read.logged.iter().any(|l| l.contains("assistant is a number")));
}

/// [DESIGN] D84 [RULE] R-SAFE-3: a file that is no property list, not a
/// dictionary, past its bound, or no file at all but a folder, cannot be
/// read: told, it locks nothing.
#[test]
fn a_file_that_cannot_be_read_locks_nothing() {
    let dir = crate::testing::scratch("policy/macos/bad");
    let write = |name: &str, bytes: &[u8]| {
        std::fs::write(dir.join(name), bytes).unwrap();
        dir.join(name)
    };
    let long =
        format!("<plist><dict><key>adminActs</key><false/></dict></plist>{}", " ".repeat(usize::try_from(MAX_POLICY_BYTES).unwrap()));
    for (path, why) in [
        (write("garbage", b"not a property list"), ""),
        (write("array", b"<plist><array><false/></array></plist>"), "not a dictionary"),
        (write("long", long.as_bytes()), "longer than"),
        (dir.clone(), ""),
    ] {
        let read = read_plist(Path::new(&path));
        assert_eq!(read.policy, Policy::default(), "{}", path.display());
        assert!(read.unreadable.is_some_and(|t| t.contains(why)), "{}", path.display());
    }
}
