//! Tauri's build step, with the application's own commands named so each
//! is a permission a window must be granted (RULES.md R-SEC-5): no command
//! is reachable from a webview its capability does not list.
//!
//! On Windows, the application's manifest, which asks for Common Controls
//! 6, is linked into every program of the package, the tests among them:
//! Tauri links it into the application alone, and a test program without
//! it cannot start (STATUS_ENTRYPOINT_NOT_FOUND).

/// Every command the application defines, as `src/commands.rs` registers
/// them and `capabilities/main.json` grants them; the checks tool holds the
/// three lists equal.
const COMMANDS: [&str; 142] = [
    "app_info",
    "activity_start",
    "activity_sample",
    "activity_view",
    "activity_detail",
    "activity_heat",
    "activity_alerts",
    "activity_stop",
    "activity_save",
    "activity_open",
    "take_link",
    "admin_view",
    "admin_act",
    "admin_statement_log",
    "live_settings",
    "save_live_settings",
    "live_status",
    "live_present",
    "live_invite",
    "live_answer",
    "live_remove",
    "live_grant",
    "live_hand_over",
    "live_choose",
    "live_publish",
    "live_end",
    "live_join",
    "live_hand",
    "live_suggest",
    "live_leave",
    "live_audit",
    "clear_live_audit",
    "live_records",
    "read_live_record",
    "assistant_settings",
    "save_assistant_settings",
    "set_assistant_key",
    "assistant_policy",
    "save_assistant_policy",
    "export_assistant_policy",
    "import_assistant_policy",
    "set_assistant_login_password",
    "assistant_audit",
    "clear_assistant_audit",
    "assistant_ask",
    "assistant_answer",
    "assistant_forget",
    "open_connection",
    "close_connection",
    "reconnect",
    "cancel_statement",
    "run_statement",
    "run_watched",
    "fetch_rows",
    "close_result",
    "result_value",
    "session_state",
    "set_autocommit",
    "ping_connection",
    "list_threads",
    "choose_database_directory",
    "choose_keys_directory",
    "check_database_directory",
    "open_embedded",
    "embedded_info",
    "default_owner",
    "quit_studio",
    "list_saved_connections",
    "save_connection",
    "delete_saved_connection",
    "open_saved_connection",
    "keychain_status",
    "import_client_identity",
    "forget_client_identity",
    "client_identity",
    "load_settings",
    "save_settings",
    "load_layout",
    "save_layout",
    "forget_layout",
    "set_aside_notices",
    "log_failure",
    "managed_policy",
    "catalog_schemas",
    "catalog_objects",
    "catalog_table",
    "catalog_routine",
    "catalog_statistics",
    "debug_start",
    "debug_ask",
    "debug_stop",
    "debug_text",
    "catalog_type",
    "catalog_graphs",
    "catalog_analysis",
    "catalog_usage",
    "catalog_security",
    "catalog_dependencies",
    "catalog_search",
    "catalog_definition",
    "save_text_file",
    "export_query",
    "save_binary_file",
    "open_model_file",
    "choose_import_file",
    "import_formats",
    "detect_import",
    "preview_import",
    "import_rows",
    "cancel_import",
    "choose_sql_file",
    "scan_sql_file",
    "run_sql_file",
    "cancel_sql_file",
    "save_sql_file_log",
    "ddl_model",
    "save_generated_script",
    "save_database_script",
    "notify_finished",
    "sql_words",
    "split_script",
    "statement_scope",
    "judge_script",
    "statement_parameters",
    "search_history",
    "record_history",
    "clear_history",
    "load_worksheets",
    "keep_worksheets",
    "list_queries",
    "keep_query",
    "forget_query",
    "list_reports",
    "keep_report",
    "forget_report",
    "open_sql_file",
    "read_sql_file",
    "write_sql_file",
    "project_folders",
    "add_project_folder",
    "remove_project_folder",
    "project_files",
];

/// The manifest every Windows program of the package is linked with.
const WINDOWS_MANIFEST: &str = "windows-app-manifest.xml";

fn main() {
    let manifest = tauri_build::AppManifest::new().commands(&COMMANDS);
    let mut attributes = tauri_build::Attributes::new().app_manifest(manifest);
    let windows_msvc = std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|env| env == "msvc");
    if windows_msvc {
        attributes = attributes.windows_attributes(tauri_build::WindowsAttributes::new_without_app_manifest());
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(WINDOWS_MANIFEST);
        #[allow(clippy::print_stdout, reason = "a build script speaks to cargo by its standard output")]
        {
            println!("cargo:rerun-if-changed={WINDOWS_MANIFEST}");
            println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
            println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", path.display());
        }
    }
    #[allow(clippy::expect_used, reason = "a build script reports its failure by panicking, which cargo shows")]
    tauri_build::try_build(attributes).expect("Tauri's build step");
}
