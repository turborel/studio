//! A client identity held in memory: read of the keychain's PEM, of a
//! credential helper's answer, and of files, with nothing of its key told.

use super::{IdentitySource, MAX_IDENTITY_BYTES, answered, imported, of_pem, rfc3339, words};
use crate::secret::Secret;

/// A certificate of `name`, self-signed, valid through 2030, and its key,
/// each PEM.
fn made(name: &str) -> (String, String) {
    let mut params = rcgen::CertificateParams::new(Vec::<String>::new()).unwrap();
    params.distinguished_name.push(rcgen::DnType::CommonName, name);
    params.not_before = rcgen::date_time_ymd(2025, 1, 1);
    params.not_after = rcgen::date_time_ymd(2030, 1, 1);
    let key = rcgen::KeyPair::generate().unwrap();
    let certificate = params.self_signed(&key).unwrap();
    (certificate.pem(), key.serialize_pem())
}

/// [CLIENT A certificate held in memory] [DESIGN] D85: a chain and its key
/// kept together are read as one identity, its certificate told by its
/// subject and last second; a PEM of no key is refused, 08001.
#[test]
fn a_kept_identity_is_read() {
    let (chain, key) = made("ann");
    let identity = of_pem(&Secret::new(format!("{chain}{key}"))).unwrap();
    let view = super::IdentityView::from(identity.certificate());
    assert_eq!((view.subject.as_str(), view.common_name.as_deref()), ("CN=ann", Some("ann")));
    assert!(view.not_after.starts_with("2030-01-01"), "{}", view.not_after);
    assert_eq!(of_pem(&Secret::new(chain)).unwrap_err().sqlstate, "08001");
}

/// [CLIENT A certificate held in memory] [RULE] R-SEC-1: files are
/// imported as one secret, checked first; a key not the certificate's is
/// refused, and no failure quotes the key.
#[test]
fn files_are_imported_checked() {
    let dir = std::env::temp_dir().join(format!("studio-identity-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let ((chain, key), (_, other)) = (made("ann"), made("bob"));
    for (name, text) in [("ann.pem", &chain), ("ann.key", &key), ("bob.key", &other)] {
        std::fs::write(dir.join(name), text).unwrap();
    }
    let (kept, view) = imported(&dir.join("ann.pem"), &dir.join("ann.key")).unwrap();
    assert_eq!(view.subject, "CN=ann");
    assert!(of_pem(&kept).is_ok());
    let refused = imported(&dir.join("ann.pem"), &dir.join("bob.key")).unwrap_err();
    assert_eq!(refused.sqlstate, "08001");
    assert!(!refused.message.contains("PRIVATE KEY"), "{}", refused.message);
    assert!(imported(&dir.join("none.pem"), &dir.join("ann.key")).is_err());
    std::fs::write(dir.join("long.pem"), "x".repeat(MAX_IDENTITY_BYTES + 1)).unwrap();
    assert!(imported(&dir.join("long.pem"), &dir.join("ann.key")).unwrap_err().message.contains("longer than"));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// [DESIGN] D85: a helper's answer gives the user, the URI and the
/// identity, and expires at the sooner of its `expires` and the
/// certificate's last second; seconds and RFC 3339 are both read.
#[test]
fn a_helpers_answer_is_read() {
    let (chain, key) = made("svc");
    let json = |expires: &str| {
        Secret::new(
            serde_json::json!({"user": "SVC", "certificate": chain, "key": key, "url": "turborel://db.example/sales", "expires": serde_json::from_str::<serde_json::Value>(expires).unwrap()})
                .to_string(),
        )
    };
    let helped = answered(&json(r#""2026-12-05T10:00:00Z""#)).unwrap();
    assert_eq!((helped.user.as_deref(), helped.url.as_deref()), (Some("SVC"), Some("turborel://db.example/sales")));
    assert_eq!(helped.expires, 1_796_464_800);
    assert_eq!(answered(&json("1700000000")).unwrap().expires, 1_700_000_000);
    let late = answered(&json("4000000000")).unwrap();
    assert_eq!(late.expires, late.identity.certificate().not_after.unix_seconds());
    assert!(!format!("{late:?}").contains("PRIVATE"));
    for bad in [r#""tomorrow""#, "true", r#""2026-13-01T00:00:00Z""#] {
        assert_eq!(answered(&json(bad)).unwrap_err().sqlstate, "08001", "{bad}");
    }
    let refused = answered(&Secret::new(format!("{{\"certificate\": 1, \"key\": \"{}\"}}", key.replace('\n', "\\n")))).unwrap_err();
    assert!(!refused.message.contains("PRIVATE"), "{}", refused.message);
    assert!(answered(&Secret::new("x".repeat(MAX_IDENTITY_BYTES + 1))).unwrap_err().message.contains("longer than"));
}

/// [DESIGN] D85: RFC 3339 times in UTC are read, others refused.
#[test]
fn times_are_read() {
    assert_eq!(rfc3339("1970-01-01T00:00:00Z"), Some(0));
    assert_eq!(rfc3339("2000-03-01T00:00:00.5+00:00"), Some(951_868_800));
    assert_eq!(rfc3339("2026-12-05 10:00:00Z"), Some(1_796_464_800));
    assert_eq!(rfc3339("2026-12-05T10:00:00+01:00"), None);
    assert_eq!(rfc3339("2026-12-05T24:00:00Z"), None);
}

/// [DESIGN] D85: a helper's command is split as a shell splits words, of
/// no shell; a quote not closed, no word, or a NUL is refused.
#[test]
fn a_command_is_split_into_words() {
    assert_eq!(words("vault-helper  --role 'db reader' \"x y\"").unwrap(), ["vault-helper", "--role", "db reader", "x y"]);
    assert_eq!(words("a ''").unwrap(), ["a", ""]);
    assert!(words("a 'b").is_err());
    assert!(words("   ").is_err());
    assert!(words("a\0b").is_err());
    let source: IdentitySource = serde_json::from_str(r#"{"from":"helper","command":"h --x"}"#).unwrap();
    assert_eq!(source, IdentitySource::Helper { command: "h --x".to_owned() });
    assert!(serde_json::from_str::<IdentitySource>(r#"{"from":"file"}"#).is_err());
}

/// [DESIGN] D85: a helper that cannot be run, that fails, or that takes
/// too long is refused, told by its first line of error output alone.
#[cfg(unix)]
#[test]
fn a_helper_that_fails_is_refused() {
    use std::time::Duration;

    use super::run_helper;
    let missing = run_helper("/nonexistent/studio-helper", Duration::from_secs(5)).unwrap_err();
    assert!(missing.message.contains("cannot be run"), "{}", missing.message);
    let failed = run_helper("sh -c 'echo no ticket >&2; echo second >&2; exit 3'", Duration::from_secs(5)).unwrap_err();
    assert_eq!(failed.sqlstate, "08001");
    assert!(failed.message.ends_with(": no ticket"), "{}", failed.message);
    let slow = run_helper("sleep 5", Duration::from_millis(100)).unwrap_err();
    assert!(slow.message.contains("no answer within"), "{}", slow.message);
    let junk = run_helper("echo not-json", Duration::from_secs(5)).unwrap_err();
    assert!(junk.message.contains("not JSON"), "{}", junk.message);
}

/// A helper's answer of a certificate of `name`, expiring at `expires`.
fn helped(name: &str, expires: i64) -> super::Helped {
    let (chain, key) = made(name);
    let json = serde_json::json!({"user": name.to_uppercase(), "certificate": chain, "key": key, "url": "turborel://db.example/", "expires": expires});
    answered(&Secret::new(json.to_string())).unwrap()
}

/// [CLIENT Replacing credentials] [DESIGN] D85: a helper's identity is
/// kept and given again until it is due, a minute before it expires; then
/// the helper is run again and the kept credentials replaced in place, so
/// a connection made of the old ones presents the new; one given expired
/// is refused, and a failure of its renewal leaves the kept one.
#[test]
fn a_helpers_identity_is_kept_until_due() {
    let helpers = super::Helpers::default();
    let runs = std::cell::Cell::new(0);
    let run = |name: &'static str, expires: i64| {
        let runs = &runs;
        move |_: &str| {
            runs.set(runs.get() + 1);
            Ok(helped(name, expires))
        }
    };
    let first = helpers.presented("h", 1_000, run("ann", 2_000)).unwrap();
    assert_eq!((first.user.as_deref(), runs.get()), (Some("ANN"), 1));
    assert_eq!(helpers.view("h").unwrap().subject, "CN=ann");
    helpers.presented("h", 1_900, run("bob", 9_000)).unwrap();
    assert_eq!(runs.get(), 1, "kept until a minute before it expires");
    let renewed = helpers.presented("h", 1_941, run("bob", 9_000)).unwrap();
    assert_eq!(runs.get(), 2);
    assert_eq!(first.credentials.current().unwrap().certificate().subject, "CN=bob", "replaced in place");
    assert_eq!(renewed.credentials, first.credentials);
    assert_eq!(helpers.renew_due(5_000, run("carol", 9_000)).len(), 0);
    assert_eq!(runs.get(), 2, "nothing due");
    let failed = helpers.renew_due(8_950, |_| Err(crate::error::StudioError::misuse("[DESIGN] no ticket")));
    assert_eq!(failed.len(), 1);
    assert_eq!(helpers.view("h").unwrap().subject, "CN=bob");
    let expired = helpers.presented("old", 3_000, run("dan", 2_000)).unwrap_err();
    assert_eq!(expired.sqlstate, "08001");
    helpers.forget();
    assert!(helpers.view("h").is_none());
}

/// [DESIGN] D85 [RULE] R-SEC-1: a saved connection presents nothing of its
/// own with no source; the identity the keychain keeps, refused until one
/// is imported; and a helper's, its user and URI over the settings'.
#[test]
fn a_saved_connection_presents_its_identity() {
    use crate::connections::spec::ConnectionSpec;
    use crate::saved::{PasswordChange, SavedConnection, SavedConnections};
    let path = crate::testing::scratch("identity/presenting").join("connections.json");
    let saved = SavedConnections::new(path, std::sync::Arc::new(crate::secrets::MemorySecrets::default()));
    let helpers = super::Helpers::default();
    let spec = ConnectionSpec { host: Some("db.example".into()), user: Some("ann".into()), ..ConnectionSpec::default() };
    let connection = SavedConnection {
        id: String::new(),
        name: "Kept".into(),
        folder: Vec::new(),
        spec,
        environment: crate::saved::Environment::Development,
        colour: None,
        read_only: false,
        pinned: false,
        favourites: Vec::new(),
        embedded: None,
        workspace_view: None,
        identity: None,
    };
    let none = |_: &str| -> crate::error::Result<super::Helped> { panic!("no helper runs") };
    let plain = saved.save(connection.clone(), PasswordChange::Keep).unwrap();
    assert!(super::presenting((&saved, &helpers), &plain, 0, none).unwrap().1.is_none());
    let kept = saved.save(SavedConnection { identity: Some(IdentitySource::Keychain), ..plain.clone() }, PasswordChange::Keep).unwrap();
    assert_eq!(super::presenting((&saved, &helpers), &kept, 0, none).unwrap_err().sqlstate, "08001");
    let (chain, key) = made("ann");
    saved.keep_identity(&kept.id, Some(&Secret::new(format!("{chain}{key}")))).unwrap();
    let (_, credentials) = super::presenting((&saved, &helpers), &kept, 0, none).unwrap();
    assert_eq!(credentials.unwrap().current().unwrap().certificate().subject, "CN=ann");
    saved.keep_identity(&kept.id, None).unwrap();
    assert!(saved.identity(&kept.id).unwrap().is_none());
    assert!(saved.keep_identity("nobody", None).is_err());
    let helper = SavedConnection { identity: Some(IdentitySource::Helper { command: "h".into() }), ..kept };
    let (spec, credentials) = super::presenting((&saved, &helpers), &helper, 0, |_| Ok(helped("svc", 9_000))).unwrap();
    assert_eq!((spec.user.as_deref(), spec.uri.as_deref()), (Some("SVC"), Some("turborel://db.example/")));
    assert!(credentials.is_some());
    let bad = SavedConnection { identity: Some(IdentitySource::Helper { command: "'unclosed".into() }), ..plain };
    assert!(saved.save(bad, PasswordChange::Keep).is_err());
}
