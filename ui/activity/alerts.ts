/**
 * Slower statements, said in plain words (RULES.md D78): a statement whose
 * calls over the last minutes of a recording took some times their mean
 * before, its text cut short.
 */
import type { Alert, Percentiles } from "../ipc/activity";

/** The recent part of a recording, in minutes, as the backend's `alerts::RECENT_MS`. */
export const RECENT_MINUTES = 5;
/** How many times slower a statement must be, as the backend's `alerts::SLOWER`. */
export const SLOWER = 3;
/** The fewest calls on each side, as the backend's `alerts::MIN_CALLS`. */
export const MIN_CALLS = 20;
/** How often the alerts are asked again while the recording is followed live: each 5 seconds. */
export const ALERTS_MS = 5000;
/** The most characters of a statement's text said in an alert. */
const SAID_CHARACTERS = 80;

/** Microseconds over `calls`, as milliseconds a call, written. */
export function msACall(micros: number, calls: number): string {
  return (calls <= 0 ? 0 : micros / calls / 1000).toFixed(1);
}

/** How many times slower, whole. */
export function times(alert: Alert): number {
  const before = alert.earlierMicros / Math.max(alert.earlierCalls, 1);
  const recent = alert.recentMicros / Math.max(alert.recentCalls, 1);
  return before <= 0 ? 0 : Math.round(recent / before);
}

/** The statement's text, cut short, or who ran it if not shown. */
export function said(alert: Alert): string {
  if (alert.text === null) {
    return `A statement of ${alert.user}'s, its text not shown,`;
  }
  return alert.text.length > SAID_CHARACTERS ? `${alert.text.slice(0, SAID_CHARACTERS).trimEnd()} …` : alert.text;
}

/** The alert in plain words: what got how much slower, and the time a call on each side. */
export function told(alert: Alert): string {
  return (
    `${said(alert)} got ${String(times(alert))} times slower: ` +
    `${msACall(alert.recentMicros, alert.recentCalls)} ms a call over the last ${String(RECENT_MINUTES)} minutes, ` +
    `${msACall(alert.earlierMicros, alert.earlierCalls)} ms before`
  );
}

/** The lower bound of the last bucket of a call's time, in microseconds: 2^25. */
const LAST_BUCKET_MICROS = 33_554_432;

/** `micros` written in the unit that suits it: µs, ms or s. */
export function timeSaid(micros: number): string {
  if (micros < 1000) {
    return `${String(micros)} µs`;
  }
  return micros < 1_000_000 ? `${(micros / 1000).toFixed(1)} ms` : `${(micros / 1_000_000).toFixed(1)} s`;
}

/** A percentile's bound in words: under its bucket's upper bound, or of the last bucket, at or over its lower. */
function bound(upper: number | null): string {
  return upper === null ? `${timeSaid(LAST_BUCKET_MICROS)} or more` : `under ${timeSaid(upper)}`;
}

/** A side's percentiles in words. */
function side(p: Percentiles): string {
  return `half ${bound(p.median)}, 95 in 100 ${bound(p.p95)}, 99 in 100 ${bound(p.p99)}`;
}

/**
 * The alert's percentiles in words, of the buckets of its calls' times:
 * each side's median, 95th and 99th; null of a recording without them.
 */
export function percentilesSaid(alert: Alert): string | null {
  const { recentPercentiles: recent, earlierPercentiles: earlier } = alert;
  if (recent === null || earlier === null) {
    return null;
  }
  return `Its calls over the last ${String(RECENT_MINUTES)} minutes: ${side(recent)}; before: ${side(earlier)}.`;
}

/** The time the alerts are asked as of: the second shown, or while live the last 5 seconds' start, so they are asked each 5 seconds. */
export function asOf(at: number, live: boolean): number {
  return live ? Math.floor(at / ALERTS_MS) * ALERTS_MS : at;
}
