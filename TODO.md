# TODO

Open work, by area, in the order of Studio's milestones. Each item names
the rows of [CONFORMANCE.md](CONFORMANCE.md) it marks done, where it has
any. An item leaves this file when it is done, and its design choices
become decisions in [RULES.md](RULES.md).

Code never cites this file (R-DOC-5).

## M4 SQL worksheet

- Waiting on Turborel: the text of a routine or trigger as it was
  written, which a breakpoint's line and a frame's place count in, shown
  to those who may debug it, as a column of ROUTINES and TRIGGERS or a
  Debug request. Until then the debugger numbers the lines of Studio's
  own CREATE, and marks no line where a pause does not fall where it
  says; with it, `routine_text` gives it in place of the CREATE.

## M5 Results

- Waiting on Glide Data Grid: a stable release whose peers name React
  19, its makers' main line's already; with it, `package.json`'s
  `overrides` gives the grid Studio's React no more (D11), and `marked`
  moves to the peer that release names (D13).
- If no stable release of Glide Data Grid names React 19 by 2027-02-01,
  a maintained grid that supports React 19 weighed in its place (D13,
  R-DEP-1); the override goes either way, with that release or with the
  grid.

## M6 Data

- Parquet files imported, once a crate fits R-DEP-2: the Apache Arrow
  project's `parquet` crate, Apache-2.0, is the one of note, and it
  brings the Arrow crates and a codec of each compression with it; a
  plug-in of the import formats (D68) once that weight is taken.

## M9 Assistant

- A check against the real API, for a maintainer to run with a key, as no
  test calls a real model:
  1. Build Studio, open a saved connection of a development database
     that holds a table or two, and **View > Assistant Settings…**: turn
     the assistant on, keep Claude and `claude-opus-5-5`, and save a key.
  2. Ask "Which tables have no primary key?" with a worksheet's SQL
     sent: the preview shows the body, of no key; **Send**; the answer
     streams, `list_tables` and `describe_table` are shown with their
     outcomes, and the turn ends with its tokens.
  3. Ask the same again: the turn's tokens name some read of the cache.
  4. Ask it to count a table's rows: `run_query` asks, with its class,
     objects and estimate; **Run**; the count comes back.
  5. Ask it to drop the table: its draft is shown in red, blocked, and
     its worksheet runs only once the table's name is typed.
  6. Set the level to **Explain only**, ask it to count rows again:
     `run_query` is shown blocked by `LEVEL`.
  7. **Show the Log**: each request is there, of no key; **Clear the
     Log** empties it.
  8. Choose a model of the user's own, a local model server's
     chat-completions endpoint, and ask again.

## M10 Live Sessions

- A check across machines, for a maintainer: two computers on one network,
  one presenting and one joining directly; then both through a
  `studio-relay` on a third, reached by its address and fingerprint.

## M11 Administration

What the window offers, built in slices, each a pull request with its
manual, tests and README (D82, D83, D84):

2. The activity recorder and the cluster view taking the standing as the
   monitor's tabs do: each view the session cannot read withheld with
   its tip and not read, and the recorder of a session that sees only
   its own sessions saying so before it starts (D82).

- Waiting on Turborel: how a database spread over many nodes splits its
  data into ranges, as a view of the Information Schema. With it, the
  monitor's Replication tab shows each range, its leader and its
  replicas, and the page masters, read again at the monitor's interval,
  a range split or moved said in words as a member's role is (D79), in
  place of its "needs a newer server".

- Waiting on Turborel: each table's own reads and writes counted, in
  TABLE_STATISTICS or a view beside it. With them, activity's hot tables
  show each table's rows read and written per second beside its reads
  through its indexes, and the heatmap gives a table its heat of them.
- Waiting on Turborel: a stable identifier of each statement's plan, and
  a histogram of its calls' times, in STATEMENT_STATISTICS or a view
  beside it. With them, a slower statement's alert shows the plan it ran
  before and the one it runs now side by side, read of the plan's
  identifier as it changed, and its calls' percentiles before and after
  in place of their means.
- Waiting on Turborel: a running statement's progress, as CONNECTIONS or
  a view of its own tells it, the rows read so far and the plan's
  estimate, and of a query spread over several nodes, each node's. With
  it, Activity's statements running long show the rows read against the
  estimate, as a share and in words, and each node's beside its address,
  in place of saying they need a newer server (RULES.md D77).

## M12 Polish and the security audit

- The keychain checked by hand on Windows and Linux, as on macOS, by the
  test STUDIO_TEST_KEYCHAIN runs.
- The signing certificates the nightly signs by, once they exist
  (CONTRIBUTING.md names each secret): an Apple Developer Program
  membership's Developer ID Application certificate and an App Store
  Connect API key, for macOS; an Azure Artifact Signing account and its
  certificate profile, for Windows.
- The nightly for macOS on Intel, once a runner of its own is there.
- The full manual, every feature checked again against turborel-client
  and Turborel's manual at the pinned commit.
