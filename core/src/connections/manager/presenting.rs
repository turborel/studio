//! A connection opened presenting a client certificate held in memory
//! (RULES.md D85, `[CLIENT A certificate held in memory]`): its settings'
//! credentials shared with every connection made of them, so one made
//! again, or beside it, presents the identity they then hold.

use turborel_client::tls::identity::Credentials;

use super::{ConnectionManager, Opened};
use crate::connections::spec::ConnectionSpec;
use crate::error::Result;
use crate::guard::policy::Guards;
use crate::secret::Secret;

impl ConnectionManager {
    /// Connects by `spec`, as `open` does, presenting `credentials` if
    /// given, in place of the files the settings name.
    ///
    /// # Errors
    ///
    /// As `open`'s; SQLSTATE 08001 of a certificate held that has expired.
    pub fn open_presenting(
        &self,
        (spec, guards): (&ConnectionSpec, Guards),
        password: Option<&Secret>,
        credentials: Option<Credentials>,
        variable: impl Fn(&str) -> Option<String>,
    ) -> Result<Opened> {
        let mut settings = spec.resolve(password, variable)?;
        settings.key_cache = self.key_cache.clone();
        settings.tls.credentials = credentials;
        let id = self.next_id();
        let (handle, session) = self.start(id, settings, self.policy.guards(guards))?;
        self.handles().insert(id, handle);
        Ok(Opened { connection: id, session, told: None })
    }
}
