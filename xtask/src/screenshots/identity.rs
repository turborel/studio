//! The scenes of a client certificate held in memory (RULES.md D60, D85):
//! the saved connection of the demo server's user that signs in by
//! certificate edited, its certificate and key, of the authority the
//! server trusts, imported into the keychain and its subject and expiry
//! shown; then a credential helper named that prints them as JSON, the
//! connection made by it, signed in by the certificate, and what it gave
//! shown. Of Unix alone, where the demo server runs.

use crate::error::{Error, Result, fail};
use crate::screenshots::connections::{CERTIFIED_NAME, DIALOG};
use crate::screenshots::desktop::name_in_dialog;
use crate::screenshots::scene::{SAVED_ROWS, Scene, quoted};

/// The saved connection of the user that signs in by certificate, its
/// dialog opened, its TLS part shown.
fn edit(scene: &Scene<'_>) -> Result<()> {
    let row = format!("{SAVED_ROWS}[aria-label={}]", quoted(CERTIFIED_NAME));
    scene.until(
        &format!("const r = document.querySelector({}); if (!r) return false; window.studioMenu(r); return true;", quoted(&row)),
        "no saved connection of the user that signs in by certificate",
    )?;
    scene.click_text("[role=\"menu\"] [role=\"menuitem\"]", "Edit Connection…")?;
    scene.session.wait_for(DIALOG)?;
    scene.session.script(
        "for (const d of document.querySelectorAll('[role=dialog] details.field-group')) { d.open = d.querySelector('summary').textContent.includes('TLS'); }",
    )?;
    Ok(())
}

/// A certificate imported into the keychain, its subject and expiry shown;
/// then a credential helper named, the connection made by it, and what it
/// last gave shown; an animation of each.
pub fn identity_scene(scene: &Scene<'_>) -> Result<()> {
    let Some(server) = scene.server else { return fail("the client certificate's scene needs the demo server") };
    let tls = &server.tls;
    edit(scene)?;
    let mut film = scene.film(Some(scene.area(DIALOG)?));
    film.frame(100)?;
    scene.choose("Client certificate from", "keychain")?;
    film.frame(100)?;
    scene.click_text("[role=\"dialog\"] button", "Import from Files…")?;
    name_in_dialog("Client Certificate", &tls.certificate, true)?;
    name_in_dialog("Client Key", &tls.key, true)?;
    scene.wait_text("[role=\"dialog\"] p.hint", "CN=CERTIFIED, valid until")?;
    film.frame(300)?;
    film.write("identity-keychain", None)?;
    let read = |path: &std::path::Path| std::fs::read_to_string(path).map_err(|e| Error(format!("{}: {e}", path.display())));
    let answer = serde_json::json!({
        "user": crate::screenshots::server::CERTIFIED,
        "certificate": read(&tls.certificate)?,
        "key": read(&tls.key)?,
    });
    // Beside the certificate, a short path for the field to show whole.
    let answered = tls.authority.with_file_name("answer.json");
    std::fs::write(&answered, answer.to_string()).map_err(|e| Error(e.to_string()))?;
    let mut film = scene.film(None);
    scene.choose("Client certificate from", "helper")?;
    scene.fill("Credential helper", &format!("cat '{}'", answered.display()))?;
    film.frame(150)?;
    scene.click_exact("[role=\"dialog\"] .dialog-buttons button", "Save and Connect")?;
    scene.wait_text("footer.status-bar", CERTIFIED_NAME)?;
    film.frame(150)?;
    edit(scene)?;
    scene.wait_text("[role=\"dialog\"] p.hint", "Last given: CN=CERTIFIED")?;
    film.frame(300)?;
    film.write("identity-helper", None)?;
    scene.escape()?;
    scene.disconnect_others(Some(crate::screenshots::connections::DEMO_NAME))
}
