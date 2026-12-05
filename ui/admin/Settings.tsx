/**
 * The monitor's settings (RULES.md D57): each setting as the session sees
 * it, filtered, one set for the session or the database, or given its
 * default; the database's the owner's alone, withheld with its tip by the
 * session's standing (D82).
 */
import { PolicyButton } from "../shell/Locked";
import { useId, useState } from "react";
import { useStore } from "../state/store";
import { runAct } from "./admin";
import { useStanding, withheld } from "./standing";
import { RowsTable, lower, useView } from "./views";

/** The buttons that set a setting for the session or the database, or give it its default. */
function SetButtons(props: {
  readonly sessionSettable: boolean;
  readonly database: string | null;
  readonly set: (database: boolean, toDefault: boolean) => void;
}) {
  const tip = useId();
  const acts: readonly (readonly [string, boolean, boolean])[] = [
    ["Set for Session", false, false],
    ["Session Default", false, true],
    ["Set for Database", true, false],
    ["Database Default", true, true],
  ];
  return (
    <div className="dialog-buttons">
      {acts.map(([label, database, toDefault]) => {
        const why = database ? props.database : null;
        return why === null ? (
          <PolicyButton
            key={label}
            lock="adminActs"
            disabled={!database && !props.sessionSettable}
            onClick={() => {
              props.set(database, toDefault);
            }}
          >
            {label}
          </PolicyButton>
        ) : (
          <button key={label} type="button" aria-disabled aria-describedby={tip}>
            {label}
          </button>
        );
      })}
      {props.database !== null && (
        <span id={tip} className="hint">
          Set for Database and Database Default: {lower(props.database)}
        </span>
      )}
    </div>
  );
}

/** The setting chosen's editor: its value set for the session or the database, or its default. */
function SettingEditor(props: {
  readonly connection: number;
  readonly row: readonly (string | null)[];
  readonly onAct: () => void;
}) {
  const store = useStore();
  const standing = useStanding(props.connection);
  const [, current, , , kind, sessionSettable, takesEffect, description] = props.row;
  const name = props.row[0] ?? "";
  const [value, setValue] = useState(current ?? "");
  const [told, setTold] = useState("");
  const set = (database: boolean, toDefault: boolean) =>
    void runAct(store, props.connection, {
      kind: database ? "setDatabase" : "setSession",
      name,
      value: toDefault ? { kind: "default" } : { kind: "value", value, integer: (kind ?? "").startsWith("INTEGER") },
    }).then((outcome) => {
      setTold(outcome.kind === "failed" ? outcome.why : outcome.kind === "done" ? `${name} is set.` : "");
      props.onAct();
    });
  return (
    <fieldset className="monitor-setting">
      <legend>{name}</legend>
      <p className="hint">
        {description ?? ""} Takes {kind ?? "a value"}; a change takes effect {(takesEffect ?? "").toLowerCase()}.
      </p>
      <label className="field">
        <span>Value</span>
        <input
          value={value}
          onChange={(e) => {
            setValue(e.target.value);
          }}
        />
      </label>
      <SetButtons sessionSettable={sessionSettable === "YES"} database={withheld(standing, "operator")} set={set} />
      {told !== "" && <p role="status">{told}</p>}
    </fieldset>
  );
}

/** The settings, filtered, one chosen to be set. */
export function Settings({
  connection,
  tick,
  onAct,
}: {
  readonly connection: number;
  readonly tick: number;
  readonly onAct: () => void;
}) {
  const read = useView(connection, "settings", tick);
  const [filter, setFilter] = useState("");
  const [chosen, setChosen] = useState<string | null>(null);
  if (typeof read !== "object" || read === null) {
    return <RowsTable read={read} label="Settings" />;
  }
  const shown = { ...read, rows: read.rows.filter((r) => (r[0] ?? "").toLowerCase().includes(filter.toLowerCase())) };
  const row = read.rows.find((r) => r[0] === chosen);
  return (
    <>
      <label className="field">
        <span>Filter the settings</span>
        <input
          value={filter}
          onChange={(e) => {
            setFilter(e.target.value);
          }}
        />
      </label>
      {row !== undefined && <SettingEditor key={chosen} connection={connection} row={row} onAct={onAct} />}
      <RowsTable
        read={shown}
        label="Settings"
        acts={(r) => (
          <button
            type="button"
            onClick={() => {
              setChosen(r[0] ?? null);
            }}
          >
            Change…
          </button>
        )}
      />
    </>
  );
}
