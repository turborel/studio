/**
 * Recording a connection's activity (RULES.md D76): begun and ended as the
 * user asks, each recorded connection read each second while the window is
 * shown and each 10 seconds while it is hidden, one second at a time, so a
 * read never overlaps the one before; saved and opened through the
 * platform's dialogs.
 */
import { useEffect } from "react";
import { activityOpen, activitySample, activitySave, activityStart, activityStop, activityView } from "../ipc/activity";
import { attempt, isStudioError } from "../state/actions";
import { windowShown } from "../state/shown";
import type { Store } from "../state/store";
import { HIDDEN_MS, kept, type Recorded, SAMPLE_MS } from "./state";

/** `store` with `connection`'s recording changed by `change`, if it is recorded. */
function changeRecorded(store: Store, connection: number, change: (r: Recorded) => Recorded | null): void {
  store.update((now) => {
    const recorded = now.activity.recorded[connection];
    if (recorded === undefined) {
      return now;
    }
    const rest = Object.fromEntries(Object.entries(now.activity.recorded).filter(([c]) => Number(c) !== connection));
    const changed = change(recorded);
    return {
      ...now,
      activity: { ...now.activity, recorded: changed === null ? rest : { ...rest, [connection]: changed } },
    };
  });
}

/** Begins recording `connection`'s activity, named `name`, or takes up the recording the backend goes on with. */
export async function startRecording(store: Store, connection: number, name: string): Promise<void> {
  await attempt(store, async () => {
    await activityStart(connection);
    const view = await activityView({ kind: "connection", connection }, name);
    const recorded: Recorded = { name, sources: view.sources, points: view.points, told: null };
    store.update((now) => ({
      ...now,
      activity: { ...now.activity, recorded: { ...now.activity.recorded, [connection]: recorded } },
    }));
  });
}

/** Ends `connection`'s recording, its points let go. */
export async function stopRecording(store: Store, connection: number): Promise<void> {
  changeRecorded(store, connection, () => null);
  await attempt(store, () => activityStop(connection));
}

/** Reads a second of each connection recorded, one after another; a connection closed is recorded no more. */
export async function sampleRecorded(store: Store): Promise<void> {
  for (const key of Object.keys(store.current().activity.recorded)) {
    const connection = Number(key);
    if (!store.current().open.some((c) => c.id === connection)) {
      changeRecorded(store, connection, () => null);
      continue;
    }
    try {
      const point = await activitySample(connection);
      changeRecorded(store, connection, (r) => ({ ...r, points: kept(r.points, point), told: null }));
    } catch (thrown: unknown) {
      const told = isStudioError(thrown) ? thrown.message : String(thrown);
      changeRecorded(store, connection, (r) => ({ ...r, told }));
    }
  }
}

/** How long to wait before the next second: longer while the window is minimised or hidden (RULES.md D81). */
export function nextDelay(store: Store): number {
  return windowShown(store) ? SAMPLE_MS : HIDDEN_MS;
}

/** Reads each recorded connection's seconds while the window lives, the next asked only once the last is read. */
export function useActivityRecording(store: Store): void {
  useEffect(() => {
    let timer: ReturnType<typeof setTimeout> | null = null;
    let live = true;
    const next = () => {
      timer = setTimeout(() => {
        void sampleRecorded(store).finally(() => {
          if (live) {
            next();
          }
        });
      }, nextDelay(store));
    };
    next();
    return () => {
      live = false;
      if (timer !== null) {
        clearTimeout(timer);
      }
    };
  }, [store]);
}

/** Saves `connection`'s recording to a file the user chooses. */
export async function saveRecording(store: Store, connection: number): Promise<string | null> {
  const recorded = store.current().activity.recorded[connection];
  if (recorded === undefined) {
    return null;
  }
  return (await attempt(store, () => activitySave(connection, recorded.name))) ?? null;
}

/** Opens a recording of a file the user chooses, to be shown in place of the connection's. */
export async function openRecording(store: Store): Promise<boolean> {
  const view = await attempt(store, () => activityOpen());
  if (view === undefined || view === null) {
    return false;
  }
  store.update((now) => ({ ...now, activity: { ...now.activity, opened: view } }));
  return true;
}

/** Closes the recording opened of a file. */
export function closeOpened(store: Store): void {
  store.update((now) => ({ ...now, activity: { ...now.activity, opened: null } }));
}
