/**
 * The commands of a watched query (RULES.md D80): watch the result the
 * active worksheet shows, stop, and pause or resume, of the Worksheet
 * menu and the palette, of no key by default.
 */
import { pauseShown, stopShown, watchingShown, watchShown } from "../state/watching";
import type { Command } from "./commands";

/** The watch's commands, in the order the palette lists them. */
export const WATCH_COMMANDS: readonly Command[] = [
  {
    id: "worksheet.watch",
    title: "Watch Query",
    category: "Worksheet",
    icon: "watch",
    enabled: ({ store }) => store.current().activeWorksheet !== null,
    run: ({ store }) => watchShown(store),
  },
  {
    id: "worksheet.pauseWatch",
    title: "Pause or Resume Watching",
    category: "Worksheet",
    icon: "pauseWatch",
    enabled: ({ store }) => watchingShown(store),
    run: ({ store }) => {
      pauseShown(store);
    },
  },
  {
    id: "worksheet.stopWatch",
    title: "Stop Watching",
    category: "Worksheet",
    icon: "watch",
    enabled: ({ store }) => watchingShown(store),
    run: ({ store }) => {
      stopShown(store);
    },
  },
];
