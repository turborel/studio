/**
 * Links of Studio's scheme, `turborel-studio` (RULES.md D66, D75), that the
 * platform opened Studio by: an invitation's or a connection's, read by the
 * backend and told as the event `link`, or taken as Studio starts.
 */
import { invoke } from "@tauri-apps/api/core";
import type { ConnectionSpec } from "./connections";
import type { LinkView } from "./live";

/** What a connection's link holds, as its confirmation shows it. */
export interface ConnectLinkView {
  /** The settings it gives, each a field of the connection dialog; one it does not give is null. */
  readonly spec: { readonly [K in keyof ConnectionSpec]-?: string | null };
  /** The servers, each `host:port`, in the order they are tried. */
  readonly hosts: readonly string[];
  readonly user: string;
  /** The TLS mode the connection uses. */
  readonly tlsMode: string;
  /** Whether the link named the TLS mode, rather than leaving Studio's, verify-full. */
  readonly tlsNamed: boolean;
}

/** What an invitation's link came to: what it holds, or why it is refused. */
export type InvitationOpened =
  { readonly kind: "invitation"; readonly link: LinkView } | { readonly kind: "refused"; readonly why: string };

/** What a connection's link came to: what it holds, or why it is refused. */
export type ConnectionOpened =
  | { readonly kind: "connection"; readonly link: ConnectLinkView }
  | { readonly kind: "connectionRefused"; readonly why: string };

/** What a link the platform opened Studio by came to. */
export type LinkOpened = InvitationOpened | ConnectionOpened;

/** The link the platform last opened Studio by, taken, if one is waiting. */
export function takeLink(): Promise<LinkOpened | null> {
  return invoke<LinkOpened | null>("take_link");
}
