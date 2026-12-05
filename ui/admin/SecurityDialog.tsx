/**
 * The dialogs of users, roles and privileges (RULES.md D57): a user made,
 * a password changed, a role made, a role granted or revoked, and a
 * table's privileges granted or revoked. Each act's statement is written
 * by the backend and run through the connection's guards; a password is
 * sent once and kept nowhere. A grant or revoke the session's standing or
 * the table's privileges do not allow is withheld with its tip (D82); the
 * managed policy may turn the acts off, which the dialog says above its
 * buttons (D84).
 */
import { useEffect, useState } from "react";
import type { Act, Privilege } from "../ipc/admin";
import { tableKey } from "../explorer/catalogState";
import { show } from "../state/actions";
import { loadTable } from "../state/catalog";
import { useStore, useStudio } from "../state/store";
import { Modal } from "../shell/Modal";
import { Acts, Field, Tick } from "./forms";
import { OnObjectsForm } from "./OnObjectsForm";
import { StatementLogView } from "./StatementLogView";
import { type PrivilegeName, folded, grantWithheld, revokeWithheld, useStanding, withheld } from "./standing";

/** What a dialog of security is of. */
export type SecurityForm =
  | { readonly kind: "createUser" }
  | { readonly kind: "password"; readonly user: string }
  | { readonly kind: "createRole" }
  | { readonly kind: "grantRole"; readonly role: string; readonly grantee: string }
  | {
      readonly kind: "privileges";
      readonly table: string;
      readonly schema: string;
      readonly name: string;
    }
  | { readonly kind: "onObjects"; readonly schema: string }
  | { readonly kind: "statementLog"; readonly user: string };

/** The privileges of a table, each with its name. */
const PRIVILEGES: readonly (readonly [Privilege, PrivilegeName])[] = [
  ["select", "SELECT"],
  ["insert", "INSERT"],
  ["update", "UPDATE"],
  ["delete", "DELETE"],
  ["references", "REFERENCES"],
  ["trigger", "TRIGGER"],
];

/** A user made, or a user's password changed. */
function UserForm({ connection, user }: { readonly connection: number; readonly user: string | null }) {
  const [name, setName] = useState("");
  const [password, setPassword] = useState("");
  const [again, setAgain] = useState("");
  const ready = password !== "" && password === again && (user !== null || name.trim() !== "");
  const act: Act | null = !ready
    ? null
    : user === null
      ? { kind: "createUser", name: name.trim(), password }
      : { kind: "changePassword", name: user, password };
  return (
    <>
      {user === null ? <Field label="Name" value={name} onChange={setName} /> : <p>User {user}</p>}
      <Field label="Password" secret value={password} onChange={setPassword} />
      <Field label="Password again" secret value={again} onChange={setAgain} />
      {again !== "" && again !== password && <p className="hint">The passwords differ.</p>}
      <Acts connection={connection} acts={[[user === null ? "Create User" : "Change Password", act]]} />
    </>
  );
}

/** A role made. */
function RoleForm({ connection }: { readonly connection: number }) {
  const [name, setName] = useState("");
  return (
    <>
      <Field label="Name" value={name} onChange={setName} />
      <Acts
        connection={connection}
        acts={[["Create Role", name.trim() === "" ? null : { kind: "createRole", name: name.trim() }]]}
      />
    </>
  );
}

/** A role granted to, or revoked from, a user, a role or PUBLIC. */
function GrantRoleForm(props: { readonly connection: number; readonly role: string; readonly grantee: string }) {
  const [role, setRole] = useState(props.role);
  const [grantee, setGrantee] = useState(props.grantee);
  const [admin, setAdmin] = useState(false);
  const [cascade, setCascade] = useState(false);
  const ready = role.trim() !== "" && grantee.trim() !== "";
  const standing = useStanding(props.connection);
  const why = role.trim() === "" ? null : withheld(standing, "administer", folded(role));
  return (
    <>
      <Field label="Role" value={role} onChange={setRole} />
      <Field label="To or from (a user, a role, or PUBLIC)" value={grantee} onChange={setGrantee} />
      <Tick label="With admin option" checked={admin} onChange={setAdmin} />
      <Tick label="Revoke with CASCADE" checked={cascade} onChange={setCascade} />
      <Acts
        connection={props.connection}
        acts={[
          ["Revoke", ready ? { kind: "revokeRole", role: role.trim(), grantee: grantee.trim(), cascade } : null, why],
          ["Grant", ready ? { kind: "grantRole", role: role.trim(), grantee: grantee.trim(), admin } : null, why],
        ]}
      />
    </>
  );
}

/**
 * The privileges on table `name` of `schema` the session sees, read with
 * the table's catalog as it opens (D33), and the session's current user,
 * who grants and revokes; null
 * until read.
 */
function usePrivileges(connection: number, schema: string, name: string) {
  const store = useStore();
  useEffect(() => {
    void loadTable(store, connection, schema, name);
  }, [store, connection, schema, name]);
  const held = useStudio((s) => s.catalogs[connection]?.tables[tableKey(schema, name)]?.privileges ?? null);
  const user = useStudio((s) => s.open.find((c) => c.id === connection)?.session.user ?? "");
  return { held, user };
}

/** The privileges ticked. */
function Chosen(props: {
  readonly chosen: readonly Privilege[];
  readonly onChange: (c: readonly Privilege[]) => void;
}) {
  const { chosen } = props;
  return (
    <fieldset>
      <legend>Privileges</legend>
      {PRIVILEGES.map(([p, name]) => (
        <Tick
          key={p}
          label={name}
          checked={chosen.includes(p)}
          onChange={(on) => {
            props.onChange(on ? [...chosen, p] : chosen.filter((c) => c !== p));
          }}
        />
      ))}
    </fieldset>
  );
}

/** A table's privileges granted or revoked. */
function PrivilegesForm(props: {
  readonly connection: number;
  readonly table: string;
  readonly schema: string;
  readonly name: string;
}) {
  const { held, user } = usePrivileges(props.connection, props.schema, props.name);
  const [chosen, setChosen] = useState<readonly Privilege[]>(["select"]);
  const [grantee, setGrantee] = useState("");
  const [option, setOption] = useState(false);
  const [cascade, setCascade] = useState(false);
  const ready = chosen.length > 0 && grantee.trim() !== "";
  const g = grantee.trim();
  const names = PRIVILEGES.filter(([p]) => chosen.includes(p)).map(([, n]) => n);
  const grantWhy = chosen.length === 0 ? null : grantWithheld(held, user, names);
  const revokeWhy = !ready ? null : revokeWithheld(held, user, names, g);
  return (
    <>
      <Chosen chosen={chosen} onChange={setChosen} />
      <Field label="To or from (a user, a role, or PUBLIC)" value={grantee} onChange={setGrantee} />
      <Tick label="With grant option" checked={option} onChange={setOption} />
      <Tick label="Revoke with CASCADE" checked={cascade} onChange={setCascade} />
      <Acts
        connection={props.connection}
        acts={[
          [
            "Revoke",
            ready ? { kind: "revokePrivileges", privileges: chosen, table: props.table, grantee: g, cascade } : null,
            revokeWhy,
          ],
          [
            "Grant",
            ready
              ? { kind: "grantPrivileges", privileges: chosen, table: props.table, grantee: g, grantOption: option }
              : null,
            grantWhy,
          ],
        ]}
      />
    </>
  );
}

/** The title of `form`'s dialog. */
function titleOf(form: SecurityForm): string {
  switch (form.kind) {
    case "createUser":
      return "New User";
    case "password":
      return "Change Password";
    case "createRole":
      return "New Role";
    case "grantRole":
      return "Grant or Revoke a Role";
    case "privileges":
      return `Privileges on ${form.schema}.${form.name}`;
    case "onObjects":
      return "Grant or Revoke on All or Future Objects";
    case "statementLog":
      return `Statement Log of ${form.user}`;
  }
}

/** The dialog of `form`, on `connection`. */
export function SecurityDialog({ connection, form }: { readonly connection: number; readonly form: SecurityForm }) {
  const store = useStore();
  const open = useStudio((s) => s.open.some((c) => c.id === connection));
  const body = () => {
    switch (form.kind) {
      case "createUser":
        return <UserForm connection={connection} user={null} />;
      case "password":
        return <UserForm connection={connection} user={form.user} />;
      case "createRole":
        return <RoleForm connection={connection} />;
      case "grantRole":
        return <GrantRoleForm connection={connection} role={form.role} grantee={form.grantee} />;
      case "privileges":
        return <PrivilegesForm connection={connection} table={form.table} schema={form.schema} name={form.name} />;
      case "onObjects":
        return <OnObjectsForm connection={connection} schema={form.schema} />;
      case "statementLog":
        return <StatementLogView connection={connection} user={form.user} />;
    }
  };
  return (
    <Modal
      title={titleOf(form)}
      onClose={() => {
        show(store, null);
      }}
    >
      {open ? body() : <p className="hint">The connection is closed.</p>}
    </Modal>
  );
}
