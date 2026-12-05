/**
 * Administration in the window (RULES.md D57): an act asked of the
 * backend, which writes its statement; what the guards ask confirmed as
 * any statement's is; the users and roles read again after it, and the
 * session as the server tells it. None is asked while the managed policy
 * locks the acts off (D84), which the backend refuses as well.
 */
import type { Act } from "../ipc/admin";
import { adminAct } from "../ipc/admin";
import { attempt, isStudioError, session } from "../state/actions";
import { reloadSecurity } from "../state/catalog";
import { confirmed } from "../state/running";
import type { Store } from "../state/store";
import { allows, LOCKED } from "../shell/Locked";

/** What an act came to: done, let go at the guards' question, or failed and why. */
export type ActOutcome =
  | { readonly kind: "done" }
  | { readonly kind: "declined" }
  | { readonly kind: "failed"; readonly why: string; readonly error?: unknown };

/** Whether `act` changes users, roles or privileges, so they are read again. */
function security(act: Act): boolean {
  return ![
    "endConnection",
    "cancelConnection",
    "setSession",
    "setDatabase",
    "createCopy",
    "dropCopy",
    "replicationMembers",
  ].includes(act.kind);
}

/** Runs `act` on `connection`, asking first what the guards ask. */
export async function runAct(store: Store, connection: number, act: Act): Promise<ActOutcome> {
  if (!allows(store, "adminActs")) {
    return { kind: "failed", why: LOCKED };
  }
  try {
    let answer = await adminAct(connection, act, false);
    if (answer.kind === "confirm") {
      if (!(await confirmed(store, answer.answer))) {
        return { kind: "declined" };
      }
      answer = await adminAct(connection, act, true);
    }
    if (answer.kind === "ran") {
      session(store, connection, answer.answer.session);
    }
    if (security(act)) {
      await reloadSecurity(store, connection);
    }
    return { kind: "done" };
  } catch (thrown: unknown) {
    return { kind: "failed", why: isStudioError(thrown) ? thrown.message : String(thrown), error: thrown };
  }
}

/**
 * Runs `act` as a menu's item does, which has no place of its own to say
 * a failure: the server's refusal shown as the window shows an error, as
 * a user statement refused inside a transaction.
 */
export async function runFromMenu(store: Store, connection: number, act: Act): Promise<void> {
  const outcome = await runAct(store, connection, act);
  if (outcome.kind === "failed") {
    // eslint-disable-next-line @typescript-eslint/prefer-promise-reject-errors -- the backend's refusal is Studio's error, not an Error
    await attempt(store, () => Promise.reject(outcome.error ?? new Error(outcome.why)));
  }
}
