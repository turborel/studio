/**
 * The status bar (RULES.md R-SEC-3, D32): the active connection, its
 * environment and colour, the session's user, its role and the user it
 * signed in as, its schema and transaction as
 * the server told them, whether it is secure, and the server's time for
 * the last statement; and what the result's cells selected hold. A
 * connection not secure says so plainly; an embedded database says it is
 * embedded, or in memory and not saved (D59).
 */
import type { SessionState, Transport } from "../ipc/connections";
import { openConnection, type OpenConnection, useStudio } from "../state/store";
import { ENVIRONMENT_NAMES } from "./environment";

/** How each transport is shown: a server's, or an embedded database's (RULES.md D59). */
const TRANSPORTS: Readonly<Record<Transport, string>> = {
  tls: "TLS",
  local: "Local socket",
  plain: "NOT SECURE",
  embedded: "Embedded",
  inMemory: "In-memory, not saved",
};

/** The microseconds in a millisecond. */
const MICROS = 1000;

/** The transaction's state, as the status bar shows it. */
export function transactionState(session: SessionState): string {
  const access = session.transaction.readOnly ? ", read only" : "";
  if (session.transaction.active) {
    return `Transaction active${access}`;
  }
  return session.transaction.autocommit ? `Autocommit${access}` : `No transaction${access}`;
}

/**
 * Who `session` is, as the window names it: its current user, and its
 * role once SET ROLE set one; then the user it signed in as, where SET
 * SESSION AUTHORIZATION made it another (RULES.md D82), as "ANN, signed
 * in as ADMIN".
 */
export function sessionUser(session: SessionState): string {
  const role = session.standing?.role ?? null;
  const user = role === null ? session.user : `${session.user} (role ${role})`;
  return session.user === session.signedInAs ? user : `${user}, signed in as ${session.signedInAs}`;
}

/** The parts of the status bar of `connection`. */
function parts(connection: OpenConnection): string[] {
  const { session } = connection;
  const shown = [`${connection.name} (${ENVIRONMENT_NAMES[connection.guards.environment]})`];
  shown.push(`${sessionUser(session)}${session.schema === null ? "" : ` · ${session.schema}`}`);
  shown.push(transactionState(session));
  if (connection.guards.readOnly) {
    shown.push("Read-only connection");
  }
  if (session.serverReadOnly) {
    shown.push("Replica");
  }
  if (connection.serverTime !== null) {
    shown.push(`${(connection.serverTime.total / MICROS).toFixed(1)} ms`);
  }
  return shown;
}

/** The status bar. */
export function StatusBar() {
  const connection = useStudio((s) => openConnection(s, s.active));
  const cells = useStudio((s) => s.cellSummary);
  const summary = cells === null ? null : <span className="status-cells">{cells}</span>;
  if (connection === undefined) {
    return (
      <footer className="status-bar" role="status" aria-label="Status bar">
        Not connected
        {summary}
      </footer>
    );
  }
  const { transport, lost } = connection.session;
  return (
    <footer className="status-bar" role="status" aria-label="Status bar">
      {parts(connection).map((part) => (
        <span key={part}>{part}</span>
      ))}
      <span className={transport === "plain" ? "status-insecure" : "status-secure"}>{TRANSPORTS[transport]}</span>
      {lost && <span className="status-insecure">Connection lost: reconnect to go on</span>}
      {summary}
    </footer>
  );
}
