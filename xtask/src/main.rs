//! Turborel Studio's checks tool (RULES.md D4, D19), run as
//! `cargo xtask <command>`. Project automation is this program, never shell
//! scripts (R-PROC-5).

mod checks;
mod citations;
mod command;
mod coverage;
mod docs;
mod error;
mod files;
mod functions;
mod icon;
mod images;
mod ipc;
mod pointer;
mod policy;
mod screenshots;
mod smoke;
mod webdriver;

use std::process::ExitCode;

use crate::error::Result;

/// The commands, each with what it does, as `cargo xtask` lists them.
const COMMANDS: [(&str, &str); 10] = [
    ("verify", "every check a change must pass: formatting, lints, types, the repository's rules and every test"),
    ("coverage", "the Rust and TypeScript tests' coverage, held to their floors (RULES.md D7); --files shows each file's"),
    ("audit", "the supply chain: cargo deny, npm audit of the shipped packages, and no ring in the tree"),
    ("rules", "the repository's own rules alone: sizes, markers, the manual, citations and the IPC's lists"),
    (
        "headings",
        "copy the headings of Turborel's manual, and its built-in functions, from a checkout's doc/, or a doc/ exported of the commit named after it",
    ),
    ("icons", "make Tauri's icon set, src-tauri/icons, of artwork/studio-icon.png"),
    ("install-hooks", "point git at .githooks/, so each commit runs `cargo xtask verify` first"),
    (
        "smoke",
        "the built application's window, launched under tauri-driver, drawn with no failure, of no app data and of an earlier build's",
    ),
    (
        "managed-policy",
        "macOS and Windows alone, as an administrator: the managed policy written to the platform's place, its reader's test run, and the policy removed",
    ),
    (
        "screenshots",
        "the manual's images of the built application, driven under tauri-driver against a demo database, in each theme, into doc/images",
    ),
];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let outcome = match args.first().map(String::as_str) {
        Some("verify") => checks::verify(),
        Some("coverage") => coverage::coverage(args.get(1).is_some_and(|a| a == "--files")),
        Some("audit") => checks::audit(),
        Some("rules") => checks::rules(),
        Some("headings") => citations::copy_headings(args.get(1).map(String::as_str), args.get(2).map(String::as_str)),
        Some("icons") => icon::icons(),
        Some("install-hooks") => command::install_hooks(),
        Some("smoke") => smoke::smoke(args.get(1).map(String::as_str)),
        Some("managed-policy") => policy::managed_policy(),
        Some("screenshots") => screenshots::screenshots(args.get(1).map(String::as_str)),
        _ => {
            usage();
            return ExitCode::FAILURE;
        }
    };
    finish(outcome)
}

/// Reports `outcome`, and the exit code it gives.
fn finish(outcome: Result<()>) -> ExitCode {
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            command::say(&format!("xtask: {error}"));
            ExitCode::FAILURE
        }
    }
}

/// Lists the commands.
fn usage() {
    command::say("usage: cargo xtask <command>");
    for (name, what) in COMMANDS {
        command::say(&format!("  {name:<14} {what}"));
    }
}
