/**
 * The monitor's Activity tab (RULES.md D76): the active connection's
 * activity recorded as the user asks, its timeline followed live or paused
 * at a second, the sessions and statements behind the second chosen, and
 * the recording saved, or one opened of a file in its place; the slower
 * statements and the hot tables and indexes of that second (D78).
 */
import { useState } from "react";
import type { Point, RecordingView, Source, Sources } from "../ipc/activity";
import { useStanding, withheld } from "../admin/standing";
import { lower } from "../admin/views";
import { PolicyButton } from "../shell/Locked";
import { useStore, useStudio } from "../state/store";
import { AlertsView } from "./AlertsView";
import { DetailView } from "./DetailView";
import { HeatView } from "./HeatView";
import { closeOpened, openRecording, saveRecording, startRecording, stopRecording } from "./recording";
import { clock, nearest, Timeline } from "./Timeline";
import "./activity.css";

/** What the tab shows: the connection's recording, or the one opened. */
interface Shown {
  readonly source: Source;
  readonly name: string;
  readonly sources: Sources;
  readonly points: readonly Point[];
}

/** The second shown: the latest while live, else the one chosen, or the nearest kept. */
function shownPoint(points: readonly Point[], chosen: number | null): Point | null {
  return chosen === null ? (points[points.length - 1] ?? null) : nearest(points, chosen);
}

/** Save Recording…, and where it was saved. */
function Save({ connection, recording }: { readonly connection: number; readonly recording: boolean }) {
  const store = useStore();
  const [told, setTold] = useState("");
  return (
    <>
      <PolicyButton
        lock="activityRecordings"
        disabled={!recording}
        onClick={() =>
          void saveRecording(store, connection).then((path) => {
            setTold(path === null ? "" : `Saved as ${path}.`);
          })
        }
      >
        Save Recording…
      </PolicyButton>
      {told !== "" && <span role="status">{told}</span>}
    </>
  );
}

/** The buttons of the recording: begun or ended, live or paused, saved, and one opened. */
function Controls(props: {
  readonly connection: number;
  readonly name: string;
  readonly recording: boolean;
  readonly opened: RecordingView | null;
  readonly paused: boolean;
  readonly onLive: () => void;
}) {
  const store = useStore();
  return (
    <div className="activity-controls">
      {props.recording ? (
        <button type="button" onClick={() => void stopRecording(store, props.connection)}>
          Stop Recording
        </button>
      ) : (
        <button type="button" onClick={() => void startRecording(store, props.connection, props.name)}>
          Record Activity
        </button>
      )}
      <button type="button" disabled={!props.paused} onClick={props.onLive}>
        Follow Live
      </button>
      <Save connection={props.connection} recording={props.recording} />
      <button type="button" onClick={() => void openRecording(store)}>
        Open Recording…
      </button>
      {props.opened !== null && (
        <button
          type="button"
          onClick={() => {
            closeOpened(store);
          }}
        >
          Close {props.opened.name}
        </button>
      )}
    </div>
  );
}

/** What the recording keeps, said: how long, how often, and why its last second was not read. */
function Status({ shown, told }: { readonly shown: Shown; readonly told: string | null }) {
  const first = shown.points[0];
  const last = shown.points[shown.points.length - 1];
  const span =
    first === undefined || last === undefined
      ? "no second yet."
      : `${String(shown.points.length)} seconds over ${String(Math.round((last.at - first.at) / 60_000))} minutes, from ${clock(first.at)}. Studio reads a second each second, each 10 seconds while its window is hidden, and keeps an hour.`;
  return (
    <p className="hint" role="status">
      {shown.source.kind === "file" ? `The recording ${shown.name}, opened of a file` : `Recording ${shown.name}`}:{" "}
      {span}
      {told !== null && ` The last second could not be read: ${told}`}
    </p>
  );
}

/** What a session without MONITOR is told before and while it records: its own sessions alone, and what grants every one (RULES.md D82). */
function OwnSessions({ connection }: { readonly connection: number }) {
  const why = withheld(useStanding(connection), "monitor");
  return why === null ? null : (
    <p className="hint">
      You see your own sessions alone, and other users&apos; statements without their text: every one, {lower(why)}.
    </p>
  );
}

/** The Activity tab of `connection`. */
export function ActivityTab({ connection }: { readonly connection: number }) {
  const name = useStudio((s) => s.open.find((c) => c.id === connection)?.name ?? "");
  const recorded = useStudio((s) => s.activity.recorded[connection]);
  const opened = useStudio((s) => s.activity.opened);
  const [chosen, setChosen] = useState<number | null>(null);
  const shown: Shown | null =
    opened !== null
      ? { source: { kind: "file" }, name: opened.name, sources: opened.sources, points: opened.points }
      : recorded === undefined
        ? null
        : {
            source: { kind: "connection", connection },
            name: recorded.name,
            sources: recorded.sources,
            points: recorded.points,
          };
  const point = shown === null ? null : shownPoint(shown.points, chosen);
  return (
    <div className="activity">
      <Controls
        connection={connection}
        name={name}
        recording={recorded !== undefined}
        opened={opened}
        paused={chosen !== null}
        onLive={() => {
          setChosen(null);
        }}
      />
      <OwnSessions connection={connection} />
      {shown === null ? (
        <p className="hint">
          Record Activity reads this server&apos;s statements, sessions and waits each second on a connection of its
          own, and keeps the last hour, to follow live or go back to.
        </p>
      ) : (
        <>
          <Status shown={shown} told={opened === null ? (recorded?.told ?? null) : null} />
          <Timeline points={shown.points} sources={shown.sources} chosen={point} onChoose={setChosen} />
          {point !== null && (
            <AlertsView source={shown.source} at={point.at} live={chosen === null} onChoose={setChosen} />
          )}
          {point !== null && <HeatView source={shown.source} at={point.at} sources={shown.sources} />}
          {point !== null && <DetailView source={shown.source} at={point.at} progress={shown.sources.progress} />}
        </>
      )}
    </div>
  );
}
