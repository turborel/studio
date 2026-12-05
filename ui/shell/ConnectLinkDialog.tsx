/**
 * A connection's link, confirmed (RULES.md D75): where the link connects,
 * as whom, and how TLS is used, shown before anything connects; a TLS mode
 * weaker than verify-full said plainly. A password is typed here, never
 * carried by the link. The user connects, edits the settings first in the
 * connection dialog, where they may be saved, or cancels.
 */
import { useState } from "react";
import type { ConnectionOpened, ConnectLinkView } from "../ipc/links";
import { connectSpec, show } from "../state/actions";
import { useStore } from "../state/store";
import { specOfLink } from "./links";
import { Modal } from "./Modal";

/** What each TLS mode means to the user, of the one a link names. */
const TLS_SAYS: Readonly<Record<string, string>> = {
  "verify-full": "Verified: the server's certificate is checked against the authorities trusted, and against its name.",
  "verify-ca": "The server's certificate is checked against the authorities trusted, but not against its name.",
  require: "Encrypted, but the server's certificate is not checked: anyone on the way can pose as the server.",
  prefer:
    "The server's certificate is not checked, and if TLS fails the connection is made without it: anyone on the way can read what is sent.",
  disable: "Not encrypted: anyone on the way can read and change what is sent.",
};

/** The TLS mode that verifies fully, and is given where a link names none (RULES.md D26). */
const VERIFIED = "verify-full";

/** The settings beside the servers, user and TLS mode a link may give, as the confirmation names them. */
const OTHER_SETTINGS = [
  ["database", "Database"],
  ["serverName", "Server name"],
  ["tlsSystemRoots", "Trust the platform's authorities"],
  ["channelBinding", "Channel binding"],
  ["target", "Target"],
  ["loadBalance", "Load balance"],
  ["connectTimeout", "Connect timeout (seconds)"],
] as const;

/** What the link holds: the servers, the user, TLS and the other settings it gives. */
function LinkHolds({ link }: { readonly link: ConnectLinkView }) {
  const weak = link.tlsMode !== VERIFIED;
  return (
    <section aria-label="What the link holds">
      <p>The link connects to a server, and carries no password, file or command:</p>
      <dl>
        <dt>Servers</dt>
        <dd>{link.hosts.join(", ")}</dd>
        <dt>User</dt>
        <dd>{link.user}</dd>
        <dt>TLS</dt>
        <dd>
          <code>{link.tlsMode}</code>
          {link.tlsNamed ? "" : ", Studio's own, as the link names no mode"}
        </dd>
        {OTHER_SETTINGS.map(([field, label]) => {
          const value = link.spec[field];
          return value === null ? null : (
            <div key={field}>
              <dt>{label}</dt>
              <dd>{value}</dd>
            </div>
          );
        })}
      </dl>
      <p className="hint" role={weak ? "alert" : undefined}>
        {TLS_SAYS[link.tlsMode] ?? ""}
      </p>
    </section>
  );
}

/** The password field and the buttons of a connection's link, `link` if it is not refused. */
function Actions({
  link,
  password,
  setPassword,
}: {
  readonly link: ConnectLinkView | null;
  readonly password: string;
  readonly setPassword: (password: string) => void;
}) {
  const store = useStore();
  return (
    <>
      {link !== null && (
        <label className="field">
          <span>Password, if the server asks for one</span>
          <input
            type="password"
            value={password}
            onChange={(e) => {
              setPassword(e.target.value);
            }}
          />
        </label>
      )}
      <div className="dialog-buttons">
        <button
          type="button"
          onClick={() => {
            show(store, null);
          }}
        >
          Cancel
        </button>
        {link !== null && (
          <button
            type="button"
            onClick={() => {
              show(store, { kind: "connection", editing: null, spec: specOfLink(link) });
            }}
          >
            Edit Before Connecting…
          </button>
        )}
        <button type="submit" disabled={link === null}>
          Connect
        </button>
      </div>
    </>
  );
}

/** The confirmation of a connection's link the platform opened Studio by, or why it is refused. */
export function ConnectLinkDialog({ opened }: { readonly opened: ConnectionOpened }) {
  const store = useStore();
  const [password, setPassword] = useState("");
  const close = () => {
    show(store, null);
  };
  const link = opened.kind === "connection" ? opened.link : null;
  return (
    <Modal title="Connect from a Link" onClose={close}>
      <form
        onSubmit={(e) => {
          e.preventDefault();
          if (link !== null) {
            const name = `${link.user} at ${link.hosts[0] ?? ""}`;
            const guards = { environment: "development", readOnly: false } as const;
            void connectSpec(store, name, specOfLink(link), guards, password === "" ? null : password);
          }
        }}
      >
        {opened.kind === "connectionRefused" && <p role="status">The link is refused: {opened.why}.</p>}
        {link !== null && <LinkHolds link={link} />}
        <Actions link={link} password={password} setPassword={setPassword} />
      </form>
    </Modal>
  );
}
