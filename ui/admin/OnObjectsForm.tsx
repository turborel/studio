/**
 * Privileges granted or revoked on all, or the future, tables, views or
 * sequences of a schema, of every schema, or of the schemas a user owns
 * (RULES.md D87, [DOC sql/statements/grant.md Privileges on a schema's
 * future objects]): written by the backend and run through the guards.
 * The privileges on future objects granted to or by the session are
 * listed beside it.
 */
import { useState } from "react";
import type { ObjectPrivilege, OnObjects, Scope } from "../ipc/admin";
import { useStudio } from "../state/store";
import { Acts, Field, Tick } from "./forms";

/** The privileges of each kind of object, each with its name. */
const PRIVILEGES: Readonly<Record<OnObjects["objects"], readonly (readonly [ObjectPrivilege, string])[]>> = {
  tables: [
    ["select", "SELECT"],
    ["insert", "INSERT"],
    ["update", "UPDATE"],
    ["delete", "DELETE"],
    ["references", "REFERENCES"],
    ["trigger", "TRIGGER"],
  ],
  views: [["select", "SELECT"]],
  sequences: [["usage", "USAGE"]],
};

/** Whether of the objects there now, or those created from now on. */
const WHEN = [
  ["future", "Those created from now on"],
  ["all", "Those there now"],
] as const;
/** The kinds of object. */
const KINDS = [
  ["tables", "Tables"],
  ["views", "Views"],
  ["sequences", "Sequences"],
] as const;
/** The schemas a grant may be of. */
const SCOPES = [
  ["schema", "A schema"],
  ["allSchemas", "Every schema"],
  ["ownedBy", "The schemas a user owns"],
] as const;

/** The scope of `of`, `schema` or `owner` its name. */
function scopeOf(of: Scope["of"], schema: string, owner: string): Scope | null {
  switch (of) {
    case "schema":
      return schema.trim() === "" ? null : { of, name: schema.trim() };
    case "allSchemas":
      return { of };
    case "ownedBy":
      return owner.trim() === "" ? null : { of, user: owner.trim() };
  }
}

/** The privileges on future objects granted to or by the session, as FUTURE_PRIVILEGES shows them. */
function FutureGranted({ connection }: { readonly connection: number }) {
  const future = useStudio((s) => s.catalogs[connection]?.security?.future ?? []);
  if (future.length === 0) {
    return <p className="hint">No privilege on future objects is granted to or by you.</p>;
  }
  return (
    <table className="details-table" aria-label="Privileges on future objects">
      <thead>
        <tr>
          {["Grantee", "Privilege", "Objects", "Of", "Grantor", "With grant option"].map((c) => (
            <th key={c} scope="col">
              {c}
            </th>
          ))}
        </tr>
      </thead>
      <tbody>
        {future.map((f) => (
          <tr key={`${f.grantor}.${f.grantee}.${f.scope}.${f.schema ?? f.owner ?? ""}.${f.objectType}.${f.privilege}`}>
            <td>{f.grantee}</td>
            <td>{f.privilege}</td>
            <td>{f.objectType}</td>
            <td>
              {f.scope === "SCHEMA"
                ? `schema ${f.schema ?? ""}`
                : f.scope === "ALL SCHEMAS"
                  ? "every schema"
                  : `schemas of ${f.owner ?? ""}`}
            </td>
            <td>{f.grantor}</td>
            <td>{f.grantable ? "YES" : "NO"}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

/** A labelled choice of `options`, each a value and what it says. */
function Choice<T extends string>(props: {
  readonly label: string;
  readonly value: T;
  readonly options: readonly (readonly [T, string])[];
  readonly onChange: (value: T) => void;
}) {
  return (
    <label className="field">
      <span>{props.label}</span>
      <select
        value={props.value}
        onChange={(e) => {
          props.onChange(e.target.value as T);
        }}
      >
        {props.options.map(([value, said]) => (
          <option key={value} value={value}>
            {said}
          </option>
        ))}
      </select>
    </label>
  );
}

/** The privileges of `offered`, those `picked` ticked. */
function Privileges(props: {
  readonly offered: readonly (readonly [ObjectPrivilege, string])[];
  readonly picked: readonly ObjectPrivilege[];
  readonly onPick: (picked: readonly ObjectPrivilege[]) => void;
}) {
  return (
    <fieldset>
      <legend>Privileges</legend>
      {props.offered.map(([p, name]) => (
        <Tick
          key={p}
          label={name}
          checked={props.picked.includes(p)}
          onChange={(on) => {
            props.onPick(on ? [...props.picked, p] : props.picked.filter((c) => c !== p));
          }}
        />
      ))}
    </fieldset>
  );
}

/** Privileges granted or revoked on all or future objects, of `schema` at first if one is given. */
export function OnObjectsForm({ connection, schema: first }: { readonly connection: number; readonly schema: string }) {
  const [future, setFuture] = useState(true);
  const [objects, setObjects] = useState<OnObjects["objects"]>("tables");
  const [scope, setScope] = useState<Scope["of"]>("schema");
  const [schema, setSchema] = useState(first);
  const [owner, setOwner] = useState("");
  const [grantee, setGrantee] = useState("");
  const [chosen, setChosen] = useState<readonly ObjectPrivilege[]>([]);
  const [option, setOption] = useState(false);
  const offered = PRIVILEGES[objects];
  const picked = chosen.filter((p) => offered.some(([o]) => o === p));
  const where = scopeOf(scope, schema, owner);
  const of =
    where === null || grantee.trim() === "" || picked.length === 0
      ? null
      : { privileges: picked, future, objects, scope: where, grantee: grantee.trim(), option };
  return (
    <>
      <Choice
        label="Objects"
        value={future ? "future" : "all"}
        options={WHEN}
        onChange={(w) => {
          setFuture(w === "future");
        }}
      />
      <Choice label="Of the kind" value={objects} options={KINDS} onChange={setObjects} />
      <Choice label="In" value={scope} options={SCOPES} onChange={setScope} />
      {scope === "schema" && <Field label="Schema" value={schema} onChange={setSchema} />}
      {scope === "ownedBy" && <Field label="Owner" value={owner} onChange={setOwner} />}
      <Privileges offered={offered} picked={picked} onPick={setChosen} />
      <Field label="Grantee (a user, a role or PUBLIC)" value={grantee} onChange={setGrantee} />
      <Tick label="With grant option, or revoke with CASCADE" checked={option} onChange={setOption} />
      <Acts
        connection={connection}
        acts={[
          ["Revoke", of === null ? null : { kind: "revokeOnObjects", ...of }],
          ["Grant", of === null ? null : { kind: "grantOnObjects", ...of }],
        ]}
      />
      <h4>Granted on future objects</h4>
      <FutureGranted connection={connection} />
    </>
  );
}
