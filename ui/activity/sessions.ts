/**
 * A session of a second, told in words (RULES.md D77): how long it has
 * waited, run its statement or held its transaction, by the database's
 * clock of that second, and why its statement is not known when it is
 * not. CONNECTIONS gives a session's statement only while it runs
 * ([DOC operator/11-monitoring.md What each session does]), so a session
 * idle in its transaction, the commonest holder of a lock, has none.
 */
import type { Detail, SessionAt, StepAt } from "../ipc/activity";

/** A statement running this long, in milliseconds, is shown among the long ones: 2 seconds. */
export const LONG_MS = 2000;

/** The milliseconds of a second, a minute and an hour. */
const SECOND_MS = 1000;
const MINUTE_MS = 60 * SECOND_MS;
const HOUR_MS = 60 * MINUTE_MS;

/** What a session waits on, when it waits for a table's lock or a row. */
const LOCK = "LOCK";

/** Said where the server did not give a session's statement. */
export const NO_STATEMENT_IDLE =
  "its statement is not known: the server tells a session's statement only while it runs, and this one is idle in its transaction";
/** Said where a running session's statement was not read. */
export const NO_STATEMENT = "its statement was not read";
/** Said of a running statement's progress, of a server that does not tell it. */
export const NEEDS_NEWER_SERVER =
  "Needs a newer server: this server does not tell a running statement's progress, the rows it has read against its plan's estimate, nor of a query spread over several nodes, on each node.";

/** `ms` milliseconds in words: seconds, minutes and seconds, or hours and minutes. */
export function duration(ms: number): string {
  if (ms < MINUTE_MS) {
    return `${String(Math.floor(ms / SECOND_MS))} s`;
  }
  if (ms < HOUR_MS) {
    return `${String(Math.floor(ms / MINUTE_MS))} min ${String(Math.floor((ms % MINUTE_MS) / SECOND_MS))} s`;
  }
  return `${String(Math.floor(ms / HOUR_MS))} h ${String(Math.floor((ms % HOUR_MS) / MINUTE_MS))} min`;
}

/** `what`, with how long if the server told it. */
function lasting(what: string, ms: number | null): string {
  return ms === null ? what : `${what} for ${duration(ms)}`;
}

/** What `s` does in words: what it waits on and for how long, else how long it has run or held its transaction. */
export function doing(s: SessionAt): string {
  const parts: string[] = [];
  if (s.waitingOn === LOCK) {
    parts.push(lasting(`waits on a lock${s.lockName === null ? "" : ` of ${s.lockName}`}`, s.statementMs));
  } else if (s.waitingOn === "IO") {
    parts.push(lasting("waits on the log's sync", s.statementMs));
  } else if (s.waitingOn === "WORKER") {
    parts.push(lasting("waits for a worker", s.statementMs));
  } else if (s.state === "RUNNING") {
    parts.push(lasting("running its statement", s.statementMs));
  }
  if (s.state !== "RUNNING" && s.transactionBegan !== null) {
    parts.push(
      s.transactionMs === null ? "idle in transaction" : `idle in a transaction open ${duration(s.transactionMs)}`,
    );
  } else if (s.transactionMs !== null) {
    parts.push(`in a transaction open ${duration(s.transactionMs)}`);
  }
  return parts.join(", ");
}

/** The statement of `s` as the server gave it, or why it is not known. */
export function statementOf(s: SessionAt): { readonly text: string } | { readonly unknown: string } {
  if (s.text !== null) {
    return { text: s.text };
  }
  return { unknown: s.state === "RUNNING" ? NO_STATEMENT : NO_STATEMENT_IDLE };
}

/** The sessions of `detail` running a statement for `LONG_MS` or longer, the longest first. */
export function longRunning(detail: Detail): SessionAt[] {
  return detail.sessions
    .filter((s) => s.state === "RUNNING" && s.statementMs !== null && s.statementMs >= LONG_MS)
    .sort((a, b) => (b.statementMs ?? 0) - (a.statementMs ?? 0));
}

/** A step of a running statement in words: its node and kind, a member's part, and its rows against the estimate (RULES.md D86). */
export function stepSaid(step: StepAt): string {
  const of = step.member === null ? "" : `, member ${step.member}'s part`;
  const done = step.rowsDone === null ? "rows not told" : `${step.rowsDone.toLocaleString("en")} rows`;
  const estimated = step.rowsEstimated === null ? "" : ` of about ${step.rowsEstimated.toLocaleString("en")}`;
  const share =
    step.rowsDone === null || step.rowsEstimated === null || step.rowsEstimated === 0
      ? ""
      : ` (${String(Math.min(100, Math.round((step.rowsDone / step.rowsEstimated) * 100)))}%)`;
  return `#${String(step.node)} ${step.kind}${of}: ${done}${estimated}${share}`;
}
