//! Slower statements (RULES.md D78): a statement whose mean time a call
//! over the last `RECENT_MS` of a recording is `SLOWER` times its mean
//! before, found of the statements the flight recorder kept of each second,
//! with no query of the server. A statement needs `MIN_CALLS` on both
//! sides, and to have slowed by `MIN_SLOWER_MICROS` a call, so a few calls
//! or a few microseconds do not alert.

use std::collections::HashMap;
use std::sync::Arc;

use serde::Serialize;

use super::recorder::Detail;

/// The recent part of a recording, in milliseconds: the last 5 minutes.
pub const RECENT_MS: u64 = 5 * 60 * 1000;
/// How many times its mean before a statement's recent mean must be.
pub const SLOWER: u64 = 3;
/// The fewest calls on each side for a statement to be judged.
pub const MIN_CALLS: u64 = 20;
/// The fewest microseconds a call a statement must have slowed by: a
/// millisecond.
pub const MIN_SLOWER_MICROS: u64 = 1_000;
/// The most alerts given, the most slowed first.
pub const MAX_ALERTS: usize = 20;

/// A statement that got slower.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Alert {
    /// STATEMENT_ID.
    pub id: String,
    /// The user who ran it.
    pub user: String,
    /// Its normalized text, or none if another user's not shown.
    pub text: Option<String>,
    /// Its calls over the recent part.
    pub recent_calls: u64,
    /// Their microseconds.
    pub recent_micros: u64,
    /// Its calls before.
    pub earlier_calls: u64,
    /// Their microseconds.
    pub earlier_micros: u64,
    /// The first second of the recent part whose calls took `SLOWER` times
    /// the mean before.
    pub slowed_at: u64,
    /// The recent second whose calls took the longest each.
    pub slowest_at: u64,
}

/// A statement's sums as the seconds are read.
#[derive(Default)]
struct Sums {
    text: Option<Arc<str>>,
    earlier: (u64, u64),
    recent: (u64, u64),
    slowed_at: Option<u64>,
    slowest: Option<(u64, u64, u64)>,
}

/// Whether `a` (micros, calls) is a mean at least `times` the mean `b`.
fn at_least(a: (u64, u64), times: u64, b: (u64, u64)) -> bool {
    // a.0 / a.1 >= times * b.0 / b.1, multiplied out exactly.
    let wide = u128::from;
    wide(a.0).saturating_mul(wide(b.1)) >= wide(times).saturating_mul(wide(b.0)).saturating_mul(wide(a.1))
}

impl Sums {
    /// Counts `calls` taking `micros` in the second at `second`, recent or
    /// before.
    fn add(&mut self, second: u64, recent: bool, (calls, micros): (u64, u64)) {
        let side = if recent { &mut self.recent } else { &mut self.earlier };
        *side = (side.0.saturating_add(calls), side.1.saturating_add(micros));
        if !recent || self.earlier.0 == 0 {
            return;
        }
        if self.slowed_at.is_none() && at_least((micros, calls), SLOWER, (self.earlier.1, self.earlier.0)) {
            self.slowed_at = Some(second);
        }
        if self.slowest.is_none_or(|(_, c, m)| !at_least((m, c), 1, (micros, calls))) {
            self.slowest = Some((second, calls, micros));
        }
    }

    /// The alert of statement `id` of `user`, if it got slower.
    fn alert(self, (id, user): (&str, &str)) -> Option<Alert> {
        let (rc, rm) = self.recent;
        let (ec, em) = self.earlier;
        let slower = rc >= MIN_CALLS
            && ec >= MIN_CALLS
            && at_least((rm, rc), SLOWER, (em, ec))
            && at_least((rm.saturating_sub(MIN_SLOWER_MICROS.saturating_mul(rc)), rc), 1, (em, ec));
        if !slower {
            return None;
        }
        Some(Alert {
            id: id.to_owned(),
            user: user.to_owned(),
            text: self.text.map(|t| t.to_string()),
            recent_calls: rc,
            recent_micros: rm,
            earlier_calls: ec,
            earlier_micros: em,
            slowed_at: self.slowed_at?,
            slowest_at: self.slowest?.0,
        })
    }
}

/// The statements of `seconds`, the oldest first, that got slower over the
/// `RECENT_MS` up to `at`, against the seconds before; the most slowed
/// first, at most `MAX_ALERTS`.
pub fn alerts<'a>(seconds: impl Iterator<Item = &'a Detail>, at: u64) -> Vec<Alert> {
    let from = at.saturating_sub(RECENT_MS);
    let mut sums: HashMap<(&str, &str), Sums> = HashMap::new();
    for detail in seconds.take_while(|d| d.at <= at) {
        let recent = detail.at > from;
        for s in &detail.statements {
            let sum = sums.entry((&s.id, &s.user)).or_default();
            if sum.text.is_none() {
                sum.text.clone_from(&s.text);
            }
            sum.add(detail.at, recent, (s.calls, s.micros));
        }
    }
    let mut found: Vec<Alert> = sums.into_iter().filter_map(|(key, sum)| sum.alert(key)).collect();
    // The most slowed first: the greater recent mean over the mean before.
    found.sort_by(|a, b| {
        let of = |x: &Alert| u128::from(x.recent_micros).saturating_mul(u128::from(x.earlier_calls));
        let under = |x: &Alert| u128::from(x.earlier_micros).saturating_mul(u128::from(x.recent_calls));
        of(b).saturating_mul(under(a)).cmp(&of(a).saturating_mul(under(b))).then_with(|| (&a.id, &a.user).cmp(&(&b.id, &b.user)))
    });
    found.truncate(MAX_ALERTS);
    found
}

#[cfg(test)]
mod tests;
