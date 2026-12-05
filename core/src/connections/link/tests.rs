//! A connection's link read: what it may carry, and what it never does.

use super::{CONNECT_LINK, MAX_LINK_BYTES, read};

/// `uri` as a connection's link, percent-encoded as a page encodes a
/// parameter's value.
fn link(uri: &str) -> String {
    let encoded: String = uri
        .bytes()
        .map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { char::from(b).to_string() } else { format!("%{b:02X}") })
        .collect();
    format!("{CONNECT_LINK}{encoded}")
}

/// [DESIGN] D75: a link's hosts, user and settings are read into the
/// fields the connection dialog begins with, each host shown with its
/// port, and the TLS mode the link names kept and said to be named.
#[test]
fn a_link_gives_its_hosts_user_and_settings() {
    let view =
        read(&link("turborel://ann@db1.example:7000,[2001:db8::1]/?tls_mode=verify-ca&target=read-only&server_name=db.example")).unwrap();
    assert_eq!(view.hosts, ["db1.example:7000", "[2001:db8::1]:7422"]);
    assert_eq!(view.user, "ann");
    assert_eq!((view.tls_mode.as_str(), view.tls_named), ("verify-ca", true));
    assert_eq!(view.spec.host.as_deref(), Some("db1.example:7000,[2001:db8::1]"));
    assert_eq!(view.spec.target.as_deref(), Some("read-only"));
    assert_eq!(view.spec.server_name.as_deref(), Some("db.example"));
    assert_eq!(view.spec.uri, None);
}

/// [DESIGN] D75 [CLIENT The connection URI]: a link's path names the
/// database, of those the server serves, which its settings give.
#[test]
fn a_link_names_its_database() {
    let view = read(&link("turborel://ann@db.example/sales")).unwrap();
    assert!(view.spec.database.as_deref().is_some_and(|d| d.eq_ignore_ascii_case("sales")), "{:?}", view.spec.database);
    let view = read(&link("turborel://ann@db.example/?database=HR")).unwrap();
    assert_eq!(view.spec.database.as_deref(), Some("HR"));
}

/// [DESIGN] D75 D26 [RULE] R-SEC-3: a link that names no TLS mode is
/// given `verify-full`, written into its settings, so no environment's
/// mode weakens it.
#[test]
fn a_link_of_no_tls_mode_is_verified() {
    let view = read(&link("turborel://ann@db.example")).unwrap();
    assert_eq!((view.tls_mode.as_str(), view.tls_named), ("verify-full", false));
    assert_eq!(view.spec.tls_mode.as_deref(), Some("verify-full"));
}

/// [DESIGN] D75 [RULE] R-SEC-1: a link never carries a password, in its
/// user's part or as a setting.
#[test]
fn a_link_of_a_password_is_refused() {
    for uri in ["turborel://ann:secret@db.example", "turborel://ann@db.example/?password=secret", "turborel://ann:@db.example"] {
        let why = read(&link(uri)).unwrap_err();
        assert!(why.contains("never carries a password"), "{uri}: {why}");
        assert!(!why.contains("secret"), "{why}");
    }
}

/// [DESIGN] D75: a link never names a file or local socket of this
/// computer, nor a service, nor the application's name.
#[test]
fn a_link_of_a_local_path_or_service_is_refused() {
    let refused = [
        ("turborel://ann@db.example/?passfile=/tmp/p", "passfile"),
        ("turborel://ann@db.example/?tls_roots=/tmp/ca.pem", "tls_roots"),
        ("turborel://ann@db.example/?tls_certificate=/tmp/c.pem", "tls_certificate"),
        ("turborel://ann@db.example/?tls_key=/tmp/k.pem", "tls_key"),
        ("turborel://ann@db.example/?service_file=/tmp/s", "service_file"),
        ("turborel://ann@db.example/?service=prod", "service"),
        ("turborel://ann@db.example/?application_name=x", "application"),
        ("turborel://ann@%2Frun%2Fturborel.sock", "local socket"),
        ("turborel://ann@db.example,%5C%5C.%5Cpipe%5Cturborel", "local socket"),
    ];
    for (uri, named) in refused {
        let why = read(&link(uri)).unwrap_err();
        assert!(why.contains(named), "{uri}: {why}");
    }
}

/// [DESIGN] D75 [RULE] R-SEC-6: a link of another action, of more than
/// its one parameter, of a fragment, of bad encoding, of another scheme,
/// of no user, of a setting the client does not know or cannot read, or
/// too long, is refused, saying why.
#[test]
fn a_link_not_well_formed_is_refused() {
    let refused = [
        ("turborel-studio://join?code=abc".to_owned(), "not a connection's link"),
        (format!("{}&sql=x", link("turborel://ann@db.example")), "carries more"),
        (format!("{}#x", link("turborel://ann@db.example")), "carries more"),
        (format!("{CONNECT_LINK}%zz"), "percent-encoded"),
        (format!("{CONNECT_LINK}%FF"), "percent-encoded"),
        (link("http://db.example"), "does not begin turborel://"),
        (link("turborel://db.example"), "names no user"),
        (link("turborel://ann@db.example/?colour=red"), "colour"),
        (link("turborel://ann@db.example/?tls_mode=sometimes"), "sometimes"),
        (link("turborel://ann@db.example/?role=AUDITOR"), "role"),
        (format!("{CONNECT_LINK}{}", "a".repeat(MAX_LINK_BYTES)), "too long"),
    ];
    for (given, named) in refused {
        let why = read(&given).unwrap_err();
        assert!(why.contains(named), "{given}: {why}");
    }
}

/// [DESIGN] D75: a link written by hand, its URI not encoded but of no
/// `&` or `#`, is read as one encoded.
#[test]
fn a_link_written_by_hand_is_read() {
    let view = read(&format!("{CONNECT_LINK}turborel://ann@db.example:7500/?tls_mode=require")).unwrap();
    assert_eq!((view.hosts.as_slice(), view.tls_mode.as_str()), (&["db.example:7500".to_owned()][..], "require"));
}

/// [STUDIO Connecting from a link] The manual's example link is read: its
/// server, user and target, TLS given as Studio's.
#[test]
fn the_manuals_link_is_read() {
    let view = read("turborel-studio://connect?url=turborel%3A%2F%2Fann%40db1.example%3A7422%2F%3Ftarget%3Dread-only").unwrap();
    assert_eq!((view.hosts.as_slice(), view.user.as_str()), (&["db1.example:7422".to_owned()][..], "ann"));
    assert_eq!((view.spec.target.as_deref(), view.tls_mode.as_str()), (Some("read-only"), "verify-full"));
}
