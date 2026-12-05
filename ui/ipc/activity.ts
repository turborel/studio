/**
 * Activity's commands (RULES.md D76): a connection's activity recorded on
 * a monitoring connection of its own, read each second, its points and the
 * sessions and statements behind each; saved to a file, and opened again.
 */
import { invoke } from "@tauri-apps/api/core";

/** What the server lets a recording read. */
export interface Sources {
  /** SERVER's counts, which its owner and MONITOR see. */
  readonly server: boolean;
  /** SERVER's rows read and written, read with its counts. */
  readonly rows: boolean;
  /** CONNECTIONS: a server's, not an embedded database's. */
  readonly sessions: boolean;
  /** INDEX_STATISTICS, which the hot indexes are read of (RULES.md D78). */
  readonly indexes: boolean;
  /** STATEMENT_PROGRESS, how far each running statement has gone (RULES.md D86). */
  readonly progress: boolean;
  /** TABLE_ACTIVITY, each table's own scans, rows read and rows written (RULES.md D86). */
  readonly tables: boolean;
}

/** A second of the timeline, each count since the point before. */
export interface Point {
  /** When it was read, in milliseconds since 1970. */
  readonly at: number;
  /** The milliseconds since the point before; 0 of the first. */
  readonly intervalMs: number;
  readonly calls: number | null;
  readonly running: number;
  readonly idle: number;
  readonly waitingLock: number;
  readonly waitingIo: number;
  readonly waitingWorker: number;
  /** Whether the sessions were read. */
  readonly sessions: boolean;
  readonly workersBusy: number | null;
  readonly statementsWaiting: number | null;
  readonly committed: number | null;
  readonly rolledBack: number | null;
  readonly rowsRead: number | null;
  readonly rowsWritten: number | null;
}

/** A session behind a second. */
export interface SessionAt {
  readonly id: string;
  readonly user: string | null;
  readonly state: string;
  readonly application: string | null;
  readonly text: string | null;
  readonly statementBegan: string | null;
  readonly transactionBegan: string | null;
  readonly waitingOn: string | null;
  readonly lockName: string | null;
  readonly lockHolder: string | null;
  /** The milliseconds since its statement began, by the database's clock of the second (D77). */
  readonly statementMs: number | null;
  /** The milliseconds since its transaction began, by the same clock. */
  readonly transactionMs: number | null;
  /** How far its statement has gone, each step that counts its rows, of a server that tells it (RULES.md D86). */
  readonly progress?: readonly StepAt[];
}

/** A step of a running statement: its node of the plan, a member's part of it, and its rows so far against the estimate. */
export interface StepAt {
  /** Its number in the plan, from 0, as EXPLAIN orders them. */
  readonly node: number;
  /** SeqScan, IndexScan, IndexOnlyScan, IndexJoin or Sort, or CREATE INDEX or LOAD. */
  readonly kind: string;
  /** The replica group's member whose part this is; null of the node's own. */
  readonly member: string | null;
  readonly rowsDone: number | null;
  readonly rowsEstimated: number | null;
}

/** A session in the tree of who blocks whom (D77), and the sessions waiting on it. */
export interface Blocker {
  /** Its connection's ID; one not among the sessions read is named all the same. */
  readonly id: string;
  /** Whether it is a root whose waiters come back to it: sessions waiting on each other. */
  readonly cycle: boolean;
  /** Whether it is drawn above already, where a cycle closes. */
  readonly again: boolean;
  readonly waiters: readonly Blocker[];
}

/** A statement run in a second, its counts those of the second. */
export interface StatementAt {
  readonly id: string;
  readonly user: string;
  readonly text: string | null;
  readonly calls: number;
  readonly micros: number;
  readonly rowsRead: number;
}

/** The sessions and statements behind a second, and who blocks whom among its sessions. */
export interface Detail {
  readonly at: number;
  readonly sessions: readonly SessionAt[];
  readonly sessionsCut: boolean;
  readonly statements: readonly StatementAt[];
  readonly statementsCut: boolean;
  /** Each session holding a lock another waits on, those waiting beneath (D77). */
  readonly blocking: readonly Blocker[];
}

/** An index's searches and the entries they read in a reading's seconds (RULES.md D78). */
export interface IndexHeat {
  readonly schema: string;
  readonly table: string;
  readonly index: string;
  readonly searches: number;
  readonly entriesRead: number;
}

/** A table's searches and entries read through its indexes in a reading's seconds. */
export interface TableHeat {
  readonly schema: string;
  readonly table: string;
  readonly searches: number;
  readonly entriesRead: number;
  /** Its indexes searched. */
  readonly indexes: number;
  /** Its own scans, rows read and rows written, of a server that counts them (RULES.md D86). */
  readonly scans: number;
  readonly rowsRead: number;
  readonly rowsWritten: number;
}

/** A reading of the hot indexes and tables, the hottest first. */
export interface Heat {
  /** When it was read, in milliseconds since 1970. */
  readonly at: number;
  /** The milliseconds since the reading before. */
  readonly intervalMs: number;
  readonly indexes: readonly IndexHeat[];
  /** The indexes searched past those kept. */
  readonly moreIndexes: number;
  readonly tables: readonly TableHeat[];
  /** The tables past those kept. */
  readonly moreTables: number;
  /** Whether more indexes had been searched than were read. */
  readonly cut: boolean;
  /** Whether each table's own counts were read, of a server that counts them (RULES.md D86). */
  readonly tablesCounted: boolean;
}

/** A statement that got slower over the last minutes (RULES.md D78). */
export interface Alert {
  readonly id: string;
  readonly user: string;
  /** Its normalized text, or null if another user's not shown. */
  readonly text: string | null;
  readonly recentCalls: number;
  readonly recentMicros: number;
  readonly earlierCalls: number;
  readonly earlierMicros: number;
  /** The first recent second whose calls took 3 times the mean before. */
  readonly slowedAt: number;
  /** The recent second whose calls took the longest each. */
  readonly slowestAt: number;
  /** The percentiles of its calls over the recent part, of a recording of their buckets of time. */
  readonly recentPercentiles: Percentiles | null;
  /** Those of its calls before. */
  readonly earlierPercentiles: Percentiles | null;
}

/**
 * A side's percentiles, each the upper bound in microseconds of the bucket
 * of STATEMENT_LATENCY it falls in, null of the last bucket, of calls of
 * 2^25 microseconds or more.
 */
export interface Percentiles {
  readonly median: number | null;
  readonly p95: number | null;
  readonly p99: number | null;
}

/** Which recording is read: a connection's, or the one opened of a file. */
export type Source = { readonly kind: "connection"; readonly connection: number } | { readonly kind: "file" };

/** A recording: its name, what it could read, and its points. */
export interface RecordingView {
  readonly name: string;
  readonly sources: Sources;
  readonly points: readonly Point[];
}

/** Begins recording `connection`'s activity, or goes on: what its server lets it read. */
export function activityStart(connection: number): Promise<Sources> {
  return invoke<Sources>("activity_start", { connection });
}

/** Reads `connection`'s second now, and gives its point. */
export function activitySample(connection: number): Promise<Point> {
  return invoke<Point>("activity_sample", { connection });
}

/** The recording `source` names, named `name` if a connection's. */
export function activityView(source: Source, name: string): Promise<RecordingView> {
  return invoke<RecordingView>("activity_view", { source, name });
}

/** The sessions and statements behind the second at `at`, or the latest before it. */
export function activityDetail(source: Source, at: number): Promise<Detail | null> {
  return invoke<Detail | null>("activity_detail", { source, at });
}

/** The hot indexes and tables of `source` read at `at`, or the latest reading before it. */
export function activityHeat(source: Source, at: number): Promise<Heat | null> {
  return invoke<Heat | null>("activity_heat", { source, at });
}

/** The statements of `source` that got slower over the minutes up to `at`. */
export function activityAlerts(source: Source, at: number): Promise<readonly Alert[]> {
  return invoke<readonly Alert[]>("activity_alerts", { source, at });
}

/** Ends `connection`'s recording. */
export function activityStop(connection: number): Promise<null> {
  return invoke<null>("activity_stop", { connection });
}

/** Saves `connection`'s recording to the file the platform's dialog chooses: its path, or null. */
export function activitySave(connection: number, name: string): Promise<string | null> {
  return invoke<string | null>("activity_save", { connection, name });
}

/** Opens the recording of the file the platform's dialog chooses, or null. */
export function activityOpen(): Promise<RecordingView | null> {
  return invoke<RecordingView | null>("activity_open");
}
