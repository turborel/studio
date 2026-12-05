/**
 * The parts every dialog of administration shares (RULES.md D57, D82,
 * D84): a field of text or a password, a box ticked, and the buttons of
 * its acts, each run through the guards by `runAct`, withheld with its tip
 * where the standing does not allow it, turned off, saying so, where the
 * managed policy locks the acts off.
 */
import { useId, useState } from "react";
import type { Act } from "../ipc/admin";
import { show } from "../state/actions";
import { useStore, useStudio } from "../state/store";
import { LOCKED, lockedProps } from "../shell/Locked";
import { runAct } from "./admin";

/** A field of text, or of a password. */
export function Field(props: {
  readonly label: string;
  readonly value: string;
  readonly onChange: (v: string) => void;
  readonly secret?: boolean;
}) {
  return (
    <label className="field">
      <span>{props.label}</span>
      <input
        type={props.secret === true ? "password" : "text"}
        autoComplete="off"
        value={props.value}
        onChange={(e) => {
          props.onChange(e.target.value);
        }}
      />
    </label>
  );
}

/** A box ticked or not. */
export function Tick(props: {
  readonly label: string;
  readonly checked: boolean;
  readonly onChange: (on: boolean) => void;
}) {
  return (
    <label className="check">
      <input
        type="checkbox"
        checked={props.checked}
        onChange={(e) => {
          props.onChange(e.target.checked);
        }}
      />
      <span>{props.label}</span>
    </label>
  );
}

/** A button of the dialog's: its name, its act or null while not ready, and why the standing withholds it, if it does. */
export type ActButton = readonly [string, Act | null, (string | null)?];

/** A button of an act: off until ready; withheld with its tip, still focused, if the standing does not allow it. */
function ActOf({ button, act }: { readonly button: ActButton; readonly act: (a: Act) => void }) {
  const [name, a, why = null] = button;
  const tip = useId();
  return (
    <>
      <button
        type="button"
        disabled={a === null && why === null}
        aria-disabled={why === null ? undefined : true}
        aria-describedby={why === null ? undefined : tip}
        onClick={() => {
          if (a !== null && why === null) {
            act(a);
          }
        }}
      >
        {name}
      </button>
      {why !== null && (
        <span id={tip} className="hint">
          {why}
        </span>
      )}
    </>
  );
}

/** The dialog's buttons, each an act, and what the last told; each turned off, saying so, where the managed policy locks the acts off (D84). */
export function Acts(props: { readonly connection: number; readonly acts: readonly ActButton[] }) {
  const store = useStore();
  const [told, setTold] = useState("");
  const locked = !useStudio((s) => s.policy.adminActs);
  const tip = useId();
  const close = () => {
    show(store, null);
  };
  const act = async (a: Act) => {
    const outcome = await runAct(store, props.connection, a);
    if (outcome.kind === "done") {
      close();
    } else if (outcome.kind === "failed") {
      setTold(outcome.why);
    }
  };
  return (
    <>
      {told !== "" && <p role="status">{told}</p>}
      {locked && (
        <p id={tip} className="locked-note">
          {LOCKED}
        </p>
      )}
      <div className="dialog-buttons">
        <button type="button" onClick={close}>
          Cancel
        </button>
        {props.acts.map((button) =>
          locked ? (
            <button key={button[0]} type="button" {...lockedProps(tip)}>
              {button[0]}
            </button>
          ) : (
            <ActOf key={button[0]} button={button} act={(a) => void act(a)} />
          ),
        )}
      </div>
    </>
  );
}
