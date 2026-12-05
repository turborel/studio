# Debugging Routines

[Contents](README.md)

Studio debugs a procedure, a function or a trigger written in SQL as it
runs: it stops at breakpoints set at lines of its text, steps through its
statements, and shows its call stack, each frame's parameters, variables
and cursors. The debugger is a second connection, opened beside the one
the routine runs on, of the same server and user, or a second session of
the same embedded database, attached to that connection's session
([Debugging Routines](https://github.com/turborel/turborel/blob/main/doc/user/11-debugging.md)).

## Starting

**Debug…** of a procedure or function in the explorer, or the **Debug**
tab of its details, and **Debug…** of a trigger, debug it on that
connection. Studio opens the debugging connection, attaches it to the
connection's session and opens the **Debugger** panel, the routine's text
in it. Debugging another routine stops the one before. **Debug >
Debugger** shows the panel again.

Then whatever runs the routine on that connection pauses at the
breakpoints set: a CALL in one of its worksheets, as `CALL
RAISE_PRICES(10)`, a query of a function, or a statement that fires the
trigger. While its session is paused, the worksheet waits, and the
debugger shows where.

## Breakpoints

The panel shows the routine's text, a line each, its line numbers in a
gutter. A click of a line's gutter sets a breakpoint there, marked in the
gutter, and a click again clears it. **Shift** and a click asks for a
condition over the frame's parameters and variables, as `PCT > 5`: that
breakpoint pauses only where it is true. A breakpoint at a line pauses
each statement that begins on it.

The session judges a condition itself, each time it comes to the line,
so one that is not true makes no pause at all. A condition that cannot
be judged there, as one that names a variable not in scope, pauses the
session all the same, and the panel says so, with the error: **Paused at
breakpoint 2, pause 3: its condition could not be judged here:** and why.

![The Debugger of DEMO.RAISE_PRICES: a breakpoint at line 4 pausing a CALL as pause 1, a step over to pause 2, then a breakpoint at line 4 of the condition NO_SUCH > 0 pausing the next CALL as pause 3, its condition not judged, the error said](../images/debugger-pauses-light.gif#gh-light-mode-only)
![The Debugger of DEMO.RAISE_PRICES: a breakpoint at line 4 pausing a CALL as pause 1, a step over to pause 2, then a breakpoint at line 4 of the condition NO_SUCH > 0 pausing the next CALL as pause 3, its condition not judged, the error said](../images/debugger-pauses-dark.gif#gh-dark-mode-only)

The text is the routine's whole definition as it was written, its CREATE
and all, which the debugger reads of the server, and the lines are
numbered of it, as Turborel counts them. That text is shown only to a
user who may debug the routine. Where it is not shown, Studio numbers
the lines of the CREATE it writes of the routine instead, its head on
the first line and its body below, and at each pause checks that the
paused statement begins where that text says; where it does not, the
panel says so and marks no line.

## When it pauses

At a pause the panel says why and which pause it is, **Paused at
breakpoint 1, pause 1.** or **Paused, pause 2.** at a step's end, and
marks the paused line. Below are:

- **Call stack:** each frame, the innermost first, as `#1 PROCEDURE
  DEMO.RAISE_PRICES line 4, column 3`. A frame of a routine you hold no
  DEBUG on is named alone, and never pauses. A click chooses a frame.
- **Parameters**, **Variables** and **Cursors** of the frame chosen: each
  parameter and variable with its type and value, NULL shown as such, and
  each cursor, open or closed, with its query. A trigger's parameters are
  its transition variables.

![The Debugger of DEMO.RAISE_PRICES paused at its breakpoint at line 4, its UPDATE marked, the call stack of its one frame, and its parameter PCT, 10, and variable CHANGED, 0](../images/debugger-paused-light.png#gh-light-mode-only)
![The Debugger of DEMO.RAISE_PRICES paused at its breakpoint at line 4, its UPDATE marked, the call stack of its one frame, and its parameter PCT, 10, and variable CHANGED, 0](../images/debugger-paused-dark.png#gh-dark-mode-only)

## Stepping

| Command | What it does | Default | Function keys |
|---|---|---|---|
| **Continue** | runs to the next breakpoint, or to the end | F8 | Shift+F8 |
| **Step Into** | pauses at the next statement, within a routine it invokes too | F11 | F7 |
| **Step Over** | pauses at the next statement of the same frame, or of the one it returns to | F10 | F8 |
| **Step Out** | pauses at the next statement of the frame this one returns to | Shift+F11 | Shift+F7 |
| **Interrupt** | pauses the running session at its next statement | Shift+F8 | Cmd+Shift+F8, Ctrl+Shift+F8 |
| **Stop Debugging** | detaches; the session goes on at once, as if never debugged | Shift+F5 | Cmd+F2, Ctrl+F2 |

![The Debugger of DEMO.RAISE_PRICES after Step Over: paused at line 5, its SET, the UPDATE before it run](../images/debugger-stepped-light.png#gh-light-mode-only)
![The Debugger of DEMO.RAISE_PRICES after Step Over: paused at line 5, its SET, the UPDATE before it run](../images/debugger-stepped-dark.png#gh-dark-mode-only)

They are the panel's tools and the **Debug** menu's items, each enabled
where the session allows it: the steps and Continue while it is paused,
Interrupt while it runs. The keys are those of the scheme chosen
([Appendix A](../appendix/a-keyboard.md)).

Each pause is numbered, and a step or Continue answers the pause the
panel shows. One sent as that pause ends by itself, as it times out, is
refused, so it never lets a later pause go; the panel says so, and the
next pause is shown when it comes.

## When a pause ends by itself

A paused session holds what it holds, its locks among them. It waits for
its debugger at most the database's setting DEBUGGER.PAUSE_TIMEOUT_MS,
five minutes unless set, and then goes on by itself; the panel says
**The pause timed out**. **Cancel Statement** of the paused worksheet
ends the pause, its statement failing as cancelled, and the panel says
so. A session that ends detaches its debugger, and the panel says
**The session ended**; Stop Debugging, or closing the connection, lets
the session go on at once, and another debugger may attach to it
straight away.

## Who may debug what

You may debug the routines you own, and those you hold DEBUG on, and a
trigger of a schema you own. A breakpoint in another routine is refused,
SQLSTATE 42000, and the panel says how DEBUG is granted, by the
routine's owner:

```sql
GRANT DEBUG ON PROCEDURE DEMO.RAISE_PRICES TO ANN;
```

Your debugger attaches only to your own connection's session, as Studio
opens it of the same user; its server must grant the capability
`debugger`.

## Embedded databases

An embedded database is debugged the same way: the debugger is a second
session of the database, in Studio's own process, attached to the
session of the connection the routine runs on.
