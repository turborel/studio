import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import type { User } from "../ipc/catalog";
import type { Ran, Standing } from "../ipc/connections";
import { EMPTY_CATALOG } from "../explorer/catalogState";
import type { MenuEntry, MenuItem } from "../shell/ContextMenu";
import { SESSION } from "../test/backend";
import { catalogBackend, opened, refused, settle, within } from "../test/catalog";
import type { Store } from "../state/store";
import { MakeGroup } from "./Cluster";
import { accountMenu } from "./menus";
import { SecurityDialog } from "./SecurityDialog";
import { settingOf, Stores, targetsSaid } from "./Stores";
import { TIPS } from "./standing";
import { StatementLogView } from "./StatementLogView";
import { UserDetails, userSaid } from "./UserDetails";

/** What a statement run gave. */
const RAN: { kind: "ran"; answer: Ran } = {
  kind: "ran",
  answer: {
    outcome: { kind: "done", sqlcode: 0, sqlstate: "00000", rowsAffected: 0, generated: [] },
    warnings: [],
    serverTime: null,
    session: SESSION,
  },
};

/** No standing at all. */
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

/** ERIN, protected, pinned, logged, its certificates before a time refused. */
const ERIN: User = {
  name: "ERIN",
  owner: false,
  createRole: false,
  signIn: "CERTIFICATE",
  certificateCutoff: "2026-12-01 00:00:00+00:00",
  protected: true,
  statementLog: true,
  pinned: true,
};

/** A connection opened as `standing`, ERIN and DAVE among the users it sees, and the acts it runs. */
async function as(standing: Standing) {
  const asked = catalogBackend({
    open_saved_connection: () => ({
      connection: 1,
      session: { ...SESSION, owner: standing.owner, standing },
      told: null,
    }),
    admin_act: () => RAN,
  });
  const store = await opened();
  const dave: User = {
    ...ERIN,
    name: "DAVE",
    protected: false,
    pinned: false,
    statementLog: false,
    certificateCutoff: null,
  };
  act(() => {
    store.update((now) => ({
      ...now,
      catalogs: {
        ...now.catalogs,
        1: {
          ...(now.catalogs[1] ?? EMPTY_CATALOG),
          security: { users: [ERIN, dave], roles: [], enabled: [], administrable: [], future: [] },
        },
      },
    }));
  });
  return { store, asked };
}

/** The entry of `items` labelled `label`. */
function entry(items: readonly MenuItem[], label: string): MenuEntry {
  const found = items.find((i) => i !== "separator" && i.label === label);
  if (found === undefined || found === "separator") {
    throw new Error(`no ${label}`);
  }
  return found;
}

/** The acts `asked` ran. */
function acts(asked: readonly { command: string; args: Record<string, unknown> }[]): unknown[] {
  return asked.filter((a) => a.command === "admin_act").map((a) => a.args["act"]);
}

/** Opens `form`'s dialog on connection 1 of `store`. */
function dialog(store: Store, form: Parameters<typeof SecurityDialog>[0]["form"]) {
  within(store, <SecurityDialog connection={1} form={form} />);
}

describe("a user's standing", () => {
  it("offers the owner protection, logging and certificates, a pinned user's sign-in and protection withheld [DESIGN] D87 [DOC operator/05-users.md Pinned users]", async () => {
    const { store, asked } = await as({ ...NONE, owner: true });
    const erin = accountMenu(store, 1, { kind: "user", name: "ERIN" });
    expect(entry(erin, "Protect No More").why).toBe("Pinned by the node's USERS.PINNED");
    expect(entry(erin, "Change Password…").why).toBe("Pinned by the node's USERS.PINNED");
    expect(entry(erin, "Drop User").why).toBe("Pinned by the node's USERS.PINNED");
    expect(entry(erin, "Refuse No Certificates").why).toBe("Pinned by the node's USERS.PINNED");
    entry(erin, "Stop Logging Statements").run?.();
    await settle();
    const dave = accountMenu(store, 1, { kind: "user", name: "DAVE" });
    expect(() => entry(dave, "Refuse No Certificates")).toThrow();
    entry(dave, "Protect from USER_ADMIN").run?.();
    entry(dave, "Refuse Certificates Issued Before Now").run?.();
    entry(dave, "Log Statements").run?.();
    await settle();
    expect(acts(asked)).toEqual([
      { kind: "statementLog", name: "ERIN", on: false },
      { kind: "protectUser", name: "DAVE", protected: true },
      { kind: "certificateCutoff", name: "DAVE", refuse: true },
      { kind: "statementLog", name: "DAVE", on: true },
    ]);
  });

  it("shows the server's refusal of a menu's act, as of a user statement inside a transaction [DESIGN] D57 [RULE] R-ERR-2", async () => {
    const asked = catalogBackend({
      admin_act: () =>
        refused({
          sqlcode: -917,
          sqlstate: "25000",
          message: "a user statement runs outside a transaction: commit or roll back first",
          rule: null,
          position: null,
          active: true,
          diagnostics: null,
        }),
    });
    const store = await opened();
    act(() => {
      store.update((now) => ({
        ...now,
        catalogs: {
          ...now.catalogs,
          1: {
            ...(now.catalogs[1] ?? EMPTY_CATALOG),
            security: { users: [ERIN], roles: [], enabled: [], administrable: [], future: [] },
          },
        },
      }));
    });
    entry(accountMenu(store, 1, { kind: "user", name: "ERIN" }), "Stop Logging Statements").run?.();
    await settle();
    expect(asked.some((a) => a.command === "admin_act")).toBe(true);
    expect(store.current().error).toMatchObject({ sqlstate: "25000", sqlcode: -917 });
    expect(store.current().error?.message).toMatch(/commit or roll back first/u);
  });

  it("gives a holder of USER_ADMIN the users it manages, but not protection, the owner's alone [DESIGN] D87 [DOC operator/05-users.md Managing users without the owner]", async () => {
    const { store } = await as({ ...NONE, userAdmin: true });
    const dave = accountMenu(store, 1, { kind: "user", name: "DAVE" });
    expect(entry(dave, "Change Password…").why).toBeUndefined();
    expect(entry(dave, "Drop User").why).toBeUndefined();
    expect(entry(dave, "Log Statements").why).toBeUndefined();
    expect(entry(dave, "Protect from USER_ADMIN").why).toBe("The database's owner alone");
    const plain = await as(NONE);
    expect(entry(accountMenu(plain.store, 1, { kind: "user", name: "DAVE" }), "Show Statement Log…").why).toBe(
      TIPS.userAdmin,
    );
  });

  it("says how a user signs in, its protection, its pin and its log [DESIGN] D87 [STUDIO Users, roles and privileges]", () => {
    expect(userSaid(ERIN)).toEqual([
      ["Signs in by", "CERTIFICATE"],
      ["Certificates refused", "those issued before 2026-12-01 00:00:00+00:00"],
      ["Protected from USER_ADMIN", "yes"],
      ["Pinned by the node", "yes: its sign-in and protection are kept"],
      ["Statement log", "on"],
    ]);
    render(
      <UserDetails
        user={{ ...ERIN, signIn: null, certificateCutoff: null, protected: false, pinned: false, statementLog: false }}
      />,
    );
    const said = screen.getByLabelText("About ERIN").textContent;
    expect(said).toContain("not told");
    expect(said).toContain("Certificates refusednone");
    expect(said).toContain("Statement logoff");
  });
});

describe("a user's statement log", () => {
  it("shows each entry as text, the latest first, and says when there is none or no view [DESIGN] D87 [DOC operator/05-users.md A user's log of statements]", async () => {
    const rows = {
      columns: ["ENTRY", "PART", "BEGAN", "ENDED", "RETURNED_SQLSTATE", "ROW_COUNT", "STATEMENT"],
      rows: [["7", "1", "t1", "t2", "22012", "0", "VALUES (1 / 0)"]],
      absent: false,
    };
    const asked = catalogBackend({ admin_statement_log: () => rows });
    render(<StatementLogView connection={1} user="CAROL" />);
    await settle();
    expect(screen.getByRole("table", { name: "Statements of CAROL" }).textContent).toContain("VALUES (1 / 0)");
    expect(asked.find((a) => a.command === "admin_statement_log")?.args).toEqual({ connection: 1, user: "CAROL" });
    cleanup();
    catalogBackend({ admin_statement_log: () => ({ ...rows, rows: [] }) });
    render(<StatementLogView connection={1} user="CAROL" />);
    await settle();
    expect(screen.getByText(/No statement of CAROL is logged/u)).toBeTruthy();
    cleanup();
    catalogBackend({ admin_statement_log: () => ({ ...rows, absent: true }) });
    render(<StatementLogView connection={1} user="CAROL" />);
    await settle();
    expect(screen.getByText(/No statement of CAROL is logged/u)).toBeTruthy();
  });
});

describe("privileges on all or future objects", () => {
  it("grants on a schema's future tables, and offers a sequence's USAGE alone [DESIGN] D87 [DOC sql/statements/grant.md Privileges on a schema's future objects]", async () => {
    const { store, asked } = await as({ ...NONE, owner: true });
    dialog(store, { kind: "onObjects", schema: "ANN" });
    fireEvent.click(screen.getByLabelText("SELECT"));
    fireEvent.change(screen.getByRole("textbox", { name: "Grantee (a user, a role or PUBLIC)" }), {
      target: { value: "BOB" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Grant" }));
    await settle();
    expect(acts(asked).at(-1)).toEqual({
      kind: "grantOnObjects",
      privileges: ["select"],
      future: true,
      objects: "tables",
      scope: { of: "schema", name: "ANN" },
      grantee: "BOB",
      option: false,
    });
    cleanup();
    dialog(store, { kind: "onObjects", schema: "" });
    fireEvent.change(screen.getByLabelText("Of the kind"), { target: { value: "sequences" } });
    fireEvent.change(screen.getByLabelText("In"), { target: { value: "allSchemas" } });
    expect(screen.queryByLabelText("SELECT")).toBeNull();
    fireEvent.click(screen.getByLabelText("USAGE"));
    fireEvent.change(screen.getByRole("textbox", { name: "Grantee (a user, a role or PUBLIC)" }), {
      target: { value: "PUBLIC" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Revoke" }));
    await settle();
    expect(acts(asked).at(-1)).toMatchObject({
      kind: "revokeOnObjects",
      privileges: ["usage"],
      scope: { of: "allSchemas" },
    });
    expect(screen.getByText("No privilege on future objects is granted to or by you.")).toBeTruthy();
  });
});

describe("stores, copies and groups", () => {
  it("says where backups may go, lists the copies, makes one and drops one [DESIGN] D88 [DOC operator/12-stores.md Copies] [DOC operator/10-backups.md Where backups may go]", async () => {
    expect(targetsSaid(null)).toBe("Backups may go to any target: the node sets no BACKUP.TARGETS.");
    expect(targetsSaid(" /srv/backups; s3:bucket/nightly ;")).toContain("/srv/backups; s3:bucket/nightly");
    expect(settingOf(null, "X")).toBeNull();
    const views: Record<string, unknown> = {
      settings: {
        columns: ["SETTING_NAME", "SETTING_VALUE"],
        rows: [["BACKUP.TARGETS", "/srv/backups"]],
        absent: false,
      },
      databaseCopies: {
        columns: ["PARENT_LOCATION", "COPY_LOCATION"],
        rows: [[null, "copies/before_sale"]],
        absent: false,
      },
    };
    const asked = catalogBackend({
      open_saved_connection: () => ({
        connection: 1,
        session: { ...SESSION, standing: { ...NONE, operator: true } },
        told: null,
      }),
      admin_view: (args) => views[String(args["view"])],
      admin_act: () => RAN,
    });
    const store = await opened();
    within(store, <Stores connection={1} tick={0} />);
    await settle();
    expect(screen.getByText(/these targets alone, and below them/u).textContent).toContain("/srv/backups");
    fireEvent.click(screen.getByRole("button", { name: "Drop Copy copies/before_sale" }));
    fireEvent.change(screen.getByRole("textbox", { name: "Location" }), { target: { value: "copies/now" } });
    fireEvent.change(screen.getByLabelText("As of"), { target: { value: "restorePoint" } });
    fireEvent.change(screen.getByRole("textbox", { name: "Restore point" }), { target: { value: "BEFORE_SALE" } });
    fireEvent.click(screen.getByRole("button", { name: "Make Copy" }));
    await settle();
    expect(acts(asked)).toEqual([
      { kind: "dropCopy", location: "copies/before_sale" },
      { kind: "createCopy", location: "copies/now", point: { at: "restorePoint", name: "BEFORE_SALE" } },
    ]);
    expect(screen.getByText("The copy at copies/now is made.")).toBeTruthy();
  });

  it("makes a database served alone a group in place, the owner's or a REPLICATION_ADMIN's [DESIGN] D88 [DOC operator/09-replication.md Making a running database a group]", async () => {
    const { store, asked } = await as({ ...NONE, replicationAdmin: true });
    within(store, <MakeGroup connection={1} />);
    const make = screen.getByRole("button", { name: "Make Group" });
    expect(make).toHaveProperty("disabled", true);
    fireEvent.change(screen.getByRole("textbox", { name: "Members" }), {
      target: { value: " 1=db1:7423,2=db2:7423 " },
    });
    fireEvent.click(screen.getByRole("button", { name: "Make Group" }));
    await settle();
    expect(acts(asked)).toEqual([{ kind: "replicationMembers", members: "1=db1:7423,2=db2:7423" }]);
    cleanup();
    for (const standing of [NONE, { ...NONE, monitor: true }, { ...NONE, operator: true }]) {
      cleanup();
      const other = await as(standing);
      within(other.store, <MakeGroup connection={1} />);
      expect(screen.getByText(TIPS.replicationAdmin)).toBeTruthy();
    }
  });
});

describe("more of the rights' and stores' cases", () => {
  it("grants on the views of a user's schemas, lists each future grant by its scope, and keeps the acts off until whole [DESIGN] D87 [DOC sql/statements/grant.md Privileges on a schema's future objects]", async () => {
    const { store, asked } = await as({ ...NONE, owner: true });
    const future = (scope: string, schema: string | null, owner: string | null) => ({
      grantor: "ANN",
      grantee: "BOB",
      schema,
      scope,
      owner,
      objectType: "TABLE",
      privilege: "SELECT",
      grantable: scope === "SCHEMA",
    });
    act(() => {
      store.update((now) => {
        const catalog = now.catalogs[1] ?? EMPTY_CATALOG;
        const security = catalog.security ?? { users: [], roles: [], enabled: [], administrable: [], future: [] };
        return {
          ...now,
          catalogs: {
            ...now.catalogs,
            1: {
              ...catalog,
              security: {
                ...security,
                future: [
                  future("SCHEMA", "ANN", null),
                  future("ALL SCHEMAS", null, null),
                  future("SCHEMAS OWNED BY", null, "CAROL"),
                ],
              },
            },
          },
        };
      });
    });
    dialog(store, { kind: "onObjects", schema: "" });
    const listed = screen.getByRole("table", { name: "Privileges on future objects" }).textContent;
    expect(listed).toContain("schema ANN");
    expect(listed).toContain("every schema");
    expect(listed).toContain("schemas of CAROL");
    expect(screen.getByRole("button", { name: "Grant" })).toHaveProperty("disabled", true);
    fireEvent.change(screen.getByLabelText("Of the kind"), { target: { value: "views" } });
    fireEvent.change(screen.getByLabelText("In"), { target: { value: "ownedBy" } });
    fireEvent.click(screen.getByLabelText("SELECT"));
    fireEvent.change(screen.getByRole("textbox", { name: "Grantee (a user, a role or PUBLIC)" }), {
      target: { value: "BOB" },
    });
    expect(screen.getByRole("button", { name: "Grant" })).toHaveProperty("disabled", true);
    fireEvent.change(screen.getByRole("textbox", { name: "Owner" }), { target: { value: "CAROL" } });
    fireEvent.change(screen.getByLabelText("Objects"), { target: { value: "all" } });
    fireEvent.click(screen.getByLabelText("With grant option, or revoke with CASCADE"));
    fireEvent.click(screen.getByRole("button", { name: "Grant" }));
    await settle();
    expect(acts(asked).at(-1)).toEqual({
      kind: "grantOnObjects",
      privileges: ["select"],
      future: false,
      objects: "views",
      scope: { of: "ownedBy", user: "CAROL" },
      grantee: "BOB",
      option: true,
    });
    cleanup();
    dialog(store, { kind: "onObjects", schema: "" });
    fireEvent.click(screen.getByLabelText("SELECT"));
    fireEvent.click(screen.getByLabelText("SELECT"));
    fireEvent.change(screen.getByRole("textbox", { name: "Grantee (a user, a role or PUBLIC)" }), {
      target: { value: "BOB" },
    });
    fireEvent.change(screen.getByRole("textbox", { name: "Schema" }), { target: { value: "ANN" } });
    expect(screen.getByRole("button", { name: "Grant" })).toHaveProperty("disabled", true);
  });

  it("makes a copy as of a position or a time, refuses a position not a number, and withholds copies from a session that may not [DESIGN] D88 [DOC operator/12-stores.md Copies]", async () => {
    const views: Record<string, unknown> = {
      settings: { columns: ["SETTING_NAME", "SETTING_VALUE"], rows: [], absent: false },
      databaseCopies: { columns: ["PARENT_LOCATION", "COPY_LOCATION"], rows: [], absent: true },
    };
    const asked = catalogBackend({
      open_saved_connection: () => ({
        connection: 1,
        session: { ...SESSION, standing: { ...NONE, owner: true } },
        told: null,
      }),
      admin_view: (args) => views[String(args["view"])],
      admin_act: () => RAN,
    });
    const store = await opened();
    within(store, <Stores connection={1} tick={0} />);
    await settle();
    expect(screen.getByText("This database is kept in no store, so it has no copies.")).toBeTruthy();
    expect(screen.getByText("Backups may go to any target: the node sets no BACKUP.TARGETS.")).toBeTruthy();
    fireEvent.change(screen.getByRole("textbox", { name: "Location" }), { target: { value: "copies/p" } });
    fireEvent.change(screen.getByLabelText("As of"), { target: { value: "position" } });
    fireEvent.change(screen.getByRole("textbox", { name: "Position" }), { target: { value: "12x" } });
    expect(screen.getByRole("button", { name: "Make Copy" })).toHaveProperty("disabled", true);
    fireEvent.change(screen.getByRole("textbox", { name: "Position" }), { target: { value: "4096" } });
    fireEvent.click(screen.getByRole("button", { name: "Make Copy" }));
    fireEvent.change(screen.getByLabelText("As of"), { target: { value: "timestamp" } });
    fireEvent.change(screen.getByRole("textbox", { name: "Time" }), { target: { value: "2026-12-01 10:00:00+00:00" } });
    fireEvent.click(screen.getByRole("button", { name: "Make Copy" }));
    fireEvent.change(screen.getByLabelText("As of"), { target: { value: "end" } });
    fireEvent.click(screen.getByRole("button", { name: "Make Copy" }));
    await settle();
    expect(acts(asked)).toEqual([
      { kind: "createCopy", location: "copies/p", point: { at: "position", position: 4096 } },
      { kind: "createCopy", location: "copies/p", point: { at: "timestamp", timestamp: "2026-12-01 10:00:00+00:00" } },
      { kind: "createCopy", location: "copies/p", point: { at: "end" } },
    ]);
    cleanup();
    catalogBackend({
      open_saved_connection: () => ({ connection: 1, session: { ...SESSION, standing: NONE }, told: null }),
      admin_view: (args) =>
        String(args["view"]) === "databaseCopies"
          ? { columns: ["PARENT_LOCATION", "COPY_LOCATION"], rows: [[null, "copies/x"]], absent: false }
          : views[String(args["view"])],
    });
    const plain = await opened();
    within(plain, <Stores connection={1} tick={0} />);
    await settle();
    expect(screen.queryByRole("button", { name: /Drop Copy/u })).toBeNull();
    expect(screen.getByText(TIPS.operator)).toBeTruthy();
  });

  it("tells a log that cannot be read, by its SQLSTATE [DESIGN] D87 [RULE] R-ERR-2", async () => {
    catalogBackend({
      admin_statement_log: () => refused({ sqlcode: -104, sqlstate: "42T01", message: "beyond the holder's reach" }),
    });
    render(<StatementLogView connection={1} user="ERIN" />);
    expect(screen.getByText("Reading…")).toBeTruthy();
    await settle();
    expect(screen.getByText("42T01: beyond the holder's reach")).toBeTruthy();
  });
});
