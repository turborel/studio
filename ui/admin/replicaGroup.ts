/**
 * The replica group read of REPLICAS (RULES.md D79): each member as the
 * view gives it, each column found by its name, so the lag a newer server
 * tells is shown where it is read; and what changed between two reads,
 * told in words.
 */
import type { ViewRows } from "../ipc/admin";

/**
 * The columns of REPLICAS, at the pinned server and, the lag, of newer
 * ones (`[DOC sql/07-information-schema.md This implementation's own views *(extension)*]`).
 */
type Column =
  | "MEMBER"
  | "ADDRESS"
  | "IS_SELF"
  | "ROLE"
  | "EPOCH"
  | "VIEW_NUMBER"
  | "IS_CONNECTED"
  | "LAST_HEARD_MS"
  | "LAG_LSN"
  | "LAG_MS";

/** The milliseconds of a second. */
const MS_PER_SECOND = 1000;

/** A member of the replica group, as this node knows it. */
export interface Member {
  /** Its number. */
  readonly member: string;
  /** The host and port its replica listens at. */
  readonly address: string | null;
  /** Whether it is this node. */
  readonly self: boolean;
  /** PRIMARY, BACKUP or UNKNOWN, in the view this node knows. */
  readonly role: string | null;
  /** The epoch, or none. */
  readonly epoch: string | null;
  /** The view, or none. */
  readonly view: string | null;
  /** Whether this node's link to it is up, or none if not told. */
  readonly connected: boolean | null;
  /** The milliseconds since a frame from it arrived, or none. */
  readonly heardMs: string | null;
  /** How many positions of the log it lags the primary, or none. */
  readonly lagLsn: string | null;
  /** How long it lags the primary, in milliseconds, or none. */
  readonly lagMs: string | null;
}

/** The group as one read gave it. */
export interface Group {
  /** Its members, by number. */
  readonly members: readonly Member[];
  /** Whether the server tells how far each member lags the primary. */
  readonly lag: boolean;
}

/** YES as true, NO as false, else none. */
function yes(cell: string | null): boolean | null {
  return cell === "YES" ? true : cell === "NO" ? false : null;
}

/** The group of `read`'s rows, each column found by its name. */
export function groupOf(read: ViewRows): Group {
  const at = (row: readonly (string | null)[], name: Column): string | null => {
    const i = read.columns.indexOf(name);
    return i < 0 ? null : (row[i] ?? null);
  };
  const members = read.rows.map((row) => ({
    member: at(row, "MEMBER") ?? "",
    address: at(row, "ADDRESS"),
    self: at(row, "IS_SELF") === "YES",
    role: at(row, "ROLE"),
    epoch: at(row, "EPOCH"),
    view: at(row, "VIEW_NUMBER"),
    connected: yes(at(row, "IS_CONNECTED")),
    heardMs: at(row, "LAST_HEARD_MS"),
    lagLsn: at(row, "LAG_LSN"),
    lagMs: at(row, "LAG_MS"),
  }));
  return { members, lag: read.columns.includes("LAG_LSN") && read.columns.includes("LAG_MS") };
}

/** How long ago `member` was last heard, in words. */
export function heard(member: Member): string {
  if (member.heardMs === null) {
    return member.self ? "this node" : "not heard";
  }
  const ms = Number(member.heardMs);
  return ms < MS_PER_SECOND ? `${member.heardMs} ms ago` : `${String(Math.floor(ms / MS_PER_SECOND))} s ago`;
}

/** What changed of the group as this node sees it: its epoch and view. */
function groupChanges(before: readonly Member[], now: readonly Member[]): string[] {
  const was = before.find((m) => m.self);
  const is = now.find((m) => m.self);
  if (was === undefined || is === undefined) {
    return [];
  }
  const told: string[] = [];
  if (is.epoch !== was.epoch && is.epoch !== null) {
    told.push(`epoch ${is.epoch} began`);
  }
  if (is.view !== was.view && is.view !== null) {
    told.push(`view ${is.view} began`);
  }
  return told;
}

/** What changed of one member, `was` before and `is` now. */
function memberChanges(was: Member | undefined, is: Member): string[] {
  const name = `member ${is.member}`;
  if (was === undefined) {
    return [`${name} joined the group`];
  }
  const told: string[] = [];
  if (is.role !== was.role && is.role !== null) {
    told.push(`${name} became ${is.role}`);
  }
  if (is.connected !== was.connected && is.connected !== null) {
    told.push(`${name}'s link ${is.connected ? "came up" : "went down"}`);
  }
  return told;
}

/** What changed from `before` to `now`, in words, in the members' order; none of a first read. */
export function changes(before: readonly Member[] | null, now: readonly Member[]): string[] {
  if (before === null) {
    return [];
  }
  const left = before
    .filter((b) => !now.some((m) => m.member === b.member))
    .map((b) => `member ${b.member} left the group`);
  return [
    ...groupChanges(before, now),
    ...now.flatMap((m) =>
      memberChanges(
        before.find((b) => b.member === m.member),
        m,
      ),
    ),
    ...left,
  ];
}

/** The group in one sentence: its members, its primary, and the links down. */
export function summary(members: readonly Member[]): string {
  const primary = members.find((m) => m.role === "PRIMARY");
  const down = members.filter((m) => !m.self && m.connected === false).map((m) => m.member);
  const count = members.length === 1 ? "1 member" : `${String(members.length)} members`;
  const lead = primary === undefined ? "no primary known to this node" : `member ${primary.member} the primary`;
  const links =
    down.length === 0
      ? "every link up"
      : `the link to ${down.length === 1 ? "member" : "members"} ${down.join(", ")} down`;
  return `${count}, ${lead}, ${links}.`;
}
