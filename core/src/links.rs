//! Links of Studio's scheme, `turborel-studio` (RULES.md D66, D75), that
//! the platform opens Studio by: an invitation's, `join`, or a
//! connection's, `connect`. Each is read by the backend, of its action and
//! its one parameter alone, and shown to the user, who joins or connects
//! only by saying so.

use serde::Serialize;

use crate::connections::link::{self as connect, ConnectLinkView};
use crate::live::link::{self as invitation, LinkView};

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
    use super::{LinkOpened, opened};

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
