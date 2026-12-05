/**
 * The statements of a second running longer than `LONG_MS` (RULES.md
 * D77): each one's session, user and how long it has run, by the
 * database's clock of that second, so it counts up as the recording is
 * followed live; what it waits on, its text as text (R-UI-4), how far it
 * has gone, each step of its plan that counts its rows and each member's
 * part of a query spread over a replica group, where the server tells it
 * (D86), and Cancel Statement through the acts of administration (D57).
 */
import type { Detail, SessionAt } from "../ipc/activity";
import type { SessionAct } from "./BlockingTree";
import { duration, LONG_MS, longRunning, NEEDS_NEWER_SERVER, stepSaid } from "./sessions";

/** How far `session`'s statement has gone, each step; of a server that tells it (`told`), none said so. */
function Progress({ session, told }: { readonly session: SessionAt; readonly told: boolean }) {
  const steps = session.progress ?? [];
  if (steps.length === 0) {
    return told ? "No step that counts its rows yet." : "";
  }
  return (
    <ul className="activity-steps" aria-label={`Progress of session ${session.id}`}>
      {steps.map((p) => (
        <li key={`${String(p.node)}.${p.member ?? ""}`}>{stepSaid(p)}</li>
      ))}
    </ul>
  );
}

/** A statement running long, of `session`: cancelled by `act` if it may be. */
function Row({
  session: s,
  act,
  progress,
}: {
  readonly session: SessionAt;
  readonly act: SessionAct | null;
  readonly progress: boolean;
}) {
  return (
    <tr>
      <td>{s.id}</td>
      <td>{s.user ?? ""}</td>
      <td>{duration(s.statementMs ?? 0)}</td>
      <td>{s.waitingOn ?? ""}</td>
      <td className="activity-text">{s.text ?? ""}</td>
      <td>
        <Progress session={s} told={progress} />
      </td>
      {act !== null && (
        <td>
          <button
            type="button"
            onClick={() => {
              act("cancelConnection", Number(s.id));
            }}
          >
            Cancel Statement of Session {s.id}
          </button>
        </td>
      )}
    </tr>
  );
}

/** The statements of `detail` running long, each cancelled by `act` if it may be; how far each has gone if `progress`. */
export function LongStatements({
  detail,
  act,
  progress = false,
}: {
  readonly detail: Detail;
  readonly act: SessionAct | null;
  readonly progress?: boolean;
}) {
  const long = longRunning(detail);
  if (long.length === 0) {
    return <p className="hint">No statement had run for {duration(LONG_MS)} or longer.</p>;
  }
  return (
    <div className="monitor-table">
      <table className="details-table" aria-label="Statements running long">
        <thead>
          <tr>
            {[
              "Connection",
              "User",
              "Running for",
              "Waiting on",
              "Statement",
              "Progress",
              ...(act === null ? [] : ["Act"]),
            ].map((c) => (
              <th key={c} scope="col">
                {c}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {long.map((s) => (
            <Row key={s.id} session={s} act={act} progress={progress} />
          ))}
        </tbody>
      </table>
      {!progress && <p className="hint">{NEEDS_NEWER_SERVER}</p>}
    </div>
  );
}
