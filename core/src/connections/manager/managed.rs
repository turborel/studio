//! The connection manager under the machine's managed policy (RULES.md
//! D84): each connection opened under it, so a production connection
//! whose writes it locks off begins each transaction READ ONLY on every
//! path a statement takes (R-SEC-7, D29); and what it allows, which the
//! administration acts, the exports and the assistant ask of it.

use super::ConnectionManager;
use crate::policy::Policy;

impl ConnectionManager {
    /// The manager under `policy`, each connection it opens after under it.
    #[must_use]
    pub fn under(mut self, policy: Policy) -> ConnectionManager {
        self.policy = policy;
        self
    }

    /// The managed policy the manager opens connections under.
    pub fn policy(&self) -> Policy {
        self.policy
    }
}
