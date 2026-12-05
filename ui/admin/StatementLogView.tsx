/**
 * One user's log of statements (RULES.md D87,
 * [DOC operator/05-users.md A user's log of statements]): each entry, the
 * latest first, when it began and ended, its SQLSTATE, the rows it changed
 * or fetched, and its text, shown as text (R-UI-4), a long one in parts.
 * The owner sees every user's, a holder of USER_ADMIN those of the users it
 * manages; the server decides.
 */
import { useEffect, useState } from "react";
import { adminStatementLog, type ViewRows } from "../ipc/admin";
import { isStudioError } from "../state/actions";

/** The log of `user`'s statements as read of `connection`: its rows, why not, or null while reading. */
function useLog(connection: number, user: string): ViewRows | string | null {
  const [read, setRead] = useState<ViewRows | string | null>(null);
  useEffect(() => {
    let current = true;
    adminStatementLog(connection, user).then(
      (rows) => {
        if (current) {
          setRead(rows);
        }
      },
      (thrown: unknown) => {
        if (current) {
          setRead(isStudioError(thrown) ? `${thrown.sqlstate}: ${thrown.message}` : String(thrown));
        }
      },
    );
    return () => {
      current = false;
    };
  }, [connection, user]);
  return read;
}

/** The log of `user`'s statements, read of `connection`. */
export function StatementLogView({ connection, user }: { readonly connection: number; readonly user: string }) {
  const read = useLog(connection, user);
  if (read === null) {
    return <p className="hint">Reading…</p>;
  }
  if (typeof read === "string") {
    return <p className="hint">{read}</p>;
  }
  if (read.absent) {
    return <p className="hint">Needs a newer server: this server keeps no log of a user's statements.</p>;
  }
  if (read.rows.length === 0) {
    return <p className="hint">No statement of {user} is logged, or its log is off: turn it on by Log Statements.</p>;
  }
  return <LogTable rows={read} user={user} />;
}

/** The entries of `rows`, each part a row, its text as text. */
function LogTable({ rows: read, user }: { readonly rows: ViewRows; readonly user: string }) {
  return (
    <div className="monitor-table">
      <table className="details-table" aria-label={`Statements of ${user}`}>
        <thead>
          <tr>
            {["Entry", "Part", "Began", "Ended", "SQLSTATE", "Rows", "Statement"].map((c) => (
              <th key={c} scope="col">
                {c}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {read.rows.map((r) => (
            <tr key={`${r[0] ?? ""}.${r[1] ?? ""}`}>
              {r.map((cell, i) => (
                <td key={read.columns[i] ?? String(i)} className={i === 6 ? "activity-text" : undefined}>
                  {cell ?? ""}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
