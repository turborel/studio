//! A connection's link (RULES.md D75): Studio's scheme,
//! `turborel-studio://connect?url=` and a Turborel connection URI,
//! percent-encoded, read into the settings the confirmation shows and the
//! connection dialog begins with. A link carries where a server is, the
//! user, and how TLS is used, and nothing else: no password, no file nor
//! local socket of this computer, no service. TLS is `verify-full` unless
//! the link names a mode. Nothing connects until the user says.

use serde::Serialize;
use turborel_client::settings::{
    APPLICATION_NAME, CHANNEL_BINDING, CONNECT_TIMEOUT, DATABASE, HOST, Host, KEYS, LOAD_BALANCE, Options, PASSFILE, PASSWORD, PORT,
    SCHEME, SERVER_NAME, SERVICE, SERVICE_FILE, TARGET, TLS_CERTIFICATE, TLS_KEY, TLS_MODE, TLS_ROOTS, TLS_SYSTEM_ROOTS, USER,
};

use super::spec::{ConnectionSpec, DEFAULT_TLS_MODE, MAX_URI_BYTES};

/// What a connection's link begins with: Studio's scheme, the action and
/// its one parameter.
pub const CONNECT_LINK: &str = "turborel-studio://connect?url=";

/// The bytes a byte percent-encoded takes: `%` and two hexadecimal digits
/// (RFC 3986 §2.1).
const ENCODED_BYTES: usize = 3;
/// The radix of a percent-encoded byte's digits (RFC 3986 §2.1).
const HEX_RADIX: u32 = 16;

/// The longest connection's link read, in bytes: a URI of `MAX_URI_BYTES`
/// with each byte percent-encoded, after its beginning.
pub const MAX_LINK_BYTES: usize = CONNECT_LINK.len() + ENCODED_BYTES * MAX_URI_BYTES;

/// The settings a link may carry, each turborel-client's: where the
/// servers are, the database of those they serve, the user, and how TLS
/// and the connection are made.
pub const LINK_SETTINGS: [&str; 11] =
    [HOST, PORT, USER, TLS_MODE, TLS_SYSTEM_ROOTS, SERVER_NAME, CHANNEL_BINDING, TARGET, LOAD_BALANCE, CONNECT_TIMEOUT, DATABASE];

/// What a connection's link holds, as the confirmation shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectLinkView {
    /// The settings the link gives, as the connection dialog begins with
    /// them: no URI, each setting a field, the TLS mode always named.
    pub spec: ConnectionSpec,
    /// The servers, each `host:port`, in the order they are tried.
    pub hosts: Vec<String>,
    /// The user.
    pub user: String,
    /// The TLS mode the connection uses.
    pub tls_mode: String,
    /// Whether the link named the TLS mode, rather than leaving Studio's.
    pub tls_named: bool,
}

/// What `link` holds, read and checked.
///
/// # Errors
///
/// Why it is refused, in plain words: not a connection's link, more than
/// its URI, a URI that cannot be read, or a setting a link may not carry.
pub fn read(link: &str) -> Result<ConnectLinkView, String> {
    let link = link.trim();
    if link.len() > MAX_LINK_BYTES {
        return Err("the link is too long".to_owned());
    }
    let body = link.strip_prefix(CONNECT_LINK).ok_or_else(|| format!("this is not a connection's link: it begins {CONNECT_LINK}"))?;
    if body.contains(['&', '#']) {
        return Err("the link carries more than its connection URI, and is refused".to_owned());
    }
    let uri = decoded(body).ok_or_else(|| "the link's URI is not percent-encoded UTF-8".to_owned())?;
    if !uri.starts_with(SCHEME) {
        return Err(format!("the link's URI does not begin {SCHEME}"));
    }
    let options = Options::from_uri(&uri).map_err(|e| crate::error::StudioError::from(e).message)?;
    carried(&options)?;
    view(&options)
}

/// Checks `options` hold only what a link may carry.
///
/// # Errors
///
/// Why not, naming the setting.
fn carried(options: &Options) -> Result<(), String> {
    if let Some(key) = KEYS.into_iter().find(|k| !LINK_SETTINGS.contains(k) && options.get(k).is_some()) {
        return Err(why_not(key));
    }
    let local = options.get(HOST).is_some_and(|hosts| hosts.split(',').map(str::trim).any(|h| h.starts_with(['/', '\\'])));
    if local {
        return Err("a link names no local socket: a path of this computer is never taken from a link".to_owned());
    }
    if options.get(USER).is_none_or(str::is_empty) {
        return Err("the link names no user".to_owned());
    }
    Ok(())
}

/// Why the setting `key` is refused of a link.
fn why_not(key: &str) -> String {
    match key {
        PASSWORD => "a link never carries a password: type it as you connect".to_owned(),
        PASSFILE | SERVICE_FILE | TLS_ROOTS | TLS_CERTIFICATE | TLS_KEY => {
            format!("a link never names a file of this computer, as {key} does")
        }
        SERVICE => "a link never names a service of this computer's service file".to_owned(),
        APPLICATION_NAME => "a link never names the application: Studio names itself".to_owned(),
        _ => format!("a link does not carry {key}"),
    }
}

/// The view of `options`, checked: the settings resolved as
/// turborel-client resolves them, of no environment, the TLS mode Studio's
/// where the link names none.
///
/// # Errors
///
/// Why they cannot be read, as turborel-client says.
fn view(options: &Options) -> Result<ConnectLinkView, String> {
    let given = |key: &str| options.get(key).map(str::to_owned);
    let tls_named = options.get(TLS_MODE).is_some();
    let spec = ConnectionSpec {
        host: given(HOST),
        port: given(PORT),
        user: given(USER),
        tls_mode: Some(given(TLS_MODE).unwrap_or_else(|| DEFAULT_TLS_MODE.to_owned())),
        tls_system_roots: given(TLS_SYSTEM_ROOTS),
        server_name: given(SERVER_NAME),
        channel_binding: given(CHANNEL_BINDING),
        target: given(TARGET),
        load_balance: given(LOAD_BALANCE),
        connect_timeout: given(CONNECT_TIMEOUT),
        database: given(DATABASE),
        ..ConnectionSpec::default()
    };
    let settings = spec.resolve(None, |_| None).map_err(|e| e.message)?;
    let hosts = settings.hosts.iter().map(shown).collect();
    let tls_mode = spec.tls_mode.clone().unwrap_or_default();
    Ok(ConnectLinkView { user: settings.user, hosts, tls_mode, tls_named, spec })
}

/// `host` as the confirmation shows it: `name:port`, an IPv6 address in
/// brackets.
fn shown(host: &Host) -> String {
    match host {
        Host::Tcp(name, port) if name.contains(':') => format!("[{name}]:{port}"),
        Host::Tcp(name, port) => format!("{name}:{port}"),
        Host::Local(path) => path.display().to_string(),
    }
}

/// `text` percent-decoded (RFC 3986 §2.1), as UTF-8; none if a `%` is not
/// followed by two hexadecimal digits, or the octets are not UTF-8.
fn decoded(text: &str) -> Option<String> {
    let mut octets = Vec::with_capacity(text.len());
    let mut bytes = text.bytes();
    while let Some(b) = bytes.next() {
        if b == b'%' {
            let high = char::from(bytes.next()?).to_digit(HEX_RADIX)?;
            let low = char::from(bytes.next()?).to_digit(HEX_RADIX)?;
            octets.push(u8::try_from(high.checked_mul(HEX_RADIX)?.checked_add(low)?).ok()?);
        } else {
            octets.push(b);
        }
    }
    String::from_utf8(octets).ok()
}

#[cfg(test)]
mod tests;
