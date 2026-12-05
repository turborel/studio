/**
 * A connection's client certificate held in memory (RULES.md D85,
 * R-SEC-1): from the files its settings name, the keychain, where it is
 * imported from files once, or a credential helper, a command run as the
 * connection is made that prints the user, certificate, key, URI and when
 * they expire. What the certificate says is shown, its subject and until
 * when it holds; never its key.
 */
import { useEffect, useState } from "react";
import { clientIdentity, forgetClientIdentity, importClientIdentity, type IdentityView } from "../ipc/saved";
import { attempt } from "../state/actions";
import { useStore } from "../state/store";
import type { ConnectionForm } from "./connectionForm";

/** Where a client certificate comes from, as the dialog names each. */
const SOURCES = [
  ["files", "The files named above"],
  ["keychain", "Kept in the keychain"],
  ["helper", "A credential helper"],
] as const;

/** What `view` says, in words. */
export function described(view: IdentityView): string {
  return `${view.subject}, valid until ${view.notAfter}`;
}

/** The client certificate's source, and what the one held says, of `form`. */
export function ClientIdentity({
  form,
  set,
}: {
  readonly form: ConnectionForm;
  readonly set: (change: Partial<ConnectionForm>) => void;
}) {
  const store = useStore();
  const [view, setView] = useState<IdentityView | null>(null);
  const saved = form.id !== "";
  useEffect(() => {
    if (saved && form.identityFrom !== "files") {
      void attempt(store, () => clientIdentity(form.id)).then((v) => {
        setView(v ?? null);
      });
    }
  }, [store, saved, form.id, form.identityFrom]);
  return (
    <>
      <label className="field">
        <span>Client certificate from</span>
        <select
          value={form.identityFrom}
          onChange={(e) => {
            set({ identityFrom: e.target.value as ConnectionForm["identityFrom"] });
          }}
        >
          {SOURCES.map(([value, label]) => (
            <option key={value} value={value}>
              {label}
            </option>
          ))}
        </select>
      </label>
      {form.identityFrom === "keychain" && <Kept id={form.id} view={view} setView={setView} />}
      {form.identityFrom === "helper" && <Helper form={form} set={set} view={view} />}
    </>
  );
}

/** The credential helper's command of `form`, and what it last gave. */
function Helper({
  form,
  set,
  view,
}: {
  readonly form: ConnectionForm;
  readonly set: (change: Partial<ConnectionForm>) => void;
  readonly view: IdentityView | null;
}) {
  return (
    <>
      <label className="field">
        <span>Credential helper</span>
        <input
          value={form.helperCommand}
          placeholder="db-credentials --role reader"
          spellCheck={false}
          onChange={(e) => {
            set({ helperCommand: e.target.value });
          }}
        />
      </label>
      <p className="hint">
        {view === null
          ? "Run as the connection is made; it prints JSON of user, certificate, key, url and expires."
          : `Last given: ${described(view)}.`}
      </p>
    </>
  );
}

/** The certificate the keychain keeps of saved connection `id`: imported, shown and forgotten. */
function Kept({
  id,
  view,
  setView,
}: {
  readonly id: string;
  readonly view: IdentityView | null;
  readonly setView: (view: IdentityView | null) => void;
}) {
  const store = useStore();
  if (id === "") {
    return <p className="hint">Save the connection first, then import its certificate and key.</p>;
  }
  return (
    <div>
      <p className="hint">
        {view === null ? "The keychain keeps no certificate of this connection." : described(view)}
      </p>
      <button
        type="button"
        onClick={() =>
          void attempt(store, () => importClientIdentity(id)).then((v) => {
            if (v !== undefined && v !== null) {
              setView(v);
            }
          })
        }
      >
        Import from Files…
      </button>
      {view !== null && (
        <button
          type="button"
          onClick={() =>
            void attempt(store, () => forgetClientIdentity(id)).then(() => {
              setView(null);
            })
          }
        >
          Forget
        </button>
      )}
    </div>
  );
}
