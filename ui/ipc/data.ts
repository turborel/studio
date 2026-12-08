/**
 * The data commands (RULES.md D43, D62): a file to import chosen by the
 * platform's dialog, previewed, and its rows imported into a table; a
 * `.sql` file scanned, run, cancelled, and its log saved.
 */
import { invoke } from "@tauri-apps/api/core";
import type { Cell, Confirm, StatementClass } from "./connections";

/** The formats a file to import is read as. */
export type ImportFormat = "csv" | "tsv" | "json" | "ndjson" | "xlsx";

/** How a file to import is read. */
export interface Reading {
  readonly format: ImportFormat;
  readonly header: boolean;
  readonly delimiter: string | null;
  readonly null: string | null;
  /** The sheet of a workbook, or null for its first. */
  readonly sheet: string | null;
}

/** A field's type, inferred from a file's first records. */
export interface Inferred {
  readonly typeWritten: string;
  readonly nulls: boolean;
}

/** A file's first records, each field's type inferred, and a workbook's sheets. */
export interface Preview {
  readonly headings: readonly string[] | null;
  readonly records: readonly (readonly Cell[])[];
  readonly inferred: readonly Inferred[];
  readonly sheets: readonly string[] | null;
}

/** An import: the file, how it is read, the table as SQL writes it, the column of each field or none, the batch, and whether to skip rows refused. */
export interface ImportSpec {
  readonly path: string;
  readonly reading: Reading;
  readonly table: string;
  readonly fields: readonly (string | null)[];
  readonly batch: number;
  readonly skip: boolean;
  /** The rows that may be skipped before the import stops; null for any. */
  readonly limit: number | null;
}

/** What an import did. */
export interface ImportReport {
  readonly rows: number;
  readonly rejected: number;
  readonly skipped: readonly string[];
  readonly cancelled: boolean;
  readonly rolledBack: number;
}

/** How far an import has come: records read, rows skipped, and bytes, or a sheet's rows, read of all. */
export interface ImportProgress {
  readonly records: number;
  readonly rejected: number;
  readonly read: number;
  readonly total: number;
}

/** What an import answers: its report, or the guards' question. */
export type ImportAnswer =
  { readonly kind: "imported"; readonly answer: ImportReport } | { readonly kind: "confirm"; readonly answer: Confirm };

/** A format of the import wizard, a plug-in of the backend's (RULES.md D68): its name, label, extensions, and what of a reading it takes. */
export interface FormatInfo {
  readonly id: ImportFormat;
  readonly label: string;
  readonly extensions: readonly string[];
  readonly takes: { readonly header: boolean; readonly delimited: boolean; readonly sheets: boolean };
}

/** The formats of the import wizard. */
export function importFormats(): Promise<FormatInfo[]> {
  return invoke<FormatInfo[]>("import_formats");
}

/** The format `path`, a file chosen, is most surely of, or null. */
export function detectImport(path: string): Promise<ImportFormat | null> {
  return invoke<ImportFormat | null>("detect_import", { path });
}

/** Asks which file to import: its path, or null if the user cancelled. */
export function chooseImportFile(): Promise<string | null> {
  return invoke<string | null>("choose_import_file");
}

/** The first records of `path`, read as `reading` says. */
export function previewImport(path: string, reading: Reading): Promise<Preview> {
  return invoke<Preview>("preview_import", { path, reading });
}

/** Imports the rows `spec` says on `connection`, the guards asked unless `confirmed`. */
export function importRows(connection: number, spec: ImportSpec, confirmed: boolean): Promise<ImportAnswer> {
  return invoke<ImportAnswer>("import_rows", { connection, spec, confirmed });
}

/** How a file's text is encoded. */
export type Encoding = "utf8" | "utf16Le" | "utf16Be";

/** A statement of a file a scan lists: its line, and what it is. */
export interface Listed {
  readonly line: number;
  readonly what: string;
}

/** What a `.sql` file holds, as a scan found it (RULES.md D62). */
export interface Scan {
  readonly bytes: number;
  readonly encoding: Encoding;
  readonly statements: number;
  readonly classes: Readonly<Partial<Record<StatementClass, number>>>;
  readonly destroys: readonly Listed[];
  readonly destroysCount: number;
  readonly unclassified: readonly Listed[];
  readonly unclassifiedCount: number;
  readonly firstWrite: Listed | null;
  readonly readWrite: Listed | null;
  readonly connects: Listed | null;
}

/** How a file's statements are made transactions. */
export type Transactions =
  { readonly kind: "autocommit" } | { readonly kind: "whole" } | { readonly kind: "every"; readonly every: number };

/** How a file is run. */
export interface FileOptions {
  readonly transactions: Transactions;
  readonly stopOnError: boolean;
}

/** A statement of a file that failed. */
export interface FileFailure {
  readonly number: number;
  readonly line: number;
  readonly sqlstate: string;
  readonly sqlcode: number;
  readonly message: string;
  readonly statement: string;
}

/** What a run of a file did. */
export interface FileReport {
  readonly ending: "finished" | "stopped" | "cancelled";
  readonly statements: number;
  readonly rowsAffected: number;
  readonly failed: number;
  readonly log: readonly FileFailure[];
  readonly rolledBack: boolean;
  readonly millis: number;
}

/** How far a run of a file has come. */
export interface FileProgress {
  readonly statements: number;
  readonly bytes: number;
  readonly total: number;
  readonly failed: number;
}

/** What running a file answers: what it did, or the guards' question and the scan they judged. */
export type FileAnswer =
  | { readonly kind: "ran"; readonly report: FileReport }
  | { readonly kind: "confirm"; readonly confirm: Confirm; readonly scan: Scan };

/** How a generated script carries its tables' rows: as INSERTs at its end, or a CSV file of each table beside it. */
export type DataScript = "inserts" | "csv";

/** What a script saved came to: where, and its data's rows and files. */
export interface SavedScript {
  readonly path: string;
  readonly data: { readonly rows: number; readonly files: readonly string[] } | null;
}

/** Saves `script` of `schema` on `connection` where the platform's dialog chooses, with the rows of `tables` as `data` says: where, or null. */
export function saveGeneratedScript(
  connection: number,
  request: {
    readonly schema: string;
    readonly script: string;
    readonly tables: readonly (readonly [string, string])[];
    readonly data: DataScript | null;
  },
): Promise<SavedScript | null> {
  return invoke<SavedScript | null>("save_generated_script", { connection, request });
}

/**
 * Saves the script SCRIPT DATABASE gives of `connection`'s database, of `schema` alone if given, the tables' rows as
 * INSERTs if `data`, its ARCHIVE settings kept if `archive`, where the platform's dialog chooses: where and how many
 * statements, or null if cancelled.
 */
export function saveDatabaseScript(
  connection: number,
  request: { readonly schema: string | null; readonly data: boolean; readonly archive: boolean },
): Promise<{ readonly path: string; readonly statements: number } | null> {
  return invoke<{ readonly path: string; readonly statements: number } | null>("save_database_script", {
    connection,
    request,
  });
}

/** Cancels the import running on `connection`. */
export function cancelImport(connection: number): Promise<void> {
  return invoke<undefined>("cancel_import", { connection });
}

/** Asks which `.sql` file to run: its path, or null if the user cancelled. */
export function chooseSqlFile(): Promise<string | null> {
  return invoke<string | null>("choose_sql_file");
}

/** What `path` holds, and what `connection`'s guards would ask of it. */
export function scanSqlFile(connection: number, path: string): Promise<[Scan, Confirm | null]> {
  return invoke<[Scan, Confirm | null]>("scan_sql_file", { connection, path });
}

/** Runs `path` on `connection` as `options` say, the guards asked unless `confirmed`. */
export function runSqlFile(
  connection: number,
  path: string,
  options: FileOptions,
  confirmed: boolean,
): Promise<FileAnswer> {
  return invoke<FileAnswer>("run_sql_file", { connection, path, options, confirmed });
}

/** Cancels the file running on `connection`. */
export function cancelSqlFile(connection: number): Promise<void> {
  return invoke<undefined>("cancel_sql_file", { connection });
}

/** Saves the log of `report`, a run of `path`, where the platform's dialog chooses: the path, or null. */
export function saveSqlFileLog(path: string, report: FileReport): Promise<string | null> {
  return invoke<string | null>("save_sql_file_log", { path, report });
}
