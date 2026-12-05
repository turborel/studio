/**
 * Where backups may go, and the copies of a database kept in a store
 * (RULES.md D88): the node's BACKUP.TARGETS, which bound every backup and
 * which SQL never sets, read of SETTINGS
 * ([DOC operator/10-backups.md Where backups may go]); and DATABASE_COPIES,
 * each copy made of the database and the one it is a copy of, a copy made
 * as of the log's end, a restore point, a position or a time, and one
 * dropped, the owner's and an OPERATOR's acts
 * ([DOC operator/12-stores.md Copies]).
 */
import { useState } from "react";
import type { CopyPoint } from "../ipc/admin";
import { useStore } from "../state/store";
import { runAct } from "./admin";
import { Field } from "./forms";
import { useStanding, withheld } from "./standing";
import { type Read, RowsTable, useView } from "./views";

/** The setting that bounds where backups go. */
const TARGETS = "BACKUP.TARGETS";

/** The value of setting `name` of the settings read, or null. */
export function settingOf(read: Read, name: string): string | null {
  if (typeof read !== "object" || read === null) {
    return null;
  }
  const at = read.columns.indexOf("SETTING_VALUE");
  return read.rows.find((r) => r[0] === name)?.[at] ?? null;
}

/** Where backups may go, in words, of `targets`, the setting's value. */
export function targetsSaid(targets: string | null): string {
  const list = (targets ?? "")
    .split(";")
    .map((t) => t.trim())
    .filter((t) => t !== "");
  return list.length === 0
    ? "Backups may go to any target: the node sets no BACKUP.TARGETS."
    : `Backups may go to these targets alone, and below them, as the node's BACKUP.TARGETS says: ${list.join("; ")}.`;
}

/** The point of the choice `at`, with `value` its restore point, position or time. */
function pointOf(at: CopyPoint["at"], value: string): CopyPoint | null {
  switch (at) {
    case "end":
      return { at };
    case "restorePoint":
      return value.trim() === "" ? null : { at, name: value.trim() };
    case "position":
      return /^\d+$/u.test(value.trim()) ? { at, position: Number(value.trim()) } : null;
    case "timestamp":
      return value.trim() === "" ? null : { at, timestamp: value.trim() };
  }
}

/** The choice of the point a copy is made as of. */
function AsOf({ at, onAt }: { readonly at: CopyPoint["at"]; readonly onAt: (at: CopyPoint["at"]) => void }) {
  return (
    <label className="field">
      <span>As of</span>
      <select
        value={at}
        onChange={(e) => {
          onAt(e.target.value as CopyPoint["at"]);
        }}
      >
        <option value="end">The log&apos;s end</option>
        <option value="restorePoint">A restore point</option>
        <option value="position">A position of the log</option>
        <option value="timestamp">A time</option>
      </select>
    </label>
  );
}

/** A copy made, its location and point chosen, by `connection`; `why` withholds it. */
function MakeCopy({ connection, why }: { readonly connection: number; readonly why: string | null }) {
  const store = useStore();
  const [location, setLocation] = useState("");
  const [at, setAt] = useState<CopyPoint["at"]>("end");
  const [value, setValue] = useState("");
  const [told, setTold] = useState("");
  const point = pointOf(at, value);
  const ready = why === null && location.trim() !== "" && point !== null;
  return (
    <fieldset>
      <legend>Make a copy</legend>
      <Field label="Location" value={location} onChange={setLocation} />
      <AsOf at={at} onAt={setAt} />
      {at !== "end" && (
        <Field
          label={at === "restorePoint" ? "Restore point" : at === "position" ? "Position" : "Time"}
          value={value}
          onChange={setValue}
        />
      )}
      <button
        type="button"
        disabled={!ready}
        title={why ?? undefined}
        onClick={() => {
          if (point !== null) {
            void runAct(store, connection, { kind: "createCopy", location: location.trim(), point }).then((o) => {
              setTold(o.kind === "failed" ? o.why : o.kind === "done" ? `The copy at ${location.trim()} is made.` : "");
            });
          }
        }}
      >
        Make Copy
      </button>
      {why !== null && <span className="hint">{why}</span>}
      {told !== "" && <p role="status">{told}</p>}
    </fieldset>
  );
}

/** Where backups may go, and the copies of the database, of `connection`, read again as `tick` changes. */
export function Stores({ connection, tick }: { readonly connection: number; readonly tick: number }) {
  const store = useStore();
  const settings = useView(connection, "settings", tick);
  const copies = useView(connection, "databaseCopies", tick);
  const why = withheld(useStanding(connection), "operator");
  return (
    <>
      <section aria-label="Backup targets">
        <h4>Where backups may go</h4>
        <p>{targetsSaid(settingOf(settings, TARGETS))}</p>
      </section>
      <section aria-label="Copies">
        <h4>Copies</h4>
        {typeof copies === "object" && copies?.absent === true ? (
          <p className="hint">This database is kept in no store, so it has no copies.</p>
        ) : (
          <RowsTable
            read={copies}
            label="Copies"
            {...(why === null && {
              acts: (row: readonly (string | null)[]) => (
                <button
                  type="button"
                  onClick={() => void runAct(store, connection, { kind: "dropCopy", location: row[1] ?? "" })}
                >
                  Drop Copy {row[1] ?? ""}
                </button>
              ),
            })}
          />
        )}
        <MakeCopy connection={connection} why={why} />
      </section>
    </>
  );
}
