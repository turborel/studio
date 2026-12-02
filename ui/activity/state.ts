/**
 * Activity's state in the window (RULES.md D76): each connection recorded,
 * its points as they come, and a recording opened of a file.
 */
import type { Point, RecordingView, Sources } from "../ipc/activity";

/** How often a recording reads a second while the window is shown: each second. */
export const SAMPLE_MS = 1000;
/** How often while the window is hidden or minimized, so the server is asked less: each 10 seconds. */
export const HIDDEN_MS = 10_000;
/** How long the points are kept: an hour, as the backend keeps its seconds. */
export const KEPT_MS = 60 * 60 * 1000;

/** A connection recorded. */
export interface Recorded {
  /** The connection's name, as its recording is saved under. */
  readonly name: string;
  readonly sources: Sources;
  /** Its points, the oldest first. */
  readonly points: readonly Point[];
  /** Why its last second could not be read, if it could not. */
  readonly told: string | null;
}

/** Each connection recorded, by its number, and the recording opened of a file. */
export interface ActivityState {
  readonly recorded: Readonly<Record<number, Recorded>>;
  readonly opened: RecordingView | null;
}

/** No recording. */
export const NO_ACTIVITY: ActivityState = { recorded: {}, opened: null };

/** `points` with `point` added, those older than `KEPT_MS` before it let go. */
export function kept(points: readonly Point[], point: Point): readonly Point[] {
  const from = point.at - KEPT_MS;
  return [...points.filter((p) => p.at >= from), point];
}

/** `count` over `intervalMs`, per second; null of none, or of the first point. */
export function perSecond(count: number | null, intervalMs: number): number | null {
  return count === null || intervalMs <= 0 ? null : (count * SAMPLE_MS) / intervalMs;
}
