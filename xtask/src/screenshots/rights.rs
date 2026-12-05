//! The scenes of a user's standing, a database's copies and its group
//! (RULES.md D60, D87, D88), of the demo server, kept in a store: ANN
//! protected from every holder of USER_ADMIN; ANN's statements logged and
//! read back; ANN's certificates issued before now refused; a copy made and
//! dropped; and the Replication tab, its cluster said and a group asked to
//! be made in place, the question let go. Each an animation, and each
//! undone after, so the scenes after see the demo as it was.

use crate::error::{Error, Result};
use crate::screenshots::scene::Scene;
use crate::screenshots::server::DemoServer;

/// The monitor.
const MONITOR: &str = "[role=\"region\"][aria-label=\"Monitor\"]";
/// ANN's details, as the Details panel shows them.
const ABOUT: &str = "[aria-label=\"About ANN\"]";
/// The guards' question.
const QUESTION: &str = "[role=\"dialog\"] .dialog-buttons button";

/// Runs `item` of ANN's menu, and waits until its details say `said`.
fn of_ann(scene: &Scene<'_>, item: &str, said: &str) -> Result<()> {
    scene.row_menu("ANN", &[item])?;
    scene.wait_text(ABOUT, said)
}

/// ANN protected, logged and its certificates cut off, each filmed, then
/// each undone; on the demo server's connection, the active one.
pub fn user_shots(scene: &Scene<'_>, server: &DemoServer) -> Result<()> {
    // A copy and a group are made outside a transaction, on the user's
    // session, so it commits each statement, the explorer's reads among
    // them ([DOC operator/09-replication.md Serving]); the acts of users
    // run apart in any case (RULES.md D89).
    scene.new_worksheet()?;
    scene.autocommit(true)?;
    scene.open_rows(&["Users and Roles", "ANN"])?;
    scene.select_row("ANN")?;
    scene.session.wait_for(ABOUT)?;
    let mut film = scene.film(None);
    film.frame(100)?;
    of_ann(scene, "Protect from USER_ADMIN", "USER_ADMINyes")?;
    film.frame(250)?;
    film.write("user-protect", None)?;
    of_ann(scene, "Protect No More", "USER_ADMINno")?;
    let mut film = scene.film(None);
    film.frame(100)?;
    of_ann(scene, "Log Statements", "Statement logon")?;
    film.frame(100)?;
    let mut ann = server.connect("ANN")?;
    for sql in ["VALUES (42)", "VALUES (CURRENT_USER)"] {
        ann.query(sql).map_err(|e| Error(format!("ANN's statement: {e}")))?;
    }
    drop(ann);
    scene.row_menu("ANN", &["Show Statement Log…"])?;
    scene.wait_text("table[aria-label=\"Statements of ANN\"]", "VALUES (42)")?;
    film.frame(300)?;
    film.write("user-statement-log", None)?;
    scene.escape()?;
    of_ann(scene, "Stop Logging Statements", "Statement logoff")?;
    let mut film = scene.film(None);
    film.frame(100)?;
    of_ann(scene, "Refuse Certificates Issued Before Now", "those issued before")?;
    film.frame(250)?;
    film.write("user-certificate-cutoff", None)?;
    of_ann(scene, "Refuse No Certificates", "Certificates refusednone")
}

/// A copy of the demo server made as of the log's end, listed, and
/// dropped, the guards' question of the drop answered; filmed in the
/// Backups tab.
pub fn copy_shots(scene: &Scene<'_>) -> Result<()> {
    scene.click_text(&format!("{MONITOR} [role=\"tab\"]"), "Backups")?;
    scene.session.wait_for(&format!("{MONITOR} section[aria-label=\"Copies\"]"))?;
    let mut film = scene.film(Some(scene.area(MONITOR)?));
    film.frame(100)?;
    scene.fill("Location", "copies/before_sale")?;
    scene.click_exact(&format!("{MONITOR} button"), "Make Copy")?;
    scene.wait_text(&format!("{MONITOR} [role=\"status\"]"), "is made")?;
    scene.click_text(&format!("{MONITOR} .monitor-head button"), "Refresh")?;
    scene.wait_text(&format!("{MONITOR} table[aria-label=\"Copies\"]"), "copies/before_sale")?;
    film.frame(200)?;
    scene.click_text(&format!("{MONITOR} table[aria-label=\"Copies\"] button"), "Drop Copy")?;
    scene.session.wait_for(QUESTION)?;
    film.frame(150)?;
    scene.click_exact(QUESTION, "Run")?;
    scene.click_text(&format!("{MONITOR} .monitor-head button"), "Refresh")?;
    scene.until(
        "return ![...document.querySelectorAll('table[aria-label=\"Copies\"]')].some((t) => t.textContent.includes('copies/before_sale'));",
        "the copy is still listed",
    )?;
    film.frame(250)?;
    film.write("database-copies", None)
}

/// The Replication tab of a database in no replica group: its node in no
/// cluster, and a group of two asked to be made in place, the guards'
/// question let go, so the demo server stays alone; filmed.
pub fn group_shots(scene: &Scene<'_>) -> Result<()> {
    let mut film = scene.film(Some(scene.area(MONITOR)?));
    film.frame(100)?;
    scene.click_text(&format!("{MONITOR} [role=\"tab\"]"), "Replication")?;
    scene.wait_text(&format!("{MONITOR} section[aria-label=\"Cluster\"]"), "no cluster")?;
    film.frame(200)?;
    scene.fill("Members", "1=localhost:7423,2=localhost:7424")?;
    scene.click_exact(&format!("{MONITOR} button"), "Make Group")?;
    scene.session.wait_for(QUESTION)?;
    film.frame(300)?;
    scene.click_exact(QUESTION, "Don't Run")?;
    film.frame(150)?;
    film.write("replication-group", None)
}
