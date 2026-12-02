//! The managed policy read of the platform's own place (RULES.md D84), for
//! CI's macOS and Windows runners, which may write there: the policy the
//! tests expect written, the reader's test run with
//! `STUDIO_TEST_MANAGED_POLICY` set, and the policy removed again, whether
//! the test passed or not. Each platform's steps are chosen by `cfg`
//! (R-PLAT-2); elsewhere the command is refused, saying why.

use crate::error::Result;

/// The variable that runs the tests of the platform's own policy.
#[cfg(any(target_os = "macos", windows))]
const VARIABLE: &str = "STUDIO_TEST_MANAGED_POLICY";
/// The tests run, by the part of their name they share.
#[cfg(any(target_os = "macos", windows))]
const TESTS: &str = "a_forced_policy_is_read";

/// Runs the reader's test of the platform's own policy: the policy
/// written, the test run, the policy removed.
///
/// # Errors
///
/// A step that fails; on a platform of no such place, a refusal.
#[cfg(any(target_os = "macos", windows))]
pub fn managed_policy() -> Result<()> {
    // What a write that failed part way left is removed all the same.
    let tested = platform::write().and_then(|()| {
        crate::command::run(
            "cargo",
            &["test", "--locked", "-p", "turborel-studio-core", "--lib", TESTS],
            &[(VARIABLE, "1"), ("RUST_BACKTRACE", "1")],
        )
    });
    let removed = platform::remove();
    tested.and(removed)
}

/// macOS: Studio's managed preferences, as a configuration profile leaves
/// them, put in place as root, and the preferences' daemons restarted so
/// they read them again.
#[cfg(target_os = "macos")]
mod platform {
    use crate::command::{root, run};
    use crate::error::Result;

    /// The managed preferences of Studio's domain, as a profile leaves them.
    const FILE: &str = "/Library/Managed Preferences/com.turborel.studio.plist";
    /// The policy the test expects, as a property list.
    const POLICY: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>adminActs</key>
  <false/>
  <key>productionWrites</key>
  <false/>
  <key>assistant</key>
  <true/>
</dict>
</plist>
"#;

    /// Writes the policy the tests expect, root's and readable by every
    /// user's preferences daemon as a profile leaves it, and has the
    /// daemons read it again. The file is put in place whole by `install`,
    /// not by `defaults`, whose daemon writes it later.
    pub fn write() -> Result<()> {
        let written = root().join("target").join("managed-policy.plist");
        std::fs::create_dir_all(root().join("target"))?;
        std::fs::write(&written, POLICY)?;
        let written = written.display().to_string();
        run("sudo", &["mkdir", "-p", "/Library/Managed Preferences"], &[])?;
        run("sudo", &["install", "-m", "0644", "-o", "root", "-g", "wheel", &written, FILE], &[])?;
        flush();
        Ok(())
    }

    /// Removes the policy, and has the daemons forget it.
    pub fn remove() -> Result<()> {
        let removed = run("sudo", &["rm", "-f", FILE], &[]);
        flush();
        removed
    }

    /// Restarts the preferences' daemons, which cache preferences; one not
    /// running is started again as it is next asked.
    fn flush() {
        // No daemon running is no cache to clear.
        let _ = run("sudo", &["killall", "cfprefsd"], &[]);
    }
}

/// Windows: the registry's policy key, written by `reg` as an
/// administrator: two DWORDs that lock, and a value of the wrong type,
/// which is told and ignored.
#[cfg(windows)]
mod platform {
    use crate::command::run;
    use crate::error::Result;

    /// The policy's key.
    const KEY: &str = r"HKLM\SOFTWARE\Policies\Turborel\Studio";

    /// Writes the policy the tests expect.
    pub fn write() -> Result<()> {
        for (name, kind, data) in [("adminActs", "REG_DWORD", "0"), ("productionWrites", "REG_DWORD", "0"), ("assistant", "REG_SZ", "0")] {
            run("reg", &["add", KEY, "/v", name, "/t", kind, "/d", data, "/f"], &[])?;
        }
        Ok(())
    }

    /// Removes the policy's key.
    pub fn remove() -> Result<()> {
        run("reg", &["delete", KEY, "/f"], &[])
    }
}

/// Refuses, elsewhere: no policy's place a test may write, as Linux's
/// reader is tested on files of its own.
///
/// # Errors
///
/// Always, saying why.
#[cfg(not(any(target_os = "macos", windows)))]
pub fn managed_policy() -> Result<()> {
    crate::error::fail(
        "managed-policy runs on macOS and Windows alone: Linux's policy file is read by the unit tests, of files of their own",
    )
}
