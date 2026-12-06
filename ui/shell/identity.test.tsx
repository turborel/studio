import { fireEvent, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import type { SavedConnection } from "../ipc/saved";
import { Store } from "../state/store";
import { mockBackend } from "../test/backend";
import { settle, within } from "../test/catalog";
import { described } from "./ClientIdentity";
import { ConnectionDialog } from "./ConnectionDialog";
import { formOf, invalid, savedOf } from "./connectionForm";

/** A saved connection of ANN's, its certificate in the keychain. */
const KEPT: SavedConnection = {
  id: "c1",
  name: "Orders",
  folder: [],
  spec: { host: "db.example", user: "ann" },
  environment: "development",
  colour: null,
  readOnly: false,
  pinned: false,
  favourites: [],
  identity: { from: "keychain" },
};

/** What the certificate kept says. */
const VIEW = {
  subject: "CN=ann",
  commonName: "ann",
  notBefore: "2025-01-01 00:00:00 UTC",
  notAfter: "2030-01-01 00:00:00 UTC",
  notAfterUnix: 1893456000,
};

describe("a client certificate held in memory", () => {
  it("keeps each source in the saved connection, a helper's command its own [DESIGN] D85", () => {
    const form = formOf(KEPT);
    expect(form.identityFrom).toBe("keychain");
    expect(savedOf(form).identity).toEqual({ from: "keychain" });
    const helped = { ...form, identityFrom: "helper" as const, helperCommand: " db-credentials --role reader " };
    expect(savedOf(helped).identity).toEqual({ from: "helper", command: "db-credentials --role reader" });
    expect(savedOf({ ...form, identityFrom: "files" }).identity).toBeUndefined();
    expect(invalid({ ...helped, helperCommand: "" })).toBe("Name the credential helper's command.");
    const noUser = { ...helped, spec: { ...helped.spec, user: "", uri: "" } };
    expect(invalid(noUser)).toBeNull();
    expect(invalid({ ...noUser, identityFrom: "files" })).toBe("Give a URI, a user or a service.");
    expect(formOf({ ...KEPT, identity: { from: "helper", command: "h" } }).helperCommand).toBe("h");
  });

  it("keeps a cluster range, an advanced setting, in the saved connection [CLIENT Connecting by settings]", () => {
    const form = formOf({ ...KEPT, spec: { ...KEPT.spec, range: "3" } });
    expect(form.spec.range).toBe("3");
    expect(savedOf(form).spec.range).toBe("3");
    expect(savedOf({ ...form, spec: { ...form.spec, range: "" } }).spec.range).toBeUndefined();
  });

  it("imports one into the keychain, shows what it says, never its key, and forgets it [DESIGN] D85 [RULE] R-SEC-1", async () => {
    let kept: typeof VIEW | null = null;
    const asked = mockBackend({
      client_identity: () => kept,
      import_client_identity: () => {
        kept = VIEW;
        return VIEW;
      },
      forget_client_identity: () => {
        kept = null;
        return null;
      },
    });
    within(new Store(), <ConnectionDialog editing={KEPT} />);
    await settle();
    expect(screen.getByText("The keychain keeps no certificate of this connection.")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Import from Files…" }));
    await settle();
    expect(screen.getByText(described(VIEW))).toBeTruthy();
    expect(asked.find((a) => a.command === "import_client_identity")?.args).toEqual({ id: "c1" });
    fireEvent.click(screen.getByRole("button", { name: "Forget" }));
    await settle();
    expect(asked.some((a) => a.command === "forget_client_identity")).toBe(true);
    expect(screen.getByText("The keychain keeps no certificate of this connection.")).toBeTruthy();
  });

  it("asks a new connection to be saved first, and names a helper's command [DESIGN] D85", async () => {
    mockBackend({ client_identity: () => VIEW });
    within(new Store(), <ConnectionDialog editing={null} />);
    fireEvent.change(screen.getByLabelText("Client certificate from"), { target: { value: "keychain" } });
    expect(screen.getByText("Save the connection first, then import its certificate and key.")).toBeTruthy();
    fireEvent.change(screen.getByLabelText("Client certificate from"), { target: { value: "helper" } });
    expect(screen.getByLabelText("Credential helper")).toBeTruthy();
    expect(screen.getByText(/prints JSON of user, certificate, key, url and expires/u)).toBeTruthy();
    within(new Store(), <ConnectionDialog editing={{ ...KEPT, identity: { from: "helper", command: "h" } }} />);
    await settle();
    expect(screen.getByText(`Last given: ${described(VIEW)}.`)).toBeTruthy();
  });
});
