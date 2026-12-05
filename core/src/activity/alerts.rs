//! Slower statements (RULES.md D78): a statement whose mean time a call
//! over the last `RECENT_MS` of a recording is `SLOWER` times its mean
//! before, found of the statements the flight recorder kept of each second,
//! with no query of the server. A statement needs `MIN_CALLS` on both
//! sides, and to have slowed by `MIN_SLOWER_MICROS` a call, so a few calls
//! or a few microseconds do not alert. Of a database that buckets each
//! call's time, STATEMENT_LATENCY, an alert gives the median, 95th and
//! 99th percentiles of each side, as the bucket each falls in
//! (`[DOC operator/11-monitoring.md Statement statistics]`).

use std::collections::HashMap;
use std::sync::Arc;

use serde::Serialize;

use super::probes::LATENCY_BUCKETS;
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

/// The percentiles of a side's calls, each the upper bound in
/// microseconds of the bucket it falls in, none of the last bucket, whose
/// calls took 2^25 microseconds or more.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Percentiles {
    /// Half the calls took less.
    pub median: Option<u64>,
    /// 95 of each 100 took less.
    pub p95: Option<u64>,
    /// 99 of each 100 took less.
    pub p99: Option<u64>,
}

/// The upper bound in microseconds of bucket `b`, none of the last.
fn upper(b: usize) -> Option<u64> {
    (b.saturating_add(1) < LATENCY_BUCKETS).then(|| 1_u64.checked_shl(u32::try_from(b).unwrap_or(u32::MAX))).flatten()
}

/// The percentiles of `buckets`, the calls of each bucket by its number;
/// none of fewer than `MIN_CALLS`.
fn percentiles(buckets: &[u64; LATENCY_BUCKETS]) -> Option<Percentiles> {
    let total: u64 = buckets.iter().sum();
    if total < MIN_CALLS {
        return None;
    }
    // The bucket of the call that `per` of each 100 calls are at or below.
    let at = |per: u64| {
        let wanted = total.saturating_mul(per).div_ceil(100).max(1);
        let mut seen = 0_u64;
        let b = buckets.iter().position(|c| {
            seen = seen.saturating_add(*c);
            seen >= wanted
        });
        upper(b.unwrap_or(LATENCY_BUCKETS.saturating_sub(1)))
    };
    Some(Percentiles { median: at(50), p95: at(95), p99: at(99) })
}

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
    /// The percentiles of its calls over the recent part, of a recording
    /// that has their buckets.
    pub recent_percentiles: Option<Percentiles>,
    /// Those of its calls before.
    pub earlier_percentiles: Option<Percentiles>,
}

/// A statement's sums as the seconds are read.
#[derive(Default)]
struct Sums {
    text: Option<Arc<str>>,
    earlier: (u64, u64),
    recent: (u64, u64),
    slowed_at: Option<u64>,
    slowest: Option<(u64, u64, u64)>,
    earlier_buckets: [u64; LATENCY_BUCKETS],
    recent_buckets: [u64; LATENCY_BUCKETS],
}

/// Whether `a` (micros, calls) is a mean at least `times` the mean `b`.
fn at_least(a: (u64, u64), times: u64, b: (u64, u64)) -> bool {
    // a.0 / a.1 >= times * b.0 / b.1, multiplied out exactly.
    let wide = u128::from;
    wide(a.0).saturating_mul(wide(b.1)) >= wide(times).saturating_mul(wide(b.0)).saturating_mul(wide(a.1))
}

impl Sums {
    /// Counts `latency`, a second's calls by the bucket of their time,
    /// recent or before.
    fn bucket(&mut self, recent: bool, latency: &[(u8, u64)]) {
        let side = if recent { &mut self.recent_buckets } else { &mut self.earlier_buckets };
        for &(b, calls) in latency {
            if let Some(kept) = side.get_mut(usize::from(b)) {
                *kept = kept.saturating_add(calls);
            }
        }
    }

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
            recent_percentiles: percentiles(&self.recent_buckets),
            earlier_percentiles: percentiles(&self.earlier_buckets),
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
            sum.bucket(recent, &s.latency);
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
