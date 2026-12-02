# Workspace Views

[Contents](README.md)

A workspace view is the set of the dock's panels, and of the parts
within them, that the window shows for a task. Studio has four:
Developer, Analyst, Administrator and Custom. A view only shows and
hides: it grants nothing and takes nothing away. What a session may read
or do is the server's to decide, whichever view is shown, so an owner may
work in the Developer view and see no monitoring, and a user in the
Administrator view still meets the server's refusals.

## The four views

Every view shows the **Start** panel and the worksheets, each with its
results grid, its messages and its timings. Beyond them:

| View | Shows |
|---|---|
| Developer | the Explorer, Details, a worksheet's plan pane, the Debugger, the models, the Assistant and the Live Session |
| Analyst | the Explorer, a result's **Chart View**, the reports (the explorer's **Reports** and a result's **Save as Report…**), and the Assistant |
| Administrator | every panel and part: those above, and the Monitor |
| Custom | the panels and parts you pick ([Custom's panels](#customs-panels)) |

With no view chosen, Studio shows the Administrator view, every panel. A part a view does not hold is hidden where it
stands: in the Analyst view a worksheet has no **Plan** tab, in the
Developer view a result's toolbar has no **Chart View**, and the
explorer has no **Reports**.

## Switching

The status bar ends with the four views, each a button, the one shown
pressed. A click of another switches to it at once. **View > Workspace
View: Developer**, **Analyst**, **Administrator** and **Custom** switch
as well, as do the same commands in the command palette, and a key may
be bound to each in **File > Settings…**
([Keyboard Shortcuts](../appendix/a-keyboard.md)).

A switch is kept where the view comes from: with a saved connection
active, as that connection's own view; else, with a connection not saved
or none open, as the default.

## The default and a connection's view

The default view is chosen in **File > Settings…**, as **Default
workspace view**, and kept in `settings.json` as the setting
`workspaceView` ([Settings](../appendix/b-settings.md)).

A saved connection may have a view of its own, chosen in its dialog,
**Edit Connection…**, as **Workspace view**: one of the four, or **The
default**, which follows the setting. It is kept with the connection in
`connections.json` ([Files](../appendix/d-files.md#connectionsjson)).

The view shown is the active connection's own, where it has one; else
the default. Making another connection active in the explorer shows its
view, so a production connection may open in
the Administrator view and a development one in the Developer view.

## Custom's panels

Where Custom is chosen, in **File > Settings…** or a connection's
dialog, a check box of each panel and part it may hold follows the
choice: Explorer, Details, Plan viewer, Results' charts, Reports,
Debugger, Models, Assistant, Live Session and Monitor. At first each is
checked, and a connection's Custom begins with the default's panels. Custom's panels are kept with the view, the default's in
`settings.json` and a connection's in `connections.json`, whichever view
is chosen, so Custom comes back as it was left.

## Commands of a hidden panel

A command of a panel or part the view hides is still in its menu, the
command palette and its key. The palette names the views that show it,
as **Connection: Monitor (in the Administrator and Custom views)** in
the Developer view. Run, it does not open the panel: the window says, until
dismissed, which views show it and that the status bar or the View menu
switches. These are
**Connection > Monitor** and the Monitor; **View > Assistant** and the
Assistant; **Live > Live Session**, **Present** and **Join…** and the
Live Session; **Debug > Debugger** and the Debugger; **File > New
Model**, **Open Model…** and **Import DDL into Model…** and the models;
and **Worksheet > Explain** and **Explain Analyze** and the plan pane.
Debugging begun where the Debugger is hidden says the same.

## The layout kept

Switching views moves no panel. A panel a view hides keeps its place in
the dock: its tab is not shown, and a group of no panel the view shows
is hidden whole, the others taking its room. Switching to a view that
shows it again puts it back where it was, at its size. The layout Studio
keeps, `layout.json`, holds every panel, hidden or not. **View > Reset
Layout** lays the dock out as it was first, then hides the panels the
view does not hold ([The dock](02-window.md#the-dock)).
