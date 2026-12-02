/**
 * The managed policy's locks in the window (RULES.md D84): what a lock
 * turns off says "Turned off by your organisation" where it stands. A
 * control it turns off stays focusable, `aria-disabled`, its tip text the
 * keyboard reaches and a screen reader names through `aria-describedby`
 * (R-UI-1, R-UI-3); a menu's item shows the tip in its row. The backend
 * refuses each act a lock turns off as well; the window only offers what
 * the policy allows.
 */
import { type ReactNode, useId } from "react";
import "./locked.css";
import type { Environment } from "../ipc/connections";
import type { Policy } from "../ipc/preferences";
import { type Store, useStudio } from "../state/store";
import type { MenuEntry } from "./ContextMenu";

/** What a lock says where it stands. */
export const LOCKED = "Turned off by your organisation";

/** Whether the managed policy allows the feature of `key`. */
export function allows(store: Store, key: keyof Policy): boolean {
  return store.current().policy[key];
}

/** `entry`, or, if the policy locks off the feature of `key`, `entry` disabled with the lock's tip. */
export function lockedEntry(store: Store, key: keyof Policy, entry: MenuEntry): MenuEntry {
  return allows(store, key) ? entry : { ...entry, disabled: true, tip: LOCKED };
}

/** The attributes of a control the policy turns off, its tip the element `tip`. */
export function lockedProps(tip: string) {
  return { "aria-disabled": true, "aria-describedby": tip, "data-locked": true } as const;
}

/** The tip of a control the policy turns off, as text beside it, of id `id`. */
export function LockedTip({ id }: { readonly id: string }) {
  return (
    <span id={id} className="locked-tip">
      {LOCKED}
    </span>
  );
}

/** A note in place of what the policy turns off: the lock's words, then what it is of. */
export function LockedNote({ children }: { readonly children?: ReactNode }) {
  return (
    <p className="locked-note" role="note">
      {LOCKED}
      {children === undefined ? "." : <>: {children}</>}
    </p>
  );
}

/** A button of a feature of `lock`: as any button, or, where the policy locks it off, focusable, `aria-disabled` and its tip beside it. */
export function PolicyButton(props: {
  readonly lock: keyof Policy;
  readonly onClick: () => void;
  readonly children: ReactNode;
  readonly className?: string;
  readonly disabled?: boolean;
  readonly title?: string;
  readonly label?: string;
}) {
  const allowed = useStudio((s) => s.policy[props.lock]);
  const tip = useId();
  const shared = { type: "button", className: props.className, title: props.title, "aria-label": props.label } as const;
  if (allowed) {
    return (
      <button {...shared} disabled={props.disabled} onClick={props.onClick}>
        {props.children}
      </button>
    );
  }
  return (
    <>
      <button {...shared} {...lockedProps(tip)}>
        {props.children}
      </button>
      <LockedTip id={tip} />
    </>
  );
}

/** What a connection of `environment` says of production writes: if it is a production one and the policy turns them off, that each transaction begins READ ONLY. */
export function ProductionWritesNote({ environment }: { readonly environment: Environment }) {
  const allowed = useStudio((s) => s.policy.productionWrites);
  if (allowed || environment !== "production") {
    return null;
  }
  return <LockedNote>writes on a production connection, each of its transactions begun READ ONLY</LockedNote>;
}
