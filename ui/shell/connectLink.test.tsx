import { act, fireEvent, screen } from "@testing-library/react";
import type { ConnectionOpened, ConnectLinkView } from "../ipc/links";
import { told } from "../state/actions";
import { Store } from "../state/store";
import { mockBackend } from "../test/backend";
import { settle, within } from "../test/catalog";
import { ConnectLinkDialog } from "./ConnectLinkDialog";
import { takeLink } from "./links";

/** The settings a link gives, none but those named. */
function spec(given: Partial<ConnectLinkView["spec"]>): ConnectLinkView["spec"] {
  const none = {
    uri: null,
    host: null,
    port: null,
    user: null,
    tlsMode: null,
    channelBinding: null,
    connectTimeout: null,
    service: null,
    serviceFile: null,
    passfile: null,
    target: null,
    loadBalance: null,
    tlsRoots: null,
    tlsSystemRoots: null,
    tlsCertificate: null,
    tlsKey: null,
    serverName: null,
    database: null,
    role: null,
    range: null,
  };
  return { ...none, ...given };
}

/** A connection's link, of the TLS mode Studio gives. */
const LINK: ConnectionOpened = {
  kind: "connection",
  link: {
    spec: spec({ host: "db1.example:7000", user: "ann", tlsMode: "verify-full", target: "read-only" }),
    hosts: ["db1.example:7000"],
    user: "ann",
    tlsMode: "verify-full",
    tlsNamed: false,
  },
};

describe("a connection's link", () => {
  it("opens its confirmation, showing the servers, user and TLS, and connects only on Connect [DESIGN] D75", async () => {
    const asked = mockBackend();
    const store = new Store();
    act(() => {
      told(store, { kind: "link", opened: LINK });
    });
    expect(store.current().dialog).toEqual({ kind: "connectLink", opened: LINK });
    within(store, <ConnectLinkDialog opened={LINK} />);
    const holds = screen.getByRole("region", { name: "What the link holds" }).textContent;
    expect(holds).toContain("db1.example:7000");
    expect(holds).toContain("ann");
    expect(holds).toContain("verify-full, Studio's own, as the link names no mode");
    expect(holds).toContain("read-only");
    expect(screen.queryByRole("alert")).toBeNull();
    await settle();
    expect(asked.some((a) => a.command === "open_connection")).toBe(false);
    fireEvent.change(screen.getByLabelText("Password, if the server asks for one"), { target: { value: "typed" } });
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Connect" }));
      await settle();
    });
    expect(asked.find((a) => a.command === "open_connection")?.args).toEqual({
      spec: { host: "db1.example:7000", user: "ann", tlsMode: "verify-full", target: "read-only" },
      guards: { environment: "development", readOnly: false },
      password: "typed",
    });
    expect(store.current().open.map((c) => c.name)).toEqual(["ann at db1.example:7000"]);
  });

  it("says plainly what a TLS mode weaker than verify-full allows [DESIGN] D75 [RULE] R-SEC-3", () => {
    mockBackend();
    const weak: ConnectionOpened = {
      kind: "connection",
      link: { ...LINK.link, spec: spec({ user: "ann", tlsMode: "disable" }), tlsMode: "disable", tlsNamed: true },
    };
    within(new Store(), <ConnectLinkDialog opened={weak} />);
    expect(screen.getByRole("alert").textContent).toContain("Not encrypted");
  });

  it("is edited in the connection dialog before connecting, if the user asks [DESIGN] D75", () => {
    mockBackend();
    const store = new Store();
    within(store, <ConnectLinkDialog opened={LINK} />);
    fireEvent.click(screen.getByRole("button", { name: "Edit Before Connecting…" }));
    expect(store.current().dialog).toEqual({
      kind: "connection",
      editing: null,
      spec: { host: "db1.example:7000", user: "ann", tlsMode: "verify-full", target: "read-only" },
    });
  });

  it("is refused, saying why, and is taken as Studio starts [DESIGN] D75", async () => {
    const refused: ConnectionOpened = {
      kind: "connectionRefused",
      why: "a link never carries a password: type it as you connect",
    };
    let waiting: ConnectionOpened | null = refused;
    mockBackend({
      take_link: () => {
        const taken = waiting;
        waiting = null;
        return taken;
      },
    });
    const store = new Store();
    await takeLink(store);
    expect(store.current().dialog).toEqual({ kind: "connectLink", opened: refused });
    await takeLink(store);
    within(store, <ConnectLinkDialog opened={refused} />);
    expect(
      screen.getByText("The link is refused: a link never carries a password: type it as you connect."),
    ).toBeTruthy();
    expect(screen.getByRole<HTMLButtonElement>("button", { name: "Connect" }).disabled).toBe(true);
  });
});
