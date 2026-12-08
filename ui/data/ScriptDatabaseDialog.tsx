/**
 * A database's script as the server writes it, SCRIPT DATABASE (RULES.md
 * D91): every object, privilege and setting of the database, or of one
 * schema, in an order that runs, with the tables' rows as INSERTs if
 * asked, saved where the platform's dialog chooses. Its passwords are
 * never written. The owner's or a holder of BACKUP's
 * ([DOC sql/statements/script-database.md DESCRIPTION]).
 */
import { useState } from "react";
import { saveDatabaseScript } from "../ipc/data";
import { useStanding, withheld } from "../admin/standing";
import { useStore } from "../state/store";
import { Modal } from "../shell/Modal";

/** What saving came to, in words. */
export function scriptSaid(saved: { readonly path: string; readonly statements: number } | null): string {
  return saved === null ? "" : `Saved ${String(saved.statements)} statements as ${saved.path}.`;
}

/** A choice of the script's, a box labelled `label`. */
function Choice(props: { readonly label: string; readonly on: boolean; readonly onOn: (on: boolean) => void }) {
  return (
    <label className="check">
      <input
        type="checkbox"
        checked={props.on}
        onChange={(e) => {
          props.onOn(e.target.checked);
        }}
      />
      {props.label}
    </label>
  );
}

/** Said of the archive's settings, left out of a whole database's script unless kept. */
export const ARCHIVE_NOTE =
  "The archive's settings, ARCHIVE.TARGET and the rest, are left out: run into another database, they would send its log to this one's archive.";

/** The dialog that saves connection `connection`'s database's script, of `schema` alone if given. */
export function ScriptDatabaseDialog(props: { readonly connection: number; readonly schema: string | null }) {
  const store = useStore();
  const why = withheld(useStanding(props.connection), "backup");
  const [data, setData] = useState(false);
  const [archive, setArchive] = useState(false);
  const [told, setTold] = useState("");
  const close = () => {
    store.update((now) => ({ ...now, dialog: null }));
  };
  const save = async () => {
    setTold("Writing the script…");
    try {
      setTold(scriptSaid(await saveDatabaseScript(props.connection, { schema: props.schema, data, archive })));
    } catch (thrown: unknown) {
      setTold(
        typeof thrown === "object" && thrown !== null && "message" in thrown ? String(thrown.message) : String(thrown),
      );
    }
  };
  const of = props.schema === null ? "the database" : `the schema ${props.schema}`;
  return (
    <Modal title={props.schema === null ? "Script Database" : `Script Schema ${props.schema}`} onClose={close}>
      <p>
        Saves the statements that make {of} again, as the server writes them: its objects, privileges and{" "}
        {props.schema === null ? "settings, users and roles" : "grants"}, in an order that runs, each by its owner.
        Passwords are never written; a user is made again to sign in by certificate until one is given.
      </p>
      <Choice label="With the tables' rows, as INSERT statements" on={data} onOn={setData} />
      {props.schema === null && (
        <>
          <p className="hint">{ARCHIVE_NOTE}</p>
          <Choice label="Keep the archive's settings" on={archive} onOn={setArchive} />
        </>
      )}
      {why !== null && <p className="hint">{why}</p>}
      {told !== "" && (
        <p className={told.startsWith("Saved") || told.startsWith("Writing") ? "hint" : "error"}>{told}</p>
      )}
      <div className="dialog-buttons">
        <button type="button" onClick={close}>
          Cancel
        </button>
        <button type="button" disabled={why !== null} onClick={() => void save()}>
          Save Script…
        </button>
      </div>
    </Modal>
  );
}
