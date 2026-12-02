/**
 * Live Sessions' commands (RULES.md D56): show the panel, present, join,
 * share the active worksheet, end or leave the session, its records and
 * its settings.
 */
import { endSession, leave, present, toggleShared } from "../live/live";
import { show } from "../state/actions";
import type { Command } from "./commands";

/** Live Sessions' commands, in the order the palette lists them. */
export const LIVE_COMMANDS: readonly Command[] = [
  {
    id: "live.open",
    icon: "present",
    title: "Live Session",
    category: "Live",
    enabled: () => true,
    run: ({ showPanel }) => {
      showPanel?.("live");
    },
  },
  {
    id: "live.present",
    icon: "present",
    title: "Present",
    category: "Live",
    enabled: ({ store }) => store.current().live.status.hosted === null && store.current().live.status.joined === null,
    run: async ({ store, showPanel }) => {
      showPanel?.("live");
      await present(store);
    },
  },
  {
    id: "live.join",
    icon: "joinSession",
    title: "Join…",
    category: "Live",
    enabled: ({ store }) => store.current().live.status.hosted === null && store.current().live.status.joined === null,
    run: ({ store, showPanel }) => {
      showPanel?.("live");
      show(store, { kind: "liveJoin" });
    },
  },
  {
    id: "live.share",
    icon: "shared",
    title: "Share Worksheet in Live Session",
    category: "Live",
    enabled: ({ store }) => store.current().activeWorksheet !== null,
    run: ({ store }) => {
      const id = store.current().activeWorksheet;
      if (id !== null) {
        toggleShared(store, id);
      }
    },
  },
  {
    id: "live.end",
    title: "End Session",
    category: "Live",
    enabled: ({ store }) => store.current().live.status.hosted !== null,
    run: ({ store }) => endSession(store),
  },
  {
    id: "live.leave",
    title: "Leave Session",
    category: "Live",
    enabled: ({ store }) => store.current().live.status.joined !== null,
    run: ({ store }) => leave(store),
  },
  {
    id: "live.records",
    icon: "history",
    title: "Session Records…",
    category: "Live",
    enabled: () => true,
    run: ({ store }) => {
      show(store, { kind: "liveRecords" });
    },
  },
  {
    id: "live.settings",
    icon: "settings",
    title: "Live Sessions Settings…",
    category: "Live",
    enabled: () => true,
    run: ({ store }) => {
      show(store, { kind: "liveSettings" });
    },
  },
];
