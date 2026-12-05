/**
 * Slower statements (RULES.md D78): each statement whose calls over the
 * last 5 minutes before the second shown took 3 times their mean before,
 * said in plain words, with buttons choosing the second it slowed and its
 * slowest second on the timeline. Found by the backend of the seconds it
 * recorded, with no query of the server. Texts are the server's, shown as
 * text (R-UI-4).
 */
import { useEffect, useState } from "react";
import { activityAlerts, type Alert, type Source } from "../ipc/activity";
import { isStudioError } from "../state/actions";
import { asOf, MIN_CALLS, percentilesSaid, RECENT_MINUTES, SLOWER, told } from "./alerts";
import { clock } from "./Timeline";

/** An alert: what got slower, the percentiles of its calls, who ran it, and the seconds to go to. */
function Told({ alert, onChoose }: { readonly alert: Alert; readonly onChoose: (at: number) => void }) {
  const percentiles = percentilesSaid(alert);
  return (
    <li className="activity-alert">
      <p className="activity-text">{told(alert)}</p>
      {percentiles !== null && <p>{percentiles}</p>}
      <p className="hint">Run by {alert.user}.</p>
      <div className="activity-controls">
        <button
          type="button"
          onClick={() => {
            onChoose(alert.slowedAt);
          }}
        >
          Show {clock(alert.slowedAt)}, When It Slowed
        </button>
        <button
          type="button"
          onClick={() => {
            onChoose(alert.slowestAt);
          }}
        >
          Show {clock(alert.slowestAt)}, Its Slowest Second
        </button>
      </div>
    </li>
  );
}

/** The slower statements of `source` up to the second `at`, asked each 5 seconds while `live`. */
export function AlertsView(props: {
  readonly source: Source;
  readonly at: number;
  readonly live: boolean;
  readonly onChoose: (at: number) => void;
}) {
  const [read, setRead] = useState<readonly Alert[] | string | null>(null);
  const connection = props.source.kind === "connection" ? props.source.connection : null;
  const when = asOf(props.at, props.live);
  useEffect(() => {
    let current = true;
    const from: Source = connection === null ? { kind: "file" } : { kind: "connection", connection };
    activityAlerts(from, when).then(
      (alerts) => {
        if (current) {
          setRead(alerts);
        }
      },
      (thrown: unknown) => {
        if (current) {
          setRead(isStudioError(thrown) ? thrown.message : String(thrown));
        }
      },
    );
    return () => {
      current = false;
    };
  }, [connection, when]);
  return (
    <section className="activity-alerts" aria-label="Slower statements">
      <h4>Slower statements</h4>
      {read === null ? null : typeof read === "string" ? (
        <p className="hint">{read}</p>
      ) : read.length === 0 ? (
        <p className="hint">
          No statement got {SLOWER} times slower over the last {RECENT_MINUTES} minutes than before, of those run{" "}
          {MIN_CALLS} times on each side.
        </p>
      ) : (
        <ul className="activity-alert-list">
          {read.map((a) => (
            <Told key={`${a.id}.${a.user}`} alert={a} onChoose={props.onChoose} />
          ))}
        </ul>
      )}
    </section>
  );
}
