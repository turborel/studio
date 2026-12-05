/**
 * The hot tables and indexes (RULES.md D78): a heatmap of the indexes
 * searched in the reading at or before the second shown, or of the tables
 * through their indexes, the hottest first. Each cell says its searches
 * and entries read per second as text; a one-hue ramp is a second
 * encoding, its legend beside it. The cells are one stop of the Tab key,
 * the arrow keys moving among them; **Show as Table** gives them as a
 * table. The cells change in place, with no motion.
 */
import { type KeyboardEvent, useEffect, useRef, useState } from "react";
import { activityHeat, type Heat, type Source, type Sources } from "../ipc/activity";
import { isStudioError } from "../state/actions";
import { cells, HEAT_SECONDS, HEAT_STEPS, type HeatBy, type HeatCell, MAX_INDEXES_READ, more } from "./heat";
import { clock } from "./Timeline";

/** What no server counts yet, said beside the tables. */
export const TABLES_NEEDED = "Needs a newer server: this server does not count each table's reads and writes.";

/** The ramp's legend: its steps, the coolest first. */
function Legend() {
  return (
    <p className="activity-heat-legend">
      <span>Fewer searches per second</span>
      {Array.from({ length: HEAT_STEPS }, (_, i) => (
        <span key={i} className={`activity-heat-swatch activity-heat-${String(i + 1)}`} aria-hidden="true" />
      ))}
      <span>More</span>
    </p>
  );
}

/** The cell's words: its searches and entries read per second, and for a table, through its indexes. */
function words(c: HeatCell, by: HeatBy): readonly [string, string] {
  const through = by === "tables" ? " through its indexes" : "";
  return [`${c.searches} searches/s${through}`, `${c.entries} entries read/s${through}`];
}

/** The heatmap's cells, one stop of the Tab key, moved among by the arrow keys, Home and End. */
function Grid({ shown, by }: { readonly shown: readonly HeatCell[]; readonly by: HeatBy }) {
  const [focused, setFocused] = useState(0);
  const items = useRef<(HTMLLIElement | null)[]>([]);
  const current = Math.min(focused, Math.max(shown.length - 1, 0));
  const keyed = (e: KeyboardEvent<HTMLUListElement>) => {
    const last = shown.length - 1;
    const moves: Record<string, number> = {
      ArrowRight: current + 1,
      ArrowDown: current + 1,
      ArrowLeft: current - 1,
      ArrowUp: current - 1,
      Home: 0,
      End: last,
    };
    const to = moves[e.key];
    if (to === undefined) {
      return;
    }
    e.preventDefault();
    const next = Math.min(Math.max(to, 0), last);
    setFocused(next);
    items.current[next]?.focus();
  };
  return (
    <ul className="activity-heatmap" aria-label={by === "indexes" ? "Hot indexes" : "Hot tables"} onKeyDown={keyed}>
      {shown.map((c, i) => {
        const [searches, entries] = words(c, by);
        return (
          <li
            key={c.key}
            ref={(el) => {
              items.current[i] = el;
            }}
            tabIndex={i === current ? 0 : -1}
            className={`activity-heat-cell activity-heat-${String(c.step)}`}
            onFocus={() => {
              setFocused(i);
            }}
          >
            <strong>{c.name}</strong>
            <span>{c.of}</span>
            {c.own !== null && <span>{c.own}</span>}
            <span>{searches}</span>
            <span>{entries}</span>
          </li>
        );
      })}
    </ul>
  );
}

/** The heatmap's cells as a table, each value as text. */
function Table({ shown, by }: { readonly shown: readonly HeatCell[]; readonly by: HeatBy }) {
  const through = by === "tables" ? " through its indexes" : "";
  return (
    <div className="monitor-table">
      <table
        className="details-table"
        aria-label={by === "indexes" ? "Hot indexes as a table" : "Hot tables as a table"}
      >
        <thead>
          <tr>
            {[by === "indexes" ? "Index" : "Table", by === "indexes" ? "Table" : "Indexes searched"].map((c) => (
              <th key={c} scope="col">
                {c}
              </th>
            ))}
            {shown.some((c) => c.own !== null) && <th scope="col">Its own per second</th>}
            <th scope="col">Searches per second{through}</th>
            <th scope="col">Entries read per second{through}</th>
          </tr>
        </thead>
        <tbody>
          {shown.map((c) => (
            <tr key={c.key}>
              <th scope="row">{c.name}</th>
              <td>{by === "indexes" ? c.of.replace(/^on /, "") : c.of}</td>
              {c.own !== null && <td>{c.own}</td>}
              <td>{c.searches}</td>
              <td>{c.entries}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

/** The choices of the heatmap: indexes or tables, and as a table. */
function Choices(props: {
  readonly by: HeatBy;
  readonly asTable: boolean;
  readonly onBy: (by: HeatBy) => void;
  readonly onTable: (asTable: boolean) => void;
}) {
  return (
    <div className="activity-controls">
      {(["indexes", "tables"] as const).map((b) => (
        <button
          key={b}
          type="button"
          aria-pressed={props.by === b}
          onClick={() => {
            props.onBy(b);
          }}
        >
          {b === "indexes" ? "By Index" : "By Table"}
        </button>
      ))}
      <button
        type="button"
        aria-pressed={props.asTable}
        onClick={() => {
          props.onTable(!props.asTable);
        }}
      >
        Show Heat as Table
      </button>
    </div>
  );
}

/** A reading's heatmap, by index or by table, as cells or a table. */
function Reading({ heat }: { readonly heat: Heat }) {
  const [by, setBy] = useState<HeatBy>("indexes");
  const [asTable, setAsTable] = useState(false);
  const shown = cells(heat, by);
  const rest = more(heat, by);
  return (
    <>
      <p className="activity-said">
        Searches and entries read per second, {clock(heat.at - heat.intervalMs)} to {clock(heat.at)}.
      </p>
      <Choices by={by} asTable={asTable} onBy={setBy} onTable={setAsTable} />
      {by === "tables" && (
        <p className="hint">
          {heat.tablesCounted
            ? "Each table's own scans, rows read and rows written per second, beside its reads through its indexes, the busiest first."
            : `A table's reads are those made through its indexes. Its own reads and writes per second: ${TABLES_NEEDED}`}
        </p>
      )}
      {shown.length === 0 ? (
        <p className="hint">
          {by === "tables"
            ? "No table was read or written in those seconds."
            : "No index was searched in those seconds."}
        </p>
      ) : asTable ? (
        <Table shown={shown} by={by} />
      ) : (
        <>
          <Legend />
          <Grid shown={shown} by={by} />
        </>
      )}
      {rest !== "" && <p className="hint">{rest}</p>}
      {heat.cut && (
        <p className="hint">
          More than {MAX_INDEXES_READ} indexes have been searched since the database opened; the {MAX_INDEXES_READ}{" "}
          searched most are followed.
        </p>
      )}
    </>
  );
}

/** The hot tables and indexes of `source` at the second `at`, read of the backend as the second changes. */
export function HeatView(props: { readonly source: Source; readonly at: number; readonly sources: Sources }) {
  const [read, setRead] = useState<Heat | string | null>(null);
  const connection = props.source.kind === "connection" ? props.source.connection : null;
  const { at } = props;
  useEffect(() => {
    let current = true;
    const from: Source = connection === null ? { kind: "file" } : { kind: "connection", connection };
    activityHeat(from, at).then(
      (heat) => {
        if (current) {
          setRead(heat);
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
  return (
    <section className="activity-heat" aria-label="Hot tables and indexes">
      <h4>Hot tables and indexes</h4>
      {!props.sources.indexes && !props.sources.tables ? (
        <p className="hint">This database has no INDEX_STATISTICS to read the indexes&apos; searches of.</p>
      ) : typeof read === "string" ? (
        <p className="hint">{read}</p>
      ) : read === null ? (
        <p className="hint">
          The indexes are read each {HEAT_SECONDS} seconds while recording, the first reading where their counts begin;
          the heat shows from the next.
        </p>
      ) : (
        <Reading heat={read} />
      )}
    </section>
  );
}
