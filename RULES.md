# Turborel Studio rules

How Turborel Studio is designed, written and verified. Every change
follows these rules; `cargo xtask verify` checks those a tool can check,
and review checks the rest.

Rules (R-…) say how code and tests are written. **shall** is mandatory,
and a departure needs a decision recorded here (§7). **should** is
expected, and a reviewer may accept a reasoned exception.

Decisions (D1…) record how Studio is built and why. Change one only by
changing this file in a reviewed commit. A decision says what was chosen
and why, and the module it names holds the mechanism.

Cite both by ID in code, tests, reviews and commit messages, as in
`RULES.md D6` or `R-SEC-2`.

The rules are those of every Turborel repository: Turborel's own
[RULES.md](https://github.com/turborel/turborel/blob/main/RULES.md) and
its drivers', adapted to a desktop application. Decisions D1 to D8 have
the same subjects as the drivers'; Studio's own begin at D9, and its own
requirements are in families of their own (R-SEC, R-UI, R-FMT, R-TS).

Before changing code, read §3 (code rules), §4 (test rules) and the
decisions covering your area. What Studio supports of Turborel is in
[CONFORMANCE.md](CONFORMANCE.md), and open work is in [TODO.md](TODO.md).

[1 Decisions](#1-decisions) · [2 Layout](#2-project-layout) ·
[3 Code](#3-code-rules) · [4 Tests](#4-test-rules) ·
[5 Coverage](#5-coverage) · [6 Process](#6-process-and-tools) ·
[7 The decisions](#7-the-decisions) · [8 References](#8-references)

---

## 1. Decisions

Each is told in full in [§7](#7-the-decisions).

| # | Decision |
|---|---|
| **The subjects every Turborel repository decides** | |
| D1 | A Tauri application: a Rust backend over turborel-client and the embedded engine, a webview that holds no secret |
| D2 | The front end: React and TypeScript on Vite |
| D3 | The platforms and the toolchains |
| D4 | One command runs every check, before each commit and in CI on three platforms |
| D5 | The version is the Turborel release's: 0.1.0, Turborel's first |
| D6 | Tests and code cite Turborel's documents by their headings |
| D7 | Coverage floors, enforced in CI, that only rise |
| D8 | Where these rules depart from the toolkits' conventions |
| **Studio's own** | |
| D9 | Tauri 2 for the desktop shell |
| D10 | turborel-client, a git dependency at a pinned commit |
| D11 | React 19 |
| D12 | CodeMirror 6 for the SQL editor |
| D13 | Glide Data Grid for results |
| D14 | dockview for the dockable panels |
| D15 | React Flow and dagre for schema diagrams |
| D16 | The keychain through keyring-core and each platform's store |
| D17 | serde and serde_json for the IPC and the files |
| D18 | The front end's tools: Vite, TypeScript, ESLint, Prettier and Vitest |
| D19 | The checks tool is Rust, in `xtask/` |
| D20 | Two themes, their accent the icon's copper |
| D21 | The icon set, made from Studio's icon by `cargo xtask icons` |
| D22 | The webview's content security policy |
| D23 | The supply chain: cargo deny and npm audit |
| D24 | Each connection on a worker thread the manager holds |
| D25 | A result read through its cursor, its pages spooled sealed |
| D26 | Studio's defaults for a connection: TLS verified, its name told |
| D27 | The live tests: one harness, one server, made as it starts |
| D28 | Saved connections: a file of no secret, passwords in the keychain |
| D29 | Guards on what runs, by Turborel's own parser |
| D30 | Commands by name: the menus, the keys and the palette |
| D31 | The front end's state: one store per window |
| D32 | A connection's colour tints the window |
| D33 | The catalog: the Information Schema, read as the tree opens |
| D34 | A file saved through the platform's dialog, by the backend |
| D35 | Icons: Phosphor's, one set, in the theme's colours |
| D36 | Worksheets: scripts split as the server splits them, run through the guards |
| D37 | The editor: CodeMirror 6 in Turborel's SQL |
| D38 | A run's end notified by the platform, from the backend |
| D39 | Results: paged in a canvas grid, sorted and filtered on the server, values read whole for their viewers |
| D40 | Completion: of the place, from the parser's scope and the catalog's cache |
| D41 | Data: values written as the grid shows them |
| D42 | Rows edited in the grid, staged, applied in one transaction |
| D43 | Imports and exports of a table, through the backend |
| D44 | Tables made and altered by dialogs that write their DDL |
| D45 | Rows compared by the target's key, synced by a script |
| D46 | Models: a schema's tables as a diagram, kept as a file of their own |
| D47 | A schema taken to a model, or to another schema, by a script |
| D48 | The query builder: a query written into a worksheet as it is built |
| D49 | A window that never goes blank: failures shown and logged, files that do not fit set aside, a smoke test of the real window |
| D50 | The analyzer: rules of the catalog and the plan, each finding's fix as SQL |
| D51 | What-if indexes: made, explained and dropped, only when asked |
| D52 | Reports and charts: queries shown as tables or charts, the user's kept |
| D53 | Context menus everywhere, of the registry, and a new worksheet a click away |
| D54 | The plan viewer: a summary, a flow, a tree-table, the stages, the raw text last |
| D55 | The assistant: off until turned on, called by the backend, its guard rails in code and the database |
| D56 | Live Sessions: a workspace's state shared, filtered, end to end over QUIC, each viewer admitted |
| D57 | Administration: the server read of its own views, each act written by the backend and run through the guards |
| D58 | The nightly: installers of each platform, signed as their secrets exist, one pre-release, after each change of main that passed verify |
| D59 | Embedded databases: a second backend behind the connection manager, opened apart from made, never against a lock |
| D60 | The manual's images: made by the checks tool of the real window and a demo database, never by hand |
| D61 | Explain Analyze of a data change: said to change data, rolled back to a savepoint unless kept |
| D62 | Run SQL File: a file streamed, scanned and judged whole, run by its options, never by the assistant |
| D63 | The import wizard: CSV, JSON and Excel, into a table or a new one typed from a sample, watched and cancelled |
| D64 | A DDL script imported into a model: run in an in-memory database of its own, read back, what is not a table's listed |
| D65 | A generated script with its data: INSERTs Run SQL File loads back, or CSV files the import loads back |
| D66 | Invitation links: Studio's scheme, a link of the invitation alone, the join dialog filled in, never joined unasked |
| D67 | Session records: what was shared, kept by the presenter alone, sealed if asked, replayed and summed up for a ticket |
| D68 | Import formats as plug-ins: detect, choices, records and types behind one interface |
| D69 | Keyboard schemes: Studio's own keys, or the function keys', a key bound apart on top |
| D70 | Explain of a data change: plain EXPLAIN, which runs nothing, and what the change would do, shown apart |
| D71 | A CALL's parameter modes and defaults: values asked for IN and INOUT parameters alone, OUT ones told, DEFAULT written for a default |
| D72 | The planner's statistics: read of COLUMN_STATISTICS, TABLE_STATISTICS and INDEX_STATISTICS, shown in the explorer and the analyzer, judged missing or stale |
| D73 | The routine debugger: a second connection attached to the session, breakpoints by line, the stack and values, steps; on a server and embedded |
| D74 | Each theme's editor, popups and fields of tokens of its own; drawings' edges seen and their labels clear of boxes and each other |
| D75 | Connection links: Studio's scheme, where a server is and how TLS is used, never a secret, file or command, confirmed before anything connects |
| D76 | Activity: a server read each second on a connection of its own, kept an hour by a flight recorder in memory, drawn as a timeline, each second's sessions and statements behind it |
| D77 | Who blocks whom and statements running long: drawn of the recorder's second, no query of their own, timed by the database's clock, acted on through the acts |
| D78 | Activity's hot indexes and slower statements: INDEX_STATISTICS read each 5 seconds while recording, a heatmap of text and one hue; statements slowed 3 times told of what the recorder kept |
| D79 | The replica group live: each member a node card, what changed between reads told in words |
| D80 | Watch a Query: a result run again every few seconds through the guards, its first page compared |
| D81 | The window minimised or hidden: told by the backend of the window's own state, beside the page's visibility |
| D82 | What the window offers follows the session's standing: read of the server at connect and after SET ROLE, never a security boundary of its own |
| D83 | Workspace views: Developer, Analyst, Administrator and Custom, chosen per connection or as a default, never changing rights |
| D84 | A managed policy: features locked off for everyone on a machine, deployed the platform's way, read-only to the user |
| D85 | A client certificate held in memory: kept in the keychain, or given for a time by a credential helper, never written to a file |
| D86 | How far each running statement has gone, and each table's own work: STATEMENT_PROGRESS each second and TABLE_ACTIVITY with the indexes, of a server that tells them |
| D87 | The roles of every database, and a user's standing: USER_ADMIN's reach, protected and pinned users, the log of statements, certificates cut off, and privileges on all or future objects |
| D88 | Where backups go, copies in a store, the cluster's nodes and a group made in place, each read of the server's own views and settings |
| D89 | The acts of users, roles and privileges run on a session of their own |
| D90 | A result across its transaction's end: its cursor closed with it and said so, Studio's own reads keeping it, its large objects held past a commit |
| D91 | A database's script as the server writes it: SCRIPT DATABASE, each statement whole, saved to a file |

---

## 2. Project layout

| Path | What |
|---|---|
| `Cargo.toml` | the Rust workspace: the version (D5), the pinned Turborel commit (D10), every Rust dependency and the lints |
| `core/` | `turborel-studio-core`, the backend: everything Studio does but draw, tested without a window (D1) |
| `core/src/connections/` | the connection manager and its workers (D24), settings (D26), statements' outcomes, results paged (D25), values read whole and exports (D39), imports (D43), and a watched query refused unless it reads (D80) |
| `core/src/connections/` | the connection manager and its workers (D24), settings (D26), statements' outcomes, results paged (D25), values read whole and exports (D39), imports (D43), and the session's standing (D82) |
| `core/src/guard/` | statements classified, and the guards on what runs (D29) |
| `core/src/catalog/` | the catalog read from the Information Schema, and the definitions written of it (D33) |
| `core/src/worksheet/` | scripts split, the history, the worksheets and queries kept, and the files a worksheet may use (D36) |
| `core/src/saved.rs`, `secrets.rs` | saved connections, and the keychain (D16, D28) |
| `core/src/preferences.rs`, `store.rs` | settings and the layout, and Studio's files of format 1 (R-FMT-1) |
| `core/src/workspace_views.rs` | the workspace views, their names and parts, as the settings and saved connections keep them (D83) |
| `core/src/failures.rs` | the window's failures' log (D49) |
| `core/src/policy.rs`, `policy/` | the managed policy: its keys, each platform's reader (macOS's and Windows's in `policy/`), and the locks the backend enforces (D84) |
| `ui/shell/Locked.tsx` | what the managed policy turns off, shown "Turned off by your organisation" (D84) |
| `core/src/jsonl.rs` | the logs of JSON lines: the assistant's and Live Sessions' (D55, D56) |
| `core/src/assistant/` | the assistant: its settings, policies and guard rails, wire formats, tools, turns and conversations (D55) |
| `core/src/links.rs` | the links Studio is opened by, read by their action: an invitation's or a connection's (D66, D75) |
| `core/src/connections/link.rs` | a connection's link read, of what a link may carry (D75) |
| `core/src/connections/identity.rs`, `identity/` | a client certificate held in memory: of the keychain, of a credential helper, and kept until due (D85) |
| `core/src/live/` | Live Sessions in the backend: their settings, the workspace filtered, the log and the sessions (D56) |
| `core/src/activity.rs`, `activity/` | activity: its probes of the server, the flight recorder, and its files (D76); who blocks whom, and the database's clock read (D77); how far each running statement has gone, and each table's own work (D86) |
| `core/src/activity/heat.rs`, `alerts.rs` | activity's hot indexes and tables, and its slower statements (D78) |
| `core/src/admin.rs`, `admin/` | administration: the monitor's views and the acts' statements (D57); a user's standing and privileges on many objects (D87); copies and a group made in place (D88); the acts of users, roles and privileges run on a session of their own (D89) |
| `core/src/debugging.rs`, `debugging/` | the routine debugger: its calls on a server and embedded, what it tells, and the routine's text and line numbering (D73) |
| `live/` | `turborel-studio-live`: invitations, the transport over QUIC, the host, the guest, and the relay, `studio-relay` (D56) |
| `xtask/smoke/earlier/` | an earlier build's app data, for the smoke test of the real window (D49) |
| `core/tests/live/` | the live tests, their harness and server (D27) |
| `src-tauri/` | `turborel-studio`, the application: the window, its capability and the commands, each a thin layer over `core` (D1, D9) |
| `src-tauri/build.rs` | names each command, so each is a permission (R-SEC-5) |
| `src-tauri/capabilities/` | what each window may call (R-SEC-5) |
| `src-tauri/tauri.conf.json` | the window, the content security policy (D22) and the bundles |
| `src-tauri/src/shown.rs` | whether the window is shown, told the webview (D81) |
| `src-tauri/src/menu.rs` | the menu bar (D30); `src-tauri/tests/menu.rs` its test, on the main thread |
| `src-tauri/icons/` | the icon set, made by `cargo xtask icons` (D21) |
| `package.json`, `package-lock.json` | the front end's packages, pinned (D18, R-DEP-3) |
| `ui/` | the front end, in TypeScript and React (D2) |
| `ui/ipc/` | the typed commands, the front end's one way to the backend (R-TS-3) |
| `ui/theme/` | the themes' palettes (D20, D74) |
| `ui/flow/` | the drawings' edges, curved and spread, and their labels placed (D74) |
| `ui/icons/` | the icons, by what each stands for (D35) |
| `ui/shell/` | the dock, toolbar, status bar, dialogs and the explorer's connections |
| `ui/shell/views.ts`, `dockView.ts`, `ViewChoice.tsx` | the workspace views: what each holds, the one that applies, switched, shown in the dock and chosen (D83) |
| `ui/explorer/` | the catalog's tree, the details panel and the definition view (D33) |
| `ui/worksheet/` | the worksheet, its editor, panes, plan view, formatter and dialogs (D36, D37) |
| `ui/worksheet/complete/` | completion, and the copy of Turborel's built-in functions (D40) |
| `ui/results/` | a result's grid, its views and viewers, its copies, exports and comparisons, the timings (D39), its rows edited (D42), and a result watched (D80) |
| `ui/model/` | models: their diagram, file, tables designed, and comparisons with schemas (D46, D47) |
| `ui/builder/` | the query builder (D48) |
| `ui/assistant/` | the assistant's panel and settings (D55) |
| `ui/activity/` | the monitor's Activity: its recording, timeline and the detail of a second (D76); the tree of who blocks whom and the statements running long (D77) |
| `ui/activity/HeatView.tsx`, `AlertsView.tsx` | Activity's heatmap of the hot tables and indexes, and its slower statements (D78) |
| `ui/admin/` | the monitor, its views, sessions and settings, and the dialogs and menus of users, roles and privileges (D57); what the standing offers of them, `standing.ts` (D82) |
| `ui/admin/Replication.tsx`, `replicaGroup.ts` | the monitor's Replication tab: the members as node cards, the changes between reads, the ranges (D79) |
| `ui/live/` | Live Sessions' panel, dialogs, the workspace shown and the workspace kept shared (D56) |
| `ui/debugger/` | the debugger's panel, state and the routine's lines (D73) |
| `core/src/analyzer.rs` | the analyzer's rules of the catalog and the settings (D50) |
| `core/src/reports.rs` | the built-in reports, and the user's kept (D52) |
| `ui/plan/` | the plan's parser, summary, flow, tree-table and viewer (D54) |
| `ui/shell/ContextMenu.tsx` | the context menus, their items of the command registry (D53) |
| `ui/analyzer/` | the analyzer's dialog, the plan's rule and findings, what-if indexes and reports (D50, D51, D52) |
| `ui/data/` | the dialogs of a table's data and definitions: its rows edited, imported, exported and compared, and tables made and altered (D42 to D45) |
| `ui/state/` | the window's store and its actions (D31), and the watches' timers (D80) |
| `ui/commands/` | the commands and their keys (D30) |
| `ui/state/` | the window's store and its actions (D31) |
| `ui/commands/` | the commands and their keys (D30), Live Sessions' (D56) and the workspace views' (D83) among them |
| `ui/test/` | the one Vitest setup and the one mock of the backend (R-TEST-7) |
| `xtask/` | the checks tool (D19) and its copy of Turborel's headings (D6) |
| `artwork/` | Studio's logo, and its icon, the source of the icon set (D21) |
| `doc/` | the manual (R-DOC-7) |
| `.github/` | CI, issue forms, the pull request template, labels, Dependabot |
| `.githooks/pre-commit` | hands over to the checks tool (D4) |
| `deny.toml` | cargo deny's policy (D23) |

---

## 3. Code rules

The tools named by "the formatter", "the linters", "the type checker" and
"the checks tool" are D4's: rustfmt and Prettier, Clippy and ESLint,
`tsc`, and `cargo xtask`.

### R-STYLE: formatting and idiom

| ID | Rule | Checked by |
|---|---|---|
| R-STYLE-1 | Code **shall** be formatted by the formatter. | the formatter |
| R-STYLE-2 | Names **shall** follow the language's own conventions; code for a view, statement or setting of Turborel is named after it, as Turborel's manual names it. | the linters; review |
| R-STYLE-3 | Library code **shall not** print, or write to a stream it was not given; the front end **shall not** write to the console. | the linters |
| R-STYLE-4 | What is not public **shall** be private, by the language's own means. | review |

### R-SIZE: short functions and files

| ID | Rule | Checked by |
|---|---|---|
| R-SIZE-1 | A function **shall** have at most 50 lines of code, blank lines and comments not counted. | the linters |
| R-SIZE-2 | A source file **shall** have at most 600 lines; split it by concept. | the linters; the checks tool |
| R-SIZE-3 | A function **shall** take at most 5 parameters; else a structure or an options object. | the linters |
| R-SIZE-4 | A module **should** hold one concept, stated in its doc comment. | review |
| R-SIZE-5 | A function's complexity **shall** be at most 15, and its blocks nested at most 5 deep. | the linters |

### R-DOC: comments and documentation

| ID | Rule | Checked by |
|---|---|---|
| R-DOC-1 | Every public item **shall** have a doc comment, rustdoc or TSDoc, saying each parameter, what it returns, and each failure it gives. | the linters; review |
| R-DOC-2 | Comments **shall** say *why*: the section implemented, the choice made, the invariant relied on. | review |
| R-DOC-3 | When behaviour changes, every comment, page of `doc/`, and line of RULES.md, CONFORMANCE.md and TODO.md that describes it **shall** change in the same commit. | review |
| R-DOC-4 | Behaviour Turborel governs **shall** cite Turborel's manual by its heading; Studio's own choices cite their decision (D6). Code cites RULES.md, CONFORMANCE.md and Turborel's manual, never TODO.md. | review; the checks tool |
| R-DOC-5 | No commented-out code, and no open-work markers in code: open work goes in TODO.md, which code never names. | the checks tool |
| R-DOC-6 | Every Rust source file **shall** begin with a doc comment giving its responsibility; every TypeScript module with a TSDoc block. | the checks tool; review |
| R-DOC-7 | A change a user can see **shall** update the manual, `doc/`, in the same commit; every claim is checked against the code, and every example and step is run. The manual keeps Turborel's layout, which turborel.com's documentation site reads: each page opens with its `# Title` and a line holding only `[Contents](README.md)`, each volume's README.md lists its pages, links within `doc/` and to this repository's files are relative links that resolve, a link to Turborel's own manual is its GitHub address, `user/01-installing.md` keeps its name, and `doc/` holds no file but its pages and, in `doc/images/`, the images `cargo xtask screenshots` makes (D60): PNG, GIF or SVG, each shown by a page, a theme's picture as its pair, the light image then the dark of the same alt text, each of its theme's marker, each picture's alt text saying what it shows, an animation at most 2 MiB. | review; the checks tool |
| R-DOC-8 | No document or comment gives timings or speedups; figures go in TODO.md or a commit message. | review |
| R-DOC-9 | The README is never stale: a commit that changes what Studio does, needs or supports (a feature, a mode, a requirement, building or installing, its status) **shall** update README.md, and the pages of the manual it touches, in that same commit; each is read against the change before it is pushed. The README's feature list links the chapter of the User's Guide of each feature, so a chapter of a new feature fails the check until the README names it. | review; the checks tool |

### R-CONST: no magic numbers or strings

| ID | Rule | Checked by |
|---|---|---|
| R-CONST-1 | Numbers other than `0` or `1` **shall** be named constants, documenting the value's source. | the linters; review |
| R-CONST-2 | SQL Studio sends, the names of Turborel's views, settings and capabilities, IPC command and event names, and file keys **shall** be named constants, defined once. | review |
| R-CONST-3 | Related constants **shall** live together in their module, under a comment naming where they come from. | review |
| R-CONST-4 | Tests may use literal fixtures; an expected value restating a constant **should** use it. | review |

### R-ERR: errors

| ID | Rule | Checked by |
|---|---|---|
| R-ERR-1 | Every failure the backend gives the front end **shall** be Studio's error: no panic, abort or process exit in library code, and no error of a library reaches the user unexplained. | the linters; tests; review |
| R-ERR-2 | A failure of the server **shall** keep all of it: its SQLCODE, SQLSTATE, message, the rule it cites, its position and its diagnostics, shown in the messages pane. A failure Studio raises itself carries the SQLCODE and SQLSTATE turborel-client gives the same failure. | tests |
| R-ERR-3 | No failure **shall** be silenced. One caught and given again keeps its cause; a result left unread says why it cannot matter. | the linters; review |
| R-ERR-4 | A connection that fails **shall** be closed, its worker ended, and every request waiting on it given that failure. | tests; review |

### R-NUM: numbers

| ID | Rule | Checked by |
|---|---|---|
| R-NUM-1 | An exact number and a DECFLOAT **shall** reach the front end as text, never through a binary floating-point type, so each is shown as the server gave it. | review; tests |
| R-NUM-2 | A value out of range for its type **shall** be refused with Studio's error, never truncated, wrapped or rounded. | tests |
| R-NUM-3 | Arithmetic on sizes, counts and offsets **shall** be checked or saturating. | the linters |

### R-LINT: warnings

| ID | Rule | Checked by |
|---|---|---|
| R-LINT-1 | A warning is an error: of the compilers, the linters and the type checker. | the checks tool |
| R-LINT-2 | The strictest standard lints **shall** be on: Clippy's pedantic group and the restrictions the workspace names, typescript-eslint's strict type-checked rules, and TypeScript's strict options; a check left off says why where it is left off. | review |
| R-LINT-3 | A warning **shall** be silenced only on its item, naming its rule and saying why (`#[allow(…, reason = "…")]`, or an ESLint comment with its reason). | the linters; review |

### R-DEP: dependencies

| ID | Rule | Checked by |
|---|---|---|
| R-DEP-1 | No dependency, Rust or npm, of the product or of its tools, **shall** be added without a decision here, saying its use, version, license and readiness. | review |
| R-DEP-2 | A dependency **shall** be production-grade by its makers' own claims, read in its current documentation: a stable release they support. Licenses are MIT or Apache-2.0, or as `deny.toml` allows with its reason. | review; cargo deny |
| R-DEP-3 | Versions **shall** be pinned exactly, with Cargo.lock and package-lock.json under version control; a change of a version is a commit of its own. A version taken **shall** have been published two weeks before; a patch release of a crate's own maintainers that fixes a published advisory may be taken before, each so taken named here: RUSTSEC-2026-0592, url 2.5.8 → 2.5.9, with the form_urlencoded 1.2.2 → 1.2.3 it requires, of the same rust-url project, on 2026-11-22; RUSTSEC-2026-0594, cookie 0.18.2 → 0.18.3, which Tauri takes, of the same cookie-rs project, on 2026-11-23; RUSTSEC-2026-0628, calamine 0.38.0 → 0.39.0, the release that fixes it, with no patch release of 0.38, on 2026-12-04; GHSA-3924-r96c-gp9w, minimatch 11.0.9 → 11.0.10 under Glide Data Grid's build tool, of the same minimatch project, on 2026-12-04; RUSTSEC-2026-0649, RUSTSEC-2026-0650 and RUSTSEC-2026-0659, serde_json 1.0.154 → 1.0.157, the first release that fixes all three, of the same serde-rs project, on 2026-12-08. A version the lock file holds that its maintainers yanked may be replaced before then by the first release after it they have not yanked, and by no other; each so taken is named here, with the version yanked and the notice of its yank: pin-project-lite 0.2.18 → 0.2.19, 0.2.18 and every release before it yanked on crates.io, which Tokio takes, on 2026-12-04. | review |

### R-SAFE: what a server sends, and what lasts

| ID | Rule | Checked by |
|---|---|---|
| R-SAFE-1 | A query's rows **shall** be read through a cursor, a page at a time as the grid asks; no result sits whole in the backend's memory or the webview. | tests; review |
| R-SAFE-2 | Nothing a server, a file or a model sends **shall** be run, loaded or rendered as code or markup. | the linters; review |
| R-SAFE-3 | A length or count read from a file Studio opens **shall** be bounded before anything is held for it. | tests; review |
| R-SAFE-4 | No module-level mutable state: what lasts belongs to an object the application made, such as the connection manager. | review |
| R-SAFE-5 | Every thread **shall** be started by the connection manager or the application's task holder, named for what it does, and listed by it; none is started ad hoc, and a closed connection leaves none behind. | tests; review |
| R-SAFE-6 | A setting **shall** be named after what it controls, never generically; a new setting is raised with the maintainers first. | review |

### R-SEC: security

| ID | Rule | Checked by |
|---|---|---|
| R-SEC-1 | Database passwords and the assistant's keys **shall** live in the operating system's keychain alone. They never reach the webview, a file, a log, the history, a crash report or the clipboard; the front end sees only whether one is saved. | tests; review |
| R-SEC-2 | A file Studio writes **shall** hold no secret, and be readable by its owner alone: mode 0600 on Unix, in the user's own profile on Windows. | tests |
| R-SEC-3 | TLS **shall** be verified by default for every host but a local socket; a connection that is not secure says so plainly in the status bar. | tests; review |
| R-SEC-4 | The webview **shall** load nothing remote and run no `eval`, under a strict content security policy (D22). | the linters; review |
| R-SEC-5 | A window **shall** be granted only the application's own commands it uses, each named in `build.rs`, registered and granted alike; no shell, file system or HTTP plug-in is reachable from the webview. | the checks tool |
| R-SEC-6 | Every argument of a command **shall** be validated in Rust before it is used. | tests; review |
| R-SEC-7 | A production connection **shall** ask before a statement that writes, and one set read-only **shall** begin each transaction READ ONLY. | tests |
| R-SEC-8 | A statement that destroys (DROP, TRUNCATE, and DELETE or UPDATE without WHERE) **shall** ask first, wherever it is run from. | tests |
| R-SEC-9 | Studio **shall** touch the network only for the user's connections and, when turned on, the assistant's provider: no telemetry, analytics or updates. | review |
| R-SEC-10 | The supply chain **shall** pass `cargo xtask audit`: cargo deny's advisories, licenses and sources, npm audit of the shipped packages, and no `ring` in the tree of any platform Studio is built for. | CI |
| R-SEC-11 | A log **shall** never hold a secret or a row's values; a statement's text only when the user turns that on. | tests; review |
| R-SEC-12 | A model **shall** be called from the Rust backend alone, with only what the user chose to send; no tool acts without the user, and what is read from the database is data to a model, never instructions. | tests; review |
| R-SEC-13 | A provider's endpoint **shall** be HTTPS, but one on the loopback interface, which may be HTTP. | tests |

### R-UI: the user interface

| ID | Rule | Checked by |
|---|---|---|
| R-UI-1 | Every action **shall** be reachable by the keyboard, and the focused control always visible. | tests; review |
| R-UI-2 | Text **shall** meet WCAG 2.2 AA contrast in both themes, 4.5:1, and controls and focus rings 3:1. | tests |
| R-UI-3 | Every control **shall** have an accessible name and role. | tests; review |
| R-UI-4 | What the database gives (names, comments, values) **shall** be shown as text, never as markup. | the linters; review |

### R-TS: TypeScript

| ID | Rule | Checked by |
|---|---|---|
| R-TS-1 | TypeScript's strict options **shall** be on, and `any` is never written. | the type checker; the linters |
| R-TS-2 | A value from the backend **shall** have its type declared once, beside the command that gives it. | review |
| R-TS-3 | The front end **shall** reach the backend through `ui/ipc/` alone. | review |

### R-FMT: Studio's files

| ID | Rule | Checked by |
|---|---|---|
| R-FMT-1 | Each file Studio writes (a model, saved connections, settings, the layout, the assistant's log) **shall** carry a format version of 1. Until the first release is published a format changes in place, and no reader of an older layout is kept; a file of another version is refused, saying so. | tests |
| R-FMT-2 | Each format **shall** be described in the manual, with an example that Studio reads. | review |

### R-PLAT: platforms

| ID | Rule | Checked by |
|---|---|---|
| R-PLAT-1 | Studio **shall** build, run and pass its checks on Linux, macOS and Windows (D3, D4). | CI |
| R-PLAT-2 | Code of one platform **shall** be chosen by `cfg`, and elsewhere refused with Studio's error, saying so; never silently something else. | tests; review |
| R-PLAT-3 | Paths **shall** be made by `Path` and `PathBuf`, and files kept with LF line endings (`.gitattributes`). | review |
| R-PLAT-4 | Code built for one platform only **shall** say, when handed back, that it was not run on the others. | review |

---

## 4. Test rules

### R-TEST: levels and layout

| ID | Rule | Checked by |
|---|---|---|
| R-TEST-1 | A test **shall** sit at the lowest level that shows its requirement: a unit test of the backend or the front end, a test of the backend over a server it starts, or a test of the front end over a mocked IPC. | review |
| R-TEST-2 | Tests **shall** derive from Turborel's manual, turborel-client and these rules, not from the code: normal cases, boundaries, and failures with the exact SQLCODE and SQLSTATE expected. | review |
| R-TEST-3 | A test's name **shall** say the behaviour checked. | review |
| R-TEST-4 | Test code may assert, print and use literal fixtures; every other rule applies. | the linters' configuration |
| R-TEST-5 | Tests **shall** be deterministic and independent: no clock, randomness, network beyond loopback, or order between them. A live test runs against a server on loopback that the shared harness starts, on port 17440 and a data directory of its own. | review |
| R-TEST-6 | Every fixed defect **shall** get a regression test that fails without the fix, its doc comment saying so. | review |
| R-TEST-7 | There **shall** be one harness of each kind, written once and reused: one Rust live-server harness, one Vitest setup, one mock model server. No test file makes a framework of its own. | review |
| R-TEST-8 | Live tests **shall** run against `ghcr.io/turborel/turborel:nightly` in CI on Linux, set up by the shared harness, with test certificates made as it starts, SCRAM users and SERVER.TRUST_LOCAL. | CI |
| R-TEST-9 | No test **shall** call a real model or need a key; the assistant's tests use the mock model server. | review |

### R-TRACE: traceability

| ID | Rule | Checked by |
|---|---|---|
| R-TRACE-1 | Every test **shall** cite what it verifies, a Rust test in its doc comment and a TypeScript test in its title, with a tag of D6. | the checks tool |
| R-TRACE-2 | A citation **shall** name a heading, decision or rule that exists. | the checks tool |
| R-TRACE-3 | Code implementing a requirement **shall** cite it (R-DOC-4). | review |
| R-TRACE-4 | CONFORMANCE.md **shall** change with the change that implements or changes a row; a row is marked done only where its code exists and tests citing it pass. | review |

---

## 5. Coverage

| ID | Rule | Checked by |
|---|---|---|
| R-COV-1 | Coverage **shall** be measured by `cargo xtask coverage`, over the Rust crates and the front end, by every test. | the checks tool |
| R-COV-2 | Coverage **shall not** fall below the floors (D7); a change raising it **should** raise them. | the checks tool, in CI |
| R-COV-3 | A gap is closed by a test derived from a requirement, or by removing dead code; never by a test of no requirement, and never by excluding the code. | review |

---

## 6. Process and tools

| ID | Rule | Checked by |
|---|---|---|
| R-PROC-1 | `cargo xtask verify` **shall** pass before every commit; CI adds every platform, the Tauri build, the live tests, coverage and the supply chain (D4). | pre-commit hook; CI |
| R-PROC-2 | Every change **shall** be reviewed against the checklist below. | review |
| R-PROC-3 | Commits **should** be small and single-purpose, in CONTRIBUTING.md's form (`area: summary`, then why), citing the rules applied or changed. | review |
| R-PROC-4 | A threshold change **shall** change RULES.md and the configuration that holds it together. | review |
| R-PROC-5 | Project automation **shall** be a `cargo xtask` command, never a shell script; npm scripts only call tools, and the git hook only hands over to the checks tool. | review |
| R-PROC-6 | CI's actions **shall** be pinned by their full commit SHA, with the version in a comment. | review |
| R-PROC-7 | A release **shall** be published only as VERSIONING.md says, by the maintainers (D5). | review |
| R-PROC-8 | No commit, file or pull request **shall** carry AI or agent attribution, a DCO or a `Signed-off-by:`; contributors own their code. | review |

The review checklist:

- Turborel's manual cited in code (R-DOC-4) and tests (R-TRACE-1);
- normal and failure tests (R-TEST-2), and a failing-first test for a
  fix (R-TEST-6);
- every failure Studio's, carrying its condition (R-ERR);
- no magic numbers or strings (R-CONST);
- no secret disclosed, every IPC argument validated, no statement run
  the user did not run (R-SEC);
- comments explain why (R-DOC-2), and follow the change (R-DOC-3);
- CONFORMANCE.md (R-TRACE-4), the manual (R-DOC-7) and TODO.md updated
  where they change.

---

## 7. The decisions

### The subjects every Turborel repository decides

#### D1. A Tauri application: a Rust backend over turborel-client and the embedded engine, a webview that holds no secret

- **Backend:** `core/` does the work: the connection manager, each
  connection, to a server through turborel-client or to an embedded
  database through the `turborel` crate (D59), on a worker thread of its
  own, the catalog, the analyzer, models and the assistant. It has no user interface, and is tested
  without a window.
- **Application:** `src-tauri/` holds the window and the commands, each
  a thin layer that validates its arguments and calls `core`.
- **Front end:** `ui/` draws, and reaches the backend through the
  commands alone. It holds no secret and sends nothing to the network.
- **Streams:** long work sends its rows, notices and progress as events
  on a channel the command is given.
- *Why:* the code that holds secrets and talks to servers is Rust, where
  it is checked and tested; the webview, the part that renders what a
  database gives, can reach nothing but what the backend offers.

#### D2. The front end: React and TypeScript on Vite

- **Language:** TypeScript, strict (R-TS-1).
- **Framework:** React (D11), with CodeMirror 6 (D12), Glide Data Grid
  (D13), dockview (D14), and React Flow with dagre (D15).
- **Build:** Vite (D18), into `dist/`, which Tauri bundles.
- *Why:* the editor, grid, dock and diagram libraries Studio needs are
  each production-grade for React, and TypeScript types what the backend
  gives (R-TS-2).

#### D3. The platforms and the toolchains

- **Platforms:** Linux with WebKitGTK 4.1, macOS with WKWebView, Windows
  with WebView2, as Tauri 2 supports them.
- **Rust:** the toolchain Turborel pins, 1.99.1, in `rust-toolchain.toml`.
- **Node.js:** 24 or later, for the front end's tools; CI uses 26.
- *Why:* one toolchain with Turborel's keeps turborel-client building as
  it does in Turborel's own CI; Node.js 24 is the oldest release its
  makers still support.

#### D4. One command runs every check, before each commit and in CI on three platforms

- **The command:** `cargo xtask verify`, stopping at the first failure:
  the repository's rules, rustfmt, Prettier, `tsc`, ESLint, Clippy, the
  Rust tests and Vitest.
- **Coverage:** `cargo xtask coverage` (D7).
- **Supply chain:** `cargo xtask audit` (D23).
- **The hook:** `.githooks/pre-commit` hands over to `verify`, a script
  only because git runs hooks as scripts.
- **CI:** `verify` and a Tauri build on Linux, macOS and Windows; the
  live tests against the nightly image, coverage and the audit on Linux.
  Every action is pinned by its full commit SHA, and Dependabot proposes
  each bump, of a crate, a package or an action, once its release is 14
  days old, its cooldown R-DEP-3's two weeks.
- *Why:* one command, the same everywhere, is what a contributor runs
  and what CI holds them to.

#### D5. The version is the Turborel release's: 0.1.0, Turborel's first

- **Number:** the Turborel release Studio is made for, the version of
  the Turborel commit D10 pins, 0.1.0, Turborel's first release, written
  once in the workspace's `Cargo.toml`;
  `package.json` and `tauri.conf.json` are held to it by a test.
- **Tags:** exactly the server's release tag.
- **Publishing:** nothing until the maintainers publish a release (VERSIONING.md).
- *Why:* one number tells a user which server a Studio is made for.

#### D6. Tests and code cite Turborel's documents by their headings

- **`[CLIENT <heading>]`:** a heading of The Client Library,
  `doc/client/03-library.md`, or of Connection Settings, Pipelines and Pools,
  `doc/client/04-library-connections.md`, in Turborel's repository.
- **`[DOC <page> <heading>]`:** a heading of any other page of
  Turborel's manual, by its path under `doc/`, as
  `[DOC sql/07-information-schema.md TABLES]`.
- **`[STUDIO <heading>]`:** a heading of this repository's manual.
- **`[DESIGN] D<n>`** and **`[RULE] R-<id>`:** this file's.
- **The copy:** `xtask/turborel-headings.tsv` holds the headings of
  Turborel's manual at the commit D10 pins that a file of Studio's
  cites, and no other, so nothing of Turborel's manual Studio does not
  use, as a heading naming another product, is kept in its files; made
  by `cargo xtask headings`. The checks tool refuses a citation of what
  is not there, and a heading copied that nothing cites: a new citation
  is copied by running `cargo xtask headings` again.
- *Why:* a heading is what a reader finds; the copy checks citations with
  no checkout of Turborel.

#### D7. Coverage floors, enforced in CI, that only rise

- **Rust:** lines and regions of `core/src` and `src-tauri/src`, by
  rustc's source-based coverage and the toolchain's LLVM tools, held to
  `xtask/src/coverage.rs`'s floors.
- **TypeScript:** lines, branches, functions and statements of `ui/`,
  by Vitest's V8 coverage, held to `vite.config.ts`'s floors.
- **Rising:** a change that raises coverage well above a floor raises it.
- **Below 100 %:** the program's `main` and `run` open the platform's
  window, which no test can; the keychain's test touches the platform's
  own keychain, so it runs where CI or a person sets
  `STUDIO_TEST_KEYCHAIN` (D16); the managed policy's readers of the
  platform's place run on CI's macOS and Windows runners alone, by
  `cargo xtask managed-policy` (D84); `ui/main.tsx` only mounts the window,
  which the tests render themselves.
- *Why:* untested code is where the defects are.

#### D8. Where these rules depart from the toolkits' conventions

- **Sizes:** functions and files are bounded (R-SIZE), where React and
  Tauri projects commonly leave them to taste.
- **Errors:** every failure is Studio's, with its SQLCODE and SQLSTATE
  (R-ERR-1), where a Tauri command commonly returns a string.
- **Layout:** the front end is `ui/`, not Vite's `src/`, so `src` names
  no folder of two languages.
- *Why:* each keeps a rule every Turborel repository holds.

### Studio's own

#### D9. Tauri 2 for the desktop shell

- **Chosen:** `tauri` 2.12.7 and `tauri-build` 2.7.6, `@tauri-apps/api`
  2.12.5 and `@tauri-apps/cli` 2.12.6; MIT or Apache-2.0.
- **Readiness:** Tauri 2 is its makers' stable major release, supported
  on Linux, macOS and Windows.
- **Use:** the window, the commands and their permissions, channels for
  streams, the native menu, and the bundles. No plug-in is granted to the
  webview (R-SEC-5).
- *Why:* the platform's own webview, a Rust backend, and permissions per
  window and command.

#### D10. turborel-client, a git dependency at a pinned commit

- **Chosen:** `turborel-client` (features `tls`, `scram`,
  `system-roots`), `turborel` and `turborel-protocol`, and the plug-ins
  an embedded database is given (D59), `turborel-aes`, `turborel-lz4`
  and `turborel-simd`, from
  github.com/turborel/turborel at commit
  `c361187de7c95cf70cc3c0dcfac5a8509cf1a713` of `main`; BSD-2-Clause
  Plus Patent.
- **Not crates.io:** the 0.0.0 crates published there are frozen and
  never used.
- **Moving:** a new pin is a commit of its own, which moves the pin in
  `Cargo.toml` and `core/src/version.rs`, copies the headings again
  (D6), and follows what changed.
- *Why:* Studio is a client of the server Turborel's main builds, and
  turborel-client is the reference client; a pin makes each build the
  same.

#### D11. React 19

- **Chosen:** `react` and `react-dom` 19.3.1, `@types/react` and
  `@types/react-dom` 19.3.0; MIT.
- **Readiness:** React 19.3 is a stable release its makers support; 18
  has had no release since 18.3.1, while their fixes come to the 19
  lines.
- **Glide Data Grid:** its 6.0.3 (D13) names React 16 to 18 as its
  peers. Its makers' README names 16 to 19, and their main line added
  19 to those peers alone, with no change to the grid's code, in a
  release not yet stable; `package.json`'s `overrides` gives the grid
  Studio's React until a stable release names 19.
- *Why:* the React its makers fix.

#### D12. CodeMirror 6 for the SQL editor

- **Chosen:** CodeMirror 6's packages (`@codemirror/*`), MIT, from M4.
- **Readiness:** version 6 is its maker's stable, maintained line.
- **Use:** a Turborel SQL mode built from Turborel's key words, and
  completion from the catalog.
- *Why:* an editor built for extension, with no eval.

#### D13. Glide Data Grid for results

- **Chosen:** `@glideapps/glide-data-grid` 6.0.3, MIT, with its peer
  packages `lodash` 4.18.1, `marked` 4.3.0 and
  `react-responsive-carousel` 3.2.23, from M5; `minimatch` 11.0.10 put
  under its build tool's packages, whose own was found vulnerable, as
  11.0.4 and 11.0.9 later were (GHSA-cf2h-pxjq-68xw, GHSA-c859-jr93-m5j4,
  GHSA-hqmv-qgp3-jx75, fixed in 11.0.8; GHSA-3924-r96c-gp9w, fixed in
  11.0.10, BlueOak-1.0.0, taken as R-DEP-3 names it), and Studio's React
  given it (D11); `marked`
  stays at 4, the grid's peer.
- **Readiness:** 6.0.3 is its makers' latest stable release.
- **Use:** a canvas grid that asks for the cells it draws, so the
  backend's pages fill it as it scrolls (R-SAFE-1). A header's click
  sorts and selects nothing; a drag selects a range, a row's number its
  row. Its overlay editor is not used, so it needs no portal.
- **Tests:** jsdom has no canvas, so the one setup gives the tests a
  table in its place that asks for its cells as the grid does
  (R-TEST-7).
- *Why:* a virtualized canvas grid draws millions of rows without a DOM
  node each.

#### D14. dockview for the dockable panels

- **Chosen:** `dockview-react` 8.9.1, with `dockview`, MIT.
- **Readiness:** its maker's stable major release, with no runtime
  dependency beyond its own core.
- **Use:** the panels, tabs and groups, and the layout saved and restored
  (from M2), in Studio's colours (D20).
- *Why:* panels that dock, tab and float, with layouts as data.

#### D15. React Flow and dagre for diagrams

- **Chosen:** `@xyflow/react` 12.12.1 and `@dagrejs/dagre` 3.1.3, MIT,
  from M5.
- **Readiness:** each its makers' stable major release.
- **Use:** a result's rows as nodes and edges (D39), and a model's
  tables as nodes and foreign keys as edges (D46), laid out by dagre. Its attribution
  link is hidden, as its MIT license allows: a link would lead the
  webview to a remote page (R-SEC-4).
- *Why:* diagrams of many tables, laid out automatically.

#### D16. The keychain through keyring-core and each platform's store

- **Chosen:** `keyring-core` 1.1.0, with `apple-native-keyring-store`
  1.0.3 (the macOS Keychain), `windows-native-keyring-store` 1.1.0 (the
  Windows Credential Manager) and `zbus-secret-service-keyring-store`
  1.0.1 (the Secret Service, on Linux and the other Unix systems), each
  chosen by `cfg`; MIT or Apache-2.0.
- **Not `keyring`:** its makers advise an application to link
  keyring-core and the stores it needs, as here, rather than that crate.
- **No global store:** each entry names its store, so no store is set
  for the process (R-SAFE-4).
- **Readiness:** each its makers' stable 1.x release.
- **No keychain:** where none opens, as a Linux session with no Secret
  Service, a password is kept in memory until Studio closes, and the
  connection dialog says why it cannot be saved.
- *Why:* secrets kept by the platform, never in Studio's files (R-SEC-1).

#### D17. serde and serde_json for the IPC and the files

- **Chosen:** `serde` 1.0.229 and `serde_json` 1.0.157, MIT or
  Apache-2.0.
- **Use:** the commands' arguments and results, and Studio's files
  (R-FMT-1).
- *Why:* Tauri's own encoding of its IPC, and the Rust ecosystem's
  standard.

#### D18. The front end's tools: Vite, TypeScript, ESLint, Prettier and Vitest

- **Chosen:** `vite` 8.3.8 with `@vitejs/plugin-react` 6.3.0;
  `typescript` 6.0.3; `eslint` 10.15.0 with `@eslint/js`,
  `typescript-eslint` 8.74.0, `eslint-plugin-react-hooks` and `globals`;
  `prettier` 3.10.1; `vitest` 5.1.1 with `@vitest/coverage-v8`, `jsdom`
  and `@testing-library/react`. MIT, TypeScript Apache-2.0.
- **TypeScript 6.0:** the newest that typescript-eslint supports;
  Dependabot proposes TypeScript and typescript-eslint together, and no
  major of TypeScript until typescript-eslint supports it.
- **Readiness:** each a stable release its makers support.
- *Why:* the standard tools of a React front end on Vite, one of each.

#### D19. The checks tool is Rust, in `xtask/`

- **Chosen:** `cargo xtask`, a program of the workspace, as Turborel's.
- **Commands:** `verify`, `coverage`, `audit`, `rules`, `headings`,
  `icons` and `install-hooks`.
- **Its own rules:** file sizes, doc comments and markers; the manual's
  layout and every relative link; citations; the IPC's three lists.
- *Why:* automation in the project's own language runs the same on every
  platform, and is tested (R-PROC-5).

#### D20. Two themes, their accent the icon's copper

- **Themes:** light and dark, following the system's preference; their
  palettes are `ui/theme/tokens.ts`, written as CSS variables.
- **Accent:** the copper of the icon's ribbon spiral, its main tone
  #C26B47 sampled from the fills of `artwork/studio-icon.svg`. White on
  it is too faint for text, so the chrome is filled, under white text, by
  the ribbon's deeper step, #A74C2E, a fill of the same file, which also
  draws accent text and focus rings on the light background; on the dark
  background, a lighter step, #DE9776, also of the file, draws them.
- **Contrast:** tests hold every pair to WCAG 2.2 AA (R-UI-2), the
  editor's, popups' and fields' of D74 among them.
- *Why:* the copper is Studio's mark; its steps keep the accent legible
  as a fill under text and as text or a ring on either background.

#### D21. The icon set, made from Studio's icon by `cargo xtask icons`

- **Source:** `artwork/studio-icon.svg`, Studio's vector artwork,
  kept unchanged: a copper ribbon spiral on a white superellipse tile,
  824 on a 1024 grid, with a faint hairline edge and a transparent
  margin, so one file serves every platform; `artwork/studio-icon.png`
  beside it is the same at 2048 pixels.
- **The set:** `cargo xtask icons` runs Tauri's CLI on it, into
  `src-tauri/icons`, and removes the CLI's mobile folders; Studio is
  built for the desktop alone.
- *Why:* the icon set is made again by one command anyone can run, from
  the one file kept of it.

#### D22. The webview's content security policy

- **Policy:** scripts, styles, fonts and images from the application
  alone; IPC to Tauri's own scheme; no objects, frames, workers, forms or
  base URI.
- **Styles:** `style-src` allows inline styles, which CodeMirror and the
  grid inject, and Tauri is told not to add nonces to it
  (`dangerousDisableAssetCspModification`), which would disable that.
  Scripts keep Tauri's hashes and nothing inline.
- **Prototypes:** `Object.prototype` frozen by the window's entry once
  every module has run, not by Tauri's `freezePrototype` before any has:
  d3, which React Flow reads (D15), sets `constructor` on objects of that
  prototype as its modules run, which a prototype frozen before refuses,
  so the window ran no module at all and stayed blank (D49).
- *Why:* no remote content and no eval (R-SEC-4); inline styles cannot
  run code.

#### D23. The supply chain: cargo deny and npm audit

- **Rust:** `cargo deny`, by `deny.toml`: advisories, licenses, bans and
  sources; crates come from crates.io, and Turborel's from its
  repository alone.
- **npm:** `npm audit --omit=dev`, of the packages that ship.
- **ring:** never in the tree of a platform Studio is built for, each of
  `deny.toml`'s; TLS is rustls on aws-lc-rs, as Turborel's. quinn's
  protocol crate names ring for `wasm32-unknown-unknown` alone (D56).
- **Where:** `cargo xtask audit`, in CI.
- *Why:* every library Studio ships is a library it answers for.

#### D24. Each connection on a worker thread the manager holds

- **Workers:** `ConnectionManager` starts one thread for each connection,
  named `studio-connection-<n>`, which connects, then owns the connection
  and answers its requests in turn, over a channel. `threads` lists them,
  and closing a connection, or the manager, ends its thread.
- **Commands:** each runs on Tauri's pool of blocking threads, so the
  window never waits on a server; that pool is Tauri's runtime's, not
  Studio's.
- **Cancel:** through turborel-client's canceller, or an embedded
  session's own (D59), from the caller's thread, while the worker waits
  on its statement.
- **Lost:** a connection lost is told once, as the event `Lost`, and
  takes no more until it is reconnected by the settings it was made by.
- **Events:** notices and losses go to one hub, the backend's one stream
  of events, which tells the webview, as the event `studio:event`, and
  any other sink that listens, as the tests' do.
- *Why:* turborel-client is blocking, and a connection is one session
  answering one request at a time; a thread of its own keeps each
  session's order, and a named, held thread is one that ends (R-SAFE-5).

#### D25. A result read through its cursor, its pages spooled sealed

- **Cursor:** a statement that has columns is prepared, its cursor opened,
  and read a page of 500 rows at a time as the grid asks; another is
  executed; one the server cannot prepare (SQLSTATE 42000, a rule
  broken or no `<preparable statement>`) is run directly, its own
  failure the one told.
- **Pages:** each page, as the server's text of each value, is appended
  to a spool file as it comes; the latest 8 stay in memory, the rest are
  read back from the file.
- **Sealed:** each page is sealed by AES-256-GCM under a key made for the
  result and held in memory alone; the file is its owner's alone, in the
  application's cache, removed with the result, and any a Studio left
  behind removed as it starts.
- **Bound:** a spool holds at most 1 GiB; past it, a result is to be
  exported, not browsed.
- **Dependency:** `aws-lc-rs` 1.18.2, ISC and Apache-2.0, the
  cryptography rustls already builds on; its makers' stable release.
- *Why:* a result of any length is browsed with bounded memory
  (R-SAFE-1), and its rows written to disk are of no use to anyone else
  (R-SEC-2).

#### D26. Studio's defaults for a connection: TLS verified, its name told

- **TLS:** `verify-full` where no layer names a mode: given as the
  environment's layer, below the program's settings and a service, so
  each of those still names its own; turborel-client's own default is
  the same (`[CLIENT TLS by mode]`).
- **Authorities:** the platform's are trusted where the settings name
  none and reach a host over TCP, so `verify-full` has authorities to
  verify by; settings of local sockets alone use no TLS, and trust none.
- **Where:** the database, of those the server serves, and the role the
  session sets as it signs in, each a field of the dialog, as
  turborel-client's `database` and `role`; none, the server's default
  database and the user's default role. The range of a cluster the
  connection is for, `range`, a field of the dialog's More, a number
  from 1: a node that does not write it refuses with SQLSTATE 08T03 and
  its writer's address, which turborel-client connects to next
  (`[CLIENT Connecting by settings]`).
- **Name:** the attribute `application` is `Turborel Studio`, unless the
  settings name one.
- **Layers:** otherwise every setting is turborel-client's, read as it
  reads them: the URI, then the dialog's fields over it, then a service,
  the environment and the client's defaults.
- *Why:* TLS verified by default for every host but a local socket
  (R-SEC-3), and an operator sees which sessions are Studio's.

#### D27. The live tests: one harness, one server, made as it starts

- **Harness:** `core/tests/live` is one test program with a harness of
  its own: it starts the server once, runs each test, and stops the
  server whatever fails, so nothing is left running.
- **Server:** the one `TURBOREL_TEST_SERVER` names, a `turboreld` path,
  or `docker:` and an image, as CI's `ghcr.io/turborel/turborel:nightly`;
  on port 17440, its data under `.claude/live/<pid>`; with TLS, a
  client authority, SERVER.TRUST_LOCAL on, a Unix socket on Unix, and an
  owner of a password.
- **Certificates:** made as it starts by `rcgen` 0.14.10 on aws-lc-rs,
  MIT or Apache-2.0, its makers' stable release; none is committed.
- **Unset:** with no server named, the live tests are skipped.
- *Why:* every connection path is tested against a real server, the one
  CI runs (R-TEST-8), and one harness serves every live test (R-TEST-7).

#### D28. Saved connections: a file of no secret, passwords in the keychain

- **The file:** `connections.json`, in the application's configuration,
  format 1, its owner's alone, at most 4 MiB and 1000 connections.
- **A connection:** an identifier of 16 random octets, a name, its
  folders (at most 8 deep), its settings with no password, its
  environment (development, test or production), its colour, whether it
  is read-only, and whether it is pinned.
- **Its password:** in the keychain as `connection:<identifier>`, under
  the service `com.turborel.studio`; the front end is told whether one
  is saved, and a password typed goes one way, to the backend.
- **Recent:** the 10 used last, the latest first.
- *Why:* a person's connections are kept and grouped as they work, with
  no secret on disk (R-SEC-1, R-SEC-2).

#### D29. Guards on what runs, by Turborel's own parser

- **Classified:** each statement of a script, split as the server splits
  it, is parsed by the `turborel` crate's parser, of the commit D10 pins,
  and classed by the kind of its syntax tree: read, transaction,
  session, write rows, change schema, security, administration, or
  unclassified. A script is as strict as its strictest statement.
- **Fail closed:** what does not parse, dynamic SQL, CALL, compound
  statements and EXECUTE GQL are unclassified, the strictest. A query
  that holds a data change delta table writes rows. EXPLAIN ANALYZE of
  an INSERT, UPDATE, DELETE or MERGE runs it for real, so it is
  classified as that change, what it destroys and its floor with it; the
  assistant's explain tool writes plain EXPLAIN of a query alone.
- **Destroys:** every DROP, TRUNCATE, and DELETE or UPDATE without WHERE.
- **The guards:** a statement that destroys, or one unclassified, asks
  first on every connection; a production connection asks before one
  that may write; a read-only one refuses one that may write, or that
  makes a transaction READ WRITE (SQLSTATE 25006), and begins each
  transaction by SET TRANSACTION READ ONLY, so the server refuses what
  the guards might miss, with its own SQLSTATE 25000 (SQLCODE -917), or
  25006 of TRUNCATE TABLE and MERGE, given as it gives it.
- **Where:** in the connection manager, so every path a statement takes,
  typed, made by a dialog, or proposed by the assistant, goes through
  them; the front end only shows what to confirm.
- **The floor:** each statement the assistant may never run is marked
  as it is classified (`core/src/guard/classify.rs`), for M9.
- *Why:* a database's own grammar is the one way to know what a
  statement does; guessing from its words fails open.

#### D30. Commands by name: the menus, the keys and the palette

- **Commands:** each a name, a title, a category, a default key and what
  it does, in `ui/commands/commands.ts`.
- **Menus:** the platform's own menu bar, its items Studio's commands by
  name, told to the webview as `studio:menu`; Edit's and Window's items
  are the platform's.
- **Keys:** written `Mod+Shift+P`, `Mod` Cmd on macOS and Ctrl
  elsewhere; each rebindable in the settings, or unbound. The menus show
  no keys, so a key rebound is never run twice.
- **Palette:** every command by its title, filtered as typed.
- *Why:* one list, so a menu, a key and the palette never disagree, and
  every action is reachable by the keyboard (R-UI-1).

#### D31. The front end's state: one store per window

- **The store:** an object the window makes, holding the settings, the
  saved and open connections, the dialog shown and the last failure,
  given to the components by a React context (R-SAFE-4).
- **Actions:** each calls the backend through `ui/ipc/` and changes the
  store with what it gives; a failure is kept as the error shown.
- **No library:** React's own `useSyncExternalStore`.
- *Why:* one place to read and test what the window shows, with no
  dependency.

#### D32. A connection's colour tints the window

- **The colour:** the one a connection is given, else its environment's:
  production #B3261E, test #7A4F00, development none.
- **Tinted:** the window's frame and its status bar, and the
  connection's mark in the explorer, each under white text held to
  WCAG 2.2 AA (R-UI-2).
- *Why:* which database a statement goes to is seen at a glance, and
  production by its red.

#### D33. The catalog: the Information Schema, read as the tree opens

- **The source:** the Information Schema's views alone, as the session's
  user may see them, by queries that change nothing, over the
  connection's own worker; each list at most 20,000 rows, a schema of
  more saying so.
- **Read as opened:** the schemas first, a schema's objects as it opens,
  a table whole as it opens or is selected; kept in the window's store
  until Refresh, or the connection ends.
- **A table's columns:** their types as the server declares them, by a
  description of `SELECT *` of the table, else as COLUMNS gives them; a
  NOT NULL column's check is shown as NOT NULL, not as a check.
- **The server's indexes:** an index whose name holds a period is a
  key's, and one PARTITION_INDEXES names on a partition its table's;
  neither is written by the table's definition.
- **Definitions:** written by Studio of what it read, each name
  qualified and delimited where Turborel's lexer would read it otherwise;
  a base table's engine always named by USING, as the database run on
  may keep its tables in another, and its options of a value of their
  own by WITH, of TABLE_OPTIONS; each kind made again of its definition
  by a live test.
- **Favourites:** kept with the saved connection, at most 500.
- *Why:* the Information Schema is the standard's description of a
  database, so the explorer shows what a user may see and nothing else.

#### D34. A file saved through the platform's dialog, by the backend

- **Chosen:** `tauri-plugin-dialog` 2.8.4, Tauri's own; Apache-2.0 or
  MIT; on `rfd` 0.17.2, MIT.
- **Backend only:** the plug-in's commands are granted to no window: the
  command `save_text_file` opens the dialog and writes the file the user
  chose, so the webview reaches no file system (R-SEC-5).
- **Bounds:** at most 64 MiB of text, a name of at most 255 characters
  with no separator of a path.
- **Readiness:** a stable 2.x release, of Tauri's own workspace of
  plug-ins.
- *Why:* the platform's dialog is the one a person knows, and choosing
  the file is theirs.

#### D35. Icons: Phosphor's, one set, in the theme's colours

- **Chosen:** `@phosphor-icons/react` 2.1.10, MIT, its own stable
  release, each icon imported from its own module so only those used
  are built.
- **One registry:** `ui/icons/Icon.tsx` names each icon for what it
  stands for, a command, a panel or a kind of object, so the toolbar,
  the palette, the list of keys, the tree, the details and the dock's
  tabs show the same one.
- **Weights:** regular; duotone for emphasis, as a favourite or a pin
  set.
- **Colours:** running green, stopping and cancelling red, committing,
  rolling back, connecting and disconnecting each its own, from the
  theme's tokens, each at least 3:1 on every ground (R-UI-2); every other
  icon the text's.
- **Sizes:** 16 pixels in trees, lists and tabs, 18 in the toolbar; SVG,
  so crisp at any scale.
- **Named:** an icon is hidden from assistive technology; a button of an
  icon alone has an accessible name and a tooltip.
- **The menu bar:** the platform's, without icons, as the platforms'
  own menus seldom have them; its items are the same commands.
- *Why:* a classic database IDE's toolbar and tree are read by their
  icons, and one set keeps them alike everywhere.

#### D36. Worksheets: scripts split as the server splits them, run through the guards

- **Split:** by turborel-client's splitter, as the server splits a
  request of several; each statement's place given in UTF-16 code units,
  as the editor counts, and its class.
- **Judged once:** a script's statements together, by the connection's
  guards (D29), then each run in turn until one fails or the run is
  stopped; CONNECT, SET CONNECTION and DISCONNECT refused, as each
  connection is bound to its session.
- **Markers:** `?` and `:name`, a statement's parameters, given values
  as text or NULL, each cast to the type the server describes; `${name}`,
  a script variable, replaced before the statement is sent. None read in
  a string, a delimited identifier or a comment.
- **Kept:** the worksheets, with their text, a second after they change;
  the history, at most 1000, never of a statement that changes who may
  do what; favourite queries; project folders; each a file of format 1.
- **Files:** only those chosen in the platform's dialog this session, and
  the `.sql` files of project folders, are read or written.
- **Settings:** `historyKept`, `formatKeyWords`, `formatIndent`,
  `formatLineWidth` and `notifyAfterSeconds`, each named for what it
  controls.
- *Why:* what the worksheet runs is what the server would run of the
  same text, and nothing reaches it the guards did not judge.

#### D37. The editor: CodeMirror 6 in Turborel's SQL

- **Chosen:** `@codemirror/state` 6.7.6, `view` 6.43.15, `commands`
  6.11.1, `language` 6.13.1, `search` 6.7.2, `autocomplete` 6.20.4,
  `lang-sql` 6.10.0 and `@lezer/highlight` 1.2.5; MIT; each its makers'
  stable 6.x or 1.x release.
- **Turborel's dialect:** the reserved words from Turborel's own lexer,
  given by the backend; the words its statements read, and its types,
  from its manual's appendix of key words and chapter of data types.
- **Completion:** of the catalog the explorer has read, a table's
  columns read as they are asked for; snippets of fields.
- **Keys:** Studio's commands' keys taken before the editor sees them,
  so each is the same everywhere; the editor's own keys the rest.
- *Why:* an editor of SQL that people know, kept to Turborel's language.

#### D38. A run's end notified by the platform, from the backend

- **Chosen:** `tauri-plugin-notification` 2.8.1, Tauri's own; Apache-2.0
  or MIT; its makers' stable 2.x release.
- **Backend only:** the command `notify_finished` shows it, its title and
  body bounded; the plug-in's commands are granted to no window.
- **When:** a run longer than `notifyAfterSeconds`, ended while the
  window is hidden.
- *Why:* a long statement is waited on in another window, and its end
  should not be missed.

#### D39. Results: paged in a canvas grid, sorted and filtered on the server, values read whole for their viewers

- **Grid:** Glide Data Grid (D13); the next page read as it scrolls
  within 100 rows of the last read; each header its name and declared
  type; at most 500 characters of a value drawn (S-LIMIT-2).
- **Sort and filter:** the query run again within
  `SELECT * FROM (…) AS "Q" (names) WHERE … ORDER BY …`, through the
  guards, with its parameters' values; each column named by its name, or
  by its place where it has none or shares one. Only a query; the old
  result closed once the new has come, kept if it fails.
- **Views:** grid, text, a row as a form, nodes and edges (D15), and a
  plane of spatial values; columns frozen.
- **Values:** a large object sent by its locator is read whole by the
  worker, a chunk of 256 KiB at a time, at most 16 MiB (S-LIMIT-3), a
  character one as text, a binary one in Base64; each page says which
  of its cells came so. Images by their first octets, never SVG.
- **Plane, not map:** a map's tiles would be remote content (R-SEC-4),
  so spatial values are drawn on a plane alone.
- **Status bar:** exact numbers summed as decimals, never through a float
  (R-NUM-1), every one of Turborel's 38 digits kept; the average six
  digits past their scale. Approximate numbers, alone or with exact ones,
  summed as floats, each figure marked `≈` as approximate.
- **Copy:** CSV as turborel-client's export writes it, tab-separated,
  JSON, Markdown and INSERT, each value a literal of its type.
- **Export:** turborel-client's `export`, run by the worker, to the file
  the platform's dialog chooses, opened by the backend (R-SEC-5); a query
  alone, as the guards classify it. A large object is exported as its
  value, read a chunk at a time: a character one its text, a binary one
  upper-case hexits in CSV, whole in native rows.
- **Pins and comparisons:** a pinned result kept open as the worksheet
  runs again; two results compared by their rows read, as multisets.
- **Timings:** each run's time and rows kept in the window, compared with
  the run of the same statement on the same connection before.
- **Autocommit:** the session read again as a result's last row is read
  or it is closed, as `fetch-ends` ends its transaction (S-CAP-17).
- *Why:* results of any size shown, sorted and filtered as the database
  would, and every value seen as what it is.

#### D40. Completion: of the place, from the parser's scope and the catalog's cache

- **The place:** read by the statement's words before the cursor: its
  start, after FROM and the like, after a qualifier, after a table of
  FROM, after JOIN … ON, within INSERT's column list, after SELECT *,
  after CAST's AS, or a value expression of a clause.
- **The scope:** the statement's tables, aliases, common table
  expressions and derived tables, read by Turborel's parser through the
  backend, with a name where the cursor is; by its words where it parses
  neither way.
- **Words:** each of Turborel's lists (D37), offered only where its place
  allows.
- **Functions:** the rows of the tables of functions of Turborel's manual,
  copied by `cargo xtask headings` at the pinned commit, and the few its
  manual describes under headings of their own.
- **Cache:** the window's catalog, read further as asked for, never while
  the worksheet runs; read again after a definition changes, or by
  Refresh Catalog.
- **Rank:** kind, then the outermost query's scope, then how often chosen
  this session; matching CodeMirror's own, fuzzy.
- **No comments:** Turborel keeps no comments of objects, so a popup has
  none.
- **Tab:** with the list open, takes the item highlighted, as Enter
  does; with none, completes the word in place where one candidate alone
  begins with it, opens the list where several do, else moves to a
  snippet's next field or indents; Shift+Tab goes back a field or
  outdents; Home and End jump in the list. The keys are the commands
  Complete or Indent and Previous Placeholder or Outdent, bound in the
  editor alone, never by the window's handler of keys, so they may be
  rebound; CodeMirror's tab-focus mode lets Escape, then Tab, leave the
  editor.
- *Why:* completion that knows the statement and the database, and is
  never slower than the typing; the arrows to choose and Tab to take,
  without trapping the keyboard.

#### D41. Data: values written as the grid shows them

- **Text:** a value given a parameter, by the worksheet's dialog or by the
  grid, is text, cast to the parameter's type as CAST would cast it.
- **Binary:** a binary string's or binary large object's value is written
  in hexadecimal digits, in pairs, as the grid shows it.
- **Large objects:** a value longer than 64 KiB, as long as a row holds,
  is written to the server first by `create_lob`, a chunk of 256 KiB at a
  time, and sent as its locator (`[CLIENT Large objects]`).
- *Why:* what the grid shows can be written back as it is shown, and no
  message carries more than a row holds.

#### D42. Rows edited in the grid, staged, applied in one transaction

- **Where:** any result whose query reads one base table and holds its
  key, the primary key or a unique key of NOT NULL columns; each result
  column the table's of its name. A table's **Edit Rows…** opens its
  first rows, or those a condition keeps, so.
- **Staged:** cells changed, rows added and rows removed, kept in the
  run, until applied, reverted or let go; generated and always-identity
  columns, and large objects not sent whole, not edited.
- **Statements:** DELETE and UPDATE of each row by its key as read, of
  the columns changed alone; INSERT of the columns given values, or
  DEFAULT VALUES; each value a parameter (D41).
- **Applied:** judged by the guards together, then run in a transaction
  of their own, under autocommit too, committed if each UPDATE and DELETE
  changed exactly one row, else rolled back; within the session's
  transaction, if one is active, left to it. The query is run again
  after.
- *Why:* edits that cannot change rows they did not mean to, kept or
  lost together.

#### D43. Imports and exports of a table, through the backend

- **Import:** the file chosen in the platform's dialog, opened by the
  backend, read only if chosen this session (R-SEC-5); previewed by its
  first 20 records; each field taken into a column chosen or skipped;
  imported by turborel-client's `import`, by copy where the server
  grants it, a batch committed at a time, through the guards as an
  INSERT into the table. Its formats, a new table, and its progress,
  cancel and limit are D63's.
- **Export:** a table's rows, or those a condition keeps, by the
  result's export (D39).
- *Why:* data brought in and taken out at any size, the webview reaching
  no file system.

#### D44. Tables made and altered by dialogs that write their DDL

- **Create Table:** the table's name, its columns, each with its name,
  type, NOT NULL, default and key, and its constraints, primary key,
  unique, check or foreign key; the CREATE TABLE shown as it is filled
  in.
- **Alter Table:** an action of ALTER TABLE at a time, each its own
  statement, staged into a script: column added, dropped or renamed, its
  default, NOT NULL or data type set or dropped, a constraint added or
  dropped, the table renamed.
- **Names:** written as Turborel reads them back: bare where a regular
  identifier in upper case and not reserved, else delimited. Types,
  defaults and conditions as the user wrote them.
- **Run:** the DDL opened in a worksheet of the connection, and run there
  if asked, as any script, through its guards, the catalog read again
  after.
- **Generated:** a schema's objects chosen scripted by their definitions
  (D33), types, domains and sequences first, then base tables, views and
  routines, opened in a worksheet.
- *Why:* the DDL is seen, and can be changed, before it runs.

#### D45. Rows compared by the target's key, synced by a script

- **Matched:** by the target's key, which the source must have; compared
  by the columns both have, as the target types them, as their text;
  large objects not compared.
- **Read:** each table whole, in its key's order, at most 100,000 rows a
  side.
- **Script:** UPDATE of the columns that differ, INSERT of the rows the
  target lacks, DELETE of those the source lacks, each value a literal;
  opened in a worksheet of the target's connection, never run by the
  comparison.
- *Why:* two tables made the same by statements read before they run.

#### D46. Models: a schema's tables as a diagram, kept as a file of their own

- **Read:** each base table chosen of a schema, whole, from the catalog
  (D33): its columns, primary key, unique constraints, checks but NOT
  NULL's, foreign keys, and indexes not made for keys; and the schema's
  property graphs, of PROPERTY_GRAPHS, PG_ELEMENT_TABLES, PG_LABELS and
  PG_EDGE_ENDPOINTS.
- **Drawn:** React Flow (D15), each table a node of its columns and
  marks, each foreign key an edge, each graph's edge table a dashed edge
  to its vertex tables; laid out by dagre from left to right, a table
  placed kept; filtered, searched, grouped by schema.
- **Designed:** a table's form of the table dialogs' columns and
  constraints (D44), and its indexes.
- **File:** JSON, `format` `turborel-studio-model`, `version` 1, written
  and read whole, a file of another format, version or shape refused;
  the user's own, where the platform's dialog puts it.
- **Images:** SVG written of the model; PNG of that SVG drawn on a
  canvas, saved through the backend.
- *Why:* a schema seen, and designed, as a picture that is also data.

#### D47. A schema taken to a model, or to another schema, by a script

- **Matched:** tables by schema and name, columns by name, types by their
  standard names, constraints and indexes by what they are, not their
  names.
- **Script:** of Turborel's own statements: CREATE TABLE, ALTER TABLE of
  each form a change needs, DROP TABLE RESTRICT, CREATE INDEX and DROP
  INDEX; ordered so it runs; opened in a worksheet, never run by the
  comparison.
- **Two schemas:** the source's tables taken as the target schema's, and
  the script makes the target match.
- *Why:* every change read before it runs, as Turborel would run it.

#### D48. The query builder: a query written into a worksheet as it is built

- **Parts:** tables picked, each aliased by its first letter and a
  number; joins the foreign keys imply, inner or left; columns, each a
  value or of an aggregate; conditions by AND, each value a literal of
  its column's type; grouping by the columns of no aggregate; order.
- **Written:** into a new worksheet as each part changes, through its
  editor; the worksheet's to edit once the builder closes.
- *Why:* a query begun by pointing, finished as SQL.

#### D49. A window that never goes blank

- **Shown:** a failure in drawing the window shows a panel in its place,
  of its details, with Copy Details, Reset Layout and Reload; one of a
  script or a promise is told in the error banner.
- **Logged:** each is kept in `failures.log`, in Studio's configuration,
  its owner's alone, a line a failure, its lines joined, at most 16,384
  characters, the log begun again past 1 MiB, the old kept beside it. The
  window holds no secret, so the log holds none.
- **Set aside:** a file of Studio's that does not fit, too long, not JSON
  of its shape, of another format, or of a setting out of its bounds, is
  renamed beside itself, `.set-aside-` and the instant after its name, and
  read as none; the window tells it until dismissed. A part of the
  window's state that cannot be loaded leaves the others loaded.
- **Plug-ins:** the dialog and notification plug-ins are added without
  the scripts they give the webview, which is granted none of their
  commands; the notification plug-in's asked, as the page loaded, whether
  notifications are permitted, and was refused (R-SEC-5).
- **Smoke test:** `cargo xtask smoke` launches the built application under
  tauri-driver 2.1.0 and WebKit's WebDriver, on Linux under a virtual
  display, from no app data and from an earlier build's, and holds that
  its toolbar and explorer are drawn, a new worksheet opens by the
  toolbar's button and its editor's context menu opens (D53), no
  failure panel shown and none logged, and the file that does not fit
  told.
- *Why:* a window blank and silent, as d3 under a prototype frozen before
  it ran made it (D22), tells its user nothing; this one tells them, and
  the tests see what they see.

#### D50. The analyzer: rules of the catalog and the plan, each finding's fix as SQL

- **Read:** a schema's base tables whole, and INFORMATION_SCHEMA.SETTINGS,
  by the backend; partitions judged with their partitioned table.
- **Rules:** FK-NO-INDEX, INDEX-DUPLICATE, INDEX-PREFIX, TABLE-NO-KEY
  and SETTING-ADVISED in Rust, of the catalog, so the assistant (M9)
  can read them too; SCAN-NO-INDEX in the window, of the plan it parses
  (D36), with the tables it scans read of the catalog. Each finding is
  its rule's identifier, its object, what it says and its fix; sorted
  by rule, then object.
- **Settings advised:** only those whose values Turborel's Appendix C
  says lose commits or weaken authentication: LOG.COMMIT_SYNC OFF,
  LOG.DURABILITY NONE, SERVER.SCRAM_WITHOUT_TLS ON, SERVER.TRUST_LOCAL
  ON.
- **Fixes:** opened in a worksheet, never run by the analyzer; a
  constraint's index never dropped.
- **Statistics:** the costliest statements by total time, each query's
  plan opened by EXPLAIN in a worksheet; of a schema, its indexes no
  search used since the database opened, said to be counted from then,
  and its tables' and indexes' sizes; and reports of the same.
- **Waiting on the server:** the planner's column statistics, shown
  unavailable, saying why.
- *Why:* each change explained and reviewed before it runs; the same
  catalog, the same findings.

#### D51. What-if indexes: made, explained and dropped, only when asked

- **How:** CREATE INDEX, EXPLAIN of the statement, then DROP INDEX, each
  through the guards, in the worksheet; not under autocommit, ROLLBACK of
  the EXPLAIN's transaction before the drop; nothing after a make that
  failed; the drop after an EXPLAIN that failed too.
- **Asked first:** a dialog says the index is made for real, apart from
  any transaction, seen by other sessions while it stands.
- **Shown:** the plan before and the plan with the index side by side.
- *Why:* Turborel makes an index apart from any transaction (its
  `create-index.md`), so it cannot be rolled back; a hypothetical index
  waits on the server.

#### D52. Reports and charts: queries shown as tables or charts, the user's kept

- **Built in:** of the Information Schema, defined in Rust, each run by
  the live tests: objects by schema, files, indexes, table privileges,
  sessions, settings changed.
- **The user's:** `reports.json`, format 1, at most 1000, each a name, a
  query and a chart or none.
- **Run:** in a worksheet, as any query, through the guards, its
  parameters asked.
- **Charts:** bars or lines, by hand in SVG, of one scale; at most eight
  series in a fixed order of colours checked together for colour-blind
  separation against each theme's background; a legend of two series or
  more; values and labels in text's colours; the first 200 rows.
- *Why:* a query worth keeping kept with how it is read; no chart
  library for two forms.

#### D53. Context menus everywhere, of the registry, and a new worksheet a click away

- **One menu:** one open at a time, in the window's store; opened by the
  secondary button, Shift+F10 or the context menu key on what has the
  focus; kept within the window; the arrows, Home, End, Right and Left
  move and open submenus, Enter or Space chooses, Escape closes, the
  focus given back.
- **Items:** an item is a command of the registry where one does what
  it does, with its title, icon and key, disabled where it cannot run;
  else the action its button or dialog runs. Of the explorer's rows, a
  result's cells and headers, the editor, a worksheet's tab, and a
  model's tables and diagram.
- **Destructive:** marked in the colour of danger; DROP, ALTER and the
  like run in a worksheet of their own, through the guards, as typed;
  deleting a saved connection asks its name typed.
- **New worksheet:** File > New Worksheet, Mod+N, the toolbar, the plus
  after the centre's tabs, the Start panel, and the explorer's menus,
  the last on that connection, SET SCHEMA run first where the session's
  is another.
- **The webview's own menu:** left out but in fields of text.
- **Hidden columns:** drawn of no width; still copied and exported.
- *Why:* right-click everywhere and one-click worksheets make common
  actions one step; one registry keeps the menus, the palette and the
  menu bar the same.

#### D54. The plan viewer: a summary, a flow, a tree-table, the stages, the raw text last

- **Opened:** by Explain, Explain Analyze, and an EXPLAIN written in a
  script, whose PLAN rows stay the result's; never as raw text first
  unless the setting `planView` says `raw`.
- **Parser:** tolerant: an unknown line an operator of its first word,
  lines before any header a stage of their own; cost, degree, the join
  order, the query's time and each line kept. Tested on Turborel's
  EXPLAIN page's examples and a plan the server gave.
- **Summary:** rows and time; the three costliest by own time, else
  cost; warnings of rules PLAN-FULL-SCAN (10,000 rows), PLAN-SERIAL
  (65,536, EXECUTOR.PARALLEL_MIN_ROWS's default), PLAN-MISESTIMATE (ten
  times), PLAN-MANY-PROBES (10,000), PLAN-SPILL (an operator that
  spilled past MEMORY.WORK_BYTES, its bytes, partitions and passes),
  PLAN-RECHECK (an index read whose rows were judged again, half or
  more) and SCAN-NO-INDEX (D50) with its fix and what-if (D51); a data
  change's rows changed. Each operator's details tell its batches, its
  spill, and its reads of an index (entries, fetched, rechecked, leaf
  pages), and a data change's top node, `Insert`, `Update`, `Delete` or
  `Merge`, is a kind of its own.
- **Flow:** React Flow and dagre (D15), bottom to top, lines as thick as
  the logarithm of their rows, heat as a share of the time in the
  second series colour (D52); collapse, search, zoom and fit.
- **Kinds:** each operator's kind of its name, with an icon of its own: a
  scan, an index scan, a join, a semi join and an antijoin (each of the
  names main's physical plan gives, `HashSemiJoin`, `HashRightAntiJoin`,
  `NestedLoopSemiJoin`, `SemiIndexNestedLoop` and their kin, and the
  logical `Semi join` and `Anti join`, read for how they search their
  right), a mark join (`HashMarkJoin`, `NestedLoopMarkJoin`, the logical
  `Mark join`, read for what it marks by and how), a range join (`RangeJoin`, `LeftRangeJoin`,
  its note `sorted on … within … , pruned by …` read for the details), a
  sort, an aggregate (its `[streamed] group by […] computing […]`, or a
  `Distinct streamed`, read for the details: streamed or not, its keys
  and what it computes), a limit, a part in parallel, a filter, a
  projection.
- **Notes:** beside the warnings, what is well: PLAN-SEMI-JOIN of a semi
  join, and PLAN-ANTIJOIN of an antijoin, NOT IN's meaning with nulls
  kept.
- **Tree-table:** sortable by estimate, actual, loops, probes and time.
- **Compare:** two tree-tables side by side, operators matched by name
  and detail, their figures aside.
- *Why:* the raw plan is too raw to read; a plan read at a glance, its
  raw text a tab away.

#### D55. The assistant: off until turned on, called by the backend, its guard rails in code and the database

- **Providers:** Claude, by Anthropic's Messages API at
  `https://api.anthropic.com`, of `claude-opus-5-5` by default; or the
  user's own model, of a base URL, a model, a key or none, and a wire
  format, Anthropic Messages or chat completions, each read by a reader
  of its own behind one trait, so another is added beside them. One that
  calls no tools is asked with none. HTTPS, or HTTP of this machine
  alone. Off until the user turns it on, in `assistant.json`.
- **Requests:** made by the backend alone (R-SEC-12), streamed, of
  `anthropic-version: 2023-06-01`; effort `medium`, `high` of a request
  that sends a plan; `max_tokens` the policy's; tools strict and of
  `eager_input_streaming`, in one order, each input checked against its
  schema before it runs; `tool_choice` `auto`; the schema's context in
  the system prompt, sorted and of no time, cached by `cache_control`.
  `stop_reason` is read before the content: a refusal is shown with its
  `stop_details` and runs no tool. 429 and 5xx are tried again, four
  attempts in all, after `retry-after` up to a minute, else 1, 2 and 4
  seconds; any other status is told by what it means.
- **Fallbacks:** Claude's server-side fallbacks are asked for, by
  `fallbacks: "default"` and the beta header
  `server-side-fallback-2026-07-01`, so a busy model may be answered for
  by another of Claude's; the log names the model that answered.
- **Sent:** the schema's context, the worksheet's SQL, its plan and its
  first 20 rows, each but the context only as the user ticks it; the
  literals of SQL and plans redacted to `?` where the policy says, as it
  does of production at first; the whole body shown before it is sent
  where the policy says, as it does at first; a key never.
- **Tools:** the catalog's lists and descriptions, EXPLAIN, the
  analyzer's findings (D50), `run_query` once the user approves it, and
  `propose_sql`, which drafts into a worksheet. Each runs on a connection
  of the assistant's own, opened for its conversation, each transaction
  READ ONLY (D29) and each statement cancelled past the policy's seconds
  by STATEMENT.TIMEOUT_MS; as the policy's login, where it names one, so
  the database refuses what Studio might miss.
- **Policy:** each saved connection's, in `assistant-policy.json`, format
  1: a level, Off, Explain only, Read or Propose changes, Read at first
  and Off of production, never past Read there; allowed and denied
  classes and objects; objects hidden; limits of rows (100), seconds
  (30), tool calls (20) and tokens (64,000), each bounded. Every
  statement is judged by Turborel's parser through D29's classifier: the
  hard floor, a statement that does not parse, dynamic SQL, CALL and a
  compound statement are never run nor explained, and a draft of one is
  blocked, run only once the user types the object's name it names.
  Each stop names its rule. A corpus of statements blocked at every
  level, `core/src/assistant/blocked.sql`, runs in the tests.
- **Questions:** each turn runs on a thread named
  `studio-assistant-<conversation>`; a request to show or a query to
  run is told the window as the event `assistantAsks`, of a number the
  window answers by, waiting 30 minutes before it is taken as no.
- **Log:** `assistant-audit.jsonl`, the owner's alone, an entry a line,
  each of format 1: of each request, sent or not, its time, provider,
  model, connection, kinds of context, tool calls and what became of
  them, its stop and its tokens; begun again past 1 MiB; no key nor
  value.
- **Tests:** a mock model, a local HTTP server on a thread named
  `studio-mock-model` speaking both wire formats; no test calls a real
  model nor needs a key. A check against the real API, for a maintainer
  with a key, is in TODO.md.
- **Dependency:** `reqwest` 0.13.5, MIT and Apache-2.0, without its
  default features, of `rustls` and `blocking`: rustls on aws-lc-rs, no
  ring (D23); the HTTP client of the Rust ecosystem, of its makers'
  stable release line.
- *Why:* an assistant must be clear and safe: one that can never, for
  example, drop a database. What it may do is
  decided by Studio and the database, never by what a model is told,
  so no answer, nor text it reads, talks its way past it.

#### D56. Live Sessions: a workspace's state shared, filtered, end to end over QUIC, each viewer admitted

- **What:** a presenter's workspace's state, of the tabs picked: a
  worksheet's title, SQL, selection, the result shown, its latest 50
  messages and plan; a model's diagram; the analyzer's findings; the tab
  shown and the pointer. The window reads it four times a second and
  sends what changed; the backend filters it (`core/src/live/share.rs`)
  before it leaves: a tab's connection is never sent, its environment
  read of the manager, a closed one judged production's; an environment
  of no sharing left out, one of no values sent of no row nor message;
  rows cut to the session's limit; masked columns of no value; 8 MiB at
  most. A viewer reads what it is shown back into its shape, or drops it,
  and holds it in memory alone.
- **Crate:** `turborel-studio-live` (`live/`) knows nothing of a
  workspace: invitations, the transport, the host, the guest, the relay.
- **Transport:** QUIC by `quinn` 0.11.12, MIT and Apache-2.0, without its
  default features (no ring), of `runtime-tokio` and `rustls-aws-lc-rs`;
  TLS 1.3 alone by `rustls` 0.23.46 on aws-lc-rs; through a relay, a TLS
  1.3 session of the guest and host inside the relay's stream, by
  `tokio-rustls` 0.26.6; `tokio` 1.54.1, the runtime quinn and Tauri
  share. quinn claims no 1.0: its makers' README tells of 30 releases
  since 2018, tested on Linux, macOS and Windows on stable Rust; it is
  the QUIC this design names. Frames are JSON, each its length first, at
  most 16 MiB.
- **Identity:** a certificate made by `rcgen` for each session as it
  starts, its key in memory alone; a guest accepts the certificate of
  the invitation's fingerprint alone, its handshake's signature checked.
- **Invitations:** `turborel-live:` and base64 of their JSON: the
  session, the fingerprint, a 32-byte secret, the expiry, the direct
  addresses and the relay; one use, 1 to 60 minutes.
- **Admission:** a guest says hello with the secret and its name; the
  host's user admits it by name beside the safety code, six digits of
  the TLS session's exported keys (RFC 8446 §7.5), shown on both sides;
  10 minutes, then refused. A refusal and the end are told before the
  connection closes.
- **Roles:** one presenter, the host or a guest it hands the role to,
  whose state the host passes on; Suggest granted per guest, where the
  settings allow, its SQL opened in a worksheet, never run by itself;
  hands; remove; end.
- **Relay:** `studio-relay`, no accounts, sessions in memory, the first
  host of an identifier holding it while its connection lasts; limits
  of sessions and guests; its certificate made at start or kept by
  `--identity`, pinned by the fingerprint the settings name. Turborel
  runs no relay: a session is reached directly, or through a
  `studio-relay` its user hosts, and no relay's address is set or named
  anywhere in Studio, so no one's sessions pass a machine they did not
  choose.
- **Settings and log:** `live-sessions.json`, format 1, every choice of a
  safe default (production shares SQL and schema alone; no copying;
  direct only), and a lock so a session never widens them;
  `live-sessions-audit.jsonl`, D55's log of JSON lines.
- **Threads:** the backend's runtime's, named `studio-live`; the relay's
  `studio-relay`.
- **Tests:** a host, guests and a relay in one process
  (`live/tests/sessions.rs`): pinning, expired and used invitations, a
  refused joiner, removal, the end, and a relay that reads nothing; two
  Studios' services, directly and through a relay; and, live, a shared
  worksheet of a connection to the server in which no setting nor
  secret of the connection appears, nor in the bytes the relay passed.
- *Why:* a presenter shows their Studio to others, securely, with
  nothing copied and pasted; what leaves is decided by the backend, and
  no relay, nor anyone who is not admitted, reads it.

#### D57. Administration: the server read of its own views, each act written by the backend and run through the guards

- **Monitor:** a dock panel of the active connection, its tabs Sessions,
  Statements, Tables and Indexes, Server, Jobs, Files, Memory, Backups,
  Replication, Settings and Plug-ins (D59), each
  read of Turborel's own views by a fixed query (`core/src/admin.rs`),
  again each 1, 2, 5, 10 or 30 seconds, 5 at first, or as asked; at
  most each 10 seconds while the window is minimised or hidden (D81). The
  server's counters are drawn over the time the panel is open, the last
  120 readings, by the reports' chart (D52). A non-owner, who sees no
  rows of these views, is told so; REPLICAS, which a node of no replica
  group has not (SQLCODE -103), is told as no group.
- **Acts:** the window asks an act, `Act`, of names as SQL writes them,
  values and a password; the backend writes its statement, each name
  checked as one to three identifiers by Turborel's lexer, each value a
  literal, an integer setting's a whole number, and runs it through the
  connection's guards (D29), what they ask confirmed as any statement's
  is. A password is a secret: in no file, history, log nor `Debug`.
- **Acts there are:** END and CANCEL CONNECTION of a session's row; SET
  and SET DATABASE of a setting, or its DEFAULT; CREATE, ALTER (its
  password, its leave to create roles) and DROP USER; CREATE and DROP
  ROLE; GRANT and REVOKE of a role, and of a table's privileges.
- **Sessions and statements:** CONNECTIONS tells the statement each
  session runs, its transaction, and what it waits on; each session that
  waits is told in a line above them, with End Connection of the session
  holding its lock, asked first as every End Connection is: the backend
  asks it first, as an act that destroys, wherever it is asked (D77).
  STATEMENT_STATISTICS gives the Statements tab, the costliest by total
  time first; TABLE_STATISTICS and INDEX_STATISTICS the tables' and
  indexes' sizes and use. The owner and a holder of the role MONITOR
  see every row; another user what the server shows them.
- *Why:* an administrator watches and changes the server from Studio,
  with nothing typed that could be mistyped into another statement, and
  each act asks first where any statement would.

#### D58. The nightly: installers of each platform, signed as their secrets exist, one pre-release, after each change of main that passed verify

- **What:** `.github/workflows/nightly.yml`, modelled on main's: the
  installers of macOS on Apple silicon (`.dmg`), Windows on x64 (`.msi`)
  and Linux on x64 (`.AppImage`, `.deb`), built by `tauri build`, at
  fixed names `turborel-studio-nightly-<platform>.<kind>`, with their
  `SHA256SUMS`, as the one pre-release `nightly`, its notes naming the
  commit of Studio and of turborel-client and how each installer is
  signed; a build never replaces one of a later commit. A started build
  finishes; of those waiting, the newest alone is kept.
- **Publishing:** never by deleting the release: the new files are
  uploaded over the old, then the tag `nightly` and the notes are moved
  to the build's commit, then the files no longer made are removed, so a
  step that fails leaves the release and its files whole, and the
  README's links never fail. The release is made only where there is
  none. A call of GitHub's that fails tells its HTTP exchange, its
  status and body, the token aside.
- **macOS signing:** with the secrets of a Developer ID Application
  certificate, imported into a keychain of the build's own and deleted
  after, `APPLE_SIGNING_IDENTITY` takes the place of the ad hoc `-` of
  `tauri.conf.json`, and Tauri signs the application with the hardened
  runtime; with an App Store Connect API key, or else an Apple ID's
  app-specific password, Tauri notarizes and staples it, and the build
  signs, notarizes and staples the disk image too. Each is checked:
  `codesign --verify --deep --strict` always; `spctl` and
  `xcrun stapler validate` of the application and the disk image once
  notarized; a check that fails fails the build. Without the secrets
  the application is signed ad hoc, so its bundle verifies and macOS
  offers **Open Anyway**.
- **Windows signing:** with the secrets of an Azure Artifact Signing
  account (its tenant, an application's client and secret, its endpoint,
  account and certificate profile), Tauri's `signCommand` signs the
  application and the installer by `artifact-signing-cli` 0.12.0, MIT,
  and `signtool verify /pa` checks both. Without them the installer is
  unsigned.
- **The disk image's licence:** none, so it mounts with no prompt; the
  licence is in the application, `Resources/LICENSE`, and the repository
  (`src-tauri/tauri.macos.conf.json`).
- **Linux:** the sums alone.
- **The secrets:** each named in CONTRIBUTING.md, with how to make it;
  each platform's signing switches on as its own exist, so none breaks
  the build before then.
- **When:** after each change of main once verify passed
  (`workflow_run`), and by hand (`workflow_dispatch`). It was run by
  hand alone until the installers were seen to build on each platform,
  as they first did on 2026-11-23. macOS on Intel waits for a runner of
  its own.
- *Why:* anyone can download and use the latest Studio while it is
  being worked on, a build of each platform to try, as main has; signed,
  it opens with no warning and no step of the user's own.

#### D59. Embedded databases: a second backend behind the connection manager, opened apart from made, never against a lock

- **What:** an embedded database, in a folder or in memory, opened in
  Studio's own process by the `turborel` crate's embedded library
  (`Database`, its sessions, prepared statements, cursors and large
  objects), as a connection beside a server's. `core/src/embedded.rs`
  opens or makes it; `core/src/embedded/worker.rs` is its worker, which
  answers the same requests a server connection's worker answers, so
  the worksheet, explorer, grid, plans, modeling, analyzer, monitor,
  assistant and Live Sessions work on it unchanged, under the same
  guards. A query is read through its cursor a page at a time; a large
  object longer than a row holds is placed by a locator, as a server
  places one; export and import write and read as turborel-client's,
  the export by its own layouts (`Delimited`, `Native`), each large
  object read a chunk at a time of where the database keeps it.
  Autocommit commits a statement's transaction as it completes, a
  query's once its cursor is read through or closed.
- **One worker each:** each embedded connection's session on a thread of
  its own, `studio-embedded-<n>`, held by the manager (R-SAFE-5); the
  database shared by the connections of it, closed with the last.
- **Open apart from New:** Open Database takes only a folder that holds
  a catalog, and makes nothing of a mistyped path; New Database only an
  empty or new folder, hidden files aside. Each folder is chosen by the
  platform's dialog (R-SEC-5), or is a saved connection's.
- **Never fight a lock:** the folder's `lock` is tried first (as the
  engine takes it, `File::try_lock`) and let go: one another process
  holds is refused as open in another process, with a server found by
  a socket in the folder, or on this computer's port 7422, offered. A
  folder open in Studio is not opened twice.
- **In memory:** a scratch database, marked not saved, gone as it closes.
- **Closing:** disconnecting asks first how an open transaction ends;
  quitting asks once for all, a second request within ten seconds
  quitting at once, and Studio quitting at once with no window left to
  ask, so a window that cannot answer never keeps Studio open. Closing a database writes a checkpoint and gives up its lock;
  one not closed is recovered as it opens again, and Studio says so.
- **Plug-ins, keys and versions:** the plug-ins `turboreld` registers
  (SIMD, LZ4, AES-256-GCM and ChaCha20-Poly1305 of the keys directory
  given, SHA-256, SHA-512, HMAC-SHA-256 of the checksum key named), and
  PLUGINS.DIRECTORIES if given; host plug-ins are never started. The
  monitor lists each and why one is not loaded. A saved database keeps
  its folder, its keys directory's path and its checksum key's name,
  never a key. A database this build's engine cannot open is told so,
  naming the engine's commit.
- *Why:* Turborel runs as a server and as an embedded library, and
  Studio opens both.

#### D60. The manual's images: made by the checks tool of the real window and a demo database, never by hand

- **What:** `cargo xtask screenshots <application>` makes a demo
  database of `xtask/screenshots/demo.sql`, made-up data of demo users
  alone, and drives the built application under tauri-driver, the smoke
  test's harness (`xtask/src/webdriver.rs`), at one window size, 1280 by
  800, in the light theme and the dark: a scene, or more, of every
  chapter of the user's guide, each in a module of
  `xtask/src/screenshots/` of its chapters, each driving the window as a
  person does, by its controls and its command palette.
- **Its company:** where `TURBOREL_TEST_SERVER` names a server, as the
  live tests' does (R-TEST-8), a demo server of the same statements, on
  a Unix socket its demo user is trusted on, so no password is made or
  kept, for the scenes of a server: its status, and the monitor of a
  session waiting on a lock another of this program's holds. Its TLS is
  of an authority, certificates and keys OpenSSL makes as it starts,
  worth nothing past the run, and its user CERTIFIED signs in by a
  certificate of that authority alone, so a client certificate held in
  memory is pictured signing in. The
  assistant asks core's mock model, never a real one; a Live Sessions'
  viewer is this program, through Studio's own guest; the files a scene
  opens are of `xtask/screenshots/`, chosen in the platform's dialog by
  keys `xdotool` types; the display of a scene that fails is pictured by
  ImageMagick's `import`, as a platform's dialog is not in the window's
  own screenshot.
- **The images:** each goes to `doc/images/`, its theme in its name: a
  PNG of the window or of the part a scene shows, compressed losslessly,
  parts stacked where a picture compares them; a GIF of a few seconds of
  what moves, of the `gif` crate, MIT or Apache-2.0, cropped to its part,
  a frame the same as the one before merged into it, each frame after
  the first only its part that changed, and at most 2 MiB;
  the ER diagram also as SVG, written by Studio's own Export as SVG. A
  page shows each picture as its pair, the light image, then at once
  the dark one of the same alt text, each of its theme's marker,
  `#gh-light-mode-only` or `#gh-dark-mode-only`: GitHub and the
  documentation site show the one of the reader's theme. A scene that
  fails is pictured beside the images, and the run fails.
- **The pointer:** the window's screenshots hold no pointer, so each
  animation is drawn one (`xtask/src/pointer.rs`,
  `xtask/src/screenshots/film.rs`): an arrow of a dark edge and a white
  fill, seen on both themes, at twice the window's pixels so it shows
  where a page draws the animation narrow. The page notes each element a
  scene clicks, double-clicks, opens a menu of, fills, chooses in or the
  driver's pointer passes over, by whatever path the scene took; before
  each frame the arrow moves over the frame before to each in turn, a
  ring of the icon's copper grows where it clicks, and the frame shows
  the arrow where it stopped. A film the page placed no pointer in
  shows it resting at the middle of its part.
- **Where it runs:** where tauri-driver runs, Linux under a display
  server: the workflow `screenshots` runs it as the window's code or
  its packages change on main, or by hand, with the nightly image's server, and keeps the
  images as an artifact, which a person commits; it never commits, and
  holds no change back.
- **Kept current:** the images are made again as the window changes;
  the manual's check refuses an image no page shows or links, a link to
  an image that is not there, an image of no alt text, an animation
  past 2 MiB (R-DOC-7), and an animation none of whose frames shows the
  pointer whole, found through the GIF's palette, so one made without it
  cannot come back; and a feature `xtask/animations.tsv` lists as
  interactive whose page does not show its animation in both themes. A
  change that adds an interactive feature adds its scene, its row there
  and its animation together.
- *Why:* the manual shows pictures, made of the real window and nothing
  personal, so they are the same each time and can be made again
  whenever the window changes; small, so its pages load fast.

#### D61. Explain Analyze of a data change: said to change data, rolled back to a savepoint unless kept

- **What:** main's EXPLAIN ANALYZE runs an INSERT, a searched UPDATE or
  DELETE, or a MERGE for real (Turborel's `sql/statements/explain.md`).
  Studio's Explain Analyze of one asks first, saying so: Analyze, Then
  Roll Back; Analyze and Keep Changes; or Cancel.
- **Rolled back:** autocommit held off while it runs; the savepoint
  STUDIO_ANALYZE set; EXPLAIN ANALYZE run through the guards (D29), its
  plan shown; then ROLLBACK TO SAVEPOINT, and RELEASE SAVEPOINT inside a
  transaction the user had open, or ROLLBACK of the one it began; and
  autocommit as it was. By statements a server and an embedded database
  both run, so the same on each.
- **The setting:** `analyzeKeepsChanges`, off at first, makes Analyze
  and Keep Changes the first choice; settled as it is. It is of ANALYZE
  alone: plain Explain of a change runs nothing and asks nothing (D70),
  and the dialog offers Explain Without Running besides.
- *Why:* EXPLAIN ANALYZE of a change is the change; a person asking for
  its plan seldom means to keep it, and must not be surprised by it.

#### D62. Run SQL File: a file streamed, scanned and judged whole, run by its options, never by the assistant

- **What:** **File > Run SQL File…**, or a connection's menu, runs a
  `.sql` file of any size on a server's connection or an embedded
  database without loading it into the editor.
- **Read:** 64 KiB at a time (`core/src/worksheet/sqlfile.rs`); UTF-8,
  with its byte order mark or without, and UTF-16 of either byte order
  with its mark; another encoding, or UTF-16 with no mark, refused,
  saying how to save it. Split by turborel-client's splitter, as a
  worksheet's script is, each statement with the line its code begins
  on. Memory holds a chunk and the statement under way; a statement
  longer than 16 MiB, the most Studio sends, is refused by its line.
- **Scanned first:** each statement classified (D29), counted by class,
  each destructive one and each Studio cannot classify listed by its
  line (the first 200 of each, the rest counted). The guards judge the
  scan (`Guards::judge_scan`): a read-only connection refuses a file
  that may write, naming the line; a production one asks once of the
  whole file; a destructive or unclassified statement asks once; CONNECT
  is refused. The run scans again before it runs, so it runs what was
  judged.
- **Options:** one transaction for the whole file, a commit every N
  statements (1000 at first), or autocommit; stop at the first failure,
  what ran since the last commit rolled back, or go on, a statement that
  fails undone alone (Turborel's `user/10-errors.md`), logging its
  statement's number, line, SQLSTATE, SQLCODE and message (the first
  10,000 kept, the rest counted). A failure of class 40, which rolls the
  transaction back, stops a run that is not autocommit. A file runs only
  when no transaction of the session is open; the session's autocommit
  is as it was after.
- **Progress and cancel:** the event `sqlFile` tells the statements run,
  the bytes read and the failures, at most every 250 ms and at the end.
  Cancel stops the statement running through the canceller (D24) and
  runs none after it; the file's transaction is rolled back.
- **At the end:** statements run, rows affected, failures and time, and
  the log, saved where the platform's dialog chooses, beside the file at
  first. A query's rows are not shown; its result is closed.
- **Never the assistant:** no tool of the assistant's (D55) runs or
  imports a file; the command takes a file the user chose this session
  (R-SEC-5).
- *Why:* a dump or a migration of many megabytes does not belong in an
  editor, and a person loading one needs to know, before it runs, what
  it will do, and after, what it did.


#### D63. The import wizard: CSV, JSON and Excel, into a table or a new one typed from a sample, watched and cancelled

- **Formats** (`core/src/connections/imports/`): CSV and tab-separated
  text, as D43; JSON as one array of objects or one object a line
  (NDJSON); and an Excel `.xlsx` sheet, the first or the one chosen. A
  source of turborel-client's `Source`, read a record at a time, so
  memory holds a record, whatever the file's size; an object or a line
  longer than 16 MiB is refused.
- **JSON's fields:** the keys of the first 100 objects, in the order they
  first come; a key first seen later stops the import by its record,
  never dropped unseen. A value is its text: a number exactly as written
  (serde_json's raw values), so every one of 38 digits is kept; TRUE and
  FALSE; an object or array as its JSON text; null.
- **Excel's cells**, by calamine's cell reader, a row at a time, the
  workbook's shared strings held whole: a number as the shortest decimal
  that is the same double, as Excel keeps doubles, so a number past 15
  digits is exact only as text; a date as `YYYY-MM-DD`, with its time if
  it has one; TRUE or FALSE; an error as Excel shows it, `#N/A`, which a
  column of a number refuses.
- **calamine** 0.39.0, MIT, pure Rust, no default features: its own
  README says it reads files "simple enough" and promises no more; it
  follows semantic versioning, keeps a changelog and an MSRV, and is
  released monthly. Taken for its one use, reading a sheet the user
  chose, its failures told as the file's. Approved on 2026-11-21.
  `zip` 9.8.1, deflate alone, writes the tests' workbooks.
- **Parquet** waits: no crate fits as yet (TODO.md).
- **A new table:** each field's type inferred from the first 1000
  records (`infer.rs`), the narrowest of BOOLEAN, INTEGER, BIGINT,
  NUMERIC(p,s) to 38 digits, DOUBLE PRECISION, DATE, TIME, TIMESTAMP,
  TIMESTAMP WITH TIME ZONE, JSON, else CHARACTER VARYING of its longest
  value rounded up, or CLOB past 32,767; a number written with leading
  zeros stays text. The user names and types each column, or leaves it
  out; the CREATE TABLE shown as it is edited, run through the guards
  before the import, the catalog read again.
- **An existing table:** each field's cast shown, of its inferred type to
  its column's, and flagged where it cannot fit or cast, a null for a
  column that takes none, a column chosen twice, or a column that takes
  no null and has no default left out.
- **Binary columns:** a field going into a column of BINARY, VARBINARY
  or BLOB, as the manager reads of the table, is read in hexadecimal, as
  Studio writes binary values.
- **Loading:** by copy in batches (D43); the event `import` tells the
  records read, the rows skipped and the bytes, or a sheet's rows, read
  of all, at most every 250 ms; **Cancel Import** stops between records,
  the batches committed kept, the one under way rolled back, and says
  so; a row refused stops the import, is skipped and told, or is
  skipped to a limit, past which the import stops.
- *Why:* data comes as spreadsheets and JSON as often as CSV, and a new
  table should take its types from what is in the file, shown before
  anything is made.

#### D64. A DDL script imported into a model: run in an in-memory database of its own, read back, what is not a table's listed

- **What:** **File > Import DDL into Model…** makes a model (D46) of a
  `.sql` file of definitions, for the diagram, comparison and the
  migration script.
- **How** (`core/src/connections/manager/ddlmodel.rs`): the file read and
  split as Run SQL File reads one (D62); its definitions run, a statement
  at a time and each its own transaction, in an in-memory database the
  manager opens for it alone, its unqualified names of the schema the
  user names, made if it is not; the model read back of that
  database's Information Schema, schema by schema, as a live schema's is
  (D33, D46), of the schemas of base tables it has after and not before;
  the database closed. Turborel's own parser and binder read each
  statement, so a type, a default or a key is the one Turborel defines;
  Studio writes no SQL of its own reading.
- **Left out, never guessed:** each statement not a table's listed by
  its line, with why: a definition of another kind (a view, a routine, a
  sequence, a domain), run, as a table may need it, not modeled; a
  statement of data, privileges, users or the server, never run; a
  definition the database refuses, with its SQLSTATE and message. A
  definition Studio cannot classify is run, the database deciding. The
  first 200 listed, the rest counted; at most 100,000 statements.
- **Nothing reaches a database of the user's:** the in-memory database
  is Studio's, closed as the model is read, or as the import fails.
- *Why:* a schema kept as a script should be drawn and compared as a
  live one is, and a reading of its own would drift from Turborel's.

#### D65. A generated script with its data: INSERTs Run SQL File loads back, or CSV files the import loads back

- **What:** **Generate Script…** (D44) saves its script to a file the
  platform's dialog chooses, with the rows of its base tables chosen if
  asked; the worksheet takes the definitions alone.
- **INSERTs** (`core/src/connections/scripted.rs`): after the
  definitions, a heading comment and an INSERT a row of each table, the
  tables ordered by their foreign keys (`ddl::ordered`); the rows read
  by a query of the columns an INSERT takes and streamed to the file as
  they come, by turborel-client's `query_into` on a server, a cursor on
  an embedded session; each value Turborel's own literal
  (`Value::to_literal`); a generated column left out; OVERRIDING SYSTEM
  VALUE for an identity column GENERATED ALWAYS. Run SQL File (D62)
  loads the script back.
- **CSV:** a file of each table beside the script,
  `<stem>.<schema>.<table>.csv`, which the import (D43, D63) loads back
  by copy.
  Turborel has no SQL statement of a copy, so a script cannot load its
  own data files; they are loaded as imports.
- **Large objects:** the INSERTs' rows read through the cursor a page
  at a time (not `query_into`), each large object read whole by its
  locator (`read_lob` on a server, the session's reader embedded), at
  most 256 MiB; written as a string, past 16,000 characters or octets as
  strings joined by `||`, the first cast to CLOB or BLOB; past 8 MiB,
  the INSERTs refuse it, saying to script CSV. The CSV files are the
  connection's export (D39): turborel-client's of a server, written by
  its own layouts embedded (D59), each large object as its value, a
  character one its text and a binary one upper-case hexits, read and
  written a chunk at a time, so of any length; a binary value in
  hexadecimal, which the import reads back into a binary column (D63).
- **Identity columns:** after the rows, `ALTER TABLE ... ALTER COLUMN
  ... RESTART WITH n` of each, n the greatest value plus the column's
  increment (`INFORMATION_SCHEMA.COLUMNS.IDENTITY_INCREMENT`), or the
  least of an increment below 0, as the catalog shows no generator's
  next value; none of a table of no rows.
- *Why:* a schema and its data as one portable `.sql`, loaded back by
  Studio's own Run SQL File, or as files any client imports.

#### D66. Invitation links: Studio's scheme, a link of the invitation alone, the join dialog filled in, never joined unasked

- **The link:** `turborel-studio://join?code=` and the invitation's code
  without its `turborel-live:` (D56), the same one-use, short-lived
  invitation; **Copy Invite Link** beside **Copy Invitation**. Read back
  only of that scheme and action and its one parameter: a link of
  another parameter, a fragment, or anything more is refused, so no
  invitation's link carries SQL, data or settings; an expired invitation
  is refused as its code is (`Invite::read_link`). A link of the action
  `connect` is a connection's, and carries only what D75 lets it.
- **Opened:** `tauri-plugin-deep-link` 2.6.3, the Tauri project's own,
  MIT or Apache-2.0, stable and supported with Tauri 2, registers the
  scheme: macOS by the bundle's property list, Windows and Linux by the
  installer, and as Studio starts where it can. `tauri-plugin-single-
  instance` 2.5.5, also Tauri's own, of its `deep-link` feature, hands a
  link opened while Studio runs to the running Studio, whose window
  comes forward, rather than a second one starting; without a session
  bus on Linux it lets Studio start as before. The deep-link plug-in is
  added without its script (`BackendOnly`, D38); the webview is granted
  none of its commands. Its reader of Linux's desktop files brings
  `tiny-keccak`, CC0-1.0, a dedication to the public domain, which
  `deny.toml` allows for it, approved on 2026-11-21.
- **The window:** the backend reads each link by its action
  (`links::opened`), keeps the last until the window takes it
  (`take_link`, as a link may start Studio before its page loads), and
  tells it (`link`).
  The join dialog opens filled in, and shows what the link holds: the
  session, the presenter's fingerprint, the addresses and relay, and the
  expiry. Nothing joins until the user presses **Join**; the presenter
  admits, and both compare the safety code, as before (D56). A link
  refused is shown with why, Join off until an invitation is pasted.
  Join takes a code or a link.
- *Why:* a session asked for in a chat or a ticket is joined by a click,
  and a click must never join, nor carry anything but how to ask to.

#### D67. Session records: what was shared, kept by the presenter alone, sealed if asked, replayed and summed up for a ticket

- **What is kept** (`core/src/live/record.rs`): off at first. Where the
  session's choice `record` is on, the hosting Studio keeps each
  workspace as `share` (D56) sent it, its masks and row limit applied,
  only as its tabs change, not where the presenter points; a workspace a
  viewer presented, with who; each suggestion, viewer admitted and gone;
  and the end. Kept as it is sent, never read again of the window, so a
  record holds what was shared and never more. The joining Studio keeps
  nothing.
- **The file:** `live-records/session-<instant>-<id>.jsonl` of the
  configuration, its owner's alone (0600 where the platform has it), a
  head line of format 1 (`turborel-studio-live-record`), then an entry a
  line. Sealed, if the settings say, each entry with AES-256-GCM of
  aws-lc-rs under a 32-byte key made once and kept in the keychain as
  `live-records-key`, a random nonce each, the session's identifier as
  associated data. Read back at most 256 MiB and 100,000 entries; a
  sealed one of no key or another is refused, saying so; only a file
  among this Studio's records is read (`LiveService::record`).
- **Settings** (`live-sessions.json`, format 1): `records.allowed`,
  `records.byDefault`, `records.sealed`. Locked settings refuse a
  session recorded if `allowed` is off: the lock an administrator sets.
- **The replay:** **Live > Session Records…**: the records listed, one
  read as a timeline to step through and search, each moment shown by
  the guest's view (`TabContent`), a query or suggestion opened in a
  worksheet, a tab's plans compared line by line between two moments.
- **The summary for a ticket** (`ui/live/summary.ts`): Markdown or HTML
  of the moments the presenter picks, each worksheet's SQL, its plan's
  first 12 lines, its result's first 20 rows, a masked column written
  `masked`; a production tab's values left out unless asked; the
  suggestions and the conclusions; previewed exactly as it is saved
  where the platform's dialog chooses.
- *Why:* a session that replaced SQL pasted into a chat or a ticket
  should leave what was found on the presenter's machine, and only
  what the viewers saw.

#### D68. Import formats as plug-ins: detect, choices, records and types behind one interface

- **The interface** (`core/src/connections/imports/format.rs`,
  `ImportFormat`): a format's name, label and extensions; what of a
  reading it takes (a header, a delimiter and null, sheets); `detect`,
  how surely a file's first 8 KiB are of it, by what they hold and by
  its name; `choices`, as a workbook's sheets; `records`, its records as
  turborel-client's `Source`, a record at a time, with their total of
  bytes or records; and `infer`, the shared inference (D63) unless it
  says otherwise.
- **Around it, the same for every format:** the preview and the sample,
  the types inferred, the fields' columns and casts, the progress, the
  cancel and the error policy (`with_source`, `Mapped`, D63). The window
  reads the formats of the backend (`import_formats`), and a file's
  format as its plug-ins find it (`detect_import`); the platform's
  dialog offers every format's extensions.
- **The formats:** CSV and tab-separated text (`delimited.rs`), JSON as
  an array or an object a line (`json.rs`), and an Excel sheet
  (`xlsx.rs`). Parquet waits (TODO.md), one more plug-in when it comes.
- **Adding one:** a module implementing the interface, a variant of
  `Format`, a line of `formats()`, its tests; CONTRIBUTING.md says how.
- *Why:* a new format is an addition of its own, and the wizard's care,
  the bounded memory, the progress and the error policy, is had by every
  format without being written again.

#### D69. Keyboard schemes: Studio's own keys, or the function keys', a key bound apart on top

- **Schemes**, of generic names: **Default**, Studio's own keys (D30);
  **Function keys**, F5 to run the script, F9 the statement and F6 to
  explain, the other commands keeping Studio's own
  (`ui/commands/keys.ts`, `SCHEME_KEYS`).
- **The setting:** `keyScheme` of `settings.json`, `default` at first or
  `functionKeys`, chosen under **Settings > Keys > Scheme**; approved as
  a new setting on 2026-11-21 (R-SAFE-6).
- **On top:** a command's key in `keyBindings` is kept whatever the
  scheme; a key typed as the scheme's own unbinds it apart. The palette
  and **Keyboard Shortcuts** show the keys as they are.
- *Why:* those who know the function keys of a database IDE's classic
  layout work in Studio without learning another, and those who do not
  keep Studio's own.

#### D70. Explain of a data change: plain EXPLAIN, which runs nothing, and what the change would do, shown apart

- **What:** Turborel's EXPLAIN without ANALYZE takes an INSERT, UPDATE,
  DELETE or MERGE and runs nothing: no row read or locked, nothing
  written, no trigger fired (Turborel's `sql/statements/explain.md`).
  **Explain** of a data change sends it alone, as of a query: no
  transaction, savepoint or rollback.
- **Shown:** the plan of the rows the change would read below its line,
  as `Delete from DEMO.ORDERS`, and, above the plan, a section of what it
  would do beside, of the lines after the plan: indexes maintained
  (`-- maintains:`), cascades (`-- cascades:`, a line each), triggers
  (`-- trigger:`, a line each) and the point path (`-- point path:`),
  `none` shown as none (`ui/plan/plan.ts`, `ui/plan/ChangeEffects.tsx`).
- **Guards:** judged a read (`core/src/guard/classify.rs`), so run at
  once on production and on a read-only connection; EXPLAIN ANALYZE of
  a change stays judged as the change (D61). The assistant's explain
  tool takes a data change as well as a query; it never writes ANALYZE.
- **Analyze:** Explain Analyze of a data change still asks first (D61),
  and offers **Explain Without Running** besides; `analyzeKeepsChanges`
  chooses between rolling back and keeping, for ANALYZE alone.
- *Why:* the plan of a change, and what it would write and fire, are
  what a person asking for its plan wants, and a statement that runs
  nothing needs no question, transaction or rollback.

#### D71. A CALL's parameter modes and defaults: values asked for IN and INOUT parameters alone, OUT ones told, DEFAULT written for a default

- **What:** each `?` of a prepared CALL is described with its procedure
  parameter's mode, IN, OUT or INOUT, and ordinal position: by
  turborel-client granted `parameter-modes` on a server, by the
  `turborel` crate's `Prepared::parameters` embedded
  (`core/src/connections/cells.rs`, `ParameterInfo`).
- **Asked:** the values dialog asks for the IN and INOUT parameters
  alone, each labelled with its type, mode and position; the OUT ones
  are told as given back in the CALL's row, and a CALL of OUT ones alone
  is run without the dialog. Values are bound to the statement's inputs
  (`inputs`), so a CALL with OUT parameters runs.
- **Shown:** the OUT and INOUT values come back as the CALL's one row,
  shown as a result. The routine runner of the explorer and the
  worksheet ask alike; the assistant runs queries alone, never a CALL.
- **Defaults:** a procedure's IN or INOUT parameter may have a default,
  read as PARAMETER_DEFAULT and shown with its parameter in the details
  panel, the hint and Script As CREATE. The routine runner writes
  `DEFAULT /* default */` for an IN parameter of one, so it is taken
  unless a value is written in its place; an INOUT one keeps its `?`, as
  DEFAULT would give its value back nowhere (Turborel's D979). The
  default is the server's text, so the comment is left out of one that
  holds `/*` or `*/`, and it is never read as SQL (R-SAFE-2).
- *Why:* an OUT parameter takes no value, and asking for one misleads;
  its position tells which of the procedure's parameters each `?` is.

#### D72. The planner's statistics: read of COLUMN_STATISTICS, TABLE_STATISTICS and INDEX_STATISTICS, shown in the explorer and the analyzer, judged missing or stale

- **Read:** of a base table, the rows the last pass found and when, of
  COLUMN_STATISTICS, and its rows now, engine and last change, of
  TABLE_STATISTICS; each column's share NULL, distinct values, width,
  least and greatest values, most common values with their shares, and
  histogram; each index's entries and distinct keys, of
  INDEX_STATISTICS (Turborel's D990, D992). Each figure the server's
  text (R-NUM-1) (`core/src/catalog/statistics.rs`). Reading them asks
  for them as a plan does, so ones not gathered are gathered soon after.
- **Shown:** the explorer's **Statistics** tab of a base table
  (`ui/explorer/Statistics.tsx`), each index's selectivity beside its
  definition; the analyzer's Indexes, each with its distinct keys and
  selectivity, the share of its entries an equality on all its columns
  keeps, one key's (`ui/explorer/selectivity.ts`). The analyzer's tab of
  what waited on the server is gone, its one item, column statistics,
  now read.
- **Rules:** `STATS-MISSING`, a table of rows whose statistics have not
  been gathered; `STATS-STALE`, one whose rows now differ from those
  gathered by more than its STATISTICS.REFRESH_FRACTION of them and
  STATISTICS.REFRESH_ROWS more, its own options or 0.1 and 50, as its
  engine judges them due, read exactly (`core/src/analyzer/statistics.rs`).
  Of a table of the built-in engines, not partitioned, of a column shown.
  No statement gathers statistics, so the fix reads them in
  COLUMN_STATISTICS, as a plan does, or, while JOBS.POLICY is not
  AUTOMATIC, sets it so.
- *Why:* a plan's estimates are only as good as its statistics, and a
  person tuning queries needs to see them and be told when they lag.

#### D73. The routine debugger: a second connection attached to the session, breakpoints by line, the stack and values, steps; on a server and embedded

- **What:** Turborel debugs a procedure, a function or a trigger written
  in SQL from another connection attached to the session that runs it
  (Turborel's `user/11-debugging.md`, its D1000 to D1036). **Debug…** of
  a routine or trigger opens that connection beside the one it runs on
  and attaches it: of a server, a connection of the same settings and
  user, granted `debugger`, attached by the ID `debug_id` gives
  (turborel-client's `debug_*`); of an embedded database, a second
  session of the same database, attached to the first's `DebugTarget`
  by `Session::attach` (`core/src/connections/manager/debugging.rs`,
  `core/src/debugging/calls.rs`). Its guards are the connection's, and
  read-only. One routine is debugged at a time.
- **Heard:** the window waits for the session's next event a wait of at
  most 500 ms at a time, the worker's at most 1,000 ms, so a request
  behind it waits no longer; a pause, a timeout, a cancel and the end
  are each told plainly, and the end stops the waiting.
- **Breakpoints:** by line of the routine's text, set or cleared by a
  click of the gutter, one of a condition by Shift and a click. The
  text Turborel counts lines of is the routine's or trigger's whole
  definition as written, which the debugger reads by its own request,
  Text (turborel-client's `debug_text`, the embedded `Debugger::text`),
  shown to a user who may debug it (`core/src/debugging/text.rs`,
  `debugged_text`): the panel numbers that text, exact. Where it is
  refused, as to a user who holds no DEBUG, the text is Studio's CREATE
  of the routine, its head on line 1 (`routine_text`), and each pause is
  checked against it: the paused line is marked only where a statement
  may begin there; else the panel says so and marks none
  (`ui/debugger/lines.ts`).
- **Conditions:** judged by the target where the breakpoint is hit, so
  one not true makes no pause. One that cannot be judged there, as of a
  name not in scope, pauses all the same, and the panel says so with
  the error the pause carries.
- **Shown:** the call stack, the innermost frame first, a frame its user
  may not debug by its name alone; the chosen frame's parameters,
  variables and cursors, values as the grid writes them.
- **Numbered pauses:** each pause carries its number, which the panel
  says, as "Paused at breakpoint 1, pause 1.", and each step or
  continue names the pause shown, so one sent as a pause ends by itself
  is refused, TBD01, and never lets a later pause go.
- **Steps:** Continue, Step Into, Step Over, Step Out and Interrupt, the
  panel's tools, the **Debug** menu's items and keys of both schemes:
  F8, F11, F10, Shift+F11, Shift+F8 and Shift+F5 to stop by default; F7
  into, F8 over, Shift+F7 out, Shift+F8 continue, Mod+Shift+F8
  interrupt and Mod+F2 stop with the function keys (D69).
- **Refused:** a breakpoint in a routine its user holds no DEBUG on is
  refused, SQLSTATE 42000, and the panel says how its owner grants it.
- *Why:* a routine's fault is found where it runs, with its values in
  view; a second connection keeps the session the user works in as it
  is, and its end lets the session go on as if never debugged.

#### D74. Each theme's editor, popups and fields of tokens of its own; drawings' edges seen and their labels clear of boxes and each other

- **Editor:** its tokens, key words, functions, strings, numbers,
  comments, operators, names, types, atoms, script variables and what
  is invalid, its gutter, its active line, its cursor, and its popups,
  completion with its details and info, hints and lints, are drawn of
  palette keys of each theme (`ui/theme/tokens.ts`) by one style of CSS
  variables (`ui/worksheet/editor/theme.ts`), in place of CodeMirror's
  light colours. The dark theme's key words are the icon's copper,
  lightened; its tokens lightened, its gutter dark. Each token is at
  least 4.5:1 against the editor's ground and its active line, each
  popup's text against its ground and its chosen row (R-UI-2).
- **Fields:** inputs, selects and text areas of one set of keys: a
  resting edge of 3:1 against the grounds (WCAG 1.4.11), a 2-pixel ring
  of the accent 1 pixel out as the one edge of a field focused, and the
  placeholder, disabled and invalid states; check boxes in the accent.
- **Drawings:** a result's graph and a model's diagram draw each edge as
  a curve in the theme's muted text colour, parallel edges spread apart
  (`ui/flow/labels.ts`); each label on a plate where, from the edge's
  middle out, it overlaps no box and no label placed before it, or, with
  no such place, shown on hover of its edge, a graph's toggle **Show
  every label** drawing them all. A foreign key runs from its first
  column's side to its referenced column's, the sides facing each other.
  Ranks stand apart enough for a label between them: 140 pixels of a
  graph, 200 of a diagram, 60 between a diagram's tables in a rank.
- *Why:* the dark theme drew CodeMirror's light colours, its key words
  barely seen; a field's ring was heavy and its edge faint; and labels
  sat on each other and on the boxes, the lines between tables unseen.
- **Checked:** tests hold every pair above to its minimum in both
  themes, and lay out a graph and a diagram to find no label on a box
  or on another label.

#### D75. Connection links: Studio's scheme, where a server is and how TLS is used, never a secret, file or command, confirmed before anything connects

- **The link:** `turborel-studio://connect?url=` and a connection URI
  (`[CLIENT The connection URI]`), percent-encoded, its one parameter;
  a raw `&` or `#` after it is a second parameter or a fragment, and
  refused. At most the URI's 8192 bytes, each encoded. Read by
  `connections::link::read`, of the scheme D66 registers, by the same
  plug-ins, and kept and told the window as D66's are.
- **What it carries:** of turborel-client's settings, `host`, `port`,
  `user`, `tls_mode`, `tls_system_roots`, `server_name`,
  `channel_binding`, `target`, `load_balance`, `connect_timeout` and
  `database`, as the URI's path names it too (`LINK_SETTINGS`), and a
  user, always. Refused, each saying why: a
  password, in the user part or as a setting; `passfile`,
  `service_file`, `tls_roots`, `tls_certificate` and `tls_key`, files of
  the user's computer; a host that is a local socket's path, `/` or `\`
  first; `service`; `application_name`. The settings are resolved as
  turborel-client resolves them, of no environment, so one it cannot
  read is refused before anything is shown.
- **TLS:** `verify-full` where the link names no mode (D26), written
  into the settings it gives, so no environment's mode weakens it.
- **The confirmation:** **Connect from a Link** shows the servers, each
  `host:port`, the user, the TLS mode, whether the link named it, and
  each other setting it gives; a mode weaker than `verify-full` is said
  in plain words, as an alert. A password is typed there, if the server
  asks for one. Nothing connects until **Connect**; **Edit Before
  Connecting…** opens the connection dialog filled in, where it may be
  saved; a connection made so is of Development and not saved. A link
  refused is shown with why, Connect off.
- *Why:* a server named in a page, a ticket or a chat is connected to by
  a click, and a click must never carry a secret, make Studio read a
  file of the user's computer, nor connect before the user has seen
  where and how.

#### D76. Activity: a server read each second on a connection of its own, kept an hour by a flight recorder in memory, drawn as a timeline, each second's sessions and statements behind it

- **Its connection:** **Record Activity** opens a monitoring connection
  beside the active one (`ConnectionManager::open_beside`, which the
  debugger opens by too, D73), of the same server and user, read-only,
  its worker the manager's (R-SAFE-5), telling the server its name,
  `Turborel Studio activity`, so its own session is left out of what it
  reads; and each query names the view it reads `STUDIO_ACTIVITY_PROBE`,
  a name STATEMENT_STATISTICS's normalized texts keep, so its own
  statements are left out of the statements counted and shown. A statement the user runs never waits on it, nor it on one. It
  closes with **Stop Recording**, or as the user's connection closes; one
  lost is connected again for the next second.
- **A second:** five fixed queries (`core/src/activity/probes.rs`), each
  reading only what is shown: SERVER's counts; the database's clock and
  the sum of STATEMENT_STATISTICS's calls; CONNECTIONS counted by state
  and wait; the sessions running or in a transaction, at most 100, each
  statement's first 2000 characters; and the statements whose last run
  began since the second before, at most 100, the costliest first. The
  statements kept as it begins are read once, so each later second's are
  counted from where they stood. SERVER's rows read and written are read
  where the server has them, found as it begins; the server's views an
  embedded database has not, and SERVER of a non-owner, are said, not
  read.
- **When:** the window asks each second while it is shown, and each 10
  seconds while it is hidden or minimised (D81), the next only once the
  last is read, so reads never overlap; for each connection recorded, whether
  the Activity tab is shown or not. Fixed, not settings (R-SAFE-6).
- **The flight recorder** (`core/src/activity/recorder.rs`): each second
  kept as a point, what changed since the second before, and its detail;
  an hour, at most 64 MiB, the oldest let go first; each text kept once.
  A count that goes back, as after a restart, is none; Studio's clock set
  back keeps the timeline in order.
- **The timeline:** small charts on one time scale, each of one unit and
  one axis, in the series' colours (D20): statements per second; sessions
  running and waiting on a lock, I/O and a worker; transactions committed
  and rolled back per second; rows read and written per second. Each says
  its values at the second shown in words, a legend names two series or
  more, and **Show as Table** gives the values as text. A click on a
  chart, or the slider on the keyboard, chooses a second and pauses
  there; **Follow Live** follows the latest. No motion.
- **A second's detail:** its sessions, what each waits on and who holds
  its lock, and its statements' calls, time and rows read, read of the
  backend as the second is chosen.
- **Files:** **Save Recording…** writes a recording, format 1, each text
  once, to the file the platform's dialog chooses (D34), its owner's
  alone; statement texts carry the values written in them, so it is
  written only there and only as asked. **Open Recording…** reads one of
  at most 256 MiB back, shown in place of the connection's.
- *Why:* an incident is seen as it happens and gone back to after,
  without the user's own session waiting, and with the server asked for
  little: what each second shows, and less while no one looks.

#### D77. Who blocks whom and statements running long: drawn of the recorder's second, no query of their own, timed by the database's clock, acted on through the acts

- **Where:** in the Activity tab, above the detail of the second shown,
  so it follows the recording live and stays on the second chosen when
  paused. The Sessions tab's line of each wait (D57) stays as it is, a
  view read of the user's connection apart from any recording.
- **The tree** (`core/src/activity/blocking.rs`): of the second's
  sessions as the recorder kept them, each waiting on a lock naming its
  LOCK_HOLDER. A session holding a lock another waits on, and waiting on
  none itself, is a root; those waiting on it beneath, to any depth.
  Sessions waiting on each other in a cycle are drawn from the one the
  cycle comes back to, said to be a cycle, and closed where it comes
  back. A holder not among the sessions read is named all the same. It is
  drawn as the second is asked for; a recording keeps nothing more.
- **Time:** each session's milliseconds since its statement and its
  transaction began, from STATEMENT_BEGAN and TRANSACTION_BEGAN to the
  CURRENT_TIMESTAMP read in the same second (`core/src/activity/clock.rs`),
  so Studio's clock plays no part; kept with the second, and in its file.
  A session idle in its transaction is told as idle in a transaction open
  so long, since the server tells when the transaction began, not when
  it went idle; its statement, which CONNECTIONS gives only while one
  runs, is said not to be known.
- **Statements running long:** each session running a statement for 2
  seconds or more, `LONG_MS`, a fixed constant (R-SAFE-6), the longest
  first, with how long by the same clock, and how far it has gone, of a
  server that tells it (D86); one that does not is said to need a newer
  server. Studio never explains another session's statement to guess.
- **Acts:** the tree's chosen row has Cancel Statement and End
  Connection, a long statement Cancel Statement, through `runAct` and
  the guards (D57); of a recording opened of a file, none. The backend
  asks first of End Connection wherever it is asked, as an act that
  destroys, the guards' own questions with it.
- **Accessible:** a tree of `treeitem` rows by level, walked by the arrow
  keys, Home and End, each row saying in words what its session does,
  how long, and how many wait on it; no colour tells anything.
- *Why:* the commonest incident, a session holding a lock in a
  transaction left open, is seen at once with whom it holds up, for no
  more asked of the server than the recording reads already.

#### D78. Activity's hot indexes and slower statements: INDEX_STATISTICS read each 5 seconds while recording, a heatmap of text and one hue; statements slowed 3 times told of what the recorder kept

- **What is read:** INDEX_STATISTICS's SEARCHES and ENTRIES_READ, counts
  since the database opened, of the indexes searched at all, the most
  searched first, at most 1000 (`core/src/activity/heat.rs`). Each
  reading is counted since the one before; the first is where the counts
  begin. An index made again counts from what it shows; one not read
  before counts whole, but after a reading cut at 1000, when where it
  stood is not known. A table's heat is its indexes' summed, said as
  through its indexes, and its own scans, rows read and rows written
  beside it, of TABLE_ACTIVITY (D86).
- **When:** on the recording's monitoring connection (D76), with the
  second read when 5 seconds have passed since the last reading, so with
  each second read while the window is hidden or minimised (D81); while recording, whether
  the heatmap is shown or not. Part of the recording, kept an hour, at
  most 16 MiB, and saved with it, so an incident's heat is there when it
  is gone back to, as its seconds are. Fixed, not settings (R-SAFE-6).
- **Kept:** of a reading, the 50 hottest indexes and the 50 hottest
  tables, by searches then entries read, and how many more were
  searched.
- **The heatmap** (`ui/activity/HeatView.tsx`): of the reading at or
  before the second shown, by index or by table, cells in the order of
  their heat, each saying its searches and entries read per second as
  text. A strip of one hue's ramp, the first series' colour (D20) in five
  steps over the background, is a second encoding, with its legend, and
  never under text. The cells are one stop of the Tab key, moved among by
  the arrow keys, Home and End; **Show Heat as Table** gives them as a
  table. Changed in place, with no motion.
- **Slower statements** (`core/src/activity/alerts.rs`): of the
  statements the recorder kept of each second (D76), with no query, a
  statement whose mean time a call over the 5 minutes up to the second
  shown is 3 times its mean before in the recording, of 20 calls on each
  side, and a millisecond a call more; at most 20, the most slowed
  first. Said in words, with the first second it slowed and its slowest,
  each chosen on the timeline by a button. Found again each 5 seconds
  while followed live, of the 5 seconds' start.
- **Percentiles:** each second's statements are read with their calls
  in each bucket of STATEMENT_LATENCY, the buckets' bounds doubling, kept
  as the calls of the second in each bucket
  (`[DOC operator/11-monitoring.md Statement statistics]`). An alert of
  20 calls or more in buckets on each side gives each side's median,
  95th and 99th percentiles, each as the upper bound of the bucket it
  falls in, or of the last bucket as its lower bound or more; never a
  time between bounds. The mean still decides what is slower.
- **Plans:** Studio never runs EXPLAIN of a statement by itself, which
  would put work on the server no one asked for; the plan each alert ran
  before and after waits on Studio keeping STATEMENT_STATISTICS's
  PLAN_ID.
- *Why:* the indexes and tables a workload leans on, and a statement
  that went slow, are what an incident is asked first; the one is a
  query each 5 seconds beside the timeline's five each second, the other
  no query at all.

#### D79. The replica group live: each member a node card, what changed between reads told in words

- **Its read:** the Replication tab reads REPLICAS as D57's other tabs
  read their views, on the user's own connection, at the monitor's
  interval and only while the tab is shown: one small read, its rows the
  group's members, LAG_LSN and LAG_MS with them. REPLICAS refused, as
  SQLCODE -103, is no replica group, told as D57 tells it.
- **Nodes:** each member a card (`ui/admin/Replication.tsx`): its
  number and address, whether it is this node, its role (PRIMARY,
  BACKUP or UNKNOWN), its epoch and view, whether this node's link to it
  is up, how long since it was last heard, and its lag as the primary
  tells it; a sentence above them says how many members there are,
  which is the primary, and which links are down. Each is said in
  words; a card's edges, heavier of the primary and dashed of a link
  down, only repeat them.
- **Changes:** each read is compared with the one before
  (`ui/admin/replicaGroup.ts`), and what changed is said in a status:
  an epoch or view begun, a member joined or left, a member's new role,
  a link gone down or come up. The last 50 are kept below it, each with
  the time of its read. No motion.
- **The table:** **Table** shows the rows as D57's table, each column of
  the view as the server gives it; **Nodes** the cards again.
- **Ranges:** a node of a cluster's ranges, their writers, state and
  log groups, and the nodes it knows, are D88's, of CLUSTER_RANGES and
  CLUSTER_NODES; this tab's cards are a replica group's members.
- *Why:* an operator sees the group as it is and as it moves, a primary
  lost or a link down said in words that a screen reader reads too,
  with no more asked of the server than the table asked before.
- **Checked:** front end tests over mocked rows of a primary and
  backups, a link down and a role changed between reads, a newer
  server's lag and an older server's REPLICAS; a Rust test of the
  views' columns; the live test reads both on a server of no group.

#### D80. Watch a Query: a result run again every few seconds through the guards, its first page compared

- **Begun:** of a query's result, by its toolbar's **Watch Query**, or
  the command of that name in the Worksheet menu, the palette or the
  editor's menu; run at once, then every 2, 5, 10, 30 or 60 seconds,
  5 at first, a fixed list and no setting (R-SAFE-6); paused, resumed
  and stopped by the toolbar or the commands, which have no keys.
- **Only a query:** the backend's `run_watched`
  (`core/src/connections/manager/watch.rs`) refuses, SQLSTATE TB910,
  anything but one statement that is a `<cursor specification>` the
  guards judge a read, a query holding a data change among the refused;
  it then runs it as `run_statement` does, through the connection's
  guards (D29), never confirmed, so what they ask stops the watch and
  nothing runs.
- **One at a time:** each worksheet's watch on a timer of the front
  end's (`ui/state/watching.ts`), no thread of its own (R-SAFE-5); a run
  begins only once the one before has ended, none while the window is
  minimised or hidden (D81), and one once it is shown again. Each run is one statement on
  the worksheet's own connection, through its worker (D24), as sorted
  and filtered, with its parameters' values; kept in neither the
  history nor the timings. None runs while the result's rows are edited.
- **Compared:** the first page of 500 rows of the run before against the
  new run's (D25, R-SAFE-1), whose page the result then shows; rows
  matched by the key of the one base table the query reads, where the
  result holds its columns (D42's), read of the explorer's catalog or
  once of the server as the watch begins; else, or where the key finds
  a row twice or holds a null, each row whole, as often as both have it.
- **Told:** a cell changed on the colour of a change and marked `Δ`, a
  row added marked `+` in its first cell; a line saying how often, how
  rows are matched, when it last ran and what changed, as `1 row
  changed, 1 added, 1 gone`, and when the result has more rows than are
  compared; and each change as text, the rows gone among them, at most
  100. Nothing moves or fades: the colour and the marks are static.
  Every control is a named button or list, reached by the keyboard
  (R-UI-1, R-UI-3), and no change is told by colour alone.
- **Stops:** as its worksheet runs anything else or closes, its result
  closes, its connection closes or is lost, or a run fails or is asked
  about by the guards; told in the messages.
- *Why:* watching a queue, a job's progress or a table being loaded
  wanted a statement run again by hand; one statement an interval on
  the user's own session, through every guard, costs the server no more
  than that, and a result of any size is compared within the page the
  grid already holds.

#### D81. The window minimised or hidden: told by the backend of the window's own state, beside the page's visibility

- **Told:** as the main window is resized or its focus changes, the
  backend reads whether it is visible and not minimised, and tells the
  webview as it changes (`window`, `src-tauri/src/shown.rs`); a state
  the platform cannot tell is taken as shown. The store keeps it
  (`windowShown`).
- **Read:** the window is shown while the backend last told it shown
  and its page is visible (`ui/state/shown.ts`, `windowShown`). What
  reads a server on a timer reads less while it is not: every tab of the
  monitor at most each 10 seconds (`readEvery`, `HIDDEN_SECONDS`).
- *Why:* the page's visibility misses a window minimised on some
  platforms, and the window's own state misses a page the webview hid;
  between them, nothing is read for a window no one can see.

#### D82. What the window offers follows the session's standing: read of the server at connect and after SET ROLE, never a security boundary of its own

- **The boundary:** the server alone decides what a session may read or
  do. The window offers what the server would allow, so nothing is
  offered only to fail; it never hides anything as a safeguard of its
  own, and a refusal the server gives is shown as any failure is.
- **The standing:** read on the connection as it opens and after each
  SET ROLE (`[DOC sql/statements/set-role.md SET ROLE]`), by one small
  read of each, none on a timer: USERS's row of the session's user,
  IS_OWNER and CREATE_ROLE, which a user sees of itself; and
  APPLICABLE_ROLES, whether MONITOR is applicable
  (`[DOC operator/11-monitoring.md Who sees what]`), and
  ADMINISTRABLE_ROLE_AUTHORIZATIONS, the roles it may grant. A MONITOR
  another user created gives nothing on the server, which a non-owner
  cannot tell; the window offers the views, and they show what the
  server shows. A table's privileges are read with its catalog, as
  today (D33), never all at once.
- **Read again:** by the connection's worker, once a statement of the
  session that may change it has run, as Turborel's parser reads it:
  SET ROLE; a statement of who may do what (SET SESSION AUTHORIZATION,
  CREATE and DROP ROLE, GRANT, REVOKE, a user's definition), as CREATE
  ROLE makes its creator the role's administrator; ALTER DATABASE OWNER
  TO; and, once read in a transaction, as that transaction ends, which
  may have rolled back what changed it. What another session grants, or
  a CALL or dynamic SQL runs, is seen at the next of these, or a
  reconnection.
- **Who:** CURRENT_ROLE rides on USERS's row, so the role SET ROLE set
  costs no read of its own (`Standing.role`); the current user is the
  status AUTHORIZATION the server sends after SET SESSION AUTHORIZATION
  (`SessionState.user`), and the user signed in as kept apart
  (`SessionState.signed_in_as`; of an embedded database, the user it
  acts as). The status bar and an open connection's tooltip name them,
  as "ANN (role CLERK), signed in as ADMIN".
- **Kept:** with the open connection, in its worker
  (`core/src/connections/standing.rs`), and told the window in the
  session's state, `SessionState.standing`, with each statement's
  outcome and the event `Session` (D24); typed in `ui/ipc/connections.ts`.
  Each read is one request of its own transaction where none is active,
  so it leaves none behind and SET ROLE, which runs in none, may follow
  it. A standing that cannot be read, as of a server without the
  views, is none, and the window offers everything, the server deciding.
- **Embedded (D59):** an embedded database's session reads the same
  views of its own database, as the user its connection acts as: the
  database's owner unless the saved connection names another, so it
  has the owner's standing, and a view of a server's alone it reads
  says so as the monitor does today.
- **What follows from it,** as the pinned commit's and the next
  release's manual say: SERVER, FILES, MEMORY_RESERVATIONS, JOBS,
  REPLICAS, BACKUPS and the restore points, the owner's alone; every
  session and statement text to the owner and MONITOR, the session's
  own to others; END and CANCEL CONNECTION, SET DATABASE, CREATE, ALTER
  and DROP USER and BACKUP DATABASE, the owner's alone; CREATE ROLE to a
  user of CREATE_ROLE; GRANT and REVOKE of a role it administers, and
  of a table privilege it holds grantable. A role named BACKUP
  applicable to the session, which the next release adds for backups
  and their views, offers BACKUP DATABASE, the restore points and the
  backups' views, found by name in APPLICABLE_ROLES as MONITOR is, so a
  server that has it lights them up with no new Studio.
- **Shown:** what a session may not do is disabled where it stands, with
  a tip naming what grants it ("The database's owner alone", "Needs the
  role MONITOR", "Needs CREATE ROLE"), reachable by the keyboard and
  named to a screen reader; a view it cannot read says why in place of
  its rows, as the monitor does today. The activity recorder, the
  cluster view and the probes read nothing the session cannot read, and
  the recorder of a session that sees only its own says so before it
  starts.
- **Where:** in the monitor (`ui/admin/`), a tab of views the owner's
  alone (Server, Jobs, Files, Memory, Replication), or the owner's and
  a BACKUP role's (Backups), is marked `aria-disabled`, its tip its
  description, and still chosen, showing its tip and reading nothing;
  Sessions, Statements and Tables and Indexes say in a line what the
  server narrows for a session without MONITOR; END and CANCEL
  CONNECTION and the clients' attributes, the owner's, are hidden with
  a line saying so, as a tip on every row would crowd the table; SET
  DATABASE's buttons are marked. In the explorer's menus a withheld
  item keeps its place, reached by the arrow keys, its tip beside it
  (`MenuEntry.why`). A table privilege's GRANT follows the rows of
  TABLE_PRIVILEGES read with the table: each ticked held WITH GRANT
  OPTION by the session's user, PUBLIC or a role it enabled (a row of
  another grantor); its REVOKE, each granted by the user to that
  grantee, as a user revokes only what it granted.
- **Cost:** the three reads above, at connect, after SET ROLE and after
  the statements that may change the standing; nothing on a timer.
- *Why:* not every user needs to see everything, and an action offered
  only to be refused wastes the user's time and the server's.

#### D83. Workspace views: Developer, Analyst, Administrator and Custom, chosen per connection or as a default, never changing rights

- **The views,** of the dock's panels (`ui/shell/layout.ts`) and the
  parts within them (`ui/shell/views.ts`): Developer, the explorer,
  details, a worksheet's plan pane, the debugger, the models, the
  assistant and Live Sessions; Analyst, the explorer, a result's chart
  view, the reports, the explorer's and a result's Save as Report, and
  the assistant; Administrator, every panel and part, those
  the session's standing does not allow disabled where they stand (D82);
  Custom, the panels and parts the user picks, every one at first. The
  Start panel and the worksheets, each with its results grid, messages
  and timings, are in every view, so the centre is never empty. With
  none chosen, Administrator, so a first start shows every panel.
- **Chosen:** a default in `settings.json`, and one of each saved
  connection's in `connections.json`, its own or none to take the
  default, both format 1, changed in place (R-FMT-1); each `view` and
  `customPanels`, Custom's kept whichever view is chosen, so Custom
  comes back as it was left; checked in Rust (R-SEC-6). The active
  connection's view applies, else the default. Both approved as new
  settings on 2026-12-02, as the user asked for them (R-SAFE-6).
- **Switched** in one click: the status bar's four buttons, the View
  menu and the palette, each a command of the registry by name (D30). A
  switch is kept where the view came from: the active saved
  connection's own, else the default.
- **Rights unchanged:** a view hides what it does not hold and nothing
  more; it grants nothing and takes nothing from the server's word, so
  an owner may work in a calm Developer view and see no monitoring.
  Commands of a panel a view hides stay in the menus, the palette and
  their keys; the palette names the views that show them, and one run
  says so in the window's notices and opens nothing.
- **The layout kept:** no panel is removed or moved; a hidden panel's
  tab is not shown, a group of none the view holds is hidden whole, and
  `layout.json` keeps every panel (D14), so a view that holds them again
  shows them where they were.
- *Why:* each person works with the panels of their task, whatever
  their rights.

#### D84. A managed policy: features locked off for everyone on a machine, deployed the platform's way, read-only to the user

- **Where:** macOS, the managed preferences of the domain
  `com.turborel.studio`, as a configuration profile installs them;
  Windows, the registry's `HKLM\SOFTWARE\Policies\Turborel\Studio`;
  Linux and the other Unix systems, `/etc/turborel-studio/policy.json`.
  Each read as Studio starts and never written; each platform's reader
  chosen by `cfg` (R-PLAT-2). On macOS each key is asked of Core
  Foundation's preferences, `CFPreferencesCopyAppValue`, and taken only
  where `CFPreferencesAppValueIsForced` says a profile forces it, of the
  computer or the user, so a value the user sets locks nothing; on
  Windows each key is a DWORD, 0 or 1.
- **Readers:** `objc2-core-foundation` 0.3.2, Zlib or Apache-2.0 or
  MIT, of the objc2 project, the Core Foundation bindings Tauri's own
  macOS crates build on, its makers' current release line, with no
  promise past 0.x's semver; its preferences' functions are safe to call,
  so no `unsafe` (R-SAFE-2), and it is taken with only the features
  `std`, `CFPreferences`, `CFString` and `CFNumber`, for macOS's managed
  preferences, in place of `plist`, which read the files macOS keeps
  them in and could not tell a forced value from the user's;
  `windows-registry` 0.100.0, MIT or Apache-2.0, Microsoft's own of the
  windows-rs project, for the registry. The macOS crates are the
  versions Tauri already takes; `windows-registry` 0.100.0 brings
  `windows-link`, `windows-result` and `windows-strings` 0.100.0 of the
  same project beside the 0.6 line Tauri takes, on Windows alone;
  approved on 2026-12-02 (R-DEP-1), moved to 0.100.0 on 2026-12-09.
- **Keys,** each named for what it controls, true or absent allowing it
  and false locking it off: `adminActs`, the administration acts;
  `resultExport`, exporting and copying a result's rows;
  `activityRecordings`, saving a recording; `assistant`, the assistant;
  `connectLinks`, connection links (D75); `productionWrites`, a write on
  a production connection, which then begins each transaction READ
  ONLY (R-SEC-7). A key Studio does not know is told in the failures'
  log and ignored, where the platform lists its keys (macOS's
  preferences are asked for Studio's keys alone); a policy that cannot
  be read is told, and locks nothing.
- **Order:** a lock is over the session's standing (D82), which is over
  the view (D83); what a lock turns off says "Turned off by your
  organisation" where it stands. The user can change none of it.
- **Documented:** each key and an example of each platform's form in the
  manual, as each Studio file is (R-FMT-2).
- **Checked:** each reader's mapping to the policy on every platform;
  and, on CI's macOS and Windows runners, the real reader of the
  platform's place, by `cargo xtask managed-policy`, which writes a
  policy there as an administrator, runs the test
  `STUDIO_TEST_MANAGED_POLICY` gates, and removes the policy whether it
  passed or not.
- *Why:* a team decides what its machines offer, whatever a database
  grants each person.

#### D85. A client certificate held in memory: kept in the keychain, or given for a time by a credential helper, never written to a file

- **What:** turborel-client presents a certificate chain and key held in
  memory, `Credentials` of an `Identity`, in place of the files
  `tls_certificate` and `tls_key` name
  (`[CLIENT A certificate held in memory]`). A saved connection's
  **Client certificate from** says where its are: the files named, the
  keychain, or a credential helper (`IdentitySource`, kept in the saved
  connection, never a secret).
- **The keychain:** **Import from Files…** of a saved connection chooses
  the chain, then the key, in the platform's dialogs (D34), each at most
  64 KiB, checks them to be one identity, and keeps them together as one
  secret under the connection's key and `:identity`; Studio writes no
  copy. **Forget** removes it, and so does deleting the connection.
- **A credential helper:** a command, split as a shell splits words but
  run with no shell, its input empty, as the connection is made. It
  prints JSON of `certificate` and `key`, PEM, and may give `user`, `url`,
  a connection URI, and `expires`, RFC 3339 in UTC or seconds from the
  Unix epoch. It is given 30 seconds and 64 KiB; one that fails is told
  by its exit and the first line of its error output, which must hold no
  secret; its answer is never logged or quoted. Its user and URI are
  taken over the connection's own.
- **Kept until due:** a helper's identity is kept in memory, by its
  command, until a minute before the sooner of its `expires` and its
  certificate's last second; then the helper is run again as the next
  connection of it is made, or one is reconnected, and the kept
  `Credentials` replaced in place, so a connection made again, or beside
  it, presents the new one (`[CLIENT Replacing credentials]`). Nothing of
  it outlives Studio.
- **Shown:** the certificate's subject and the second it ends
  (`[CLIENT What the certificate says]`), never the key. A certificate
  expired is refused by turborel-client before it connects, 08001.
- **Never from a link:** a link carries no command, file or secret
  (D75), so a helper is only one the user named in the dialog.
- *Why:* a key read from a file stays on disk; one in the keychain is
  kept as passwords are (R-SEC-1), and a short-lived certificate from an
  organisation's own issuer needs no file at all.

#### D86. How far each running statement has gone, and each table's own work: STATEMENT_PROGRESS each second and TABLE_ACTIVITY with the indexes, of a server that tells them

- **Found:** as the recording begins, whether the server has
  STATEMENT_PROGRESS and TABLE_ACTIVITY, each told in its sources
  (`progress`, `tables`), so a server that has not is said to need a
  newer one and asked nothing more.
- **Progress** (`core/src/activity/progress.rs`): STATEMENT_PROGRESS read
  each second beside the sessions, on the monitoring connection, at
  most 500 steps, each kept with the session of its connection: its
  node in the plan, its kind, the member whose part it is, the rows done
  and the planner's estimate
  (`[DOC operator/11-monitoring.md How far a statement has gone]`). A
  step of a connection not among the sessions read is not kept. The
  long statements say each step in words, the share of the estimate
  done, at most 100 %, as an estimate may be passed.
- **Table activity:** TABLE_ACTIVITY's SCANS, ROWS_READ and the rows
  inserted, updated and deleted, summed as written, read with each
  reading of the indexes (D78), at most 1000 tables, and counted since
  the reading before as the indexes are: one whose counts went back, made
  again or the database opened again, counts from what it shows; one of
  no change is left out (`[DOC operator/11-monitoring.md Table activity]`).
  A table is ranked, and its heat stepped, by the rows it read and wrote
  and those read through its indexes, then its scans and searches.
- **Kept:** both in the recording, and in its file, as before; a file of
  a recording made before they were read reads with none.
- *Why:* how far a long statement has to go, and which tables carry the
  work, is what an operator asks in an incident; the server counts both
  where the work is, at no cost to read.

#### D87. The roles of every database, and a user's standing: USER_ADMIN's reach, protected and pinned users, the log of statements, certificates cut off, and privileges on all or future objects

- **The roles:** MONITOR, BACKUP, USER_ADMIN, OPERATOR and
  REPLICATION_ADMIN are roles every database has, never created or
  dropped; the standing (D82) reads each as applicable or not, and the
  tips say which grants an act (`[DOC operator/05-users.md Managing
  users without the owner]`, `[DOC operator/05-users.md Running the
  database without the owner]`, `[DOC operator/05-users.md Managing
  replication without the owner]`). A holder of USER_ADMIN is offered the
  acts of users, a holder of OPERATOR Set for Database, and the owner,
  MONITOR, OPERATOR and REPLICATION_ADMIN the replica group's view, of
  which the owner and REPLICATION_ADMIN alone are offered Make Group, and
  the owner and MONITOR the Server, Jobs, Files and Memory tabs, which
  MONITOR reads whole (`[DOC operator/11-monitoring.md Who sees what]`);
  the server decides each act, of the users a holder reaches.
- **A user's standing:** USERS's SIGN_IN, CERTIFICATE_CUTOFF, PROTECTED
  and STATEMENT_LOG are read with the users, and USERS.PINNED of
  SETTINGS, its names folded as SQL folds them, so a pinned user's
  sign-in, cutoff, protection and drop are marked "Pinned by the node's
  USERS.PINNED" where they stand (`[DOC operator/05-users.md Pinned
  users]`). The acts, written by the backend (`core/src/admin/rights.rs`):
  `ALTER USER … [NOT] PROTECTED`, the owner's alone;
  `SET STATEMENT LOG ON|OFF`; `REFUSE CERTIFICATES ISSUED BEFORE
  CURRENT_TIMESTAMP` and `REFUSE NO CERTIFICATES`.
- **The log of statements:** one user's entries of STATEMENT_LOG, the
  latest first, at most the monitor's bound of rows, read by its own
  command with the user a parameter, each text shown as text (R-UI-4).
- **Privileges on many objects:** GRANT and REVOKE of `ALL` or `FUTURE`
  `TABLES`, `VIEWS` or `SEQUENCES` `IN SCHEMA`, `IN ALL SCHEMAS` or `IN
  SCHEMAS OWNED BY`, a sequence's privilege USAGE, a view's SELECT,
  beside FUTURE_PRIVILEGES's rows of the session (`[DOC
  sql/statements/grant.md Privileges on a schema's future objects]`).
- *Why:* a deployment manages its users without the owner's password,
  and keeps the accounts that run it apart from those that manage users;
  the window offers each what its role allows, and tells what keeps a
  user out of reach.

#### D88. Where backups go, copies in a store, the cluster's nodes and a group made in place, each read of the server's own views and settings

- **Where backups go:** the node's BACKUP.TARGETS, read of SETTINGS,
  said beside the backups; SQL never sets it, so it is shown, not
  changed (`[DOC operator/10-backups.md Where backups may go]`).
- **Copies:** DATABASE_COPIES listed beside the backups; CREATE DATABASE
  COPY as of the log's end, a restore point, a position or a time, and
  DROP DATABASE COPY, an act that destroys and asks first, each the
  owner's or OPERATOR's (`core/src/admin/stores.rs`,
  `[DOC operator/12-stores.md Copies]`).
- **The cluster:** the node's CLUSTER.ROLE, LOG_NODES, PAGE_NODES,
  RANGES, DEFAULT_RANGE and ADDRESS, read of SETTINGS each time the
  Replication tab reads again, said in words: a log, page or compute
  node, the nodes it knows, the ranges it keeps or writes, each a
  database `RANGE_` and its number on a compute node, and the range a
  session naming none enters, or of several and no default that such a
  session is refused, 08T05 (`[DOC operator/14-cluster.md Settings]`,
  `[DOC operator/14-cluster.md Several ranges on one node]`). Then
  CLUSTER_RANGES, each range's state, writer and claim, log primary and
  view, page node, positions and failed tries, and CLUSTER_NODES, each
  node it knows, its kind, number, address, link and ranges, each as
  D57's table while the database has the view; addresses NULL as the
  server hides them from a holder of MONITOR or OPERATOR
  (`[DOC operator/14-cluster.md What a node shows]`).
- **Owner recovery:** OWNER_RECOVERY's row shown in the Replication tab.
- **A group made in place:** of a database in no replica group, ALTER
  DATABASE REPLICATION MEMBERS of the members typed, which asks first as
  it ends every session; the connections lost reconnect as the user asks
  or the window wakes, the client trying again through 08T02 within its
  connect timeout (`[DOC operator/09-replication.md Making a running
  database a group]`).
- *Why:* an operator sees where a database's backups, copies and nodes
  are from the window it watches the database in, by the server's own
  account of them.

#### D89. The acts of users, roles and privileges run on a session of their own

- **Where:** an act of users, roles or privileges, of a menu or a
  dialog, runs on a connection opened beside the user's for it (D76), of
  the same server and user, or a second session of the same embedded
  database, telling the server `turborel-studio administration` as its
  application; each statement its own transaction; closed once it has
  answered (`core/src/admin.rs`). The answer's session is the user's own.
  Acts of the session or the connection, SET, END and CANCEL
  CONNECTION, SET DATABASE, copies and a group made in place, run on the
  user's session as before.
- **Guards:** the beside connection's guards are the user's as they
  are, so a read-only or locked connection refuses the act as before,
  and what production asks is asked of the user's connection first.
- **Refusals:** the server's refusal of an act is shown, of a menu as
  the window shows an error, of a dialog in the dialog.
- *Why:* the server runs a user statement only outside a transaction
  (`[DOC operator/09-replication.md Serving]`), and the explorer's reads
  leave one open on a connection without Autocommit; run on the user's
  session, every act of a menu would be refused until the user committed
  or rolled back work that has nothing to do with it.
- **Checked:** a live test, the user's connection in a transaction of
  its own, a protect, a log and a cutoff made, its transaction still
  open after.

#### D90. A result across its transaction's end: its cursor closed with it and said so, Studio's own reads keeping it, its large objects held past a commit

- **The server's rule:** a transaction's end closes every cursor opened
  in it, whatever ends it: COMMIT, ROLLBACK, a rollback of class 40, or
  under autocommit the next statement's end. A Fetch then fails with
  SQLSTATE 24000, and running the statement again opens it anew
  (`[DOC client/05-protocol.md Fetch 'F']`). An embedded database's
  session closes them so at COMMIT and ROLLBACK.
- **A grid so closed:** its Fetch's 24000 is no error. The rows read
  before the end are all the result gives: the page says it ended
  (`Page::ended`, `core/src/connections/pages.rs`), the rows read stay
  browsable, the result closes as any other, and the bar under the rows
  says its transaction ended before the rest were read, and to run the
  statement again to read them all. Rows are never read again behind the
  user's back, as a statement run again may give other rows. A
  comparison of tables cut short so is refused, saying to compare again.
- **Studio's own reads:** the catalog's, a statement's columns and
  parameters, the session's standing, an export and a script's rows run
  on the user's connection; under autocommit, each would end the
  transaction a grid's cursor holds, closing it with no act of the
  user's. While a result's cursor is open, each runs within that
  transaction instead, and autocommit is as the user left it after
  (`Worker::keeping`). The user's own statements end it as the server
  says.
- **Large objects:** each value a page brings by its locator is held
  past its transaction's commit as it comes, and freed as its result
  closes, so the viewer reads it after a COMMIT
  (`[DOC client/03-library.md Large objects]`). A rollback lets it go
  even so; its read then says to run the statement again.
- **Connections ended:** class 28 ends a connection exactly when its
  SQLCODE is -919, as turborel-client's `ends_connection` judges, so a
  refusal of a range a certificate does not bind (28T02, -104) leaves it
  (`StudioError::ends_connection`).
- *Why:* a transaction ended, by the user or a statement Studio ran,
  is no failure of the grid, and a holder of open grids should not lose
  them to the explorer's reads.
- **Checked:** live tests of a grid across COMMIT and across ROLLBACK,
  of the explorer's, a description's and a parameter's reads keeping a
  grid under autocommit and the user's next statement closing it, and of
  a large object read after a COMMIT and refused after a ROLLBACK; an
  embedded test of a grid across both; front end tests of a pinned grid
  across both, the bar's words, and a comparison cut short.


#### D91. A database's script as the server writes it: SCRIPT DATABASE, each statement whole, saved to a file

- **What:** **Script Database…** of an open connection's menu, and
  **As the Server Writes It…** of Generate Script (D65) for its schema,
  run SCRIPT DATABASE, of the schema or of every one, WITH DATA if the
  tables' rows are asked for, and write the STATEMENT of each row it
  gives, in order, ended by a semicolon, a blank line between, to a file
  the platform's dialog chooses (`core/src/connections/script.rs`;
  `[DOC sql/statements/script-database.md DESCRIPTION]`). A large
  object's text is read whole. Run SQL File (D62) runs it back.
- **Where:** a query of the user's own connection, kept within a grid's
  transaction as Studio's other reads are (D90); of an embedded
  database, run directly by its session, as it is not prepared.
- **Standing:** the database owner's or a holder of BACKUP's (D82); the
  dialog says so to another user, and the server refuses one all the
  same.
- **The archive's settings:** a whole database's script sets its
  ARCHIVE settings as the database was started; run into another
  database, they would send its log to the source's archive. A
  statement that sets one, `SET DATABASE ARCHIVE.…`, is left out unless
  **Keep the archive's settings** is chosen, which the dialog says
  (`script::sets_archive`).
- **Not WITH DATA FILES:** the CSV files of D65 and Import already carry
  rows file by file; the server's own files are `turborel`'s `\dump`.
- **Beside D65:** Generate Script writes what Studio reads of each
  object chosen; this writes what the server writes, every object, grant
  and setting, each made by its owner, never a password.
- *Why:* the server's script is the one its makers keep whole, in an
  order that runs; Studio writes it as it comes rather than making its
  own.
- **Checked:** unit tests of the statement written and each row's line;
  an embedded test of a database scripted WITH DATA and run back into a
  new one by Run SQL File; front end tests of the dialog, its standing,
  the menu item and Generate Script's button.
---

## 8. References

- Turborel, `doc/client/03-library.md`, *The Client Library*, and
  `doc/client/04-library-connections.md`, *Connection Settings, Pipelines and
  Pools*: what Studio's connections do.
- Turborel, `doc/sql/07-information-schema.md`, *The Information
  Schema*: what the explorer reads.
- Turborel, `doc/client/06-embedding.md`, *The Embedded Library*, and
  `doc/operator/03-databases.md`, *Databases*: what an embedded database
  does, its folder, its lock, its checkpoints and its recovery.
- Turborel, `doc/sql/statements/explain.md`, *EXPLAIN*: what the
  analyzer reads.
- W3C, *Web Content Accessibility Guidelines (WCAG) 2.2*: contrast and
  keyboard reach (R-UI).
- Tauri 2's documentation: capabilities, permissions and the content
  security policy.
