# Administration

[Contents](README.md)

Studio watches and changes the server of the active connection: its
sessions, its counters, its work, files and memory, its backups, its
replica group and its settings, in the **Monitor**; and its users,
roles and privileges, from the Object Explorer. Each change is a
statement Studio writes of what you choose, never typed, and runs
through the connection's guards, as any statement runs
([Connections](03-connections.md)): a statement that destroys asks
first, and a production connection asks before any write. A machine's
managed policy may turn these acts off
([Appendix E](../appendix/e-policy.md)): each then says "Turned off by
your organisation" where it stands, a menu's item in its row and a
button in a tip beside it, and Studio refuses it if asked all the same.

The server shows the rows of most of these views to the database's
owner alone
([The Information Schema](https://github.com/turborel/turborel/blob/main/doc/sql/07-information-schema.md)).
The sessions, the statements and the tables' and indexes' statistics it
shows as the next section says. What your session may read and do is
its standing ([Connections](03-connections.md#what-your-standing-allows)):
a tab or an act it does not allow is marked so where it stands, with a
tip naming what grants it, and Studio does not read a view the server
would show you no rows of. [What each needs](#what-each-needs) lists
them.

## Who sees the sessions and statements

Statement texts carry the values written in them, so the server narrows
who sees them
([Monitoring](https://github.com/turborel/turborel/blob/main/doc/operator/11-monitoring.md)).
The database's owner sees every session, statement and table. So does a
user granted MONITOR, a role every database has:

```sql
GRANT MONITOR TO BOB;
```

**Grant a Role…** of the user grants it ([Users, roles and
privileges](#users-roles-and-privileges)); REVOKE MONITOR FROM BOB
RESTRICT takes it back. Any other user sees their own sessions, every
statement with other users' texts empty, and the tables they hold a
privilege on, with those tables' indexes.

Every database has four more such roles, which the owner grants
([Users and Authentication](https://github.com/turborel/turborel/blob/main/doc/operator/05-users.md)):
BACKUP takes the backups; USER_ADMIN manages every user but the owner,
the other holders and those beyond its reach; OPERATOR runs the
database for its owner, its node's settings, copies and the primary
moved; and REPLICATION_ADMIN changes the replica group's members. Studio
reads which you hold as it connects, and offers what each allows.

## The monitor

**Connection > Monitor** shows the **Monitor** panel, of the active
connection. **Refresh** reads its views again, and **Read again every**
reads them each 1, 2, 5, 10 or 30 seconds, 5 at first, or never; while
Studio's window is minimised or hidden, at most each 10 seconds, so the
server is not asked for what no one sees.

![The monitor of the demo server's sessions: a session waiting on a lock of a row of DEMO.CUSTOMERS another holds, with End Connection, above the sessions](../images/monitor-sessions-light.png#gh-light-mode-only)
![The monitor of the demo server's sessions: a session waiting on a lock of a row of DEMO.CUSTOMERS another holds, with End Connection, above the sessions](../images/monitor-sessions-dark.png#gh-dark-mode-only)

![The monitor's Statements: each statement run, by its text, the costliest by total time first](../images/monitor-statements-light.png#gh-light-mode-only)
![The monitor's Statements: each statement run, by its text, the costliest by total time first](../images/monitor-statements-dark.png#gh-dark-mode-only)

![The monitor's Tables and Indexes: each table's engine, rows and bytes, and each index's searches and size](../images/monitor-tables-light.png#gh-light-mode-only)
![The monitor's Tables and Indexes: each table's engine, rows and bytes, and each index's searches and size](../images/monitor-tables-dark.png#gh-dark-mode-only)

![The monitor's Replication of the demo server, which is in no replica group, with Make it a group of replicas, and its node in no cluster](../images/monitor-replication-light.png#gh-light-mode-only)
![The monitor's Replication of the demo server, which is in no replica group, with Make it a group of replicas, and its node in no cluster](../images/monitor-replication-dark.png#gh-dark-mode-only)

![The monitor's Plug-ins of the demo shop: each plug-in Studio gave it and whether it is loaded](../images/monitor-plugins-light.png#gh-light-mode-only)
![The monitor's Plug-ins of the demo shop: each plug-in Studio gave it and whether it is loaded](../images/monitor-plugins-dark.png#gh-dark-mode-only)

| Tab | What it shows | Of the view |
|---|---|---|
| **Activity** | the server's activity second by second, recorded as asked and kept an hour: statements per second, sessions running and waiting by kind, transactions and rows per second; the statements that got slower, the indexes and tables searched most, and the sessions and statements behind any second, who blocks whom and the statements running long ([Activity](#activity)) | STATEMENT_STATISTICS, CONNECTIONS, SERVER, INDEX_STATISTICS |
| **Sessions** | each connection the server serves: its ID, user, where it came from, whether it is secure, its state (LOGIN, IDLE or RUNNING), its application, the statement it runs and when it began, when its transaction began, and what it waits on, the lock and the session holding it; above them, each session that waits, in a line; and the attributes each client gave | CONNECTIONS, CONNECTION_ATTRIBUTES |
| **Statements** | each statement run since the database opened, by its text, its literals written `?`, and its user, the costliest by total time first: its calls, its total, mean and longest time in microseconds, the rows it gave or changed, read and spilled, and when it last ran | STATEMENT_STATISTICS |
| **Tables and Indexes** | each base table's engine, rows, bytes, whether they are estimated, and when it last changed and was compacted; each index's method, searches and the entries they read since the database opened, its entries, height and bytes | TABLE_STATISTICS, INDEX_STATISTICS |
| **Server** | the workers running a statement, the statements waiting for one, the connections, those refused and closed untold, and the transactions committed and rolled back; drawn over the time the panel is open | SERVER |
| **Jobs** | each job of the database's background work: its state, whether a thread of its own runs it, its runs, restarts and last error | JOBS |
| **Files** | each file of the database: its kind, class of durability, whether it is open, its reads, writes and syncs; and whether each kind of file is in the formats the settings name | FILES, FILE_FORMATS |
| **Memory** | each part of the memory budget reserved | MEMORY_RESERVATIONS |
| **Backups** | the backups, the restore points and the log's segments archived; where backups may go; the database's copies | BACKUPS, RESTORE_POINTS, ARCHIVED_SEGMENTS, SETTINGS, DATABASE_COPIES |
| **Replication** | each member of the database's replica group as a node: its address, role, epoch and view, whether this node's link to it is up, and when it was last heard; what changed since the last read; of a database in no replica group, that it is in none | REPLICAS |
| **Settings** | each setting, its value as the session sees it, where the value comes from, its default and kind, whether a session may set it, and when a change takes effect | SETTINGS |
| **Plug-ins** | of an embedded database, each plug-in Studio gave it, whether it is loaded, and why not ([Connections](03-connections.md#settings-and-plug-ins)); then each extension created, its version, directory and signer, and its plug-in's processes and calls since the database opened | EXTENSIONS |

An embedded database has no server, so no **Sessions** nor **Server**
views: the monitor says so in those tabs, and shows the rest.

The **Server** tab draws the workers busy, the statements waiting and
the connections, read by read, the last 120 readings, once read twice.

A session that waits on another's lock is told above the sessions,
"Session 7 waits on a lock of ANN.T, held by session 8", with **End
Connection 8**, which ends the session that holds it, asked about first
as every End Connection is. STATEMENTS.KEPT bounds the statements kept,
1000 unless set otherwise; setting it to 0 in **Settings** forgets them
all.

### Activity

**Record Activity**, in the **Activity** tab, records the server's
activity: Studio opens a connection of its own beside the active one, of
the same server and user, and reads a second each second while its
window is shown, and each 10 seconds while it is hidden or minimised. A
statement you run never waits on it, nor it on yours. It keeps the last
hour in memory, at most 64 MiB, the oldest seconds let go first, until
**Stop Recording** or until the connection closes. It goes on while
another tab or panel is shown.

Each second is five small queries of the views below, each reading only
what the tab shows, and each 5 seconds a sixth, of the indexes searched
([Hot tables and indexes](#hot-tables-and-indexes)). The recording's own session is left out of what it
counts and shows, as is any other Studio's, by the name it tells the
server, `Turborel Studio activity`; and so are the statements it runs,
each of which names the view it reads `STUDIO_ACTIVITY_PROBE`.

| Chart | What it shows, each second | Of the view |
|---|---|---|
| Statements per second | the calls of every statement kept | STATEMENT_STATISTICS |
| Sessions | the sessions running a statement, and those waiting on a lock, on I/O and for a worker | CONNECTIONS |
| Transactions per second | the transactions committed and rolled back | SERVER |
| Rows per second | the rows read and written | SERVER, of a server that counts them |

Each chart has one scale, and says its values at the second shown in
words; a chart of two series or more has a legend. A chart the server
cannot give is said in its place: an embedded database has no sessions;
and only the database's owner, or a holder of MONITOR, sees SERVER.

The second shown is the latest, followed live. A click on any chart, or
the **Second shown** slider, which the arrow keys move, shows another,
and pauses there while the recording goes on; **Follow Live** follows
the latest again. **Show as Table** gives the minute about the second
shown as a table, each value as text. Below the charts, the second's:

- who blocks whom ([Who blocks whom](#who-blocks-whom));
- statements running 2 seconds or longer ([Statements running
  long](#statements-running-long));
- sessions, each running a statement or in a transaction: its ID, user
  and state, what it waits on, the lock and the session that holds it,
  when its statement and its transaction began, and its statement's
  first 2000 characters; at most 100;
- statements run in that second, the costliest first: their user, their
  calls, time and rows read in that second, and their text, its literals
  written `?`; at most 100.

**Save Recording…** writes the recording to a file you choose
([Appendix D](../appendix/d-files.md#an-activity-recording)). Statement
texts carry the values written in them, so a recording is written only
where you choose, its owner's alone, and only where your organisation's
policy allows it ([Appendix E](../appendix/e-policy.md)). **Open Recording…** shows a
recording of a file in place of the connection's, to go back over an
incident; **Close** and its name return to the connection's.

#### Slower statements

Above the second's sessions and statements, **Slower statements** names
each statement that got slower: its calls over the 5 minutes up to the
second shown took 3 times as long each as its calls before them in the
recording, and a millisecond longer at least, of 20 calls or more on
each side, so a few calls do not count. Studio finds them in the
statements it recorded each second, and asks the server nothing more.
Each is said in words:

```
SELECT V FROM T WHERE K = ? got 11 times slower: 12.3 ms a call over the last 5 minutes, 1.1 ms before
```

A statement of another user whose text you may not see is named by its
user. **When It Slowed** shows the first second whose calls took 3 times
as long, and **Its Slowest Second** the second whose calls took the
longest each, pausing the timeline there. Of a server that buckets each
call's time, STATEMENT_LATENCY, an alert also gives the percentiles of
its calls on each side, each the bound of the bucket it falls in, the
buckets doubling:

```
Its calls over the last 5 minutes: half under 8.2 ms, 95 in 100 under 16.4 ms, 99 in 100 under 32.8 ms; before: half under 1.0 ms, 95 in 100 under 1.0 ms, 99 in 100 under 2.0 ms.
```

The mean decides what is slower. Studio never runs EXPLAIN of a
statement by itself. While the recording is followed live, the alerts
are found again each 5 seconds.

#### Hot tables and indexes

**Hot tables and indexes** shows which indexes the server searched,
read of INDEX_STATISTICS each 5 seconds while recording, or with each
second read while the window is hidden or minimised, the first reading
where their counts begin, so the heat shows from the next. The reading
shown is the one at or before the second shown. Each cell says
its searches and the entries they read per second, the hottest first;
the strip above its numbers, lighter to darker, is the same heat again,
with a legend beside the cells. The Tab key reaches the cells, and the
arrow keys, Home and End move among them. **Show Heat as Table** gives
them as a table.

**By Table** shows each table's searches and entries read through its
indexes, and how many of its indexes were searched. Of a server that
counts each table's own work, in TABLE_ACTIVITY, read with the indexes,
each table also says its own scans, rows read and rows written per
second, as "1 scans/s, 1K rows read/s, 10 rows written/s", and the
tables are ordered, and their heat stepped, by all the rows they read
and wrote; a table no index was searched of is among them.

![Activity's hot tables of the demo server by table: DEMO.ORDERS and DEMO.CUSTOMERS, each its own scans, rows read and rows written per second, beside its reads through its indexes](../images/activity-hot-tables-light.png#gh-light-mode-only)
![Activity's hot tables of the demo server by table: DEMO.ORDERS and DEMO.CUSTOMERS, each its own scans, rows read and rows written per second, beside its reads through its indexes](../images/activity-hot-tables-dark.png#gh-dark-mode-only)

![Activity's hot tables of the demo server switched to By Table, DEMO.ORDERS counted as it is scanned, its scans, rows read and rows written per second beside its reads through its indexes](../images/activity-hot-tables-light.gif#gh-light-mode-only)
![Activity's hot tables of the demo server switched to By Table, DEMO.ORDERS counted as it is scanned, its scans, rows read and rows written per second beside its reads through its indexes](../images/activity-hot-tables-dark.gif#gh-dark-mode-only)

At most 50 indexes and 50 tables are shown, the hottest, and how many
more were searched is said, as "and 7 more". Of the indexes searched
since the database opened, the 1000 searched most are followed. A user
who is not the database's owner, nor a holder of MONITOR, sees the
indexes of the tables they hold a privilege on.

#### Who blocks whom

Each session holding a lock another waits on is at a root of a tree,
the sessions waiting on it beneath, and those waiting on them beneath
those. It is drawn of the second shown, so it follows the recording
live and stays on a second chosen; it asks the server nothing more.
Each row says the session's ID and user, what it does and for how long,
and how many wait on it, then its statement:

```
Session 8, BOB: idle in a transaction open 1 min 5 s; 1 waiting on it
    its statement is not known: the server tells a session's statement only while it runs, and this one is idle in its transaction
  Session 7, ANN: waits on a lock of ANN.T for 12 s, in a transaction open 20 s; 1 waiting on it
    UPDATE T SET V = 3 WHERE K = 1
```

A session idle in a transaction is the commonest holder: the server
tells when its transaction began, not when it went idle, and gives a
session's statement only while it runs, so Studio says its statement is
not known. Times are the database's, from when the statement or the
transaction began to the server's clock of that second. Sessions that
wait on each other are said to be in a cycle, and the row where the
cycle comes back says so. A holder not among the sessions read of the
second is named all the same.

The tree is walked by the keyboard: the up and down arrows move, the
right arrow opens a row or goes to the first beneath it, the left arrow
closes it or goes to the row above it, and Home and End go to the first
and last. Below it, **Cancel Statement of Session 8** and **End
Connection 8** act on the row chosen, as in **Sessions**; a recording
opened of a file has neither.

#### Statements running long

Each session running a statement for 2 seconds or longer, the longest
first: its ID, user, how long it has run by the database's clock, what
it waits on and its statement, with **Cancel Statement of Session 5**.
**Progress** says how far it has gone, of STATEMENT_PROGRESS read each
second: each step of its plan that counts its rows, a scan, an index
join, a sort, an index's build or a load, by its number in the plan, as
EXPLAIN orders them, with the rows done against the planner's estimate:

```
#0 SeqScan: 40,960 rows of about 100,000 (41%)
#0 SeqScan, member 2's part: rows not told
```

A query spread over a replica group's members has a line for each
member's part beside the node's own. The counts move in steps of about
2,048 rows, and an estimate may be passed. Studio never explains another
session's statement to guess at it.

![Activity's statements running long: a join of DEMO.ORDERS with itself running, its steps' rows counted against the plan's estimates as it goes, then cancelled](../images/activity-progress-light.gif#gh-light-mode-only)
![Activity's statements running long: a join of DEMO.ORDERS with itself running, its steps' rows counted against the plan's estimates as it goes, then cancelled](../images/activity-progress-dark.gif#gh-dark-mode-only)

### Replication

**Replication** shows each member of the database's replica group as a
node, as the node Studio is connected to knows them
([Replication](https://github.com/turborel/turborel/blob/main/doc/operator/09-replication.md)).
A sentence first says how many members there are, which is the
primary, and which links are down. Each node then gives the member's
number and address, whether it is this node, its role, PRIMARY, BACKUP
or UNKNOWN, its epoch and view, whether this node's link to it is up,
and how long since this node last heard from it, and how far the member
lags the primary, in positions of the log and in milliseconds, as the
primary alone tells it. The primary's
node has a heavier edge, and the node of a link down a dashed one, but
each is said in words on the node.

The tab reads REPLICAS each time the monitor reads again, one small
query on your connection, as the other tabs read their views, and only
while it is shown. **Changes** says what changed since the read before:
"member 3 became PRIMARY", "member 2's link went down", a member that
joined or left, an epoch or view that began. The last 50 changes stay
listed below it, each with the time it was read. **Table** shows the
members as a table, each column as the server gives it; **Nodes** shows
the nodes again.

The database's owner sees REPLICAS's rows, and so do holders of
MONITOR, OPERATOR and REPLICATION_ADMIN, a monitor's and an operator's
with each member's address empty. **Owner recovery** shows where the
latest recovery of the owner's password staged on this member stands,
STAGED, ASKED, RECOVERED or SUPERSEDED, and when
([Where a recovery stands](https://github.com/turborel/turborel/blob/main/doc/operator/09-replication.md#where-a-recovery-stands)).

**Cluster** says what this node is in a cluster, of its node settings:
a log node, keeping every range's log with the other log nodes; a page
node, keeping its ranges' pages in a store; or a compute node, writing
its ranges and serving their clients. It lists the log nodes and page
nodes the node knows, the ranges it keeps or writes, and the address
its clients reach it at, or says the node is in no cluster
([The Cluster](https://github.com/turborel/turborel/blob/main/doc/operator/14-cluster.md)).
On a compute node each range is a database of its own, `RANGE_` and
its number, and **Cluster** says which range a session that names none
enters, or, of several ranges and no default, that such a session is
refused (SQLSTATE 08T05): name the range in the connection's **Cluster
range**, or its database in **Database**. Below, **Ranges** shows each
range the node holds, its state, writer, claim, log primary, page node,
positions and failed tries, and **Nodes** each node it knows, its kind,
address, link and ranges, as the node knows them. A holder of MONITOR
or OPERATOR sees no addresses there. A compute node shows every range
in its own database, which a connection enters by the database name
`NODE`, and a range's database shows its own range.

Of a database served alone, **Make it a group of replicas** names its
own member and one more, as `1=db1.example.com:7423,2=db2.example.com:7423`,
and **Make Group** runs ALTER DATABASE REPLICATION MEMBERS: the database
becomes a group of one in place, keeping its data and address, and the
second member is added. Studio asks first, as every session of the
database ends while it opens again as a group; your connections are lost
and reconnect once it serves, a login meanwhile refused with SQLSTATE
08T02 and tried again within the connect timeout
([Making a running database a group](https://github.com/turborel/turborel/blob/main/doc/operator/09-replication.md#making-a-running-database-a-group)).

![The monitor's Replication of the demo server: its node in no cluster, two members named under Make it a group of replicas, and Make Group asking first as every session will end](../images/replication-group-light.gif#gh-light-mode-only)
![The monitor's Replication of the demo server: its node in no cluster, two members named under Make it a group of replicas, and Make Group asking first as every session will end](../images/replication-group-dark.gif#gh-dark-mode-only)

### Where backups may go, and copies

![The monitor's Backups of the demo server: where backups may go, as the node sets no BACKUP.TARGETS, and its copies, of which there are none, with Make a copy](../images/monitor-backups-light.png#gh-light-mode-only)
![The monitor's Backups of the demo server: where backups may go, as the node sets no BACKUP.TARGETS, and its copies, of which there are none, with Make a copy](../images/monitor-backups-dark.png#gh-dark-mode-only)


Below the backups, **Where backups may go** says the node's
BACKUP.TARGETS, the targets every backup is bound to, which only the
node's operator sets, or that the node sets none
([Where backups may go](https://github.com/turborel/turborel/blob/main/doc/operator/10-backups.md#where-backups-may-go)).
A backup to another target is refused with SQLSTATE 42T02.

**Copies** lists the copies of a database kept in a store, and the one
it is a copy of, of DATABASE_COPIES: each copy's directory, the
checkpoint and branch point of the log it was made as of, its timeline,
when it was made, and whether it was opened yet. **Make a copy** names a
location, beside the database's if relative, and the point it is made as
of: the log's end, a restore point, a position of the log or a time;
**Make Copy** runs CREATE DATABASE COPY. **Drop Copy** of a row runs DROP
DATABASE COPY, which drops every page of its own, and asks first. Each
is the database's owner's, or OPERATOR's. A database kept in no store
has no copies, and the server refuses one
([Stores and Copies](https://github.com/turborel/turborel/blob/main/doc/operator/12-stores.md)).

![The monitor's Backups of the demo server: a copy made at copies/before_sale, listed under Copies, then dropped, its question answered](../images/database-copies-light.gif#gh-light-mode-only)
![The monitor's Backups of the demo server: a copy made at copies/before_sale, listed under Copies, then dropped, its question answered](../images/database-copies-dark.gif#gh-dark-mode-only)

### Ending and cancelling a session

In **Sessions**, **Cancel Statement** cancels the statement a running
session runs, and **End Connection** ends the session; ending one is
marked as an act that destroys, and asked about first, wherever it is
asked. Studio writes:

```sql
CANCEL CONNECTION 7;
END CONNECTION 7;
```

([CANCEL CONNECTION](https://github.com/turborel/turborel/blob/main/doc/sql/statements/cancel-connection.md),
[END CONNECTION](https://github.com/turborel/turborel/blob/main/doc/sql/statements/end-connection.md))

### Settings

In **Settings**, **Filter the settings** finds settings by name, and
**Change…** opens a setting: its description, its kind, and when a
change takes effect. Give the **Value**, written as the view writes
values, and choose:

| Button | Studio writes | |
|---|---|---|
| **Set for Session** | `SET STATEMENT.TIMEOUT_MS = 5000` | the session's own value, where a session may set it |
| **Session Default** | `SET STATEMENT.TIMEOUT_MS = DEFAULT` | the database's value again |
| **Set for Database** | `SET DATABASE LOCKS.WAIT = 'ON'` | the database's value, the owner's to set |
| **Database Default** | `SET DATABASE LOCKS.WAIT = DEFAULT` | the built-in default again |

![The monitor's Settings filtered by LOCKS, a setting's Change open with its value and where it is set](../images/monitor-settings-light.png#gh-light-mode-only)
![The monitor's Settings filtered by LOCKS, a setting's Change open with its value and where it is set](../images/monitor-settings-dark.png#gh-dark-mode-only)

A setting of an integer's kind is written as a whole number, any other
as a quoted literal. A setting taken at the next start shows its value
waiting until then
([SET](https://github.com/turborel/turborel/blob/main/doc/sql/statements/set-setting.md),
[SET DATABASE](https://github.com/turborel/turborel/blob/main/doc/sql/statements/set-database.md)).

## Users, roles and privileges

The Object Explorer's **Users and Roles** ([The Object
Explorer](04-explorer.md)) holds the users and the roles granted. Their
menus act on them:

| Of | Item | Studio writes |
|---|---|---|
| **Users and Roles** | **New User…** | `CREATE USER BOB PASSWORD '…'` |
| | **New Role…** | `CREATE ROLE AUDITORS` |
| | **Grant on All or Future Objects…** | `GRANT SELECT ON FUTURE TABLES IN SCHEMA ANN TO BOB`, or `REVOKE … FROM BOB RESTRICT` |
| A user | **Change Password…** | `ALTER USER BOB PASSWORD '…'` |
| | **Let Create Roles**, or **Forbid Creating Roles** | `ALTER USER BOB CREATE ROLE`, or `NO CREATE ROLE` |
| | **Grant a Role…** | the dialog of a role, of the user |
| | **Protect from USER_ADMIN**, or **Protect No More** | `ALTER USER BOB PROTECTED`, or `NOT PROTECTED` |
| | **Log Statements**, or **Stop Logging Statements** | `ALTER USER BOB SET STATEMENT LOG ON`, or `OFF` |
| | **Show Statement Log…** | reads STATEMENT_LOG of the user |
| | **Refuse Certificates Issued Before Now**, or **Refuse No Certificates** | `ALTER USER BOB REFUSE CERTIFICATES ISSUED BEFORE CURRENT_TIMESTAMP`, or `REFUSE NO CERTIFICATES` |
| | **Drop User** | `DROP USER BOB` |
| A role | **Grant or Revoke…** | `GRANT AUDITORS TO BOB`, or `REVOKE AUDITORS FROM BOB RESTRICT` |
| | **Drop Role** | `DROP ROLE AUDITORS RESTRICT` |
| A table or view | **Privileges…** | `GRANT SELECT, INSERT ON TABLE ANN.STAFF TO BOB`, or `REVOKE … FROM BOB RESTRICT` |

![Users and Roles in the explorer, the user ANN's menu open: Change Password, Let Create Roles, Grant a Role, its protection, its log of statements, its certificates refused, and Drop User](../images/users-roles-light.png#gh-light-mode-only)
![Users and Roles in the explorer, the user ANN's menu open: Change Password, Let Create Roles, Grant a Role, its protection, its log of statements, its certificates refused, and Drop User](../images/users-roles-dark.png#gh-dark-mode-only)

![The privileges on DEMO.ORDERS: SELECT ticked, to the role AUDITORS, with Grant and Revoke](../images/privileges-light.png#gh-light-mode-only)
![The privileges on DEMO.ORDERS: SELECT ticked, to the role AUDITORS, with Grant and Revoke](../images/privileges-dark.png#gh-dark-mode-only)

A new user's password is given twice, and must be the same. It is sent
once to the server, and kept in no file, history or log. A name is
written as SQL writes it: an identifier is folded to upper case, as
`bob` is BOB, and a delimited one, `"bob"`, kept as written. The role's
dialog grants **With admin option**, and revokes **With CASCADE**; the
privileges' dialog grants SELECT, INSERT, UPDATE, DELETE, REFERENCES and
TRIGGER, **With grant option**, to a user, a role or PUBLIC. **Drop
User** and **Drop Role** are marked in the menus as acts that destroy;
DROP USER asks first, as the guards ask of a statement that destroys,
and on a production connection each act asks first. After each, the explorer reads the users and roles again
([GRANT](https://github.com/turborel/turborel/blob/main/doc/sql/statements/grant.md),
[REVOKE](https://github.com/turborel/turborel/blob/main/doc/sql/statements/revoke.md),
[CREATE USER](https://github.com/turborel/turborel/blob/main/doc/sql/statements/create-user.md)).

### A user's standing

A user's details say how it signs in, by password, certificate or
either; which of its certificates are refused, by when they were
issued; whether the owner protects it from every holder of USER_ADMIN;
whether its node pins it; and whether its statements are logged.

A **protected** user is out of every USER_ADMIN holder's reach: a holder
neither sees it nor changes it. Only the owner protects a user, or takes
the protection away. A **pinned** user is named by its node's setting
USERS.PINNED, which only the node's operator sets: no statement changes
how it signs in, its certificate cutoff or its protection, nor drops
it, the owner's among them, so Studio marks those acts "Pinned by the
node's USERS.PINNED".

![The user ANN's menu: Protect from USER_ADMIN chosen, ANN's details then saying it is protected, then Protect No More](../images/user-protect-light.gif#gh-light-mode-only)
![The user ANN's menu: Protect from USER_ADMIN chosen, ANN's details then saying it is protected, then Protect No More](../images/user-protect-dark.gif#gh-dark-mode-only)

**Log Statements** keeps each statement the user runs, with when it
began and ended, its SQLSTATE and its rows; **Show Statement Log…** shows
them, the latest first, each text as it was sent. The owner sees every
user's log, a holder of USER_ADMIN those of the users it manages.

![The user ANN's menu: Log Statements chosen, ANN's statements run, and Show Statement Log… listing them, the latest first](../images/user-statement-log-light.gif#gh-light-mode-only)
![The user ANN's menu: Log Statements chosen, ANN's statements run, and Show Statement Log… listing them, the latest first](../images/user-statement-log-dark.gif#gh-dark-mode-only)

Each of these acts, as every act of users, roles and privileges, runs
on a short session of its own, of your user, each its own transaction,
so a transaction open on yours never stands in its way and is left as
it was. A refusal of the server's is shown, with its SQLSTATE.

**Refuse Certificates Issued Before Now** stops the user's certificates
issued so far from signing it in, as after a key is lost; certificates
issued after go on. **Refuse No Certificates** takes that away.

![The user ANN's menu: Refuse Certificates Issued Before Now chosen, ANN's details then saying those issued before the time are refused, then Refuse No Certificates](../images/user-certificate-cutoff-light.gif#gh-light-mode-only)
![The user ANN's menu: Refuse Certificates Issued Before Now chosen, ANN's details then saying those issued before the time are refused, then Refuse No Certificates](../images/user-certificate-cutoff-dark.gif#gh-dark-mode-only)

### Privileges on all or future objects

**Grant on All or Future Objects…**, of **Users and Roles**, grants or
revokes privileges on the tables, views or sequences of a schema, of
every schema, or of the schemas a user owns: those there now, or those
created from now on, each then holding the privilege as it is made. A
sequence's privilege is USAGE, a view's SELECT. The dialog lists the
privileges on future objects granted to you or by you
([GRANT](https://github.com/turborel/turborel/blob/main/doc/sql/statements/grant.md#privileges-on-a-schemas-future-objects)).

## What each needs

The tips name what grants each tab and act, as the server decides it
([Monitoring](https://github.com/turborel/turborel/blob/main/doc/operator/11-monitoring.md)):

| Tab or act | Needs | Tip |
|---|---|---|
| **Activity** | nothing: every session's rows and other users' statement texts need the role MONITOR, else you see your own; the server's counts, the transactions and rows per second, the database's owner or MONITOR, and Studio reads no SERVER for anyone else | "You see your own sessions alone, and other users' statements without their text: every one, needs the role MONITOR." |
| **Sessions** | nothing: every session's rows need the role MONITOR, else you see your own | "You see your own sessions: every session's, needs the role MONITOR." |
| **Cancel Statement**, **End Connection** | the database's owner, or USER_ADMIN, of the users it manages | "Cancel Statement and End Connection: needs the role USER_ADMIN." |
| The clients' attributes | the database's owner | |
| **Statements** | nothing: other users' texts need the role MONITOR, else they are empty | "Other users' statement texts are empty: every one, needs the role MONITOR." |
| **Tables and Indexes** | nothing: every table needs the role MONITOR, else you see those you hold a privilege on | "You see the tables you hold a privilege on, and their indexes: every one, needs the role MONITOR." |
| **Server**, **Jobs**, **Files**, **Memory** | the database's owner, or MONITOR | "Needs the role MONITOR" |
| **Replication** | the database's owner, or MONITOR, OPERATOR or REPLICATION_ADMIN | "Needs the role MONITOR, OPERATOR or REPLICATION_ADMIN" |
| **Make Group** | the database's owner, or REPLICATION_ADMIN | "Needs the role REPLICATION_ADMIN" |
| **Make Copy**, **Drop Copy** | the database's owner, or OPERATOR | "Needs the role OPERATOR" |
| **Backups** | the database's owner, or BACKUP | "Needs the role BACKUP" |
| **Settings**, **Set for Session**, **Session Default** | nothing | |
| **Set for Database**, **Database Default** | the database's owner, or OPERATOR, of its node's settings | "Set for Database and Database Default: needs the role OPERATOR" |
| **Plug-ins** | nothing | |
| **New User…**, **Change Password…**, **Let Create Roles**, **Forbid Creating Roles**, **Log Statements**, **Show Statement Log…**, the certificates' refusal, **Drop User** | the database's owner, or USER_ADMIN, of the users it manages | "Needs the role USER_ADMIN" |
| **Protect from USER_ADMIN**, **Protect No More** | the database's owner | "The database's owner alone" |
| **New Role…** | CREATE ROLE, which the owner has and gives by **Let Create Roles** | "Needs CREATE ROLE" |
| **Grant a Role…** | a role you hold WITH ADMIN OPTION | "Needs a role WITH ADMIN OPTION" |
| A role's **Grant or Revoke…** and **Drop Role**, and the role dialog's **Grant** and **Revoke** | that role, held WITH ADMIN OPTION, as the creator of a role holds it | "Needs the role WITH ADMIN OPTION" |
| The privileges dialog's **Grant** | each privilege ticked, held WITH GRANT OPTION, as the table's privileges say | "Needs SELECT WITH GRANT OPTION" |
| The privileges dialog's **Revoke** | each privilege ticked granted by you to that grantee | "You revoke only what you granted" |

A tab that is marked is still chosen by the keys and the mouse, its tip
read out with it, and shows its tip in place of rows. A menu item that
is marked is still reached by the arrow keys, its tip shown beside it,
and choosing it does nothing. A button that is marked keeps the focus,
its tip shown beside it. Where Studio could not read your standing, as
of a server without these views, nothing is marked, and the server
refuses what you may not do, as any failure is shown.
