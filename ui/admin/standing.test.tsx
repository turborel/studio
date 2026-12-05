import { cleanup, fireEvent, screen } from "@testing-library/react";
import type { Standing } from "../ipc/connections";
import type { MenuEntry, MenuItem } from "../shell/ContextMenu";
import { openMenu } from "../shell/ContextMenu";
import { SESSION } from "../test/backend";
import { catalogBackend, opened, settle, STAFF, within } from "../test/catalog";
import { accountMenu, securityMenu } from "./menus";
import { MonitorPanel } from "./MonitorPanel";
import { SecurityDialog } from "./SecurityDialog";
import { TIPS, folded, grantWithheld, revokeWithheld, withheld } from "./standing";

afterEach(cleanup);

/** Nothing of the standing: each test gives what it grants. */
const NONE: Standing = {
  owner: false,
  createRole: false,
  monitor: false,
  backup: false,
  userAdmin: false,
  operator: false,
  replicationAdmin: false,
  administers: [],
  role: null,
};
/** The database's owner, who creates roles and administers AUDITORS. */
const OWNER: Standing = { ...NONE, owner: true, createRole: true, administers: ["AUDITORS"] };
/** A user granted MONITOR. */
const WATCHER: Standing = { ...NONE, monitor: true };
/** A user of CREATE ROLE, who made and so administers CLERKS. */
const MAKER: Standing = { ...NONE, createRole: true, administers: ["CLERKS"] };

/** A store with connection 1 open, its session of `standing`, every view read answered, and what was asked. */
async function openedAs(standing: Standing | null, user = "ANN") {
  const session = { ...SESSION, signedInAs: user, user, owner: standing?.owner ?? true, standing };
  const asked = catalogBackend({
    open_saved_connection: () => ({ connection: 1, session, told: null }),
    admin_view: (args) => ({
      columns: ["ID", "USER_NAME", "PEER", "SECURE", "STATE"],
      rows: [["7", user, "local", "YES", "RUNNING"]],
      absent: args["view"] === "replicas",
    }),
  });
  const store = await opened();
  return { store, asked };
}

/** The views read of the backend. */
function viewsRead(asked: readonly { command: string; args: Record<string, unknown> }[]): unknown[] {
  return asked.filter((a) => a.command === "admin_view").map((a) => a.args["view"]);
}

/** The entry of `items` labelled `label`. */
function entry(items: readonly MenuItem[], label: string): MenuEntry {
  const found = items.find((i): i is MenuEntry => i !== "separator" && i.label === label);
  if (found === undefined) {
    throw new Error(`no item ${label}`);
  }
  return found;
}

describe("what the standing offers", () => {
  it("withholds nothing of a standing not read, the server deciding [DESIGN] D82", () => {
    expect(withheld(null, "owner")).toBeNull();
    expect(withheld(undefined, "administer", "X")).toBeNull();
    expect(withheld(NONE, "backup")).toBe(TIPS.backup);
    expect(withheld({ ...NONE, backup: true }, "backup")).toBeNull();
    expect(withheld(WATCHER, "monitor")).toBeNull();
    expect(withheld(OWNER, "monitor")).toBeNull();
    expect(folded('"clerks"')).toBe("clerks");
    expect(folded(" clerks ")).toBe("CLERKS");
  });

  it("gives the owner every tab, act and setting [DESIGN] D82 [STUDIO The monitor]", async () => {
    const { store, asked } = await openedAs(OWNER);
    within(store, <MonitorPanel />);
    await settle();
    expect(screen.getAllByRole("tab").every((t) => t.getAttribute("aria-disabled") === null)).toBe(true);
    expect(screen.getByRole("button", { name: "End Connection" })).toBeTruthy();
    expect(viewsRead(asked)).toContain("connectionAttributes");
    fireEvent.click(screen.getByRole("tab", { name: "Server" }));
    await settle();
    expect(viewsRead(asked)).toContain("server");
    expect(securityMenu(store, 1).every((i) => i === "separator" || i.why === undefined)).toBe(true);
    expect(entry(accountMenu(store, 1, { kind: "role", name: "AUDITORS" }), "Drop Role").why).toBeUndefined();
  });

  it("gives a MONITOR holder every session but not the owner's views nor acts, read of nothing withheld [DESIGN] D82 [DOC operator/11-monitoring.md Who sees what]", async () => {
    const { store, asked } = await openedAs(WATCHER, "BOB");
    within(store, <MonitorPanel />);
    await settle();
    expect(screen.queryByText(/You see your own sessions/u)).toBeNull();
    expect(screen.getByText("Cancel Statement and End Connection: needs the role USER_ADMIN.")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "End Connection" })).toBeNull();
    const server = screen.getByRole("tab", { name: "Server" });
    expect(server.getAttribute("aria-disabled")).toBe("true");
    expect(server.getAttribute("title")).toBe("The database's owner alone");
    expect(document.getElementById(server.getAttribute("aria-describedby") ?? "")?.textContent).toBe(
      "The database's owner alone",
    );
    fireEvent.click(server);
    await settle();
    expect(screen.getByText(/so Studio does not read them/u)).toBeTruthy();
    fireEvent.click(screen.getByRole("tab", { name: "Backups" }));
    await settle();
    expect(screen.getByText(/^Needs the role BACKUP, which newer servers have: /u)).toBeTruthy();
    fireEvent.click(screen.getByRole("tab", { name: "Statements" }));
    await settle();
    expect(screen.queryByText(/every one, needs the role MONITOR/u)).toBeNull();
    expect(viewsRead(asked)).not.toContain("server");
    expect(viewsRead(asked)).not.toContain("backups");
    expect(viewsRead(asked)).not.toContain("connectionAttributes");
    expect(entry(securityMenu(store, 1), "New User…").why).toBe(TIPS.userAdmin);
  });

  it("gives a CREATE ROLE holder New Role and the roles it administers alone [DESIGN] D82 [STUDIO Users, roles and privileges]", async () => {
    const { store } = await openedAs(MAKER, "CAROL");
    const menu = securityMenu(store, 1);
    expect(entry(menu, "New Role…").why).toBeUndefined();
    expect(entry(menu, "New User…").why).toBe(TIPS.userAdmin);
    const user = accountMenu(store, 1, { kind: "user", name: "BOB" });
    expect(entry(user, "Drop User").why).toBe(TIPS.userAdmin);
    expect(entry(user, "Change Password…").why).toBe(TIPS.userAdmin);
    expect(entry(user, "Protect from USER_ADMIN").why).toBe("The database's owner alone");
    expect(entry(user, "Grant a Role…").why).toBeUndefined();
    expect(entry(accountMenu(store, 1, { kind: "role", name: "CLERKS" }), "Grant or Revoke…").why).toBeUndefined();
    expect(entry(accountMenu(store, 1, { kind: "role", name: "AUDITORS" }), "Drop Role").why).toBe(
      "Needs the role WITH ADMIN OPTION",
    );
    within(store, <SecurityDialog connection={1} form={{ kind: "grantRole", role: "auditors", grantee: "BOB" }} />);
    const grant = screen.getByRole("button", { name: "Grant" });
    expect(grant.getAttribute("aria-disabled")).toBe("true");
    expect(grant).toHaveProperty("disabled", false);
    expect(screen.getAllByText("Needs the role WITH ADMIN OPTION").length).toBe(2);
    fireEvent.change(screen.getByRole("textbox", { name: "Role" }), { target: { value: "clerks" } });
    expect(screen.getByRole("button", { name: "Grant" }).getAttribute("aria-disabled")).toBeNull();
  });

  it("tells a plain user what each view narrows, and withholds the acts it may not do [DESIGN] D82", async () => {
    const { store, asked } = await openedAs(NONE, "DAN");
    within(store, <MonitorPanel />);
    await settle();
    expect(screen.getByText("You see your own sessions: every session's, needs the role MONITOR.")).toBeTruthy();
    fireEvent.click(screen.getByRole("tab", { name: "Tables and Indexes" }));
    await settle();
    expect(screen.getByText(/You see the tables you hold a privilege on, and their indexes: every one/u)).toBeTruthy();
    fireEvent.click(screen.getByRole("tab", { name: "Settings" }));
    await settle();
    expect(viewsRead(asked)).toContain("settings");
    expect(entry(securityMenu(store, 1), "New Role…").why).toBe("Needs CREATE ROLE");
    expect(entry(accountMenu(store, 1, { kind: "user", name: "BOB" }), "Grant a Role…").why).toBe(
      "Needs a role WITH ADMIN OPTION",
    );
  });

  it("keeps a withheld item focusable by the keys, its reason named, choosing it doing nothing [RULE] R-UI-1 [RULE] R-UI-3 [DESIGN] D82", async () => {
    const { store } = await openedAs(NONE, "DAN");
    within(store, <></>);
    let ran = 0;
    openMenu(store, { x: 0, y: 0 }, [
      { label: "Refresh", run: () => (ran += 1) },
      { label: "New User…", why: TIPS.owner, run: () => (ran += 10) },
    ]);
    await settle();
    fireEvent.keyDown(screen.getByRole("menu"), { key: "ArrowDown" });
    const item = screen.getByRole("menuitem", { name: "New User…" });
    expect(document.activeElement).toBe(item);
    expect(item.getAttribute("aria-disabled")).toBe("true");
    expect(document.getElementById(item.getAttribute("aria-describedby") ?? "")?.textContent).toBe(TIPS.owner);
    fireEvent.keyDown(screen.getByRole("menu"), { key: "Enter" });
    expect(ran).toBe(0);
  });

  it("grants a table privilege held grantable, and revokes only what the user granted [DESIGN] D82 [DOC sql/statements/grant.md SYNOPSIS]", async () => {
    const held = [
      { grantor: "ANN", grantee: "DAN", privilege: "SELECT", grantable: true, column: null },
      { grantor: "ANN", grantee: "DAN", privilege: "INSERT", grantable: false, column: null },
      { grantor: "DAN", grantee: "ERIN", privilege: "SELECT", grantable: false, column: null },
      { grantor: "ANN", grantee: "DAN", privilege: "UPDATE", grantable: true, column: "NAME" },
    ];
    expect(grantWithheld(held, "DAN", ["SELECT"])).toBeNull();
    expect(grantWithheld(held, "DAN", ["SELECT", "INSERT", "UPDATE"])).toBe("Needs INSERT, UPDATE WITH GRANT OPTION");
    expect(grantWithheld(null, "DAN", ["DELETE"])).toBeNull();
    expect(revokeWithheld(held, "DAN", ["SELECT"], "erin")).toBeNull();
    expect(revokeWithheld(held, "DAN", ["SELECT"], "BOB")).toBe("You revoke only what you granted");
    const session = { ...SESSION, signedInAs: "DAN", user: "DAN", owner: false, standing: NONE };
    catalogBackend({
      open_saved_connection: () => ({ connection: 1, session, told: null }),
      catalog_table: () => ({ ...STAFF, privileges: held }),
    });
    const store = await opened();
    within(
      store,
      <SecurityDialog connection={1} form={{ kind: "privileges", table: "ANN.STAFF", schema: "ANN", name: "STAFF" }} />,
    );
    await settle();
    fireEvent.click(screen.getByRole("checkbox", { name: "DELETE" }));
    fireEvent.change(screen.getByRole("textbox", { name: "To or from (a user, a role, or PUBLIC)" }), {
      target: { value: "ERIN" },
    });
    expect(screen.getByRole("button", { name: "Grant" }).getAttribute("aria-disabled")).toBe("true");
    expect(screen.getByText("Needs DELETE WITH GRANT OPTION")).toBeTruthy();
    expect(screen.getByText("You revoke only what you granted")).toBeTruthy();
    fireEvent.click(screen.getByRole("checkbox", { name: "DELETE" }));
    expect(screen.getByRole("button", { name: "Grant" }).getAttribute("aria-disabled")).toBeNull();
    expect(screen.getByRole("button", { name: "Revoke" }).getAttribute("aria-disabled")).toBeNull();
  });

  it("tells a session of no MONITOR it records its own sessions alone, and not the owner [DESIGN] D82 [DESIGN] D76", async () => {
    const { store } = await openedAs(NONE, "DAN");
    within(store, <MonitorPanel />);
    fireEvent.click(screen.getByRole("tab", { name: "Activity" }));
    expect(screen.getByText(/You see your own sessions alone/u).textContent).toContain("needs the role MONITOR");
    cleanup();
    const owner = await openedAs(OWNER);
    within(owner.store, <MonitorPanel />);
    fireEvent.click(screen.getByRole("tab", { name: "Activity" }));
    expect(screen.queryByText(/You see your own sessions alone/u)).toBeNull();
  });

  it("marks the cluster view withheld but of the owner and the roles that see it, and reads no REPLICAS of a session of none [DESIGN] D82 [DESIGN] D79 [DESIGN] D87", async () => {
    expect(withheld(WATCHER, "replicas")).toBeNull();
    expect(withheld({ ...NONE, operator: true }, "replicas")).toBeNull();
    expect(withheld({ ...NONE, replicationAdmin: true }, "replicas")).toBeNull();
    expect(withheld({ ...NONE, userAdmin: true }, "userAdmin")).toBeNull();
    expect(withheld({ ...NONE, operator: true }, "operator")).toBeNull();
    const { store, asked } = await openedAs(MAKER, "CAROL");
    within(store, <MonitorPanel />);
    const replication = screen.getByRole("tab", { name: "Replication" });
    expect(replication.getAttribute("aria-disabled")).toBe("true");
    fireEvent.click(replication);
    await settle();
    expect(screen.getByText(/so Studio does not read them/u)).toBeTruthy();
    expect(asked.some((a) => a.command === "admin_view" && String(a.args["view"]).startsWith("replicas"))).toBe(false);
  });
});
