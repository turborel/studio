import { cleanup, fireEvent, screen } from "@testing-library/react";
import type { ViewRows } from "../ipc/admin";
import { catalogBackend, opened, refused, settle, within } from "../test/catalog";
import { changes, groupOf, heard, type Member, summary } from "./replicaGroup";
import { MAX_CHANGES } from "./Replication";
import { MonitorPanel } from "./MonitorPanel";
import { clusterSaid } from "./Cluster";

afterEach(() => {
  cleanup();
});

/** REPLICAS's columns at the pinned server. */
const COLUMNS = ["MEMBER", "ADDRESS", "IS_SELF", "ROLE", "EPOCH", "VIEW_NUMBER", "IS_CONNECTED", "LAST_HEARD_MS"];

/** A group of three, member 1 the primary and this node, as the replication chapter shows it. */
const THREE: ViewRows = {
  columns: COLUMNS,
  rows: [
    ["1", "db1.example.com:7423", "YES", "PRIMARY", "0", "0", "YES", null],
    ["2", "db2.example.com:7423", "NO", "BACKUP", "0", "0", "YES", "18"],
    ["3", "db3.example.com:7423", "NO", "BACKUP", "0", "0", "YES", "22"],
  ],
  absent: false,
};

/** The same group a view later: member 3 the primary, member 1 a backup, member 2's link down. */
const MOVED: ViewRows = {
  columns: COLUMNS,
  rows: [
    ["1", "db1.example.com:7423", "YES", "BACKUP", "0", "1", "YES", null],
    ["2", "db2.example.com:7423", "NO", "BACKUP", "0", "1", "NO", "4200"],
    ["3", "db3.example.com:7423", "NO", "PRIMARY", "0", "1", "YES", "9"],
  ],
  absent: false,
};

/** What a view the server has not gives. */
const ABSENT: ViewRows = { columns: [], rows: [], absent: true };

/** Shows the monitor's Replication tab over a backend that gives `answer` of each view asked and how often it was. */
/** SETTINGS of `settings`, each a name and its value. */
function SETTINGS(settings: readonly (readonly [string, string])[]): ViewRows {
  return { columns: ["SETTING_NAME", "SETTING_VALUE"], rows: settings.map(([n, v]) => [n, v]), absent: false };
}

async function replication(answer: (view: string, read: number) => unknown): Promise<string[]> {
  const asked: string[] = [];
  catalogBackend({
    admin_view: (args) => {
      const view = String(args["view"]);
      asked.push(view);
      return answer(view, asked.filter((v) => v === view).length);
    },
  });
  const store = await opened();
  within(store, <MonitorPanel />);
  fireEvent.click(screen.getByRole("tab", { name: "Replication" }));
  await settle();
  return asked;
}

/** Reads the monitor's views again. */
async function refresh(): Promise<void> {
  fireEvent.click(screen.getByRole("button", { name: "Refresh" }));
  await settle();
}

describe("the replica group as nodes", () => {
  it("shows each member as a node, its role, link and when last heard, and the table as asked [DESIGN] D79", async () => {
    await replication((view) => (view === "replicas" ? THREE : ABSENT));
    expect(screen.getByText("3 members, member 1 the primary, every link up.")).toBeTruthy();
    const one = screen.getByRole("listitem", { name: "Member 1 (this node)" }).textContent;
    expect(one).toContain("db1.example.com:7423");
    expect(one).toContain("PRIMARY");
    expect(one).toContain("epoch 0, view 0");
    const two = screen.getByRole("listitem", { name: "Member 2" }).textContent;
    expect(two).toContain("BACKUP");
    expect(two).toContain("Linkup");
    expect(two).toContain("18 ms ago");
    expect(screen.getByRole("status").textContent).toBe("Changes are told once read twice.");
    fireEvent.click(screen.getByRole("button", { name: "Table" }));
    expect(screen.getByRole("button", { name: "Table" }).getAttribute("aria-pressed")).toBe("true");
    expect(screen.getByRole("table", { name: "Replica group" }).textContent).toContain("db3.example.com:7423");
    fireEvent.click(screen.getByRole("button", { name: "Nodes" }));
    expect(screen.getByRole("list", { name: "Members" })).toBeTruthy();
  });

  it("tells a role changed and a link gone down between reads in words [DESIGN] D79", async () => {
    await replication((view, read) => (view === "replicas" ? (read <= 2 ? THREE : MOVED) : ABSENT));
    await refresh();
    expect(screen.getByRole("status").textContent).toBe("No change since the last read.");
    await refresh();
    expect(screen.getByRole("status").textContent).toBe(
      "Since the last read: view 1 began; member 1 became BACKUP; member 2's link went down; member 3 became PRIMARY.",
    );
    expect(screen.getByText("3 members, member 3 the primary, the link to member 2 down.")).toBeTruthy();
    const two = screen.getByRole("listitem", { name: "Member 2" });
    expect(two.getAttribute("data-link")).toBe("down");
    expect(two.textContent).toContain("4 s ago");
    const kept = screen.getByRole("list", { name: "Changes kept" }).textContent;
    expect(kept).toContain("member 3 became PRIMARY");
    expect(kept).toContain("view 1 began");
  });

  it("reads each member's lag with REPLICAS [DESIGN] D79", async () => {
    const newer: ViewRows = {
      columns: [...COLUMNS, "LAG_LSN", "LAG_MS"],
      rows: [
        ["1", "db1.example.com:7423", "YES", "PRIMARY", "0", "0", "YES", null, "0", "0"],
        ["2", "db2.example.com:7423", "NO", "BACKUP", "0", "0", "YES", "18", "12", "30"],
        ["3", "db3.example.com:7423", "NO", "BACKUP", "0", "0", "YES", "22", null, null],
        ["4", null, "NO", null, null, null, null, null, "5", null],
      ],
      absent: false,
    };
    const asked = await replication((view) => (view === "replicas" ? newer : ABSENT));
    expect(screen.getByRole("listitem", { name: "Member 2" }).textContent).toContain("12 log positions, 30 ms");
    expect(screen.getByRole("listitem", { name: "Member 3" }).textContent).toContain("not told on this node");
    const four = screen.getByRole("listitem", { name: "Member 4" }).textContent;
    expect(four).toContain("Addressnone");
    expect(four).toContain("Rolenot told");
    expect(four).toContain("epoch none, view none");
    expect(four).toContain("Linknot told");
    expect(four).toContain("5 log positions");
    expect(screen.queryByText(/how far each member lags/u)).toBeNull();
    expect(asked.filter((v) => v.startsWith("replicas"))).toEqual(["replicas"]);
  });

  it("tells a database in no replica group, offers to make it one, and says its node is in no cluster [DESIGN] D79 [DESIGN] D88", async () => {
    const asked = await replication((view) => (view === "settings" ? SETTINGS([["CLUSTER.ROLE", "NONE"]]) : ABSENT));
    expect(screen.getByText("This database is in no replica group.")).toBeTruthy();
    expect(screen.getByRole("group", { name: "Make it a group of replicas" })).toBeTruthy();
    expect(screen.getByRole("region", { name: "Cluster" }).textContent).toContain("This node is in no cluster");
    expect(asked).toContain("settings");
    cleanup();
    await replication(() => refused({ sqlcode: -1, sqlstate: "42000", message: "unreadable" }));
    expect(screen.getAllByText("unreadable").length).toBeGreaterThan(0);
    expect(screen.getByRole("region", { name: "Cluster" })).toBeTruthy();
  });

  it("says the node's place in its cluster, its log and page nodes, its ranges and its default, its ranges and nodes as it knows them, and an owner recovery staged [DESIGN] D88 [DOC operator/14-cluster.md Three kinds of node] [DOC operator/14-cluster.md Several ranges on one node] [DOC operator/14-cluster.md What a node shows]", async () => {
    const cluster = SETTINGS([
      ["CLUSTER.ROLE", "COMPUTE"],
      ["CLUSTER.LOG_NODES", "1=log1:7430, 2=log2:7430,3=log3:7430"],
      ["CLUSTER.PAGE_NODES", "pages1:7440"],
      ["CLUSTER.RANGES", "3"],
      ["CLUSTER.ADDRESS", "c3.example:7422"],
    ]);
    const recovery: ViewRows = {
      columns: ["STATE", "STAGED_AT", "ENDED_AT", "RECOVERED_LSN"],
      rows: [["RECOVERED", "2026-12-01 10:00:00", "2026-12-01 10:00:05", "4096"]],
      absent: false,
    };
    const ranges: ViewRows = {
      columns: ["RANGE_ID", "STATE", "WRITER_ADDRESS"],
      rows: [["3", "SERVING", "c3.example:7422"]],
      absent: false,
    };
    const nodes: ViewRows = {
      columns: ["NODE_KIND", "NODE_NUMBER", "ADDRESS", "IS_SELF"],
      rows: [["LOG", "1", "log1:7430", "NO"]],
      absent: false,
    };
    const views: Record<string, ViewRows> = {
      settings: cluster,
      ownerRecovery: recovery,
      clusterRanges: ranges,
      clusterNodes: nodes,
    };
    await replication((view) => views[view] ?? THREE);
    const said = screen.getByRole("list", { name: "This node in its cluster" }).textContent;
    expect(said).toContain("a compute node, keeping nothing of its own, writing its ranges");
    expect(said).toContain("Log nodes: 1=log1:7430, 2=log2:7430, 3=log3:7430.");
    expect(said).toContain("Page nodes: pages1:7440.");
    expect(said).toContain("It writes range 3, each the database RANGE_ and its number.");
    expect(said).toContain("A session naming no range enters range 3, its only one.");
    expect(said).toContain("Its clients reach it at c3.example:7422.");
    expect(screen.getByRole("table", { name: "Owner recovery" }).textContent).toContain("RECOVERED");
    expect(screen.getByRole("table", { name: "Ranges" }).textContent).toContain("SERVING");
    expect(screen.getByRole("table", { name: "Nodes" }).textContent).toContain("log1:7430");
    const compute = (more: [string, string][]) =>
      clusterSaid(SETTINGS([["CLUSTER.ROLE", "COMPUTE"], ["CLUSTER.RANGES", "1,2"], ...more]));
    expect(compute([])).toContain("It has no default range: a session naming no range is refused with SQLSTATE 08T05.");
    expect(compute([["CLUSTER.DEFAULT_RANGE", "2"]])).toContain("A session naming no range enters range 2.");
    expect(
      clusterSaid(
        SETTINGS([
          ["CLUSTER.ROLE", "pages"],
          ["CLUSTER.RANGES", "1,2"],
        ]),
      ),
    ).toEqual(["This node is a page node, keeping the pages of its ranges in a store.", "It keeps ranges 1, 2."]);
  });

  it("tells members joined and left, an epoch begun, and keeps the latest changes [DESIGN] D79", () => {
    const [one, two, three] = groupOf(THREE).members as [Member, Member, Member];
    const four: Member = { ...three, member: "4", address: "db4.example.com:7423" };
    expect(changes([one, two, three], [{ ...one, epoch: "1" }, two, four])).toEqual([
      "epoch 1 began",
      "member 4 joined the group",
      "member 3 left the group",
    ]);
    expect(changes([two], [{ ...two, connected: false }, three])).toEqual([
      "member 2's link went down",
      "member 3 joined the group",
    ]);
    expect(changes([{ ...two, connected: false }], [{ ...two, connected: true, role: null }])).toEqual([
      "member 2's link came up",
    ]);
    expect(changes(null, [one])).toEqual([]);
    expect(MAX_CHANGES).toBe(50);
  });

  it("says each member's state in words, whatever the server leaves untold [DESIGN] D79", () => {
    const [one, two] = groupOf(THREE).members as [Member, Member];
    expect(heard(one)).toBe("this node");
    expect(heard({ ...two, heardMs: null })).toBe("not heard");
    expect(heard({ ...two, heardMs: "999" })).toBe("999 ms ago");
    expect(summary([{ ...one, role: "UNKNOWN" }])).toBe("1 member, no primary known to this node, every link up.");
    expect(summary([one, { ...two, connected: false }, { ...two, member: "3", connected: false }])).toBe(
      "3 members, member 1 the primary, the link to members 2, 3 down.",
    );
    const bare = groupOf({ columns: ["MEMBER", "IS_CONNECTED"], rows: [["5", "MAYBE"]], absent: false });
    expect(bare).toEqual({
      members: [
        {
          member: "5",
          address: null,
          self: false,
          role: null,
          epoch: null,
          view: null,
          connected: null,
          heardMs: null,
          lagLsn: null,
          lagMs: null,
        },
      ],
      lag: false,
    });
    expect(groupOf({ columns: [], rows: [[]], absent: false }).members[0]?.member).toBe("");
  });
});
