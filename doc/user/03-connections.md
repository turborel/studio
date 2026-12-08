# Connections

[Contents](README.md)

A connection is a session of a Turborel server, or of a database Studio
opens itself, embedded. Studio opens a server's through Turborel's own
client library, turborel-client, and an embedded database through
Turborel's embedded library, in its own process ([Embedded
databases](#embedded-databases)). It keeps each on a thread of its own,
so one waiting on its server or its database never holds up the window
or another connection. A connection may be saved, with its settings, its
environment and its colour, and a server's password kept in the
operating system's keychain.

## Opening a connection

**File > New Connection…**, the toolbar's **New Connection**, or the
explorer's toolbar's **New Connection** opens the connection dialog. Its fields
are in groups:

| Group | Field | What it says |
|---|---|---|
| Connection | Name | the connection's name, as the explorer shows it |
| | Folder | the folders it is kept in, outermost first, separated by `/`, as `Team / EU` |
| | Environment | Development, Test or Production ([Environments and guards](#environments-and-guards)) |
| | Colour | a colour of its own, `#RRGGBB`, else its environment's |
| | Read-only | each of its transactions is begun READ ONLY |
| | Pinned | it is listed first in the explorer |
| Server | URI | a connection URI, `turborel://…` |
| | Hosts | the servers, comma-separated, each `name`, `name:port`, `[IPv6]:port`, or the path of a Unix socket |
| | Port | the port of each host that names none |
| | User | the user to connect as |
| | Database | the database, of those the server serves, as SQL writes its name; empty, the server's default |
| | Role | the role the session sets as it signs in; empty, the user's default role |
| | Password | the user's password |
| | Save the password in the keychain | keep the password typed, for this connection |
| TLS | TLS mode | `verify-full`, `verify-ca`, `require`, `prefer` or `disable` |
| | Authorities | a PEM file of the certificate authorities trusted |
| | Trust the platform's authorities | `true` to trust the platform's too |
| | Client certificate, Client key | PEM files of a certificate to present, and its key |
| | Server name | the name the server's certificate is checked against, if not the host's |
| | Channel binding | `disable`, `prefer` or `require` |
| More | Service, Service file | a section of a service file to read settings from, and the file |
| | Password file | the password file |
| | Target | `any`, `read-write` or `read-only` |
| | Load balance | `disable`, or `random` to try the hosts in an order drawn for each connection |
| | Connect timeout | whole seconds each step of connecting waits; 0 for no limit |
| | Cluster range | the range of a cluster the connection is for, a number from 1: a node that does not write it sends the connection on to the node that does; empty, any node's |

![The New Connection dialog: its name, folder, environment and colour, and a server's URI, hosts, port, user, database, role and password](../images/connection-dialog-light.png#gh-light-mode-only)
![The New Connection dialog: its name, folder, environment and colour, and a server's URI, hosts, port, user, database, role and password](../images/connection-dialog-dark.png#gh-dark-mode-only)

![The New Connection dialog: the database SALES and the role AUDITORS typed into Database and Role](../images/connection-database-role-light.gif#gh-light-mode-only)
![The New Connection dialog: the database SALES and the role AUDITORS typed into Database and Role](../images/connection-database-role-dark.gif#gh-dark-mode-only)

Each setting is turborel-client's own, of the same name, as Turborel's
[Connection Settings, Pipelines and Pools](https://github.com/turborel/turborel/blob/main/doc/client/04-library-connections.md)
describes it. A field left empty is no setting.

The dialog's buttons are:

- **Save** keeps the connection, and closes the dialog;
- **Save and Connect** keeps it and opens it;
- **Connect without Saving**, of a new connection, opens it and keeps
  nothing;
- **Cancel**, or Escape, closes the dialog.

A connection is saved only with a name, and with a URI, a user or a
service; until then the dialog says what it lacks, and Save is disabled.

If the connection cannot be made, the window shows why, by its SQLSTATE,
SQLCODE and message, above the dock, until it is dismissed. A server
whose database is being opened, as a replica's node starts or takes
over, refuses for a while (SQLSTATE 08T02), and its hosts are tried
again, each wait longer, until the connect timeout; connecting waits
that long at most. A server whose operator holds the database refused
(SQLSTATE 08T01) is told at once, its message whole, and no other host
is tried. A compute node of a cluster that writes several ranges and has no
default range refuses a connection that names neither a range nor a
database (SQLSTATE 08T05), its message naming the ranges it serves:
name one in **Cluster range**, or its database, `RANGE_` and its
number, in **Database**.

## Where settings come from

Settings come in layers, each setting taken from the first layer that
has it:

1. the dialog's fields;
2. the URI;
3. the section of the service file the settings or the environment
   name;
4. the environment's variables, as TURBOREL_HOST and TURBOREL_USER;
5. Studio's defaults: TLS mode `verify-full`, as turborel-client's own;
6. turborel-client's defaults: the host `localhost`, the port 7422.

```text
turborel://ann@db1.example:7422,db2.example/sales?tls_mode=verify-full&tls_roots=/etc/turborel/ca.pem
```

A URI's path names the database, here SALES, as the Database field does.

A URI of another scheme, of a setting turborel-client does not know, or
settings that name no user, are refused (SQLSTATE 08001).

Studio tells the server its name, `Turborel Studio`, as the connection
attribute `application`, unless the settings name another. A database's
owner sees it in INFORMATION_SCHEMA.CONNECTIONS, as the column
APPLICATION.

## TLS

A new connection is verified: its TLS mode is `verify-full`, so the
server's certificate must be signed by an authority trusted and be of
the server's name. Where no authorities are named, the platform's are
trusted. A connection to a host that is a path, a Unix socket, or a
named pipe on Windows, uses no TLS, as only its machine reaches it, and
settings that name such hosts alone need no authorities.

![The New Connection dialog with its TLS part open: the TLS mode verify-full, the authorities, client certificate and key, where the client certificate comes from, and the server name db.example](../images/connection-tls-light.png#gh-light-mode-only)
![The New Connection dialog with its TLS part open: the TLS mode verify-full, the authorities, client certificate and key, where the client certificate comes from, and the server name db.example](../images/connection-tls-dark.png#gh-dark-mode-only)

A mode of `prefer` or `disable` may connect over plain TCP. A password
is never sent so: such a connection is refused before anything is sent
(SQLSTATE 28000). The status bar shows a connection over plain TCP as
**NOT SECURE**.

A password is proved by SCRAM-SHA-256, and over TLS by
SCRAM-SHA-256-PLUS, bound to the connection; the password never
travels. A user with no password is proved by the client certificate,
if one is named, or else is trusted, as a server does of a client of its
own machine only if its setting SERVER.TRUST_LOCAL is ON. A certificate
signs in only a user who signs in by certificate; one who signs in by
password alone is refused it (SQLSTATE 28000).

### A certificate held in memory

**Client certificate from**, in the TLS part, says where a saved
connection's client certificate and key come from:

- **The files named above**, Client certificate and Client key, read as
  each connection is made;
- **Kept in the keychain:** **Import from Files…** chooses the
  certificate, then its key, checks they belong together, and keeps them
  in the keychain, as a password is kept; no copy is written. The dialog
  shows the certificate's subject and when it ends, as `CN=ann, valid
  until 2027-06-30 23:59:59 UTC`. **Forget** removes it;
- **A credential helper:** a command Studio runs as the connection is
  made, with no shell, as `db-credentials --role reader`. It prints
  JSON:

```json
{
  "user": "ANN",
  "certificate": "-----BEGIN CERTIFICATE-----\n…",
  "key": "-----BEGIN PRIVATE KEY-----\n…",
  "url": "turborel://db.example/sales",
  "expires": "2026-12-05T18:00:00Z"
}
```

`certificate` and `key` are PEM; `user`, `url` and `expires` may be left
out. `url` is a connection URI and `user` the user, each taken over the
connection's own; `expires` is RFC 3339 in UTC, or seconds since 1970.
The helper has 30 seconds to answer. One that fails is told by how it
ended and the first line it wrote to its error output, which must hold
no secret. Studio keeps the certificate in memory until a minute before
it expires, then runs the helper again as a connection of it is made or
reconnected; nothing of it is written. A connection's link never names a
helper.

![The TLS part of the saved connection Demo server by certificate: Client certificate from set to the keychain, a certificate and its key imported from files, and CN=CERTIFIED and when it ends shown](../images/identity-keychain-light.gif#gh-light-mode-only)
![The TLS part of the saved connection Demo server by certificate: Client certificate from set to the keychain, a certificate and its key imported from files, and CN=CERTIFIED and when it ends shown](../images/identity-keychain-dark.gif#gh-dark-mode-only)

![The saved connection Demo server by certificate: its client certificate given by a credential helper that prints a JSON file, the connection made by it, and Last given: CN=CERTIFIED shown when the dialog is opened again](../images/identity-helper-light.gif#gh-light-mode-only)
![The saved connection Demo server by certificate: its client certificate given by a credential helper that prints a JSON file, the connection made by it, and Last given: CN=CERTIFIED shown when the dialog is opened again](../images/identity-helper-dark.gif#gh-dark-mode-only)

## Passwords and the keychain

Studio keeps a saved connection's password in the operating system's
keychain: the Keychain on macOS, the Credential Manager on Windows, and
the Secret Service on Linux. It is never written to Studio's files, nor
shown again: the dialog's Password field is always empty, and a password
typed there replaces the one kept only when **Save the password in the
keychain** is checked. Deleting the connection forgets its password.

A connection opened with no password typed proves the one the keychain
keeps, else the password file's, else none.

Where no keychain can be opened, as a Linux session with no Secret
Service, **Save the password in the keychain** is disabled, and the
dialog says why.

## Connecting from a link

A link of Studio's scheme opens a connection's confirmation: a page, a
ticket or a chat can hold one for a server, and a click opens Studio, or
brings it forward, with the connection shown. Its form is `connect?url=`
and a connection URI, percent-encoded:

```text
turborel-studio://connect?url=turborel%3A%2F%2Fann%40db1.example%3A7422%2F%3Ftarget%3Dread-only
```

A link carries where the servers are, the user, and how TLS and the
connection are made: of the URI's settings, `host`, `port`, `user`,
`tls_mode`, `tls_system_roots`, `server_name`, `channel_binding`,
`target`, `load_balance` and `connect_timeout`, and the database, by
the URI's path or `database`. It carries nothing else, and a link that
tries is refused, saying why:

- no password, in the URI's user part or as a setting: one is typed in
  the confirmation, if the server asks for one;
- no file of this computer, as `passfile`, `service_file`, `tls_roots`,
  `tls_certificate` and `tls_key` name, and no local socket;
- no service, nor the application's name;
- no second parameter, nor a fragment.

A link that names no TLS mode is given `verify-full`, as a new
connection is. The confirmation shows the servers, the user, the TLS
mode and each other setting the link gives, and says plainly what a mode
weaker than `verify-full` allows. Nothing connects until **Connect** is
pressed; **Edit Before Connecting…** opens the connection dialog filled
in, where the connection can be changed and saved; **Cancel** keeps
nothing. A connection made from a link is of the Development
environment, and is not saved.

Studio registers its scheme as it is installed: on macOS by its
bundle, on Windows and Linux by its installer.

A machine's managed policy may turn connection links off
([Appendix E](../appendix/e-policy.md)): every connection's link is
then refused, and its confirmation says "The link is refused: Turned
off by your organisation", with no **Connect**.

## The explorer's connections

At the top of the explorer is its toolbar, a row of icons, each named
by its tooltip: **New Connection**, **Open Database**, **New Database**
and **New In-Memory Database**; then **Refresh**, **Filter** and
**Collapse All** of the catalog ([The Object Explorer](04-explorer.md)).

![Connecting: the demo shop's saved connection double-clicked, its catalog filling, then its schema, its tables and a table's columns opened](../images/connecting-light.gif#gh-light-mode-only)
![Connecting: the demo shop's saved connection double-clicked, its catalog filling, then its schema, its tables and a table's columns opened](../images/connecting-dark.gif#gh-dark-mode-only)

Below it the explorer lists the connections in sections, each folded or
opened by its heading:

- **Open**: each connection open, with its colour, its icon, an
  embedded database's a database's, and a dot of its state, filled while
  it is open and in the colour of a failure once it is lost; one in
  memory is marked **not saved**. Clicking one, or Enter, makes it the
  active connection, which the status bar, the toolbar and the
  Connection menu act on.
- **Pinned**: the saved connections pinned.
- **Saved**: every saved connection, in its folders, folders and names
  in order, each with its host, or an embedded database's folder, after
  its name, cut short to fit and whole in its tooltip, and a dot while
  it is open. A folder beneath the user's home folder is written from
  `~`, as `~/Databases/demo-shop`, here and in the dialogs.
- **Recent**: the ten saved connections used last, the latest first.

A row is one line, its name and what it is; its actions are of its
menu, opened by the pointer's second button or Shift+F10
([The Window](02-window.md#context-menus)). Double-clicking a saved
connection, or Enter on it, connects it; its menu connects, edits,
copies its URI, pins or unpins, duplicates and deletes it, **Delete…**
asking for its name typed first. **Duplicate** saves a copy of its
settings under a name of its own, its password not copied. An open
connection's menu disconnects it.

## Environments and guards

A connection's environment sets its colour and its guards:

| Environment | Colour | Statements that may write |
|---|---|---|
| Development | none | run |
| Test | amber, #7A4F00 | run |
| Production | red, #B3261E | asked about first |

On a production connection, each statement that may change the database
asks first, and runs only once confirmed. On every connection, a
statement that destroys asks first: DROP, TRUNCATE, and DELETE or UPDATE
without WHERE; so does one Studio cannot classify, as dynamic SQL or a
CALL, which may hide one. Studio classifies each statement by Turborel's
own parser, and a script by its strictest statement. EXPLAIN of a query,
and EXPLAIN ANALYZE, which runs its query, are classified as the query
is. EXPLAIN without ANALYZE of an INSERT, UPDATE, DELETE or MERGE runs
nothing, so it is classified as a read. EXPLAIN ANALYZE of one runs the
change for real, so it is classified as that change: a write, asked
about on production, refused on a read-only connection, and asked about
first if it is a DELETE or UPDATE without WHERE. A statement of dynamic parameters, `?`, is classified as
the server reads it prepared.

A connection set **Read-only** begins each transaction READ ONLY, so the
server refuses a change, as it says (SQLSTATE 25000, or 25006 of
TRUNCATE TABLE and MERGE); and Studio refuses, before sending it, a
statement that may change the database, or that makes a transaction
READ WRITE (SQLSTATE 25006, SQLCODE -910).

A machine's managed policy may turn production writes off
([Appendix E](../appendix/e-policy.md)): every production connection
then begins each transaction READ ONLY and refuses a statement that may
write, as a read-only one does, whatever its own setting. The connection
dialog says "Turned off by your organisation" under **Read-only** while
the environment is Production, and the status bar says "Writes: Turned
off by your organisation".

Every statement Studio runs on a connection goes through its guards.

## What your standing allows

The server decides what each session may read and do. So that the
window offers what the server would allow, Studio reads the session's
standing of the server's own views as the connection opens:

| What | Read of |
|---|---|
| whether you own the database | USERS, your own row's IS_OWNER |
| whether you may create roles | USERS, your own row's CREATE_ROLE |
| whether the role MONITOR is yours, which shows every session and statement | APPLICABLE_ROLES |
| whether a role BACKUP is yours, on a server that has one | APPLICABLE_ROLES |
| the roles you may grant, revoke and drop | ADMINISTRABLE_ROLE_AUTHORIZATIONS |
| the role SET ROLE set, if any | CURRENT_ROLE, read with your row of USERS |

([The Information Schema](https://github.com/turborel/turborel/blob/main/doc/sql/07-information-schema.md),
[Monitoring](https://github.com/turborel/turborel/blob/main/doc/operator/11-monitoring.md))

Studio reads it again after a statement of yours that may change it:
SET ROLE, SET SESSION AUTHORIZATION, CREATE or DROP ROLE, GRANT,
REVOKE, a user's definition and ALTER DATABASE OWNER TO; and, of one
run in a transaction, again as the transaction ends, as a rollback may
undo it. It reads nothing on a timer: what another session grants you
is seen at the next of these, or once you reconnect. Each read is a
transaction of its own, so it leaves none open. The privileges on a
table are read with the table, as the explorer opens it.

What your standing does not allow is marked where it stands, in the
monitor, the explorer's menus of users and roles and their dialogs,
with a tip naming what grants it, as "The database's owner alone" or
"Needs CREATE ROLE"; the tip is reached by the keyboard and read out by
a screen reader ([Administration](12-administration.md#what-each-needs)).

The status bar, and an open connection's tooltip in the explorer, name
the session's user as the server tells it, its role, and the user you
signed in as where SET SESSION AUTHORIZATION made it another, as "ANN
(role CLERK), signed in as ADMIN" ([The Window](02-window.md#the-status-bar)).

The standing never decides anything itself: the server still checks
every statement, and refuses what you may not do, as any failure is
shown. An embedded database's session reads the same views of its own
database, as the user it acts as: its owner, unless **Act as** names
another ([Opening a database](#opening-a-database)).

## Ending and reconnecting

**Connection > Disconnect** ends the active connection. If its
transaction is open, Studio first asks whether to **Commit** what it
changed, **Roll Back**, or **Cancel** and keep the connection open.
**Reconnect** connects it again, by the settings it was made by, in a
new session; of an embedded database, a new session of the same
database.
**Cancel Statement** cancels the statement it runs, from a connection of
its own to the server; the statement fails, SQLCODE -920, and is undone.
**Commit** and **Rollback** end its transaction.

A connection the server loses, or ends, is shown lost, in the explorer
and the status bar, and takes no more statements until it is
reconnected. Where the server said why before it closed, as "the
server's operator ended the connection", the window says that. When the window is shown again, or the network comes back,
Studio checks each open connection, and connects one lost again, unless
the setting **Check connections as the computer wakes** is off.

Quitting Studio asks alike, once for every connection whose transaction
is open: **Commit** commits each, **Roll Back** rolls each back, and
**Cancel** keeps Studio open. A commit that fails is told, and Studio
stays open. Closing the window a second time within ten seconds of being
asked quits at once, each open transaction rolled back, so a window that
cannot answer never keeps Studio open; with no window left, Studio quits
at once.

## Embedded databases

Turborel runs as a server, and as a library a program embeds. Studio
opens both. An embedded database is opened in Studio's own process, kept
in a folder, or in memory. Every part of Studio works on it as on a
server's connection: worksheets, the explorer, results, plans, modeling,
the analyzer, the monitor, the assistant and Live Sessions, under the
same guards. Each embedded database's session is on a thread of its own,
named `studio-embedded-` and the connection's number, as a server's is
named `studio-connection-` and its number.

![The status bar of three connections, one above another: a server's by a local socket, the embedded demo shop's, and a database in memory, not saved](../images/status-bar-light.png#gh-light-mode-only)
![The status bar of three connections, one above another: a server's by a local socket, the embedded demo shop's, and a database in memory, not saved](../images/status-bar-dark.png#gh-dark-mode-only)

The status bar says **Embedded** of a database in a folder, and
**In-memory, not saved** of one in memory, where a server's connection
says how it reaches its server.

### Opening a database

**File > Open Database…**, or the explorer's toolbar's **Open
Database**, opens a
database another program, or Studio, made. **Choose…** chooses its
folder, with the platform's dialog, and Studio looks at it before
anything is opened: a folder that holds no database is refused, with
**New Database…** offered instead, and nothing is made in it, so a
mistyped path never becomes a new, empty database.

![The Open Database dialog: its database folder to choose, its name, folder in the explorer, environment and colour](../images/open-database-light.png#gh-light-mode-only)
![The Open Database dialog: its database folder to choose, its name, folder in the explorer, environment and colour](../images/open-database-dark.png#gh-dark-mode-only)

| Field | What it says |
|---|---|
| Database folder | the folder that holds the database |
| Name, Folder in the explorer, Environment, Colour, Read-only | as of a server's connection |
| Act as | the authorization identifier the session acts as; empty for the database's owner |
| Keys directory | the folder of an encrypted database's keys, as `turboreld --keys` names it |
| Checksum key | the name, in the keys directory, of the key of a database whose checksums are keyed, as `turboreld --checksum-key` names it |
| Plug-in directories | the folders an extension's plug-in may be in, separated by `;`, as the setting PLUGINS.DIRECTORIES |

**Open without Saving** opens it; **Save** saves it among the
connections; **Save and Open** does both. A saved database opens its
folder, and never makes a database there.

### Making a database

**File > New Database…** makes a database in a folder that is empty, but
for hidden files, or new. A folder that holds a database is refused, with
**Open Database…** offered instead, and one that holds other files is
refused too. The **Owner** field names the database's owner, offered as
this computer's user's name in upper case; the owner is made with no
password, and its schema, of its name, is made too. **Create and Save**
makes the database and saves it, to be opened, not made, thereafter.

![The New Database dialog: its folder to choose, its name, and its owner, DEMO](../images/new-database-light.png#gh-light-mode-only)
![The New Database dialog: its folder to choose, its name, and its owner, DEMO](../images/new-database-dark.png#gh-dark-mode-only)

### A database in memory

**File > New In-Memory Database** makes a database kept in memory, a
scratch database to try things in. It is marked **not saved** in the
explorer and the status bar. Nothing of it is written anywhere, and it
is gone as its connection ends. Its owner is this computer's user's name
in upper case.

![The explorer's open connections: the demo shop, and a database in memory marked not saved](../images/in-memory-light.png#gh-light-mode-only)
![The explorer's open connections: the demo shop, and a database in memory marked not saved](../images/in-memory-dark.png#gh-dark-mode-only)

### A database another program holds

A database is opened by one program at a time, which holds its folder's
`lock` file while it has it open. Studio looks at the lock before it
opens a database: one a server or another program holds is refused as
open in another process. If a Unix socket of a server is in the folder,
or a server answers on this computer's port 7422, the dialog offers
**Connect to Its Server…**, which begins a new connection to it. A
database open in Studio already is not opened a second time.

### Closing, and after a crash

Disconnecting from an embedded database, or quitting Studio, closes it,
once its open transaction is committed or rolled back as Studio asks:
a checkpoint is written, and its lock given up. If Studio, or the
program before it, stopped without closing the database, the next
opening recovers it, as the engine does, keeping every committed
transaction and undoing the rest, and Studio says so above the window
until the notice is dismissed.

Studio's engine is Turborel at the commit Studio is built with
([Versions](../appendix/c-versions.md)). A database another build of
Turborel's alpha made, which this one cannot open, is refused with a
message that says so, and names that commit.

### Encrypted databases

An encrypted database opens with its keys directory, the folder its
keys are in, chosen with the platform's dialog, and its checksum key's
name, if its checksums are keyed. Studio keeps only the folder's path and
the key's name in its files, never a key: the engine reads each key from
the keys directory as it needs it. A database whose keys are not given
is refused with a message that asks for them.

### Settings and plug-ins

An embedded database's settings are read and changed as a server's: in
the monitor's **Settings** tab, or by `SET DATABASE`, kept with the
database ([Administration](12-administration.md)). The server's own
views, as its sessions and counters, are not there, and the monitor says
so.

Studio gives an embedded database the plug-ins `turboreld` gives one:
the SIMD kernels, LZ4 compression, AES-256-GCM and ChaCha20-Poly1305
encryption by the keys directory given, SHA-256 and SHA-512 checksums,
and HMAC-SHA-256 checksums by the checksum key given. The monitor's
**Plug-ins** tab lists each, whether it is loaded, and why not:
HMAC-SHA-256 without a checksum key; an extension's plug-in without
plug-in directories; and a host plug-in (PLUGINS.HOST), which Studio
never starts, so a database whose files, log or keys a host plug-in
keeps opens on its server. The extensions the database has, and their
plug-ins' processes and calls, are listed below them.
