//! The live tests of a client certificate held in memory (RULES.md D85):
//! one the keychain keeps, and one a credential helper gives, each
//! presented with no file of Studio's.

use turborel_client::tls::identity::Credentials;
use turborel_studio_core::connections::identity;
use turborel_studio_core::guard::policy::Guards;

use crate::server::OWNER;
use crate::{Live, no_environment};

/// [CLIENT A certificate held in memory] [DESIGN] D85: the live server's
/// client certificate, imported as the keychain keeps it, signs the owner
/// in with no password and no file named; on Unix, a helper that prints
/// it as JSON does the same, its user taken.
pub fn a_certificate_held_in_memory_signs_in(live: &Live) {
    let (manager, _) = live.manager();
    let owner = live.owner(&manager);
    manager.set_autocommit(owner, true).unwrap();
    crate::run(&manager, owner, &format!("ALTER USER {OWNER} SIGN IN BY PASSWORD OR CERTIFICATE")).unwrap();
    let (chain, key) = &live.server.certs.client;
    let (pem, view) = identity::imported(chain, key).unwrap();
    assert_eq!(view.common_name.as_deref().map(str::to_uppercase), Some(OWNER.to_owned()));
    let credentials = Credentials::new(identity::of_pem(&pem).unwrap());
    let opened = manager.open_presenting((&live.spec(), Guards::default()), None, Some(credentials), no_environment);
    #[cfg(unix)]
    let helped = by_helper(live, &manager);
    crate::run(&manager, owner, &format!("ALTER USER {OWNER} SIGN IN BY PASSWORD")).unwrap();
    let opened = opened.unwrap();
    assert_eq!(opened.session.signed_in_as, OWNER);
    manager.close(opened.connection).unwrap();
    #[cfg(unix)]
    assert_eq!(helped.unwrap(), OWNER);
    manager.close(owner).unwrap();
}

/// The owner signed in by a helper that prints the live server's client
/// certificate as JSON, its user the helper's: who it signed in as. Of
/// Unix alone, where `cat` runs it.
#[cfg(unix)]
fn by_helper(live: &Live, manager: &turborel_studio_core::connections::manager::ConnectionManager) -> Result<String, String> {
    use turborel_studio_core::connections::spec::ConnectionSpec;
    let (chain, key) = &live.server.certs.client;
    let answer = serde_json::json!({
        "user": OWNER,
        "certificate": std::fs::read_to_string(chain).map_err(|e| e.to_string())?,
        "key": std::fs::read_to_string(key).map_err(|e| e.to_string())?,
    });
    let file = live.server.dir.join("helper-answer.json");
    std::fs::write(&file, answer.to_string()).map_err(|e| e.to_string())?;
    let helpers = identity::Helpers::default();
    let command = format!("cat '{}'", file.display());
    let now = identity::unix(std::time::SystemTime::now());
    let presented = helpers.presented(&command, now, |c| identity::run_helper(c, identity::HELPER_WITHIN)).map_err(|e| e.message)?;
    let spec = ConnectionSpec { user: presented.user.clone(), ..live.spec() };
    let opened = manager.open_presenting((&spec, Guards::default()), None, Some(presented.credentials), no_environment);
    opened
        .map(|o| {
            let _ = manager.close(o.connection); // Who it signed in as is all the test asks.
            o.session.signed_in_as
        })
        .map_err(|e| e.message)
}
