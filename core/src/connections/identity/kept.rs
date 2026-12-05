//! The identities credential helpers gave, kept in memory until they are
//! due again (RULES.md D85): each by its command, its `Credentials` shared
//! by the settings of every connection made of it, so a renewal replaces
//! the identity each later connection, a reconnection among them,
//! presents (`[CLIENT Replacing credentials]`). Nothing is written.

use std::collections::BTreeMap;
use std::sync::Mutex;

use turborel_client::tls::identity::Credentials;

use super::{Helped, IdentityView};
use crate::error::{Result, StudioError};

/// How long before it expires a helper's identity is asked for again, in
/// seconds, so a connection is never made of one about to end.
pub const RENEW_BEFORE_S: i64 = 60;

/// What a kept identity presents, and where and as whom.
#[derive(Debug, Clone)]
pub struct Presented {
    /// The credentials, shared with every connection made of them.
    pub credentials: Credentials,
    /// The user the helper named, if any.
    pub user: Option<String>,
    /// The URI the helper named, if any.
    pub url: Option<String>,
}

/// An identity a helper gave, kept.
struct Kept {
    presented: Presented,
    expires: i64,
    view: IdentityView,
}

/// The identities credential helpers gave, by command.
#[derive(Default)]
pub struct Helpers {
    kept: Mutex<BTreeMap<String, Kept>>,
}

impl std::fmt::Debug for Helpers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Helpers").finish_non_exhaustive()
    }
}

/// Whether what expires at `expires` is due again at `now`.
fn due(expires: i64, now: i64) -> bool {
    now >= expires.saturating_sub(RENEW_BEFORE_S)
}

impl Helpers {
    /// The kept identities, locked.
    fn kept(&self) -> std::sync::MutexGuard<'_, BTreeMap<String, Kept>> {
        self.kept.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// What `command`'s helper presents at `now`, in seconds from the Unix
    /// epoch: the one kept, unless it is due, else what `run` gives,
    /// replacing the kept one's identity in place, so the connections made
    /// of it present the new one as they are made again.
    ///
    /// # Errors
    ///
    /// `run`'s; SQLSTATE 08001 of an identity that has expired already.
    pub fn presented(&self, command: &str, now: i64, run: impl FnOnce(&str) -> Result<Helped>) -> Result<Presented> {
        if let Some(kept) = self.kept().get(command).filter(|k| !due(k.expires, now)) {
            return Ok(kept.presented.clone());
        }
        let helped = run(command)?;
        if helped.expires <= now {
            return Err(StudioError::new(
                crate::error::CONNECTION_SQLCODE,
                crate::error::UNABLE_TO_CONNECT,
                "[DESIGN] the credential helper gave an identity that has expired already",
            ));
        }
        let view = IdentityView::from(helped.identity.certificate());
        let mut kept = self.kept();
        let credentials = match kept.get(command) {
            Some(old) => {
                old.presented.credentials.replace(helped.identity)?;
                old.presented.credentials.clone()
            }
            None => Credentials::new(helped.identity),
        };
        let presented = Presented { credentials, user: helped.user, url: helped.url };
        kept.insert(command.to_owned(), Kept { presented: presented.clone(), expires: helped.expires, view });
        Ok(presented)
    }

    /// Each kept identity due at `now` asked of its helper again, by `run`,
    /// so a connection made again presents one that holds: the failures,
    /// each the one kept left as it was.
    pub fn renew_due(&self, now: i64, run: impl Fn(&str) -> Result<Helped>) -> Vec<StudioError> {
        let due: Vec<String> = self.kept().iter().filter(|(_, k)| due(k.expires, now)).map(|(c, _)| c.clone()).collect();
        due.iter().filter_map(|command| self.presented(command, now, &run).err()).collect()
    }

    /// What the identity kept of `command` says, if one is kept.
    pub fn view(&self, command: &str) -> Option<IdentityView> {
        self.kept().get(command).map(|k| k.view.clone())
    }

    /// Forgets every kept identity.
    pub fn forget(&self) {
        self.kept().clear();
    }
}
