/**
 * What the window offers by the session's standing (RULES.md D82): each
 * view and act the server would refuse withheld where it stands, with the
 * tip naming what grants it. Never a boundary of its own: a standing not
 * read withholds nothing, and the server decides each statement.
 */
import type { Standing } from "../ipc/connections";
import type { Privilege as Held } from "../ipc/catalog";
import { useStudio } from "../state/store";

/** What grants a view or an act. */
export type Need =
  | "owner"
  | "monitor"
  | "createRole"
  | "backup"
  | "administer"
  | "administerAny"
  | "userAdmin"
  | "operator"
  | "replicas"
  | "replicationAdmin";

/** The tip of each need, naming what grants it. */
export const TIPS: Readonly<Record<Need, string>> = {
  owner: "The database's owner alone",
  monitor: "Needs the role MONITOR",
  createRole: "Needs CREATE ROLE",
  backup: "Needs the role BACKUP",
  administer: "Needs the role WITH ADMIN OPTION",
  administerAny: "Needs a role WITH ADMIN OPTION",
  userAdmin: "Needs the role USER_ADMIN",
  operator: "Needs the role OPERATOR",
  replicas: "Needs the role MONITOR, OPERATOR or REPLICATION_ADMIN",
  replicationAdmin: "Needs the role REPLICATION_ADMIN",
};

/** What grants each need, of the session's standing, and of role `role` where it names one. */
const GRANTS: Readonly<Record<Need, (standing: Standing, role: string) => boolean>> = {
  owner: (s) => s.owner,
  monitor: (s) => s.owner || s.monitor,
  createRole: (s) => s.createRole,
  backup: (s) => s.owner || s.backup,
  administer: (s, role) => s.administers.includes(role),
  administerAny: (s) => s.administers.length > 0,
  userAdmin: (s) => s.owner || s.userAdmin,
  operator: (s) => s.owner || s.operator,
  replicas: (s) => s.owner || s.monitor || s.operator || s.replicationAdmin,
  replicationAdmin: (s) => s.owner || s.replicationAdmin,
};

/** Whether `standing` grants `need`, of role `role` where it names one. */
function grants(standing: Standing, need: Need, role: string): boolean {
  return GRANTS[need](standing, role);
}

/**
 * Why `standing` withholds what `need` names, of role `role` if it names
 * one: its tip, or null if it is offered, as of a standing not read.
 */
export function withheld(standing: Standing | null | undefined, need: Need, role = ""): string | null {
  return standing === null || standing === undefined || grants(standing, need, role) ? null : TIPS[need];
}

/** The standing of connection `connection`, as last read; null if not read. */
export function useStanding(connection: number): Standing | null {
  return useStudio((s) => s.open.find((c) => c.id === connection)?.session.standing ?? null);
}

/** `name` as SQL folds it: a delimited name as written, a regular one in upper case. */
export function folded(name: string): string {
  const trimmed = name.trim();
  return trimmed.startsWith('"') && trimmed.endsWith('"') && trimmed.length > 1
    ? trimmed.slice(1, -1).replaceAll('""', '"')
    : trimmed.toUpperCase();
}

/** The SQL names of the privileges, as TABLE_PRIVILEGES writes them, of the dialog's own. */
export type PrivilegeName = "SELECT" | "INSERT" | "UPDATE" | "DELETE" | "REFERENCES" | "TRIGGER";

/**
 * Why a GRANT of `chosen` on a table whose privileges are `held` is
 * withheld from `user`: each is held WITH GRANT OPTION by the user, PUBLIC
 * or a role it enabled, as the rows the user sees say
 * ([DOC sql/statements/grant.md SYNOPSIS]); null if granted, or the
 * privileges are not read.
 */
export function grantWithheld(
  held: readonly Held[] | null,
  user: string,
  chosen: readonly PrivilegeName[],
): string | null {
  if (held === null) {
    return null;
  }
  const mine = (p: Held) =>
    p.column === null && p.grantable && (p.grantee === user || p.grantee === "PUBLIC" || p.grantor !== user);
  const lacking = chosen.filter((c) => !held.some((p) => p.privilege === c && mine(p)));
  return lacking.length === 0 ? null : `Needs ${lacking.join(", ")} WITH GRANT OPTION`;
}

/**
 * Why a REVOKE of `chosen` from `grantee` is withheld from `user`: a user
 * revokes only what it granted; null if each was granted by it, or the
 * privileges are not read.
 */
export function revokeWithheld(
  held: readonly Held[] | null,
  user: string,
  chosen: readonly PrivilegeName[],
  grantee: string,
): string | null {
  if (held === null) {
    return null;
  }
  const to = folded(grantee);
  const granted = chosen.every((c) =>
    held.some((p) => p.column === null && p.privilege === c && p.grantor === user && p.grantee === to),
  );
  return granted ? null : "You revoke only what you granted";
}
