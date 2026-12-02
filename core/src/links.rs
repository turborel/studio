//! Links of Studio's scheme, `turborel-studio` (RULES.md D66, D75), that
//! the platform opens Studio by: an invitation's, `join`, or a
//! connection's, `connect`. Each is read by the backend, of its action and
//! its one parameter alone, and shown to the user, who joins or connects
//! only by saying so. A connection's link is refused where the managed
//! policy turns connection links off (D84).

use serde::Serialize;

use crate::connections::link::{self as connect, ConnectLinkView};
use crate::live::link::{self as invitation, LinkView};
use crate::policy::{LOCKED, Lock, Policy};

/// What a connection's link begins with, before its parameter.
const CONNECT_ACTION: &str = "turborel-studio://connect";

/// What a link opened came to: what it holds, or why it is refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum LinkOpened {
    /// An invitation's link, to be shown and joined if the user says.
    Invitation {
        /// What it holds.
        link: LinkView,
    },
    /// A link refused that is not a connection's: told in the join dialog.
    Refused {
        /// Why.
        why: String,
    },
    /// A connection's link, to be shown and connected if the user says.
    Connection {
        /// What it holds; boxed, as its settings are many.
        link: Box<ConnectLinkView>,
    },
    /// A connection's link refused: told in its confirmation.
    ConnectionRefused {
        /// Why.
        why: String,
    },
}

/// What `url` holds, as `opened` reads it, under the managed policy
/// `policy`: a connection's link refused, saying so, where the policy
/// turns connection links off (D84), so the window offers no Connect.
pub fn opened_under(url: &str, policy: Policy) -> LinkOpened {
    if url.trim().starts_with(CONNECT_ACTION) && !policy.allows(Lock::ConnectLinks) {
        return LinkOpened::ConnectionRefused { why: format!("{LOCKED} (the managed policy's {})", Lock::ConnectLinks.key()) };
    }
    opened(url)
}

/// What `url`, a link the platform opened Studio by, holds: a
/// connection's, if it begins as one, else an invitation's.
pub fn opened(url: &str) -> LinkOpened {
    if url.trim().starts_with(CONNECT_ACTION) {
        match connect::read(url) {
            Ok(link) => LinkOpened::Connection { link: Box::new(link) },
            Err(why) => LinkOpened::ConnectionRefused { why },
        }
    } else {
        match invitation::read(url) {
            Ok(link) => LinkOpened::Invitation { link },
            Err(why) => LinkOpened::Refused { why },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{LinkOpened, opened, opened_under};
    use crate::policy::{LOCKED, Policy};

    /// [DESIGN] D84 D75: under a policy that turns connection links off, a
    /// connection's link is refused, saying so, whatever it holds; an
    /// invitation's is read as before, and no policy refuses nothing.
    #[test]
    fn connection_links_locked_are_refused() {
        let locked = Policy { connect_links: false, ..Policy::default() };
        let link = "turborel-studio://connect?url=turborel://ann@db.example";
        assert!(
            matches!(opened_under(link, locked), LinkOpened::ConnectionRefused { why } if why.contains(LOCKED) && why.contains("connectLinks"))
        );
        assert!(matches!(opened_under(link, Policy::default()), LinkOpened::Connection { .. }));
        assert_eq!(opened_under("turborel-studio://join?code=nothing", locked), opened("turborel-studio://join?code=nothing"));
    }

    /// [DESIGN] D66 D75: a link is read by its action: `connect` as a
    /// connection's, refused as one, and any other as an invitation's.
    #[test]
    fn a_link_is_read_by_its_action() {
        assert!(
            matches!(opened("turborel-studio://connect?url=turborel://ann@db.example"), LinkOpened::Connection { link } if link.user == "ann")
        );
        assert!(
            matches!(opened("turborel-studio://connect?url=turborel://ann:pw@db.example"), LinkOpened::ConnectionRefused { why } if why.contains("password"))
        );
        assert!(matches!(opened("turborel-studio://connect"), LinkOpened::ConnectionRefused { .. }));
        assert!(matches!(opened("turborel-studio://join?code=nothing"), LinkOpened::Refused { why } if why.contains("not an invitation")));
        assert!(matches!(opened("turborel-studio://other"), LinkOpened::Refused { .. }));
    }
}
