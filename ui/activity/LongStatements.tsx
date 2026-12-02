/**
 * The statements of a second running longer than `LONG_MS` (RULES.md
 * D77): each one's session, user and how long it has run, by the
 * database's clock of that second, so it counts up as the recording is
 * followed live; what it waits on, its text as text (R-UI-4), and Cancel
 * Statement through the acts of administration (D57). How far a running
 * statement has got, no server tells yet, and that is said.
 */
import type { Detail } from "../ipc/activity";
import type { SessionAct } from "./BlockingTree";
import { duration, LONG_MS, longRunning, NEEDS_NEWER_SERVER } from "./sessions";

/** The statements of `detail` running long, each cancelled by `act` if it may be. */
export function LongStatements({ detail, act }: { readonly detail: Detail; readonly act: SessionAct | null }) {
  const long = longRunning(detail);
  if (long.length === 0) {
    return <p className="hint">No statement had run for {duration(LONG_MS)} or longer.</p>;
  }
  return (
    <div className="monitor-table">
      <table className="details-table" aria-label="Statements running long">
        <thead>
          <tr>
            {["Connection", "User", "Running for", "Waiting on", "Statement", ...(act === null ? [] : ["Act"])].map(
              (c) => (
                <th key={c} scope="col">
                  {c}
                </th>
              ),
            )}
          </tr>
        </thead>
        <tbody>
          {long.map((s) => (
            <tr key={s.id}>
              <td>{s.id}</td>
              <td>{s.user ?? ""}</td>
              <td>{duration(s.statementMs ?? 0)}</td>
              <td>{s.waitingOn ?? ""}</td>
              <td className="activity-text">{s.text ?? ""}</td>
              {act !== null && (
                <td>
                  <button
                    type="button"
                    onClick={() => {
                      act("cancelConnection", Number(s.id));
                    }}
                  >
                    Cancel Statement of Session {s.id}
                  </button>
                </td>
              )}
            </tr>
          ))}
        </tbody>
      </table>
      <p className="hint">{NEEDS_NEWER_SERVER}</p>
    </div>
  );
}
