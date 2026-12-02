//! What the backend's unit tests share (RULES.md R-TEST-7): a scratch
//! directory of each test's own, under the build's target directory.

use std::path::{Path, PathBuf};

/// Where the test `name`'s directory is, under `target/test-scratch`, of
/// this run's own, so two runs of the tests at once never take each
/// other's directories away.
pub(crate) fn scratch_path(name: &str) -> PathBuf {
    let run = format!("run-{}", std::process::id());
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("target").join("test-scratch").join(run).join(name)
}

/// An empty directory for the test `name`, at `scratch_path`.
pub(crate) fn scratch(name: &str) -> PathBuf {
    let dir = scratch_path(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The JSON example under the heading `heading` of the manual's page
/// `page`, a path under `doc/`: the first block of JSON after it.
pub(crate) fn manual_json(page: &str, heading: &str) -> String {
    manual_block(page, heading, "json")
}

/// The example of the language `language` under the heading `heading` of
/// the manual's page `page`: the first block of it after the heading.
pub(crate) fn manual_block(page: &str, heading: &str, language: &str) -> String {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("doc").join(page)).unwrap();
    let after = text.split_once(&format!("## {heading}\n")).unwrap().1;
    let block = after.split_once(&format!("```{language}\n")).unwrap().1;
    block.split_once("```").unwrap().0.to_owned()
}

/// The app data an earlier build left, as `cargo xtask smoke` copies it,
/// copied into a scratch folder of its own, `name`.
pub(crate) fn earlier_app_data(name: &str) -> PathBuf {
    let dir = scratch(name);
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("xtask").join("smoke").join("earlier");
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        std::fs::copy(entry.path(), dir.join(entry.file_name())).unwrap();
    }
    dir
}

#[cfg(test)]
mod tests {
    /// [RULE] R-TEST-5: a test's directory is of its run's own, so a run of
    /// the tests begun while another goes on takes none of its directories
    /// away, as one did of the application's tests in a worktree where a
    /// run cut short went on beside the next.
    #[test]
    fn a_tests_directory_is_its_runs_own() {
        let dir = super::scratch("testing/own");
        assert!(dir.is_dir());
        assert!(dir.components().any(|c| c.as_os_str() == format!("run-{}", std::process::id()).as_str()));
    }
}
