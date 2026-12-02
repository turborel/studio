/**
 * The workspace view shown in the dock (RULES.md D83, D14): a panel the
 * view does not hold has its tab hidden, and a group of none it holds is
 * hidden whole; no panel is removed or moved, so the layout the user left
 * stays as it was, and comes back whole when a view holds it again.
 */
import type { DockviewApi, IDockviewPanel } from "dockview-react";
import type { ViewPart } from "../ipc/preferences";
import type { Store } from "../state/store";
import { activeView, heldParts, partOfPanel } from "./views";

/** Whether `panel` is held by a view of `held`: its part's, or of no part, as the Start panel and worksheets. */
function isHeld(panel: IDockviewPanel, held: ReadonlySet<ViewPart>): boolean {
  const part = partOfPanel(panel.api.component);
  return part === undefined || held.has(part);
}

/** The attribute set on the tab of a panel the view hides. */
export const HIDDEN_TAB = "data-hidden-by-view";

/**
 * Hides or shows `panel`'s tab: the dock's own tab element, which holds the
 * tab dockview renders for the panel, marked and set `display: none`, so
 * every webview hides the same tabs, with no selector it may not support.
 */
function showTab(panel: IDockviewPanel, shown: boolean): void {
  const tab = panel.view.tab.element.parentElement;
  if (tab !== null) {
    tab.toggleAttribute(HIDDEN_TAB, !shown);
    tab.style.display = shown ? "" : "none";
  }
}

/**
 * Shows in `api` the panels of `held` alone: each other's tab hidden, each
 * group of none hidden, the others shown, a group's active panel one it holds. A popout window's
 * group is left as it is, as the dock cannot hide one.
 */
export function applyView(api: DockviewApi, held: ReadonlySet<ViewPart>): void {
  for (const group of api.groups) {
    if (group.api.location.type === "popout") {
      continue;
    }
    const shown = group.panels.filter((p) => isHeld(p, held));
    for (const panel of group.panels) {
      showTab(panel, shown.includes(panel));
    }
    const visible = shown.length > 0;
    if (group.api.isVisible !== visible) {
      group.api.setVisible(visible);
    }
    const first = shown[0];
    const active = group.activePanel;
    if (first !== undefined && active !== undefined && !shown.includes(active)) {
      first.api.setActive();
    }
  }
}

/** Keeps `api` showing the view of `store` that applies, as it and the layout change: what stops it. */
export function keepView(api: DockviewApi, store: Store): () => void {
  let before = "";
  const apply = () => {
    const held = heldParts(activeView(store.current()));
    before = [...held].join(",");
    applyView(api, held);
  };
  apply();
  // The store changes often; the dock is shown anew only as the view does.
  const stop = store.subscribe(() => {
    if ([...heldParts(activeView(store.current()))].join(",") !== before) {
      apply();
    }
  });
  const changed = api.onDidLayoutChange(apply);
  return () => {
    stop();
    changed.dispose();
  };
}
