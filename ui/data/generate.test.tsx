import { act, cleanup, fireEvent, screen, within as inside } from "@testing-library/react";
import { SchemaActions } from "../explorer/TableActions";
import { catalogBackend, OBJECTS, opened, refused, settle, within } from "../test/catalog";
import { DataDialog } from "./DataDialog";
import { savedText, scriptedObjects } from "./GenerateDialog";
import { ARCHIVE_NOTE, scriptSaid } from "./ScriptDatabaseDialog";

describe("a schema's script generated", () => {
  it("writes the definitions of the objects chosen, types first and routines last [DESIGN] D44", async () => {
    expect(scriptedObjects("ANN", OBJECTS).map((o) => o.label)).toEqual([
      "Type ADDRESS",
      "Domain MONEY",
      "Sequence ORDER_NO",
      "Table STAFF",
      "View PAYROLL",
      "Function DOUBLED",
    ]);
    expect(
      scriptedObjects("ANN", { ...OBJECTS, routines: [{ specific: "P_1", name: "P", kind: "PROCEDURE" }] }).at(-1)
        ?.label,
    ).toBe("Procedure P");
    const asked = catalogBackend({
      catalog_definition: (args) => `-- ${(args["of"] as { kind: string }).kind}\n`,
    });
    const store = await opened();
    within(store, <SchemaActions connection={1} schema="ANN" />);
    fireEvent.click(screen.getByRole("button", { name: "Generate Script…" }));
    within(store, <DataDialog task={{ kind: "generate", connection: 1, schema: "ANN" }} />);
    expect(screen.getByText("Reading the schema…")).toBeTruthy();
    await settle();
    fireEvent.click(screen.getByRole("button", { name: "Choose None" }));
    expect(screen.getByRole("button", { name: "Open in Worksheet" })).toHaveProperty("disabled", true);
    fireEvent.click(screen.getByRole("button", { name: "Choose All" }));
    fireEvent.click(screen.getByRole("checkbox", { name: "View PAYROLL" }));
    fireEvent.click(screen.getByRole("checkbox", { name: "Domain MONEY" }));
    fireEvent.click(screen.getByRole("checkbox", { name: "Domain MONEY" }));
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Open in Worksheet" }));
      await settle();
    });
    expect(store.current().worksheets.at(-1)).toMatchObject({
      title: "ANN script",
      text: "-- type\n\n-- domain\n\n-- sequence\n\n-- table\n\n-- routine\n",
    });
    expect(asked.filter((a) => a.command === "catalog_definition")).toHaveLength(5);
  });

  it("says why a definition could not be read [DESIGN] D44", async () => {
    catalogBackend({ catalog_definition: () => refused({ message: "not the owner" }) });
    const store = await opened();
    within(store, <DataDialog task={{ kind: "generate", connection: 1, schema: "ANN" }} />);
    await settle();
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Open in Worksheet" }));
      await settle();
    });
    expect(screen.getByText("not the owner")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
  });

  it("saves the script with its tables' rows, as INSERTs or CSV files beside it [DESIGN] D65", async () => {
    const asked = catalogBackend({
      catalog_definition: (args) => `-- ${(args["of"] as { kind: string }).kind}\n`,
      save_generated_script: (args) =>
        (args["request"] as { data: string | null }).data === "csv"
          ? { path: "/data/ANN.sql", data: { rows: 3, files: ["/data/ANN.ANN.STAFF.csv"] } }
          : null,
    });
    const store = await opened();
    within(store, <DataDialog task={{ kind: "generate", connection: 1, schema: "ANN" }} />);
    await settle();
    fireEvent.click(screen.getByRole("radio", { name: "The tables' rows as a CSV file of each, beside the script" }));
    expect(screen.getByRole("button", { name: "Open in Worksheet" })).toHaveProperty("disabled", true);
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Save Script…" }));
      await settle();
    });
    expect(asked.find((a) => a.command === "save_generated_script")?.args).toEqual({
      connection: 1,
      request: {
        schema: "ANN",
        script: "-- type\n\n-- domain\n\n-- sequence\n\n-- table\n\n-- table\n\n-- routine\n",
        tables: [["ANN", "STAFF"]],
        data: "csv",
      },
    });
    expect(screen.getByText("Saved as /data/ANN.sql, with 3 rows, and 1 CSV file beside it.")).toBeTruthy();
    fireEvent.click(screen.getByRole("radio", { name: "The tables' rows as INSERT statements" }));
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Save Script…" }));
      await settle();
    });
    expect(screen.queryByText(/Saved as/u)).toBeNull();
    expect(savedText({ path: "/a.sql", data: null })).toBe("Saved as /a.sql.");
    expect(savedText({ path: "/a.sql", data: { rows: 2, files: [] } })).toBe("Saved as /a.sql, with 2 rows.");
  });

  it("saves the database's script as the server writes it, of a schema from Generate Script, with rows if asked, the owner's or BACKUP's [DESIGN] D91 [DOC sql/statements/script-database.md DESCRIPTION]", async () => {
    let fail = false;
    const asked = catalogBackend({
      save_database_script: () =>
        fail
          ? refused({ sqlcode: -551, sqlstate: "42501", message: "not the owner" })
          : { path: "/data/ANN.sql", statements: 12 },
    });
    const store = await opened();
    within(store, <DataDialog task={{ kind: "generate", connection: 1, schema: "ANN" }} />);
    await settle();
    fireEvent.click(screen.getByRole("button", { name: "As the Server Writes It…" }));
    expect(store.current().dialog).toEqual({
      kind: "data",
      task: { kind: "scriptDatabase", connection: 1, schema: "ANN" },
    });
    cleanup();
    within(store, <DataDialog task={{ kind: "scriptDatabase", connection: 1, schema: "ANN" }} />);
    const dialog = inside(screen.getByRole("dialog", { name: "Script Schema ANN" }));
    expect(dialog.getByText(/Passwords are never written/u)).toBeTruthy();
    fireEvent.click(dialog.getByRole("checkbox", { name: "With the tables' rows, as INSERT statements" }));
    await act(async () => {
      fireEvent.click(dialog.getByRole("button", { name: "Save Script…" }));
      await settle();
    });
    expect(asked.find((a) => a.command === "save_database_script")?.args).toEqual({
      connection: 1,
      request: { schema: "ANN", data: true, archive: false },
    });
    expect(dialog.queryByText(ARCHIVE_NOTE)).toBeNull();
    expect(screen.getByText("Saved 12 statements as /data/ANN.sql.")).toBeTruthy();
    fail = true;
    await act(async () => {
      fireEvent.click(dialog.getByRole("button", { name: "Save Script…" }));
      await settle();
    });
    expect(screen.getByText("not the owner")).toBeTruthy();
    expect(scriptSaid(null)).toBe("");
  });

  it("leaves a whole database's archive settings out unless kept, saying why [DESIGN] D91", async () => {
    const asked = catalogBackend({ save_database_script: () => null });
    const store = await opened();
    cleanup();
    within(store, <DataDialog task={{ kind: "scriptDatabase", connection: 1, schema: null }} />);
    const dialog = inside(screen.getByRole("dialog", { name: "Script Database" }));
    expect(dialog.getByText(ARCHIVE_NOTE)).toBeTruthy();
    fireEvent.click(dialog.getByRole("checkbox", { name: "Keep the archive's settings" }));
    await act(async () => {
      fireEvent.click(dialog.getByRole("button", { name: "Save Script…" }));
      await settle();
    });
    expect(asked.find((a) => a.command === "save_database_script")?.args).toEqual({
      connection: 1,
      request: { schema: null, data: false, archive: true },
    });
  });
});
