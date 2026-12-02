//! A connection opened beside another (RULES.md D73, D76): of the same
//! server and user, or a second session of the same embedded database,
//! its guards the other's and read-only, so the debugger and the activity
//! recorder work on a session of their own and never wait on the user's.

use super::{ConnectionManager, Opened, Origin, unknown};
use crate::error::Result;
use crate::events::ConnectionId;

impl ConnectionManager {
    /// A connection opened beside connection `target`, of its server and
    /// user, or of its embedded database, its guards the target's and
    /// read-only; of a server, telling it `application` as its name, if
    /// given, so its session is known apart in CONNECTIONS.
    ///
    /// # Errors
    ///
    /// SQLCODE -910 for an unknown connection; the server's or the
    /// database's, as the connection is made.
    pub fn open_beside(&self, target: ConnectionId, application: Option<&str>) -> Result<Opened> {
        let (origin, guards) = {
            let handles = self.handles();
            let h = handles.get(&target).ok_or_else(|| unknown(target))?;
            let origin = match &h.origin {
                Origin::Server(settings) => {
                    let mut settings = settings.clone();
                    if let Some(name) = application {
                        settings.application_name = Some(name.to_owned());
                    }
                    Origin::Server(settings)
                }
                Origin::Embedded(e) => Origin::Embedded(std::sync::Arc::clone(e)),
            };
            (origin, crate::guard::policy::Guards { read_only: true, ..h.guards })
        };
        let id = self.next_id();
        let (handle, session) = match origin {
            Origin::Server(settings) => self.start(id, *settings, guards)?,
            Origin::Embedded(e) => self.start_embedded(id, e, guards)?,
        };
        self.handles().insert(id, handle);
        Ok(Opened { connection: id, session, told: None })
    }
}
