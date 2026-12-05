//! The scenes of administration (RULES.md D60): users, roles and a
//! table's privileges, of the demo database; and, of the demo server, the
//! monitor: a session waiting on another's lock, the statements, the
//! tables and indexes, a setting changed, the backups with where they may
//! go and the copies, replication with the cluster, and the plug-ins.

use crate::error::Result;
use crate::screenshots::connections::DIALOG;
use crate::screenshots::scene::Scene;

/// How many times the scans are made, 2 seconds apart, until a reading
/// of the hot tables has counted them: a minute.
#[cfg(unix)]
const HOT_TRIES: u32 = 30;
/// A statement that runs long enough to be seen running, its scans each
/// counting the rows they read: the demo's orders joined four times over.
#[cfg(unix)]
const SLOW: &str = "SELECT COUNT(*) FROM DEMO.ORDERS A, DEMO.ORDERS B, DEMO.ORDERS C, DEMO.ORDERS D WHERE A.ID + B.ID + C.ID + D.ID >= 0";
/// The frames of the slow statement's progress, a second or so apart.
#[cfg(unix)]
const PROGRESS_FRAMES: u32 = 4;
/// The monitor.
#[cfg(unix)]
const MONITOR: &str = "[role=\"region\"][aria-label=\"Monitor\"]";

/// Users and roles in the explorer, a user's menu; and a table's
/// privileges granted to a role.
pub fn users_scene(scene: &Scene<'_>) -> Result<()> {
    scene.connection_sections(false)?;
    scene.open_rows(&["Users and Roles", "ANN"])?;
    scene.wait_row("AUDITORS")?;
    scene.session.script("window.studioRow('AUDITORS')?.scrollIntoView({block: 'end'});")?;
    scene.session.script("window.studioMenu(window.studioRow('ANN'));")?;
    scene.session.wait_for("[role=\"menu\"] [role=\"menuitem\"]")?;
    scene.save_part("users-roles", ".catalog, [role=\"menu\"]")?;
    scene.escape()?;
    scene.connection_sections(true)?;
    scene.open_rows(&["DEMO", "Tables", "ORDERS"])?;
    scene.row_menu("ORDERS", &["Privileges…"])?;
    scene.session.wait_for(DIALOG)?;
    scene.tick("SELECT")?;
    scene.fill("To or from", "AUDITORS")?;
    scene.save_part("privileges", DIALOG)?;
    scene.escape()
}

/// Clicks the monitor's tab `tab`, and waits for `shown` in it.
#[cfg(unix)]
fn monitor_tab(scene: &Scene<'_>, tab: &str, shown: &str) -> Result<()> {
    scene.click_text(&format!("{MONITOR} [role=\"tab\"]"), tab)?;
    scene.session.wait_for(&format!("{MONITOR} {shown}"))
}

/// The monitor of the demo server: a session waiting on a lock another
/// holds, the statements, the tables and indexes, a setting being changed
/// and replication; and the plug-ins of the demo database.
#[cfg(unix)]
pub fn monitor_scene(scene: &Scene<'_>) -> Result<()> {
    let Some(server) = scene.server else { return crate::error::fail("no demo server runs: TURBOREL_TEST_SERVER names none") };
    let mut holder = server.connect("DEMO")?;
    holder.set_autocommit(false);
    holder
        .query("UPDATE DEMO.CUSTOMERS SET CITY = CITY WHERE ID = 1")
        .map_err(|e| crate::error::Error(format!("the lock's holder: {e}")))?;
    let mut waiter = server.connect("DEMO")?;
    let waiting = std::thread::Builder::new()
        .name("screenshots-waiter".to_owned())
        .spawn(move || waiter.query("UPDATE DEMO.CUSTOMERS SET CITY = CITY WHERE ID = 1").map(drop))
        .map_err(|e| crate::error::Error(format!("the waiter: {e}")))?;
    let shown = monitor_shots(scene);
    let _ = holder.query("ROLLBACK"); // The waiter goes on, and the scene's own failure is the one told.
    let _ = waiting.join();
    shown
}

/// Activity of the demo server (RULES.md D86): a recording begun, two of
/// its tables scanned between the readings of the hot tables, so each
/// says its own scans and rows read, then the hot tables by table.
#[cfg(unix)]
fn activity_shots(scene: &Scene<'_>) -> Result<()> {
    let Some(server) = scene.server else { return Ok(()) };
    monitor_tab(scene, "Activity", ".activity-controls")?;
    scene.click_text(&format!("{MONITOR} .activity-controls button"), "Record Activity")?;
    let heat = format!("{MONITOR} section[aria-label=\"Hot tables and indexes\"]");
    scene.session.wait_for(&format!("{heat} button"))?;
    shown_at_top(scene, &heat)?;
    let mut film = scene.film(Some(scene.area(MONITOR)?));
    film.frame(100)?;
    scene.click_text(&format!("{heat} button"), "By Table")?;
    film.frame(100)?;
    // The first reading of the tables is where their counts begin, and
    // each later one, 5 seconds on, counts what was done since: the scans
    // go on until a reading has counted them.
    let mut reader = server.connect("DEMO")?;
    let hot = format!("{MONITOR} ul[aria-label=\"Hot tables\"]");
    for _ in 0..HOT_TRIES {
        for sql in ["SELECT COUNT(*) FROM DEMO.ORDERS WHERE ID + 0 >= 0", "SELECT COUNT(*) FROM DEMO.CUSTOMERS WHERE ID + 0 >= 0"] {
            reader.query(sql).map_err(|e| crate::error::Error(format!("a scan of the demo: {e}")))?;
        }
        if scene.session.found(&hot)? {
            break;
        }
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
    scene.session.wait_for(&hot)?;
    shown_at_top(scene, &heat)?;
    scene.save_part("activity-hot-tables", &heat)?;
    film.frame(300)?;
    film.write("activity-hot-tables", None)?;
    progress_shots(scene, server)?;
    scene.click_text(&format!("{MONITOR} .activity-controls button"), "Stop Recording")?;
    monitor_tab(scene, "Sessions", "ul[aria-label=\"Waits\"]")
}

/// A statement seeded to run long, a join of the demo's 240 orders four
/// times over, so its steps count their rows: how far it has gone filmed
/// as the long statements show it each second, then cancelled by the
/// row's Cancel Statement (RULES.md D86).
#[cfg(unix)]
fn progress_shots(scene: &Scene<'_>, server: &crate::screenshots::server::DemoServer) -> Result<()> {
    let mut slow = server.connect("DEMO")?;
    let running = std::thread::Builder::new()
        .name("screenshots-slow".to_owned())
        .spawn(move || {
            // Cancelled by the scene, so its failure is the one expected.
            let _ = slow.query(SLOW);
        })
        .map_err(|e| crate::error::Error(format!("the slow statement: {e}")))?;
    let long = format!("{MONITOR} table[aria-label=\"Statements running long\"]");
    let shown = scene.wait_text(&long, "SeqScan").and_then(|()| shown_at_top(scene, &long)).and_then(|()| {
        let mut film = scene.film(Some(scene.area(MONITOR)?));
        for _ in 0..PROGRESS_FRAMES {
            film.frame(120)?;
            std::thread::sleep(std::time::Duration::from_millis(1200));
        }
        scene.until(
            "const r = [...document.querySelectorAll('table[aria-label=\"Statements running long\"] tr')].find((r) => r.textContent.includes('ORDERS A')); const b = r?.querySelector('button'); if (!b) return false; b.click(); return true;",
            "the slow statement has no Cancel Statement",
        )?;
        std::thread::sleep(std::time::Duration::from_secs(2));
        film.frame(250)?;
        film.write("activity-progress", None)
    });
    let _ = running.join(); // It ends as it is cancelled, whatever the scene's own failure.
    shown
}

/// The element `selector` finds scrolled to the top of its panel, so its
/// picture holds it whole.
#[cfg(unix)]
fn shown_at_top(scene: &Scene<'_>, selector: &str) -> Result<()> {
    let script = format!(
        "const e = document.querySelector({}); if (!e) return false; e.scrollIntoView({{block: 'start'}}); return true;",
        crate::screenshots::scene::quoted(selector)
    );
    scene.until(&script, &format!("no {selector} to show"))
}

/// The monitor's pictures, of the demo server and then the demo database.
#[cfg(unix)]
fn monitor_shots(scene: &Scene<'_>) -> Result<()> {
    let server = crate::screenshots::connections::SERVER_NAME;
    scene.connect_saved(server)?;
    scene.wait_text("footer.status-bar", server)?;
    if let Some(demo) = scene.server {
        crate::screenshots::rights::user_shots(scene, demo)?;
    }
    scene.command("Monitor")?;
    scene.widen_right(420)?;
    scene.click_text(&format!("{MONITOR} .monitor-head button"), "Refresh")?;
    scene.wait_text(&format!("{MONITOR} ul[aria-label=\"Waits\"]"), "waits on a lock")?;
    scene.save_part("monitor-sessions", MONITOR)?;
    activity_shots(scene)?;
    monitor_tab(scene, "Statements", "table[aria-label=\"Statements\"]")?;
    scene.save_part("monitor-statements", MONITOR)?;
    monitor_tab(scene, "Tables and Indexes", "section[aria-label=\"Indexes\"]")?;
    scene.save_part("monitor-tables", MONITOR)?;
    monitor_tab(scene, "Settings", "table[aria-label=\"Settings\"]")?;
    scene.fill("Filter the settings", "LOCKS")?;
    scene.click_text("table[aria-label=\"Settings\"] button", "Change…")?;
    scene.session.wait_for("fieldset.monitor-setting")?;
    scene.save_part("monitor-settings", MONITOR)?;
    monitor_tab(scene, "Backups", "section[aria-label=\"Copies\"]")?;
    scene.save_part("monitor-backups", MONITOR)?;
    crate::screenshots::rights::copy_shots(scene)?;
    monitor_tab(scene, "Replication", "section[aria-label=\"Cluster\"]")?;
    scene.save_part("monitor-replication", MONITOR)?;
    crate::screenshots::rights::group_shots(scene)?;
    scene.activate(crate::screenshots::connections::DEMO_NAME)?;
    monitor_tab(scene, "Plug-ins", "table[aria-label=\"Plug-ins\"]")?;
    scene.save_part("monitor-plugins", MONITOR)?;
    scene.disconnect_others(Some(crate::screenshots::connections::DEMO_NAME))?;
    scene.reset_layout()
}
