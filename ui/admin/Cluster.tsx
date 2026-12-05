/**
 * The cluster of the node a connection reaches, the latest owner
 * recovery, and a database served alone made a group in place (RULES.md
 * D88). A cluster's nodes are told by node settings, read of SETTINGS:
 * this node's kind, log, page or compute, the log nodes and page nodes it
 * knows, and the ranges it keeps or writes
 * ([DOC operator/14-cluster.md Three kinds of node],
 * [DOC operator/14-cluster.md Settings]). OWNER_RECOVERY says where a
 * recovery of the owner's password stands
 * ([DOC operator/09-replication.md Where a recovery stands]). ALTER
 * DATABASE REPLICATION MEMBERS makes a database served alone a group of
 * replicas in place, the owner's or a REPLICATION_ADMIN's act, asked first
 * as it ends every session
 * ([DOC operator/09-replication.md Making a running database a group]).
 */
import { useState } from "react";
import { useStore } from "../state/store";
import { runAct } from "./admin";
import { Field } from "./forms";
import { settingOf } from "./Stores";
import { useStanding, withheld } from "./standing";
import { type Read, RowsTable, useView } from "./views";

/** What each kind of node holds, as the cluster's chapter says. */
const KINDS: Readonly<Record<string, string>> = {
  LOG: "a log node, keeping every range's log with the other log nodes",
  PAGES: "a page node, keeping the pages of its ranges in a store",
  COMPUTE: "a compute node, keeping nothing of its own, writing one range and serving its clients",
};

/** `list`'s entries, by commas, of a setting's value; none of an empty one. */
function entries(list: string | null): readonly string[] {
  return (list ?? "")
    .split(",")
    .map((e) => e.trim())
    .filter((e) => e !== "");
}

/** The cluster this node is of, in words, of the settings `read`: none if it is in none. */
export function clusterSaid(read: Read): readonly string[] | null {
  const role = (settingOf(read, "CLUSTER.ROLE") ?? "NONE").trim().toUpperCase();
  const kind = KINDS[role];
  if (kind === undefined) {
    return null;
  }
  const said = [`This node is ${kind}.`];
  const logs = entries(settingOf(read, "CLUSTER.LOG_NODES"));
  if (logs.length > 0) {
    said.push(`Log nodes: ${logs.join(", ")}.`);
  }
  const pages = entries(settingOf(read, "CLUSTER.PAGE_NODES"));
  if (pages.length > 0) {
    said.push(`Page nodes: ${pages.join(", ")}.`);
  }
  const ranges = entries(settingOf(read, "CLUSTER.RANGES"));
  if (ranges.length > 0) {
    said.push(role === "COMPUTE" ? `It writes range ${ranges.join(", ")}.` : `It keeps ranges ${ranges.join(", ")}.`);
  }
  const address = settingOf(read, "CLUSTER.ADDRESS");
  if (address !== null && address.trim() !== "") {
    said.push(`Its clients reach it at ${address.trim()}.`);
  }
  return said;
}

/** The cluster of `connection`'s node, read again as `tick` changes. */
export function Cluster({ connection, tick }: { readonly connection: number; readonly tick: number }) {
  const said = clusterSaid(useView(connection, "settings", tick));
  return (
    <section aria-label="Cluster">
      <h4>Cluster</h4>
      {said === null ? (
        <p className="hint">This node is in no cluster: CLUSTER.ROLE is NONE.</p>
      ) : (
        <ul className="cluster-roles" aria-label="This node in its cluster">
          {said.map((s) => (
            <li key={s}>{s}</li>
          ))}
        </ul>
      )}
    </section>
  );
}

/** The latest owner recovery staged on `connection`'s member, read again as `tick` changes. */
export function OwnerRecovery({ connection, tick }: { readonly connection: number; readonly tick: number }) {
  const read = useView(connection, "ownerRecovery", tick);
  const none = typeof read === "object" && read !== null && (read.absent || read.rows.length === 0);
  return (
    <section aria-label="Owner recovery">
      <h4>Owner recovery</h4>
      {none ? (
        <p className="hint">No recovery of the owner&apos;s password is staged on this member.</p>
      ) : (
        <RowsTable read={read} label="Owner recovery" />
      )}
    </section>
  );
}

/** A database served alone made a group of replicas in place, on `connection`. */
export function MakeGroup({ connection }: { readonly connection: number }) {
  const store = useStore();
  const why = withheld(useStanding(connection), "replicationAdmin");
  const [members, setMembers] = useState("");
  const [told, setTold] = useState("");
  return (
    <fieldset>
      <legend>Make it a group of replicas</legend>
      <p className="hint">
        Name this node&apos;s member and one more, as 1=db1.example.com:7423,2=db2.example.com:7423. Every session ends
        as the database opens again as a group; connections reconnect once it serves.
      </p>
      <Field label="Members" value={members} onChange={setMembers} />
      <button
        type="button"
        disabled={why !== null || members.trim() === ""}
        title={why ?? undefined}
        onClick={() =>
          void runAct(store, connection, { kind: "replicationMembers", members: members.trim() }).then((o) => {
            setTold(o.kind === "failed" ? o.why : "");
          })
        }
      >
        Make Group
      </button>
      {why !== null && <span className="hint">{why}</span>}
      {told !== "" && <p role="status">{told}</p>}
    </fieldset>
  );
}
