/**
 * The monitor's Replication tab (RULES.md D79): the database's replica
 * group, read of REPLICAS at the monitor's interval on the user's own
 * connection, each member a node card or, as chosen, a row of the table;
 * what changed since the last read told in words; where a recovery of
 * the owner's password stands; the cluster the node is of, its log, page
 * and compute nodes and its ranges (D88); and, of a database served
 * alone, its making a group in place (D88).
 */
import { Cluster, MakeGroup, OwnerRecovery } from "./Cluster";
import { type ReactNode, useEffect, useRef, useState } from "react";
import { adminView, type ViewName, type ViewRows } from "../ipc/admin";
import { isStudioError } from "../state/actions";
import { changes, groupOf, heard, type Member, summary } from "./replicaGroup";

/** What a read gave: its rows, or why not, or nothing yet. */
type Read = ViewRows | string | null;

/** The most changes kept, the latest first. */
export const MAX_CHANGES = 50;

/** A change told, with the time of the read that found it. */
interface Change {
  readonly at: string;
  readonly text: string;
}

/** What the tab holds: the latest read, what its read changed, and the changes kept. */
interface Replicas {
  readonly read: Read;
  readonly latest: readonly string[] | null;
  readonly log: readonly Change[];
}

/** The rows of `view` on `connection`, or why not. */
async function attempt(connection: number, view: ViewName): Promise<ViewRows | string> {
  try {
    return await adminView(connection, view);
  } catch (thrown: unknown) {
    return isStudioError(thrown) ? thrown.message : String(thrown);
  }
}

/**
 * REPLICAS on `connection` as `view` names it: with the lag a newer server
 * tells, else without it once a server refuses those columns (SQLCODE
 * -103, as of no replica group), `view` then naming REPLICAS alone so
 * each later read is one.
 */
async function readReplicas(connection: number, view: { current: ViewName }): Promise<ViewRows | string> {
  const read = await attempt(connection, view.current);
  if (typeof read === "object" && read.absent && view.current === "replicasLag") {
    view.current = "replicas";
    return attempt(connection, view.current);
  }
  return read;
}

/** REPLICAS on `connection`, read again as `tick` changes, and what changed from one read to the next. */
function useReplicas(connection: number, tick: number): Replicas {
  const [state, setState] = useState<Replicas>({ read: null, latest: null, log: [] });
  const view = useRef<ViewName>("replicasLag");
  const before = useRef<readonly Member[] | null>(null);
  useEffect(() => {
    let current = true;
    void readReplicas(connection, view).then((read) => {
      if (!current) {
        return;
      }
      if (typeof read === "string" || read.absent) {
        setState((s) => ({ ...s, read, latest: null }));
        return;
      }
      const members = groupOf(read).members;
      const prior = before.current;
      const found = changes(prior, members);
      before.current = members;
      const at = new Date().toLocaleTimeString();
      setState((s) => ({
        read,
        latest: prior === null ? null : found,
        log: [...found.map((text) => ({ at, text })).reverse(), ...s.log].slice(0, MAX_CHANGES),
      }));
    });
    return () => {
      current = false;
    };
  }, [connection, tick]);
  return state;
}

/** One member's card: its number and address, role, epoch and view, link, when last heard, and lag. */
function NodeCard({ member, lag }: { readonly member: Member; readonly lag: boolean }) {
  const link = member.connected === null ? "not told" : member.connected ? "up" : "down";
  const facts: [string, string][] = [
    ["Address", member.address ?? "none"],
    ["Role", member.role ?? "not told"],
    ["Epoch and view", `epoch ${member.epoch ?? "none"}, view ${member.view ?? "none"}`],
    ["Link", member.self ? "this node" : link],
    ["Last heard", heard(member)],
  ];
  if (lag) {
    facts.push([
      "Lag",
      member.lagLsn === null
        ? "not told on this node"
        : `${member.lagLsn} log positions${member.lagMs === null ? "" : `, ${member.lagMs} ms`}`,
    ]);
  }
  const title = `Member ${member.member}${member.self ? " (this node)" : ""}`;
  return (
    <li
      className="cluster-node"
      aria-label={title}
      data-role={member.role ?? ""}
      data-link={member.self ? "self" : link}
    >
      <h5>{title}</h5>
      <dl>
        {facts.map(([name, value]) => (
          <div key={name}>
            <dt>{name}</dt>
            <dd>{value}</dd>
          </div>
        ))}
      </dl>
    </li>
  );
}

/** The changes told: the latest read's in a status, the others kept after it. */
function Changes({ latest, log }: { readonly latest: readonly string[] | null; readonly log: readonly Change[] }) {
  return (
    <section aria-label="Changes">
      <h4>Changes</h4>
      <p role="status">
        {latest === null
          ? "Changes are told once read twice."
          : latest.length === 0
            ? "No change since the last read."
            : `Since the last read: ${latest.join("; ")}.`}
      </p>
      {log.length > 0 && (
        <ol className="cluster-changes" aria-label="Changes kept">
          {log.map((c, i) => (
            <li key={String(log.length - i)}>
              {c.at} {c.text}
            </li>
          ))}
        </ol>
      )}
    </section>
  );
}

/** The members as node cards, in a sentence first. */
function Nodes({ rows }: { readonly rows: ViewRows }) {
  const group = groupOf(rows);
  return (
    <>
      <p>{summary(group.members)}</p>
      <ul className="cluster-nodes" aria-label="Members">
        {group.members.map((m) => (
          <NodeCard key={m.member} member={m} lag={group.lag} />
        ))}
      </ul>
      {!group.lag && (
        <p className="hint">Needs a newer server: this server does not tell how far each member lags the primary.</p>
      )}
    </>
  );
}

/** The replica group of `connection`, as nodes or, as chosen, as `table` draws it. */
export function Replication(props: {
  readonly connection: number;
  readonly tick: number;
  readonly table: (read: Read) => ReactNode;
}) {
  const { read, latest, log } = useReplicas(props.connection, props.tick);
  const [asTable, setAsTable] = useState(false);
  if (typeof read === "object" && read?.absent === true) {
    return (
      <>
        <p className="hint">This database is in no replica group.</p>
        <MakeGroup connection={props.connection} />
        <Cluster connection={props.connection} tick={props.tick} />
      </>
    );
  }
  const shown = typeof read === "object" && read !== null && read.rows.length > 0 ? read : null;
  return (
    <>
      <div role="group" aria-label="Show the members as" className="cluster-show">
        {(["Nodes", "Table"] as const).map((label) => (
          <button
            key={label}
            type="button"
            aria-pressed={asTable === (label === "Table")}
            onClick={() => {
              setAsTable(label === "Table");
            }}
          >
            {label}
          </button>
        ))}
      </div>
      {shown === null || asTable ? props.table(read) : <Nodes rows={shown} />}
      <Changes latest={latest} log={log} />
      <OwnerRecovery connection={props.connection} tick={props.tick} />
      <Cluster connection={props.connection} tick={props.tick} />
    </>
  );
}
