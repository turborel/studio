/**
 * The monitor's sessions (RULES.md D57): each connection the server
 * serves, what it runs and waits on, cancelled or ended, and the
 * attributes its client gave; ending and cancelling, and the attributes,
 * the owner's alone, withheld with their tip by the session's standing,
 * and every session's row told as MONITOR's (D82); the acts say so where
 * they stand while the managed policy turns them off (D84).
 */
import { useState } from "react";
import { PolicyButton } from "../shell/Locked";
import { useStore } from "../state/store";
import { runAct } from "./admin";
import { useStanding, withheld } from "./standing";
import { RowsTable, ViewTable, Withheld, lower, useView } from "./views";
import { Waits } from "./Waits";

/** A session's acts: its statement cancelled, its connection ended. */
function SessionActs(props: {
  readonly row: readonly (string | null)[];
  readonly onAct: (kind: "cancelConnection" | "endConnection", id: number) => void;
}) {
  const id = Number(props.row[0]);
  return (
    <>
      <PolicyButton
        lock="adminActs"
        disabled={props.row[4] !== "RUNNING"}
        onClick={() => {
          props.onAct("cancelConnection", id);
        }}
      >
        Cancel Statement
      </PolicyButton>
      <PolicyButton
        lock="adminActs"
        className="danger"
        onClick={() => {
          props.onAct("endConnection", id);
        }}
      >
        End Connection
      </PolicyButton>
    </>
  );
}

/** What the standing withholds of the sessions, each with what grants it. */
function Notes({ every, ends }: { readonly every: string | null; readonly ends: string | null }) {
  return (
    <>
      {every !== null && <p className="hint">You see your own sessions: every session&apos;s, {lower(every)}.</p>}
      {ends !== null && <p className="hint">Cancel Statement and End Connection: {lower(ends)}.</p>}
    </>
  );
}

/** The sessions, each cancelled or ended, and their clients' attributes. */
export function Sessions({
  connection,
  tick,
  onAct,
}: {
  readonly connection: number;
  readonly tick: number;
  readonly onAct: () => void;
}) {
  const store = useStore();
  const standing = useStanding(connection);
  const sessions = useView(connection, "connections", tick);
  const [told, setTold] = useState("");
  const ends = withheld(standing, "userAdmin");
  const every = withheld(standing, "monitor");
  const act = (kind: "cancelConnection" | "endConnection", id: number) =>
    void runAct(store, connection, { kind, id }).then((outcome) => {
      setTold(outcome.kind === "failed" ? outcome.why : "");
      onAct();
    });
  return (
    <>
      {told !== "" && <p role="status">{told}</p>}
      <Notes every={every} ends={ends} />
      {typeof sessions === "object" && sessions !== null && !sessions.absent && (
        <Waits
          sessions={sessions}
          end={
            ends === null
              ? (id) => {
                  act("endConnection", id);
                }
              : null
          }
        />
      )}
      <RowsTable
        read={sessions}
        label="Sessions"
        {...(ends === null ? { acts: (row: readonly (string | null)[]) => <SessionActs row={row} onAct={act} /> } : {})}
      />
      <h4>Attributes of the clients</h4>
      {ends === null ? (
        <ViewTable connection={connection} tick={tick} view="connectionAttributes" name="Attributes" />
      ) : (
        <Withheld why={ends} />
      )}
    </>
  );
}
