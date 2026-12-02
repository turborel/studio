//! Who blocks whom (RULES.md D77), drawn of a second's sessions as the
//! recorder kept them: each session holding a lock another waits on at a
//! root, the sessions waiting on it beneath, and those waiting on them, to
//! any depth. A session names the one it waits on by LOCK_HOLDER
//! (`[DOC operator/11-monitoring.md What each session does]`), so the tree
//! costs the server no query of its own. Sessions that wait on each other
//! in a cycle are drawn from one of them, the cycle closed where it comes
//! back to it.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::Serialize;

use super::recorder::SessionAt;

/// What a session waits on when it waits for a table's lock or a row
/// another transaction changed.
const LOCK: &str = "LOCK";

/// A session in the tree, and the sessions waiting on it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Blocker {
    /// Its connection's ID, as CONNECTIONS shows it; one not among the
    /// sessions read of the second is named all the same.
    pub id: String,
    /// Whether it is a root whose waiters come back to it: sessions waiting
    /// on each other.
    pub cycle: bool,
    /// Whether it is drawn above already, where a cycle closes; its waiters
    /// are those drawn there.
    pub again: bool,
    /// The sessions waiting on a lock it holds, in the order read.
    pub waiters: Vec<Blocker>,
}

/// Each waiter by the session it waits on, and each session's holder.
struct Edges<'a> {
    waiters: BTreeMap<&'a str, Vec<&'a str>>,
    holder: HashMap<&'a str, &'a str>,
    order: Vec<&'a str>,
}

/// The edges of `sessions`: each session waiting on a lock, to the one
/// holding it.
fn edges<T>(sessions: &[SessionAt<T>]) -> Edges<'_> {
    let mut edges = Edges { waiters: BTreeMap::new(), holder: HashMap::new(), order: Vec::new() };
    for s in sessions {
        let Some(holder) = s.lock_holder.as_deref().filter(|h| s.waiting_on.as_deref() == Some(LOCK) && *h != s.id) else {
            continue;
        };
        if !edges.waiters.contains_key(holder) {
            edges.order.push(holder);
        }
        edges.waiters.entry(holder).or_default().push(&s.id);
        edges.holder.insert(&s.id, holder);
    }
    edges
}

/// The session `id` and those waiting on it; one on `path` already is drawn
/// again, closing a cycle.
fn grown<'a>(id: &'a str, edges: &Edges<'a>, path: &mut Vec<&'a str>, seen: &mut HashSet<&'a str>) -> Blocker {
    if path.contains(&id) {
        return Blocker { id: id.to_owned(), cycle: false, again: true, waiters: Vec::new() };
    }
    seen.insert(id);
    path.push(id);
    let waiters = edges.waiters.get(id).map(Vec::as_slice).unwrap_or_default();
    let waiters = waiters.iter().map(|w| grown(w, edges, path, seen)).collect();
    path.pop();
    Blocker { id: id.to_owned(), cycle: false, again: false, waiters }
}

/// The session of a cycle `id` waits into: followed holder by holder until
/// one comes back.
fn into_cycle<'a>(id: &'a str, edges: &Edges<'a>) -> &'a str {
    let mut met = HashSet::new();
    let mut at = id;
    while met.insert(at) {
        match edges.holder.get(at) {
            Some(next) => at = next,
            None => break,
        }
    }
    at
}

/// The tree of `sessions`: a root for each session holding a lock another
/// waits on and waiting on none itself, in the order read, then a root for
/// each cycle of sessions waiting on each other.
pub fn tree<T>(sessions: &[SessionAt<T>]) -> Vec<Blocker> {
    let edges = edges(sessions);
    let mut seen = HashSet::new();
    let mut roots: Vec<Blocker> = Vec::new();
    for holder in &edges.order {
        if !edges.holder.contains_key(holder) {
            roots.push(grown(holder, &edges, &mut Vec::new(), &mut seen));
        }
    }
    for holder in &edges.order {
        if !seen.contains(holder) {
            let root = into_cycle(holder, &edges);
            roots.push(Blocker { cycle: true, ..grown(root, &edges, &mut Vec::new(), &mut seen) });
        }
    }
    roots
}

#[cfg(test)]
mod tests {
    use super::{Blocker, tree};
    use crate::activity::recorder::SessionAt;

    /// A session `id`, waiting on the lock `holder` holds if it names one.
    fn session(id: &str, holder: Option<&str>) -> SessionAt<String> {
        SessionAt {
            id: id.to_owned(),
            state: "RUNNING".to_owned(),
            waiting_on: holder.map(|_| "LOCK".to_owned()),
            lock_holder: holder.map(str::to_owned),
            ..SessionAt::default()
        }
    }

    /// `b`'s IDs, depth first, each of a cycle's close marked `!`.
    fn ids(b: &Blocker) -> String {
        let below: Vec<String> = b.waiters.iter().map(ids).collect();
        let mark = if b.again { "!" } else { "" };
        if below.is_empty() { format!("{}{mark}", b.id) } else { format!("{}{mark}({})", b.id, below.join(" ")) }
    }

    /// [DESIGN] D77 [DOC operator/11-monitoring.md What each session does]:
    /// a holder is a root, its waiters beneath, theirs beneath them; a
    /// holder not among the sessions read is named all the same; a session
    /// that waits on none, or on I/O, is in no tree.
    #[test]
    fn holders_are_roots_and_waiters_beneath() {
        let mut io = session("9", None);
        io.waiting_on = Some("IO".to_owned());
        io.lock_holder = Some("3".to_owned());
        let sessions =
            [session("3", None), session("4", Some("3")), session("5", Some("4")), session("6", Some("3")), session("7", Some("8")), io];
        let roots: Vec<String> = tree(&sessions).iter().map(ids).collect();
        assert_eq!(roots, ["3(4(5) 6)", "8(7)"]);
        assert!(tree(&sessions).iter().all(|r| !r.cycle));
        assert_eq!(tree(&[session("1", None), session("2", Some("2"))]), [], "a session never waits on itself");
    }

    /// [DESIGN] D77: sessions waiting on each other are drawn from the one
    /// the cycle comes back to, marked a cycle, and closed where it comes
    /// back; a session waiting into the cycle is drawn beneath its holder.
    #[test]
    fn a_cycle_is_drawn_once_and_said() {
        let sessions = [session("1", Some("2")), session("2", Some("3")), session("3", Some("1")), session("4", Some("2"))];
        let roots = tree(&sessions);
        assert_eq!(roots.len(), 1);
        assert!(roots[0].cycle);
        assert_eq!(ids(&roots[0]), "2(1(3(2!)) 4)");
    }
}
