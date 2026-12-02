/**
 * The workspace views' commands (RULES.md D83, D30): one of each view,
 * which switches to it in one click from the View menu, the palette or a
 * key bound to it; and the part each command of a panel a view may hide
 * is of, so it stays reachable and says which view shows it.
 */
import type { ViewName, ViewPart } from "../ipc/preferences";
import type { StudioState } from "../state/store";
import { activeView, chooseView, holds, VIEW_NAMES, VIEWS } from "../shell/views";
import type { Command } from "./commands";

/** The part each command of a panel, or of a part within one, is of. */
export const COMMAND_PARTS: Readonly<Record<string, ViewPart>> = {
  "admin.monitor": "monitor",
  "assistant.open": "assistant",
  "live.open": "live",
  "live.present": "live",
  "live.join": "live",
  "debug.open": "debugger",
  "model.new": "model",
  "model.open": "model",
  "model.importDdl": "model",
  "worksheet.explain": "plan",
  "worksheet.explainAnalyze": "plan",
};

/** The part command `id` is of, if the view that applies hides it. */
export function hiddenPart(now: StudioState, id: string): ViewPart | undefined {
  const part = COMMAND_PARTS[id];
  return part === undefined || holds(now, part) ? undefined : part;
}

/** The command that switches to view `view`. */
function viewCommand(view: ViewName): Command {
  return {
    id: `view.${view}`,
    title: `Workspace View: ${VIEW_NAMES[view]}`,
    category: "View",
    icon: "layout",
    enabled: ({ store }) => activeView(store.current()).view !== view,
    run: ({ store }) => chooseView(store, view),
  };
}

/** The views' commands, in the order the palette lists them. */
export const VIEW_COMMANDS: readonly Command[] = VIEWS.map(viewCommand);
