/**
 * Who blocks whom in a second (RULES.md D77): each session holding a lock
 * another waits on at a root, the sessions waiting on it beneath, to any
 * depth, a cycle of sessions waiting on each other said in words. A tree
 * the keyboard walks, each row's text saying what its session does and
 * runs, never colour alone (R-UI-1, R-UI-3); the server's statement shown
 * as text (R-UI-4). The session chosen is cancelled or ended by the acts
 * of administration, through the guards (D57).
 */
import { type KeyboardEvent, useState } from "react";
import type { Blocker, Detail, SessionAt } from "../ipc/activity";
import { doing, statementOf } from "./sessions";

/** A row of the tree as drawn: its blocker, where it is, and whether it has rows beneath. */
export interface TreeRow {
  /** Its path of IDs from its root, so it keeps its place from second to second. */
  readonly key: string;
  readonly blocker: Blocker;
  /** 1 at a root. */
  readonly level: number;
  readonly parent: string | null;
  readonly expandable: boolean;
}

/** The rows of `roots` shown: each root and, of each row not closed, the rows beneath it. */
export function treeRows(roots: readonly Blocker[], closed: ReadonlySet<string>): TreeRow[] {
  const rows: TreeRow[] = [];
  const add = (b: Blocker, level: number, parent: string | null) => {
    const key = parent === null ? b.id : `${parent}/${b.id}`;
    rows.push({ key, blocker: b, level, parent, expandable: b.waiters.length > 0 });
    if (!closed.has(key)) {
      for (const w of b.waiters) {
        add(w, level + 1, key);
      }
    }
  };
  for (const r of roots) {
    add(r, 1, null);
  }
  return rows;
}

/** The words of a row: its session, what it does and how many wait on it. */
export function rowText(b: Blocker, session: SessionAt | undefined): string {
  if (b.again) {
    return `Session ${b.id} again, where the cycle closes: these sessions wait on each other`;
  }
  if (session === undefined) {
    return `Session ${b.id}, not among the sessions read of that second`;
  }
  const who = session.user === null ? `Session ${b.id}` : `Session ${b.id}, ${session.user}`;
  const does = doing(session);
  const waiting = b.waiters.length === 0 ? "" : `; ${String(b.waiters.length)} waiting on it`;
  const cycle = b.cycle ? "; in a cycle of sessions waiting on each other" : "";
  return `${who}${does === "" ? "" : `: ${does}`}${waiting}${cycle}`;
}

/** The keys the tree moves by, which do nothing else there. */
const KEYS = ["ArrowDown", "ArrowUp", "ArrowLeft", "ArrowRight", "Home", "End"];

/** The row `key` of the tree `tree`, focused. */
function focusRow(tree: Element | null, key: string): void {
  const rows = [...(tree?.querySelectorAll<HTMLElement>("[role='treeitem']") ?? [])];
  rows.find((r) => r.dataset["key"] === key)?.focus();
}

/** The key a key press moves to from `row`, opening or closing it by `toggle`; null for none. */
function moved(key: string, rows: readonly TreeRow[], row: TreeRow, open: boolean, toggle: () => void): string | null {
  const at = rows.indexOf(row);
  const moves: Record<string, () => string | null> = {
    ArrowDown: () => rows[at + 1]?.key ?? null,
    ArrowUp: () => rows[at - 1]?.key ?? null,
    Home: () => rows[0]?.key ?? null,
    End: () => rows[rows.length - 1]?.key ?? null,
    ArrowRight: () => {
      if (row.expandable && !open) {
        toggle();
        return null;
      }
      return row.expandable ? (rows[at + 1]?.key ?? null) : null;
    },
    ArrowLeft: () => {
      if (row.expandable && open) {
        toggle();
        return null;
      }
      return row.parent;
    },
  };
  return moves[key]?.() ?? null;
}

/** A row of the tree, with its statement or why it is not known. */
function Row(props: {
  readonly row: TreeRow;
  readonly session: SessionAt | undefined;
  readonly open: boolean;
  readonly chosen: boolean;
  readonly onChoose: () => void;
  readonly onKey: (event: KeyboardEvent<HTMLDivElement>) => void;
}) {
  const { row, session } = props;
  const statement = session === undefined || row.blocker.again ? null : statementOf(session);
  return (
    <div
      role="treeitem"
      data-key={row.key}
      tabIndex={props.chosen ? 0 : -1}
      aria-level={row.level}
      aria-expanded={row.expandable ? props.open : undefined}
      aria-selected={props.chosen}
      className={props.chosen ? "blocking-row tree-active" : "blocking-row"}
      style={{ paddingLeft: `${String((row.level - 1) * 16 + 4)}px` }}
      onClick={props.onChoose}
      onFocus={props.onChoose}
      onKeyDown={props.onKey}
    >
      <span>{rowText(row.blocker, session)}</span>
      {statement !== null &&
        ("text" in statement ? (
          <span className="activity-text blocking-statement">{statement.text}</span>
        ) : (
          <span className="hint blocking-statement">{statement.unknown}</span>
        ))}
    </div>
  );
}

/** An act on a session: its statement cancelled, or its connection ended. */
export type SessionAct = (kind: "cancelConnection" | "endConnection", id: number) => void;

/** Cancel Statement and End Connection of the session `id`, `session` as read, if it was. */
function Acts({
  id,
  session,
  act,
}: {
  readonly id: string;
  readonly session: SessionAt | undefined;
  readonly act: SessionAct;
}) {
  return (
    <div className="activity-controls" role="group" aria-label={`Acts on session ${id}`}>
      <button
        type="button"
        disabled={session !== undefined && session.state !== "RUNNING"}
        onClick={() => {
          act("cancelConnection", Number(id));
        }}
      >
        Cancel Statement of Session {id}
      </button>
      <button
        type="button"
        className="danger"
        onClick={() => {
          act("endConnection", Number(id));
        }}
      >
        End Connection {id}
      </button>
    </div>
  );
}

/** The tree of who blocks whom of `detail`, the session chosen acted on by `act`, if it may be. */
export function BlockingTree({ detail, act }: { readonly detail: Detail; readonly act: SessionAct | null }) {
  const [closed, setClosed] = useState<ReadonlySet<string>>(new Set());
  const [chosenKey, setChosenKey] = useState<string | null>(null);
  const rows = treeRows(detail.blocking, closed);
  const chosen = rows.find((r) => r.key === chosenKey) ?? rows[0];
  if (chosen === undefined) {
    return <p className="hint">No session waited on another&apos;s lock.</p>;
  }
  const sessionOf = (id: string) => detail.sessions.find((s) => s.id === id);
  const toggle = (key: string) => {
    setClosed((now) => {
      const next = new Set(now);
      if (!next.delete(key)) {
        next.add(key);
      }
      return next;
    });
  };
  return (
    <>
      <div role="tree" aria-label="Who blocks whom" className="blocking-tree">
        {rows.map((row) => (
          <Row
            key={row.key}
            row={row}
            session={sessionOf(row.blocker.id)}
            open={!closed.has(row.key)}
            chosen={row === chosen}
            onChoose={() => {
              setChosenKey(row.key);
            }}
            onKey={(event) => {
              const to = moved(event.key, rows, row, !closed.has(row.key), () => {
                toggle(row.key);
              });
              if (KEYS.includes(event.key)) {
                event.preventDefault();
              }
              if (to !== null) {
                focusRow(event.currentTarget.closest("[role='tree']"), to);
              }
            }}
          />
        ))}
      </div>
      {act !== null && <Acts id={chosen.blocker.id} session={sessionOf(chosen.blocker.id)} act={act} />}
    </>
  );
}
