/**
 * The links Studio is opened by (RULES.md D66, D75): an invitation's opens
 * the join dialog filled in, a connection's its confirmation; nothing joins
 * or connects until the user says.
 */
import type { ConnectionSpec } from "../ipc/connections";
import { type ConnectLinkView, type LinkOpened, takeLink as takeWaiting } from "../ipc/links";
import type { Store } from "../state/store";

/** Shows what `opened`, a link the platform opened Studio by, holds, in its dialog. */
export function linkOpened(store: Store, opened: LinkOpened): void {
  store.update((now) => ({
    ...now,
    dialog:
      opened.kind === "connection" || opened.kind === "connectionRefused"
        ? { kind: "connectLink", opened }
        : { kind: "liveJoin", opened },
  }));
}

/** Shows the link the platform started Studio by, if one waits. */
export async function takeLink(store: Store): Promise<void> {
  const opened = await takeWaiting().catch(() => null);
  if (opened !== null) {
    linkOpened(store, opened);
  }
}

/** The settings a connection's link gives, those it does not left out. */
export function specOfLink(link: ConnectLinkView): ConnectionSpec {
  const spec: Record<string, string> = {};
  for (const [field, value] of Object.entries(link.spec)) {
    if (value !== null) {
      spec[field] = value;
    }
  }
  return spec;
}
