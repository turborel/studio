/**
 * Administration's commands (RULES.md D57): a view of the server read,
 * and an act run through the connection's guards, its statement written
 * by the backend of what is asked here.
 */
import { invoke } from "@tauri-apps/api/core";
import type { RunAnswer } from "./connections";

/** A view of the server, its database and its sessions. */
export type ViewName =
  | "connections"
  | "connectionAttributes"
  | "server"
  | "jobs"
  | "files"
  | "fileFormats"
  | "memoryReservations"
  | "backups"
  | "archivedSegments"
  | "restorePoints"
  | "replicas"
  | "settings"
  | "extensions"
  | "statementStatistics"
  | "tableStatistics"
  | "indexStatistics"
  | "ownerRecovery"
  | "databaseCopies"
  | "clusterNodes"
  | "clusterRanges";

/** A view's rows, each cell as text, a null null. */
export interface ViewRows {
  readonly columns: readonly string[];
  readonly rows: readonly (readonly (string | null)[])[];
  /** Whether the database has not the view, as REPLICAS of a node of no replica group, or a server's view of an embedded database. */
  readonly absent: boolean;
}

/** A privilege on a table. */
export type Privilege = "select" | "insert" | "update" | "delete" | "references" | "trigger";

/** A privilege on objects of a kind, of a grant on many (RULES.md D87). */
export type ObjectPrivilege = Privilege | "usage";

/** The schemas a grant on many objects is of. */
export type Scope =
  | { readonly of: "schema"; readonly name: string }
  | { readonly of: "allSchemas" }
  | { readonly of: "ownedBy"; readonly user: string };

/** Privileges on all, or the future, tables, views or sequences of some schemas; `option` WITH GRANT OPTION of a grant, CASCADE of a revoke. */
export interface OnObjects {
  readonly privileges: readonly ObjectPrivilege[];
  readonly future: boolean;
  readonly objects: "tables" | "views" | "sequences";
  readonly scope: Scope;
  readonly grantee: string;
  readonly option: boolean;
}

/** The point a copy of the database is made as of (RULES.md D88). */
export type CopyPoint =
  | { readonly at: "end" }
  | { readonly at: "restorePoint"; readonly name: string }
  | { readonly at: "position"; readonly position: number }
  | { readonly at: "timestamp"; readonly timestamp: string };

/** A setting's value. */
export type SettingValue =
  { readonly kind: "value"; readonly value: string; readonly integer: boolean } | { readonly kind: "default" };

/** An act of administration; each name SQL as written. */
export type Act =
  | { readonly kind: "endConnection"; readonly id: number }
  | { readonly kind: "cancelConnection"; readonly id: number }
  | { readonly kind: "setSession"; readonly name: string; readonly value: SettingValue }
  | { readonly kind: "setDatabase"; readonly name: string; readonly value: SettingValue }
  | { readonly kind: "createUser"; readonly name: string; readonly password: string }
  | { readonly kind: "changePassword"; readonly name: string; readonly password: string }
  | { readonly kind: "allowCreateRole"; readonly name: string; readonly allowed: boolean }
  | { readonly kind: "dropUser"; readonly name: string }
  | { readonly kind: "createRole"; readonly name: string }
  | { readonly kind: "dropRole"; readonly name: string; readonly cascade: boolean }
  | { readonly kind: "grantRole"; readonly role: string; readonly grantee: string; readonly admin: boolean }
  | { readonly kind: "revokeRole"; readonly role: string; readonly grantee: string; readonly cascade: boolean }
  | {
      readonly kind: "grantPrivileges";
      readonly privileges: readonly Privilege[];
      readonly table: string;
      readonly grantee: string;
      readonly grantOption: boolean;
    }
  | {
      readonly kind: "revokePrivileges";
      readonly privileges: readonly Privilege[];
      readonly table: string;
      readonly grantee: string;
      readonly cascade: boolean;
    }
  | { readonly kind: "protectUser"; readonly name: string; readonly protected: boolean }
  | { readonly kind: "statementLog"; readonly name: string; readonly on: boolean }
  | { readonly kind: "certificateCutoff"; readonly name: string; readonly refuse: boolean }
  | ({ readonly kind: "grantOnObjects" } & OnObjects)
  | ({ readonly kind: "revokeOnObjects" } & OnObjects)
  | { readonly kind: "createCopy"; readonly location: string; readonly point: CopyPoint }
  | { readonly kind: "dropCopy"; readonly location: string }
  | { readonly kind: "replicationMembers"; readonly members: string };

/** The rows of `view` on `connection`. */
export function adminView(connection: number, view: ViewName): Promise<ViewRows> {
  return invoke<ViewRows>("admin_view", { connection, view });
}

/** The entries of `user`'s log of statements on `connection`, the latest first, as the session may see them (RULES.md D87). */
export function adminStatementLog(connection: number, user: string): Promise<ViewRows> {
  return invoke<ViewRows>("admin_statement_log", { connection, user });
}

/** Runs `act` on `connection` through its guards: what it gave, or what to confirm, unless `confirmed`. */
export function adminAct(connection: number, act: Act, confirmed: boolean): Promise<RunAnswer> {
  return invoke<RunAnswer>("admin_act", { connection, act, confirmed });
}
