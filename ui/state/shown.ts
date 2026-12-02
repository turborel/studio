/**
 * Whether the window is shown (RULES.md D81): neither minimised nor hidden,
 * as the backend tells of the window, and its page visible, as the webview
 * tells. What reads a server on a timer reads less while it is not.
 */
import type { Store } from "./store";

/** Whether `store`'s window is shown now: told shown by the backend, and its page visible. */
export function windowShown(store: Store): boolean {
  return store.current().windowShown && document.visibilityState === "visible";
}
