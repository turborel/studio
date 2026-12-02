/**
 * What happened in a second of the timeline (RULES.md D76): the sessions
 * running or in a transaction then, what each ran and waited on and who
 * held its lock, and the statements run in that second, the costliest
 * first. Texts are the server's, shown as text (R-UI-4).
 */
import { useEffect, useState } from "react";
import { activityDetail, type Detail, type Source } from "../ipc/activity";
import { isStudioError } from "../state/actions";
import { clock } from "./Timeline";

/** Microseconds as milliseconds, written. */
function ms(micros: number): string {
  return (micros / 1000).toFixed(1);
}

/** The sessions of a second. */
function Sessions({ detail }: { readonly detail: Detail }) {
  if (detail.sessions.length === 0) {
    return <p className="hint">No session was running a statement or in a transaction.</p>;
  }
  return (
    <div className="monitor-table">
      <table className="details-table" aria-label="Sessions in that second">
        <thead>
          <tr>
            {[
              "Connection",
              "User",
              "State",
              "Waiting on",
              "Lock",
              "Held by",
              "Statement began",
              "Transaction began",
              "Statement",
            ].map((c) => (
              <th key={c} scope="col">
                {c}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {detail.sessions.map((s) => (
            <tr key={s.id}>
              <td>{s.id}</td>
              <td>{s.user ?? ""}</td>
              <td>{s.state}</td>
              <td>{s.waitingOn ?? ""}</td>
              <td>{s.lockName ?? ""}</td>
              <td>{s.lockHolder ?? ""}</td>
              <td>{s.statementBegan ?? ""}</td>
              <td>{s.transactionBegan ?? ""}</td>
              <td className="activity-text">{s.text ?? ""}</td>
            </tr>
          ))}
        </tbody>
      </table>
      {detail.sessionsCut && <p className="hint">More sessions ran than are kept of a second.</p>}
    </div>
  );
}

/** The statements of a second. */
function Statements({ detail }: { readonly detail: Detail }) {
  if (detail.statements.length === 0) {
    return <p className="hint">No statement ran in that second.</p>;
  }
  return (
    <div className="monitor-table">
      <table className="details-table" aria-label="Statements in that second">
        <thead>
          <tr>
            {["User", "Calls", "Time (ms)", "Rows read", "Statement"].map((c) => (
              <th key={c} scope="col">
                {c}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {detail.statements.map((s) => (
            <tr key={`${s.id}.${s.user}`}>
              <td>{s.user}</td>
              <td>{s.calls}</td>
              <td>{ms(s.micros)}</td>
              <td>{s.rowsRead}</td>
              <td className="activity-text">{s.text ?? "another user's, not shown"}</td>
            </tr>
          ))}
        </tbody>
      </table>
      {detail.statementsCut && (
        <p className="hint">More statements ran than are kept of a second; the costliest are shown.</p>
      )}
    </div>
  );
}

/** The detail of the second at `at` of `source`, read as it is chosen. */
export function DetailView({ source, at }: { readonly source: Source; readonly at: number }) {
  const [read, setRead] = useState<Detail | string | null>(null);
  const connection = source.kind === "connection" ? source.connection : null;
  useEffect(() => {
    let current = true;
    const from: Source = connection === null ? { kind: "file" } : { kind: "connection", connection };
    activityDetail(from, at).then(
      (detail) => {
        if (current) {
          setRead(detail ?? "Nothing is recorded of that second.");
        }
      },
      (thrown: unknown) => {
        if (current) {
          setRead(isStudioError(thrown) ? thrown.message : String(thrown));
        }
      },
    );
    return () => {
      current = false;
    };
  }, [connection, at]);
  if (read === null) {
    return <p className="hint">Reading…</p>;
  }
  if (typeof read === "string") {
    return <p className="hint">{read}</p>;
  }
  return (
    <section className="activity-detail" aria-label={`What happened at ${clock(read.at)}`}>
      <h4>Sessions at {clock(read.at)}</h4>
      <Sessions detail={read} />
      <h4>Statements run in that second</h4>
      <Statements detail={read} />
    </section>
  );
}
