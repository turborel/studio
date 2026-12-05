/**
 * The monitor (RULES.md D57): the active connection's server and
 * database, read of Turborel's own views and read again as often as
 * chosen: its activity, recorded each second and kept (D76); its sessions, the statement each runs and what it waits on, each
 * cancelled or ended, a session another waits on too; the statements run,
 * the costliest first; the tables' and indexes' sizes and use; the
 * server's counters, drawn over the time the panel is open; the jobs; the files; the
 * memory's reservations; the backups, archived segments and restore
 * points; the replica group, its members as nodes (D79); the settings, each set for the session or
 * the database, or given its default; and the plug-ins, an embedded
 * database's as Studio gave them (D59), and the extensions. A tab or act
 * the session's standing does not allow is withheld with its tip, and its
 * views are not read (D82); each act says so where it stands while the
 * managed policy turns the acts off (D84).
 */
import { Stores } from "./Stores";
import { useEffect, useId, useMemo, useState } from "react";
import type { ViewName } from "../ipc/admin";
import { adminView } from "../ipc/admin";
import type { ColumnInfo, Standing } from "../ipc/connections";
import { chartData } from "../results/chart";
import { Drawing, Legend } from "../results/ChartView";
import { isStudioError } from "../state/actions";
import { readEvery, useWindowShown } from "../state/shown";
import { useStudio } from "../state/store";
import { Replication } from "./Replication";
import { PlugIns } from "./PlugIns";
import { Sessions } from "./Sessions";
import { Settings } from "./Settings";
import { type Need, useStanding, withheld } from "./standing";
import { type Read, RowsTable, Views, Withheld, lower } from "./views";
import { ActivityTab } from "../activity/ActivityTab";
import "./admin.css";

/** The monitor's tabs, each with its name. */
export const TABS = [
  ["activity", "Activity"],
  ["sessions", "Sessions"],
  ["server", "Server"],
  ["jobs", "Jobs"],
  ["files", "Files"],
  ["memory", "Memory"],
  ["backups", "Backups"],
  ["replication", "Replication"],
  ["statements", "Statements"],
  ["tables", "Tables and Indexes"],
  ["settings", "Settings"],
  ["plugIns", "Plug-ins"],
] as const;

/** A tab's identifier. */
export type MonitorTab = (typeof TABS)[number][0];

/**
 * What grants each tab's views, of those the server shows to some sessions
 * alone ([DOC sql/07-information-schema.md This implementation's own views *(extension)*]):
 * the server's, its jobs', files' and memory's to the owner and MONITOR,
 * the backups' to the owner or a role BACKUP, and the
 * replica group's to the owner and the roles that see it (RULES.md D87); the
 * others every session reads, each showing what the server shows it.
 */
export const TAB_NEEDS: Readonly<Partial<Record<MonitorTab, Need>>> = {
  server: "monitor",
  jobs: "monitor",
  files: "monitor",
  memory: "monitor",
  backups: "backup",
  replication: "replicas",
};

/** The intervals the monitor reads its views again at, in seconds; 0 for never. */
export const INTERVALS = [0, 1, 2, 5, 10, 30] as const;

/** The server's counters drawn, of SERVER's columns. */
const DRAWN = ["WORKERS_BUSY", "STATEMENTS_WAITING", "CONNECTIONS"];
/** The most samples of the counters kept. */
export const MAX_SAMPLES = 120;

/** The server's row, read again as `tick` changes, and its samples, each its time first, the latest last. */
function useSamples(connection: number, tick: number): [Read, readonly (readonly (string | null)[])[]] {
  const [read, setRead] = useState<Read>(null);
  const [samples, setSamples] = useState<readonly (readonly (string | null)[])[]>([]);
  useEffect(() => {
    let current = true;
    adminView(connection, "server").then(
      (rows) => {
        if (!current) {
          return;
        }
        setRead(rows);
        const [row] = rows.rows;
        if (row !== undefined) {
          setSamples((s) => [...s, [new Date().toLocaleTimeString(), ...row]].slice(-MAX_SAMPLES));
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
  }, [connection, tick]);
  return [read, samples];
}

/** The server's counters now, and drawn over the time the panel is open. */
function Server({ connection, tick }: { readonly connection: number; readonly tick: number }) {
  const [read, samples] = useSamples(connection, tick);
  const names = typeof read === "object" && read !== null ? read.columns : null;
  const columns: ColumnInfo[] = useMemo(
    () =>
      ["TIME", ...(names ?? [])].map((name) => ({ name, typeWritten: "INTEGER", typeName: "INTEGER", notNull: false })),
    [names],
  );
  const data = samples.length < 2 ? null : chartData(columns, samples, { kind: "line", label: "TIME", values: DRAWN });
  return (
    <>
      <RowsTable read={read} label="Server" />
      {data === null ? (
        <p className="hint">The counters are drawn once read twice.</p>
      ) : typeof data === "string" ? (
        <p className="hint">{data}</p>
      ) : (
        <figure className="monitor-chart" aria-label="The server's counters over time">
          <Legend data={data} />
          <Drawing data={data} kind="line" />
        </figure>
      )}
    </>
  );
}

/** The views of the tables' tab. */
const TABLE_VIEWS: readonly (readonly [ViewName, string])[] = [
  ["tableStatistics", "Tables"],
  ["indexStatistics", "Indexes"],
];

/** The views of the backups' tab. */
const BACKUP_VIEWS: readonly (readonly [ViewName, string])[] = [
  ["backups", "Backups"],
  ["restorePoints", "Restore points"],
  ["archivedSegments", "Archived segments"],
];

/** The backups' tab: its views, where backups may go, and the copies (RULES.md D88). */
function BackupsTab({ connection, tick }: { readonly connection: number; readonly tick: number }) {
  return (
    <>
      <Views connection={connection} tick={tick} views={BACKUP_VIEWS} />
      <Stores connection={connection} tick={tick} />
    </>
  );
}

/** What a session without MONITOR is shown of a view the server narrows for it, and what grants the rest (D82). */
function Narrowed({ connection, what }: { readonly connection: number; readonly what: string }) {
  const why = withheld(useStanding(connection), "monitor");
  return why === null ? null : (
    <p className="hint">
      {what.charAt(0).toUpperCase() + what.slice(1)}: every one, {lower(why)}.
    </p>
  );
}

/** The statements', or the tables' and indexes', statistics, as the server narrows them for the session. */
function Statistics(props: {
  readonly tab: "statements" | "tables";
  readonly connection: number;
  readonly tick: number;
}) {
  const { connection, tick } = props;
  return props.tab === "statements" ? (
    <>
      <Narrowed connection={connection} what="other users' statement texts are empty" />
      <Views connection={connection} tick={tick} views={[["statementStatistics", "Statements"]]} />
    </>
  ) : (
    <>
      <Narrowed connection={connection} what="you see the tables you hold a privilege on, and their indexes" />
      <Views connection={connection} tick={tick} views={TABLE_VIEWS} />
    </>
  );
}

/** The replica group's rows as a table (D79's table view). */
function replicaTable(read: Read) {
  return <RowsTable read={read} label="Replica group" />;
}

/** The tab `tab`'s content. */
function TabContent({
  tab,
  connection,
  tick,
  onAct,
}: {
  readonly tab: Exclude<MonitorTab, "activity">;
  readonly connection: number;
  readonly tick: number;
  readonly onAct: () => void;
}) {
  switch (tab) {
    case "sessions":
      return <Sessions connection={connection} tick={tick} onAct={onAct} />;
    case "server":
      return <Server connection={connection} tick={tick} />;
    case "jobs":
      return <Views connection={connection} tick={tick} views={[["jobs", "Jobs"]]} />;
    case "files":
      return (
        <Views
          connection={connection}
          tick={tick}
          views={[
            ["files", "Files"],
            ["fileFormats", "Formats"],
          ]}
        />
      );
    case "memory":
      return <Views connection={connection} tick={tick} views={[["memoryReservations", "Memory reservations"]]} />;
    case "backups":
      return <BackupsTab connection={connection} tick={tick} />;
    case "replication":
      return <Replication connection={connection} tick={tick} table={replicaTable} />;
    case "statements":
    case "tables":
      return <Statistics tab={tab} connection={connection} tick={tick} />;
    case "settings":
      return <Settings connection={connection} tick={tick} onAct={onAct} />;
    case "plugIns":
      return (
        <PlugIns connection={connection}>
          <Views connection={connection} tick={tick} views={[["extensions", "Extensions"]]} />
        </PlugIns>
      );
  }
}

/** Reads again each `chosen` seconds, at least each 10 while the window is not shown (RULES.md D81), and as asked: the tick that says when. */
function useTick(chosen: number): [number, () => void] {
  const [tick, setTick] = useState(0);
  // Every tab reads less while no one can see the window (RULES.md D81).
  const every = readEvery(chosen, useWindowShown());
  useEffect(() => {
    if (every === 0) {
      return undefined;
    }
    const timer = setInterval(() => {
      setTick((t) => t + 1);
    }, every * 1000);
    return () => {
      clearInterval(timer);
    };
  }, [every]);
  return [
    tick,
    () => {
      setTick((t) => t + 1);
    },
  ];
}

/** The monitor's head: the connection, Refresh, and how often it reads again. */
function Head(props: {
  readonly name: string | null;
  readonly every: number;
  readonly onEvery: (n: number) => void;
  readonly onRefresh: () => void;
}) {
  return (
    <div className="monitor-head">
      <span>{props.name}</span>
      <button type="button" onClick={props.onRefresh}>
        Refresh
      </button>
      <label className="field">
        <span>Read again every</span>
        <select
          value={props.every}
          onChange={(e) => {
            props.onEvery(Number(e.target.value));
          }}
        >
          {INTERVALS.map((i) => (
            <option key={i} value={i}>
              {i === 0 ? "never" : `${String(i)} s`}
            </option>
          ))}
        </select>
      </label>
    </div>
  );
}

/** Why `standing` withholds tab `tab`'s views, or null if they are read. */
function tabWithheld(standing: Standing | null, tab: MonitorTab): string | null {
  const need = TAB_NEEDS[tab];
  return need === undefined ? null : withheld(standing, need);
}

/** The tabs, each withheld by the standing still chosen by the keys, its tip its description and title (D82). */
function Tabs(props: {
  readonly standing: Standing | null;
  readonly tab: MonitorTab;
  readonly onTab: (t: MonitorTab) => void;
}) {
  const id = useId();
  return (
    <div role="tablist" className="tabs">
      {TABS.map(([t, title]) => {
        const why = tabWithheld(props.standing, t);
        return (
          <button
            key={t}
            type="button"
            role="tab"
            aria-selected={props.tab === t}
            aria-disabled={why === null ? undefined : true}
            aria-describedby={why === null ? undefined : `${id}${t}`}
            title={why ?? undefined}
            onClick={() => {
              props.onTab(t);
            }}
          >
            {title}
            {why !== null && (
              <span id={`${id}${t}`} hidden>
                {why}
              </span>
            )}
          </button>
        );
      })}
    </div>
  );
}

/** The monitor of the active connection. */
export function MonitorPanel() {
  const connection = useStudio((s) => s.active);
  const name = useStudio((s) => s.open.find((c) => c.id === s.active)?.name ?? null);
  const [tab, setTab] = useState<MonitorTab>("sessions");
  const [every, setEvery] = useState<number>(5);
  const [tick, again] = useTick(every);
  const standing = useStanding(connection ?? 0);
  if (connection === null) {
    return <div className="panel-empty">Open a connection to monitor its server.</div>;
  }
  const why = tabWithheld(standing, tab);
  return (
    <div className="panel monitor-panel" role="region" aria-label="Monitor">
      <Head name={name} every={every} onEvery={setEvery} onRefresh={again} />
      <Tabs standing={standing} tab={tab} onTab={setTab} />
      {why !== null ? (
        <Withheld why={why} />
      ) : tab === "activity" ? (
        <ActivityTab key={connection} connection={connection} />
      ) : (
        <TabContent key={`${String(connection)}.${tab}`} tab={tab} connection={connection} tick={tick} onAct={again} />
      )}
    </div>
  );
}
