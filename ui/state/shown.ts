/**
 * Whether the window is shown (RULES.md D81): neither minimised nor hidden,
 * as the backend tells of the window, and its page visible, as the webview
 * tells. What reads a server on a timer reads less while it is not.
 */
import { useEffect, useState } from "react";
import { type Store, useStudio } from "./store";

/** How often, at most, a view reads a server again while the window is not shown: each 10 seconds. */
export const HIDDEN_SECONDS = 10;

/** Whether `store`'s window is shown now: told shown by the backend, and its page visible. */
export function windowShown(store: Store): boolean {
  return store.current().windowShown && document.visibilityState === "visible";
}

/** Whether the window is shown, as it changes: the backend's word, and the page's visibility. */
export function useWindowShown(): boolean {
  const told = useStudio((s) => s.windowShown);
  const [visible, setVisible] = useState(document.visibilityState === "visible");
  useEffect(() => {
    const changed = () => {
      setVisible(document.visibilityState === "visible");
    };
    document.addEventListener("visibilitychange", changed);
    return () => {
      document.removeEventListener("visibilitychange", changed);
    };
  }, []);
  return told && visible;
}

/** The seconds between reads of a view read each `every` seconds, 0 for never: at least `HIDDEN_SECONDS` while the window is not shown. */
export function readEvery(every: number, shown: boolean): number {
  return every === 0 || shown ? every : Math.max(every, HIDDEN_SECONDS);
}
