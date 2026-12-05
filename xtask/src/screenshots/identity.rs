//! The scenes of a client certificate held in memory (RULES.md D60, D85):
//! the demo server's saved connection edited, a certificate and its key,
//! made as the scene begins by OpenSSL, imported into the keychain and its
//! subject and expiry shown; then a credential helper named that prints
//! them as JSON, the connection made by it, and what it gave shown. Of
//! Unix alone, where the demo server runs.

use std::path::{Path, PathBuf};

use crate::error::{Error, Result, fail};
use crate::screenshots::connections::{DIALOG, SERVER_NAME};
use crate::screenshots::desktop::name_in_dialog;
use crate::screenshots::scene::{SAVED_ROWS, Scene, quoted};

/// A certificate of CN=DEMO and its key, made in `dir` by OpenSSL, each a
/// PEM file: their paths.
fn made(dir: &Path) -> Result<(PathBuf, PathBuf)> {
    std::fs::create_dir_all(dir).map_err(|e| Error(format!("{}: {e}", dir.display())))?;
    let (certificate, key) = (dir.join("demo-certificate.pem"), dir.join("demo-key.pem"));
    let done = std::process::Command::new("openssl")
        .args(["req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:P-256", "-nodes", "-subj", "/CN=DEMO", "-days", "365"])
        .arg("-keyout")
        .arg(&key)
        .arg("-out")
        .arg(&certificate)
        .status()
        .map_err(|e| Error(format!("cannot run openssl: {e}")))?;
    if done.success() { Ok((certificate, key)) } else { fail("openssl made no certificate") }
}

/// The demo server's saved connection's dialog opened, its TLS part shown.
fn edit(scene: &Scene<'_>) -> Result<()> {
    let row = format!("{SAVED_ROWS}[aria-label={}]", quoted(SERVER_NAME));
    scene.until(
        &format!("const r = document.querySelector({}); if (!r) return false; window.studioMenu(r); return true;", quoted(&row)),
        "no saved demo server",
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
    let dir = scene.config.join("client-identity");
    let (certificate, key) = made(&dir)?;
    edit(scene)?;
    let mut film = scene.film(Some(scene.area(DIALOG)?));
    film.frame(100)?;
    scene.choose("Client certificate from", "keychain")?;
    film.frame(100)?;
    scene.click_text("[role=\"dialog\"] button", "Import from Files…")?;
    name_in_dialog("Client Certificate", &certificate, true)?;
    name_in_dialog("Client Key", &key, true)?;
    scene.wait_text("[role=\"dialog\"] p.hint", "CN=DEMO, valid until")?;
    film.frame(300)?;
    film.write("identity-keychain", None)?;
    let answer = serde_json::json!({
        "user": "DEMO",
        "certificate": std::fs::read_to_string(&certificate).map_err(|e| Error(e.to_string()))?,
        "key": std::fs::read_to_string(&key).map_err(|e| Error(e.to_string()))?,
    });
    let answered = dir.join("answer.json");
    std::fs::write(&answered, answer.to_string()).map_err(|e| Error(e.to_string()))?;
    let mut film = scene.film(None);
    scene.choose("Client certificate from", "helper")?;
    scene.fill("Credential helper", &format!("cat '{}'", answered.display()))?;
    film.frame(150)?;
    scene.click_exact("[role=\"dialog\"] .dialog-buttons button", "Save and Connect")?;
    scene.wait_text("footer.status-bar", SERVER_NAME)?;
    film.frame(150)?;
    edit(scene)?;
    scene.wait_text("[role=\"dialog\"] p.hint", "Last given: CN=DEMO")?;
    film.frame(300)?;
    film.write("identity-helper", None)?;
    // The saved connection as it was, its certificate the files' again.
    scene.choose("Client certificate from", "files")?;
    scene.click_exact("[role=\"dialog\"] .dialog-buttons button", "Save")?;
    scene.disconnect_others(Some(crate::screenshots::connections::DEMO_NAME))
}
