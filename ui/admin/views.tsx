/**
 * The monitor's views (RULES.md D57): each read of the backend again as
 * the monitor's tick changes, shown as a table with each row's acts, or
 * why it has no rows; and what is shown in place of views the session's
 * standing does not let it read, which are not read (D82).
 */
import { type ReactNode, useEffect, useState } from "react";
import type { ViewName, ViewRows } from "../ipc/admin";
import { adminView } from "../ipc/admin";
import { isStudioError } from "../state/actions";

/** What a view read gave: its rows, or why not. */
export type Read = ViewRows | string | null;

/** The rows of `view` on `connection`, read again as `tick` changes. */
export function useView(connection: number, view: ViewName, tick: number): Read {
  const [read, setRead] = useState<Read>(null);
  useEffect(() => {
    let current = true;
    adminView(connection, view).then(
      (rows) => {
        if (current) {
          setRead(rows);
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
  }, [connection, view, tick]);
  return read;
}

/** What is shown of a view with no rows to show: absent, or none. */
export function NoRows({ absent }: { readonly absent: boolean }) {
  return absent ? (
    <p className="hint">
      The database has not this view: an embedded database has no server, so no server&apos;s sessions or counters.
    </p>
  ) : (
    <p className="hint">No rows. Only the database&apos;s owner sees the server&apos;s and the database&apos;s rows.</p>
  );
}

/** `tip` begun in lower case, to follow other words: "the database's owner alone". */
export function lower(tip: string): string {
  return tip.charAt(0).toLowerCase() + tip.slice(1);
}

/** What is shown in place of views the standing does not let the session read, which are not read (D82). */
export function Withheld({ why }: { readonly why: string }) {
  return <p className="hint">{why}: the server shows these rows to no other session, so Studio does not read them.</p>;
}

/** The rows of a view as a table, each row's acts after it. */
export function RowsTable(props: {
  readonly read: Read;
  readonly label: string;
  readonly acts?: (row: readonly (string | null)[]) => ReactNode;
}) {
  const { read } = props;
  if (read === null) {
    return <p className="hint">Reading…</p>;
  }
  if (typeof read === "string") {
    return <p className="error">{read}</p>;
  }
  if (read.absent || read.rows.length === 0) {
    return <NoRows absent={read.absent} />;
  }
  return (
    <div className="monitor-table">
      <table className="details-table" aria-label={props.label}>
        <thead>
          <tr>
            {read.columns.map((c) => (
              <th key={c} scope="col">
                {c}
              </th>
            ))}
            {props.acts !== undefined && <th scope="col">Acts</th>}
          </tr>
        </thead>
        <tbody>
          {read.rows.map((row, r) => (
            <tr key={`r${String(r)}`}>
              {row.map((cell, c) => (
                <td key={read.columns[c] ?? String(c)}>{cell ?? "NULL"}</td>
              ))}
              {props.acts !== undefined && <td>{props.acts(row)}</td>}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

/** Views of one tab, each its own table. */
export function Views({
  connection,
  tick,
  views,
}: {
  readonly connection: number;
  readonly tick: number;
  readonly views: readonly (readonly [ViewName, string])[];
}) {
  return (
    <>
      {views.map(([view, name]) => (
        <section key={view} aria-label={name}>
          {views.length > 1 && <h4>{name}</h4>}
          <ViewTable connection={connection} tick={tick} view={view} name={name} />
        </section>
      ))}
    </>
  );
}

/** One view's table. */
export function ViewTable(props: {
  readonly connection: number;
  readonly tick: number;
  readonly view: ViewName;
  readonly name: string;
}) {
  const read = useView(props.connection, props.view, props.tick);
  if (props.view === "replicas" && typeof read === "object" && read?.absent === true) {
    return <p className="hint">This database is in no replica group.</p>;
  }
  return <RowsTable read={read} label={props.name} />;
}
