/**
 * The context menus of users and roles (RULES.md D53, D57): of the
 * explorer's Users and Roles, a user made, a role made, and privileges on
 * all or future objects of schemas granted; of a user, its password
 * changed, its leave to create roles, a role granted, its protection, its
 * log of statements turned on or off and shown, its certificates refused
 * by when they were issued, and the user dropped, each the owner's or a
 * holder of USER_ADMIN's, a pinned user's withheld where the node's pin
 * refuses it (D87); of a role, granted or revoked, and dropped. Each drop is
 * marked as one that destroys, and asks first as the guards do. What the
 * session's standing does not allow is withheld with its tip (D82); each
 * is an act the managed policy may turn off, and says so where it stands
 * (D84).
 */
import { namer } from "../data/ddl";
import type { Act } from "../ipc/admin";
import type { User } from "../ipc/catalog";
import type { MenuEntry, MenuItem } from "../shell/ContextMenu";
import { lockedEntry } from "../shell/Locked";
import { show } from "../state/actions";
import type { Store } from "../state/store";
import { runFromMenu } from "./admin";
import type { SecurityForm } from "./SecurityDialog";
import { type Need, withheld } from "./standing";

/** Opens the dialog of `form` on `connection`. */
export function openSecurity(store: Store, connection: number, form: SecurityForm): () => void {
  return () => {
    show(store, { kind: "security", connection, form });
  };
}

/** `entry`, withheld with its tip if the standing of `connection` does not grant `need`, of role `role`. */
function offered(store: Store, connection: number, need: Need, entry: MenuEntry, role = ""): MenuEntry {
  const standing = store.current().open.find((c) => c.id === connection)?.session.standing;
  const why = withheld(standing, need, role);
  return why === null ? entry : { ...entry, why };
}

/** `name` as SQL writes it. */
function sqlName(store: Store, name: string): string {
  return namer(store.current().reservedWords)(name);
}

/** `items`, each an act, turned off where the managed policy locks the acts off. */
function acts(store: Store, items: readonly MenuItem[]): MenuItem[] {
  return items.map((item) => (item === "separator" ? item : lockedEntry(store, "adminActs", item)));
}

/** The menu of the explorer's Users and Roles. */
export function securityMenu(store: Store, connection: number): MenuItem[] {
  return acts(store, [
    offered(store, connection, "userAdmin", {
      label: "New User…",
      icon: "newUser",
      run: openSecurity(store, connection, { kind: "createUser" }),
    }),
    offered(store, connection, "createRole", {
      label: "New Role…",
      icon: "role",
      run: openSecurity(store, connection, { kind: "createRole" }),
    }),
    {
      label: "Grant on All or Future Objects…",
      icon: "role",
      run: openSecurity(store, connection, { kind: "onObjects", schema: "" }),
    },
  ]);
}

/** Why the node's USERS.PINNED withholds an act of a pinned user, if it does (RULES.md D87). */
const PINNED = "Pinned by the node's USERS.PINNED";

/** `entry`, withheld with why if `pinned` and the act is one the node's pin refuses. */
function unpinned(entry: MenuEntry, pinned: boolean): MenuEntry {
  return pinned ? { ...entry, why: PINNED } : entry;
}

/** The menu of user `name`: what the owner, or a holder of USER_ADMIN of the users it manages, does of it. */
export function userMenu(store: Store, connection: number, name: string): MenuItem[] {
  const user = sqlName(store, name);
  const shown = store.current().catalogs[connection]?.security?.users.find((u) => u.name === name);
  const mayCreate = shown?.createRole === true;
  const pinned = shown?.pinned === true;
  const run = (act: Act) => () => void runFromMenu(store, connection, act);
  return acts(store, [
    offered(
      store,
      connection,
      "userAdmin",
      unpinned(
        { label: "Change Password…", icon: "key", run: openSecurity(store, connection, { kind: "password", user }) },
        pinned,
      ),
    ),
    offered(store, connection, "userAdmin", {
      label: mayCreate ? "Forbid Creating Roles" : "Let Create Roles",
      icon: "role",
      run: run({ kind: "allowCreateRole", name: user, allowed: !mayCreate }),
    }),
    offered(store, connection, "administerAny", {
      label: "Grant a Role…",
      icon: "role",
      run: openSecurity(store, connection, { kind: "grantRole", role: "", grantee: user }),
    }),
    "separator",
    ...standingItems(store, connection, { user, shown, run }),
    "separator",
    offered(
      store,
      connection,
      "userAdmin",
      unpinned(
        { label: "Drop User", icon: "remove", destructive: true, run: run({ kind: "dropUser", name: user }) },
        pinned,
      ),
    ),
  ]);
}

/** What a user's items are of: its name as written, its row of USERS, and the act each item runs. */
interface UserItems {
  readonly user: string;
  readonly shown: User | undefined;
  readonly run: (act: Act) => () => void;
}

/** The items of a user's protection and its log of statements, of `shown`, as USERS shows it. */
function standingItems(store: Store, connection: number, of: UserItems): MenuItem[] {
  const { user, shown, run } = of;
  const isProtected = shown?.protected === true;
  const logging = shown?.statementLog === true;
  const protect: MenuEntry = {
    label: isProtected ? "Protect No More" : "Protect from USER_ADMIN",
    icon: "key",
    run: run({ kind: "protectUser", name: user, protected: !isProtected }),
  };
  return [
    offered(store, connection, "owner", isProtected ? unpinned(protect, shown.pinned) : protect),
    offered(store, connection, "userAdmin", {
      label: logging ? "Stop Logging Statements" : "Log Statements",
      icon: "history",
      run: run({ kind: "statementLog", name: user, on: !logging }),
    }),
    offered(store, connection, "userAdmin", {
      label: "Show Statement Log…",
      icon: "history",
      run: openSecurity(store, connection, { kind: "statementLog", user }),
    }),
    ...certificateItems(store, connection, of),
  ];
}

/** The items of a user's certificate cutoff, withheld of a pinned user. */
function certificateItems(store: Store, connection: number, { user, shown, run }: UserItems): MenuItem[] {
  const pinned = shown?.pinned === true;
  const refuse = (refusing: boolean, label: string) =>
    offered(
      store,
      connection,
      "userAdmin",
      unpinned({ label, icon: "key", run: run({ kind: "certificateCutoff", name: user, refuse: refusing }) }, pinned),
    );
  const cutoff = shown?.certificateCutoff ?? null;
  return [
    refuse(true, "Refuse Certificates Issued Before Now"),
    ...(cutoff === null ? [] : [refuse(false, "Refuse No Certificates")]),
  ];
}

/** The menu of role `name`. */
export function roleMenu(store: Store, connection: number, name: string): MenuItem[] {
  const role = sqlName(store, name);
  return acts(store, [
    offered(
      store,
      connection,
      "administer",
      {
        label: "Grant or Revoke…",
        icon: "role",
        run: openSecurity(store, connection, { kind: "grantRole", role, grantee: "" }),
      },
      name,
    ),
    "separator",
    offered(
      store,
      connection,
      "administer",
      {
        label: "Drop Role",
        icon: "remove",
        destructive: true,
        run: () => void runFromMenu(store, connection, { kind: "dropRole", name: role, cascade: false }),
      },
      name,
    ),
  ]);
}

/** The menu of user or role `of`. */
export function accountMenu(
  store: Store,
  connection: number,
  of: { readonly kind: "user" | "role"; readonly name: string },
): MenuItem[] {
  return of.kind === "user" ? userMenu(store, connection, of.name) : roleMenu(store, connection, of.name);
}
