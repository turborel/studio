/**
 * The context menus of users and roles (RULES.md D53, D57): of the
 * explorer's Users and Roles, a user made and a role made; of a user, its
 * password changed, its leave to create roles, a role granted, and the
 * user dropped; of a role, granted or revoked, and dropped. Each drop is
 * marked as one that destroys, and asks first as the guards do. What the
 * session's standing does not allow is withheld with its tip (D82); each
 * is an act the managed policy may turn off, and says so where it stands
 * (D84).
 */
import { namer } from "../data/ddl";
import type { MenuEntry, MenuItem } from "../shell/ContextMenu";
import { lockedEntry } from "../shell/Locked";
import { show } from "../state/actions";
import type { Store } from "../state/store";
import { runAct } from "./admin";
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
    offered(store, connection, "owner", {
      label: "New User…",
      icon: "newUser",
      run: openSecurity(store, connection, { kind: "createUser" }),
    }),
    offered(store, connection, "createRole", {
      label: "New Role…",
      icon: "role",
      run: openSecurity(store, connection, { kind: "createRole" }),
    }),
  ]);
}

/** The menu of user `name`. */
export function userMenu(store: Store, connection: number, name: string): MenuItem[] {
  const user = sqlName(store, name);
  const security = store.current().catalogs[connection]?.security;
  const mayCreate = security?.users.find((u) => u.name === name)?.createRole === true;
  return acts(store, [
    offered(store, connection, "owner", {
      label: "Change Password…",
      icon: "key",
      run: openSecurity(store, connection, { kind: "password", user }),
    }),
    offered(store, connection, "owner", {
      label: mayCreate ? "Forbid Creating Roles" : "Let Create Roles",
      icon: "role",
      run: () => void runAct(store, connection, { kind: "allowCreateRole", name: user, allowed: !mayCreate }),
    }),
    offered(store, connection, "administerAny", {
      label: "Grant a Role…",
      icon: "role",
      run: openSecurity(store, connection, { kind: "grantRole", role: "", grantee: user }),
    }),
    "separator",
    offered(store, connection, "owner", {
      label: "Drop User",
      icon: "remove",
      destructive: true,
      run: () => void runAct(store, connection, { kind: "dropUser", name: user }),
    }),
  ]);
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
        run: () => void runAct(store, connection, { kind: "dropRole", name: role, cascade: false }),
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
