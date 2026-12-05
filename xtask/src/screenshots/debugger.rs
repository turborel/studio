//! The scene of the routine debugger (RULES.md D60, D73): the demo's
//! procedure RAISE_PRICES debugged, a breakpoint set at its UPDATE, its
//! CALL run in a worksheet, the guards' question of it answered, and
//! paused there, its call stack and values
//! drawn, stepped over and let go on; the CALL rolled back after, so the
//! prices the other scenes show stay as they were.

use crate::error::Result;
use crate::screenshots::scene::Scene;

/// The debugger's panel.
const PANEL: &str = "[role=\"region\"][aria-label=\"Debugger\"]";
/// What the debugger last said.
const TOLD: &str = ".debug-told";

/// Clicks the debugger's tool `name`.
fn tool(scene: &Scene<'_>, name: &str) -> Result<()> {
    scene.click_shown(&format!("[role=\"toolbar\"][aria-label=\"Debugger\"] button[aria-label=\"{name}\"]"))
}

/// Runs `CALL RAISE_PRICES(10)` in a new worksheet, its transaction rolled
/// back later, the guards' question of it answered.
fn call(scene: &Scene<'_>) -> Result<()> {
    scene.new_worksheet()?;
    scene.autocommit(false)?;
    scene.write("CALL RAISE_PRICES(10)")?;
    scene.tool("Run Statement")?;
    // The guards ask first of a CALL, which may do anything.
    scene.click_exact("[role=\"dialog\"] button", "Run")
}

/// Waits until the debugger says `told`, the worksheet's messages told if
/// it never does.
fn told(scene: &Scene<'_>, told: &str) -> Result<()> {
    scene.wait_text(TOLD, told).or_else(|e| crate::error::fail(format!("{e}; {}", scene.messages())))
}

/// The debugger: RAISE_PRICES's Debug…, a breakpoint at line 4, its CALL
/// paused there, a picture of the panel; a step over, a picture, and the
/// CALL let go on; then a breakpoint at line 4 of a condition that names
/// nothing in scope, which pauses the next CALL all the same with its
/// error, each pause numbered; an animation of it all, the CALLs rolled
/// back after (RULES.md D73).
pub fn debugger_scene(scene: &Scene<'_>) -> Result<()> {
    scene.open_rows(&["DEMO", "Routines", "RAISE_PRICES"])?;
    scene.session.script("window.studioMenu(window.studioRow('RAISE_PRICES'));")?;
    scene.click_text("[role=\"menu\"] [role=\"menuitem\"]", "Debug…")?;
    scene.session.wait_for("[aria-label=\"Routine text\"]")?;
    scene.widen_right(420)?;
    let mut film = scene.film(Some(scene.area(PANEL)?));
    scene.click_shown("button[aria-label=\"Breakpoint at line 4\"]")?;
    told(scene, "Breakpoint")?;
    film.frame(100)?;
    call(scene)?;
    told(scene, "Paused at breakpoint 1, pause 1")?;
    scene.save_part("debugger-paused", PANEL)?;
    film.frame(200)?;
    tool(scene, "Step Over")?;
    told(scene, "pause 2")?;
    scene.save_part("debugger-stepped", PANEL)?;
    film.frame(200)?;
    tool(scene, "Continue")?;
    scene.click_shown("button[aria-label=\"Breakpoint at line 4\"]")?;
    // Shift and a click asks for a breakpoint's condition.
    scene.until(
        "const b = document.querySelector('button[aria-label=\"Breakpoint at line 4\"][aria-pressed=\"false\"]'); if (!b) return false; window.studioPoint(b, 'click'); b.dispatchEvent(new MouseEvent('click', {bubbles: true, cancelable: true, shiftKey: true})); return true;",
        "no cleared breakpoint's button at line 4",
    )?;
    scene.fill("Pause only where this is true", "NO_SUCH > 0")?;
    scene.click_exact("[role=\"dialog\"] button", "OK")?;
    told(scene, "where NO_SUCH > 0")?;
    film.frame(150)?;
    call(scene)?;
    told(scene, "could not be judged")?;
    film.frame(400)?;
    film.write("debugger-pauses", None)?;
    tool(scene, "Continue")?;
    tool(scene, "Stop Debugging")?;
    scene.new_worksheet()?;
    scene.write("ROLLBACK")?;
    scene.tool("Run Statement")?;
    scene.reset_layout()
}
