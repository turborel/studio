/**
 * The commands of saved connections (RULES.md D28, R-SEC-1). The front end
 * is told whether a password is saved, never the password; one typed goes
 * one way, to the backend.
 */
import { invoke } from "@tauri-apps/api/core";
import type { ObjectRef } from "./catalog";
import type { ConnectionSpec, Environment, Opened } from "./connections";
import type { WorkspaceView } from "./preferences";

/** An embedded database a saved connection opens: its folder, and where its keys are, never a key (RULES.md D59). */
export interface SavedEmbedded {
  readonly directory: string;
  readonly keys: string | null;
  readonly checksumKey: string | null;
  readonly pluginDirectories: string | null;
  readonly user: string | null;
}

/** A saved connection. */
export interface SavedConnection {
  readonly id: string;
  readonly name: string;
  readonly folder: readonly string[];
  readonly spec: ConnectionSpec;
  readonly environment: Environment;
  readonly colour: string | null;
  readonly readOnly: boolean;
  readonly pinned: boolean;
  readonly favourites: readonly ObjectRef[];
  /** The embedded database it opens, in place of a server. */
  readonly embedded?: SavedEmbedded | null;
  /** Its own workspace view, in place of the settings' default (RULES.md D83). */
  readonly workspaceView?: WorkspaceView | null;
  /** Where its client certificate and key come from, when not from files (RULES.md D85). */
  readonly identity?: IdentitySource | null;
}

/** Where a client certificate and key held in memory come from: the keychain, or a credential helper's command. */
export type IdentitySource = { readonly from: "keychain" } | { readonly from: "helper"; readonly command: string };

/** What a client certificate held in memory says: never its key. */
export interface IdentityView {
  readonly subject: string;
  readonly commonName: string | null;
  readonly notBefore: string;
  readonly notAfter: string;
  readonly notAfterUnix: number;
}

/** Imports a client certificate and key, chosen in the platform's dialogs, into the keychain as `id`'s: what it says, or null if closed. */
export function importClientIdentity(id: string): Promise<IdentityView | null> {
  return invoke<IdentityView | null>("import_client_identity", { id });
}

/** Forgets the client certificate the keychain keeps of `id`. */
export async function forgetClientIdentity(id: string): Promise<void> {
  await invoke("forget_client_identity", { id });
}

/** What the client certificate held in memory of `id` says, if it has one. */
export function clientIdentity(id: string): Promise<IdentityView | null> {
  return invoke<IdentityView | null>("client_identity", { id });
}

/** A saved connection, and whether its password is in the keychain. */
export interface SavedView {
  readonly connection: SavedConnection;
  readonly passwordSaved: boolean;
}

/** Every saved connection, and those used last, the latest first. */
export interface SavedList {
  readonly connections: readonly SavedView[];
  readonly recent: readonly string[];
}

/** What a save does with the connection's password. */
export type PasswordChange =
  { readonly kind: "keep" } | { readonly kind: "save"; readonly password: string } | { readonly kind: "forget" };

/** Whether the keychain is open, and why not if not. */
export interface KeychainStatus {
  readonly available: boolean;
  readonly reason: string | null;
}

/** Every saved connection. */
export function listSavedConnections(): Promise<SavedList> {
  return invoke<SavedList>("list_saved_connections");
}

/** Saves a connection, new if its identifier is empty. */
export function saveConnection(connection: SavedConnection, password: PasswordChange): Promise<SavedConnection> {
  return invoke<SavedConnection>("save_connection", { connection, password });
}

/** Deletes a saved connection, and forgets its password. */
export function deleteSavedConnection(id: string): Promise<null> {
  return invoke<null>("delete_saved_connection", { id });
}

/** Opens a saved connection, proving `password` if given, else the keychain's. */
export function openSavedConnection(id: string, password: string | null): Promise<Opened> {
  return invoke<Opened>("open_saved_connection", { id, password });
}

/** Whether the keychain is open. */
export function keychainStatus(): Promise<KeychainStatus> {
  return invoke<KeychainStatus>("keychain_status");
}
