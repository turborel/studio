/**
 * The status bar (RULES.md R-SEC-3, D32): the active connection, its
 * environment and colour, the session's user, its role and the user it
 * signed in as, its schema and transaction as
 * the server told them, whether it is secure, and the server's time for
 * the last statement; and what the result's cells selected hold. A
 * connection not secure says so plainly; an embedded database says it is
 * embedded, or in memory and not saved (D59). A production connection
 * whose writes the managed policy turns off says so (D84). At its end, the
 * workspace views, each a button that switches to it in one click (D83).
 */
import type { SessionState, Transport } from "../ipc/connections";
import { openConnection, type OpenConnection, useStore, useStudio } from "../state/store";
import { ENVIRONMENT_NAMES } from "./environment";
import { LOCKED } from "./Locked";
import { activeView, chooseView, VIEW_NAMES, VIEWS } from "./views";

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

/** The parts of the status bar of `connection`, production writes allowed by the managed policy or not. */
function parts(connection: OpenConnection, productionWrites: boolean): string[] {
  const { session } = connection;
  const shown = [`${connection.name} (${ENVIRONMENT_NAMES[connection.guards.environment]})`];
  shown.push(`${sessionUser(session)}${session.schema === null ? "" : ` · ${session.schema}`}`);
  shown.push(transactionState(session));
  if (connection.guards.readOnly) {
    shown.push("Read-only connection");
  } else if (connection.guards.environment === "production" && !productionWrites) {
    shown.push(`Writes: ${LOCKED}`);
  }
  if (session.serverReadOnly) {
    shown.push("Replica");
  }
  if (connection.serverTime !== null) {
    shown.push(`${(connection.serverTime.total / MICROS).toFixed(1)} ms`);
  }
  return shown;
}

/** The workspace views, each a button pressed while it applies, which switches to it (RULES.md D83). */
export function ViewSwitch() {
  const store = useStore();
  const view = useStudio((s) => activeView(s).view);
  return (
    <span className="status-views" role="group" aria-label="Workspace view">
      {VIEWS.map((v) => (
        <button
          key={v}
          type="button"
          aria-pressed={v === view}
          title={`Workspace View: ${VIEW_NAMES[v]}`}
          onClick={() => void chooseView(store, v)}
        >
          {VIEW_NAMES[v]}
        </button>
      ))}
    </span>
  );
}

/** What the status bar tells: the active connection, or that none is. */
function Told() {
  const connection = useStudio((s) => openConnection(s, s.active));
  const cells = useStudio((s) => s.cellSummary);
  const productionWrites = useStudio((s) => s.policy.productionWrites);
  const summary = cells === null ? null : <span className="status-cells">{cells}</span>;
  if (connection === undefined) {
    return (
      <div className="status-told" role="status" aria-label="Status bar">
        Not connected
        {summary}
      </div>
    );
  }
  const { transport, lost } = connection.session;
  return (
    <div className="status-told" role="status" aria-label="Status bar">
      {parts(connection, productionWrites).map((part) => (
        <span key={part}>{part}</span>
      ))}
      <span className={transport === "plain" ? "status-insecure" : "status-secure"}>{TRANSPORTS[transport]}</span>
      {lost && <span className="status-insecure">Connection lost: reconnect to go on</span>}
      {summary}
    </div>
  );
}

/** The status bar: what it tells, then the workspace views. */
export function StatusBar() {
  return (
    <footer className="status-bar">
      <Told />
      <ViewSwitch />
    </footer>
  );
}
