//! Studio's live tests (RULES.md R-TEST-7, R-TEST-8): the backend against a
//! real server. The program is its own harness: it starts the server
//! `TURBOREL_TEST_SERVER` names once, runs every test, each in turn, and
//! stops the server, so nothing is left running whatever fails. With no
//! server named, or the variable empty, as CI sets it where it has none,
//! every test is skipped.
//!
//! A test is a function `pub fn <name>(live: &Live)`, listed in `TESTS`,
//! its doc comment citing what it verifies (R-TRACE-1).

// A test program may assert, panic and print (R-TEST-4); being its own
// harness, it is not compiled as a test, so the workspace's allowances
// for tests are given here.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::print_stdout,
    clippy::arithmetic_side_effects,
    clippy::missing_panics_doc,
    clippy::panic_in_result_fn,
    reason = "a test program, whose failures are panics (R-TEST-4)"
)]

mod activity;
mod admin;
mod analyzer;
mod assistant;
mod catalog;
mod certs;
mod connect;
mod cursors;
mod data;
mod debugging;
mod guards;
mod identity;
mod rights;
mod server;
mod session;
mod sessions;
mod standing;
mod statements;
mod watching;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use turborel_studio_core::connections::manager::{ConnectionManager, RunAnswer};
use turborel_studio_core::connections::outcome::Ran;
use turborel_studio_core::connections::spec::ConnectionSpec;
use turborel_studio_core::error::StudioError;
use turborel_studio_core::events::{ConnectionId, EventSink, KeptEvents};
use turborel_studio_core::guard::policy::Guards;
use turborel_studio_core::secret::Secret;

use crate::server::{OWNER, OWNER_PASSWORD, PORT, SERVER_VARIABLE, Server};

/// What every live test is given: the running server.
pub struct Live {
    /// The server.
    pub server: Server,
}

/// Runs `sql` on `id`, confirmed, and gives what it gave.
///
/// # Errors
///
/// The statement's failure.
pub fn run(manager: &ConnectionManager, id: ConnectionId, sql: &str) -> Result<Ran, StudioError> {
    match manager.run(id, sql, true)? {
        RunAnswer::Ran(ran) => Ok(*ran),
        RunAnswer::Confirm(confirm) => panic!("{sql} asked to confirm, confirmed: {confirm:?}"),
    }
}

/// No environment: a test's settings are its own alone.
pub fn no_environment(_: &str) -> Option<String> {
    None
}

impl Live {
    /// Settings that reach the server over TLS, verified by the tests'
    /// authority, as the owner.
    pub fn spec(&self) -> ConnectionSpec {
        ConnectionSpec {
            host: Some("localhost".into()),
            port: Some(PORT.to_string()),
            user: Some(OWNER.into()),
            tls_mode: Some("verify-full".into()),
            tls_roots: Some(self.server.certs.authority.display().to_string()),
            ..ConnectionSpec::default()
        }
    }

    /// A manager whose results are spooled in the server's directory, and
    /// the events it tells.
    pub fn manager(&self) -> (ConnectionManager, Arc<KeptEvents>) {
        let events = Arc::new(KeptEvents::default());
        let spool: PathBuf = self.server.dir.join("spool");
        std::fs::create_dir_all(&spool).unwrap();
        let sink: Arc<dyn EventSink> = events.clone();
        (ConnectionManager::new(spool, sink), events)
    }

    /// The owner's password.
    pub fn password(&self) -> Secret {
        Secret::new(OWNER_PASSWORD)
    }

    /// Makes the owner's schema, where the tests' tables are made.
    pub fn prepare(&self) {
        let (manager, _) = self.manager();
        let id = self.owner(&manager);
        run(&manager, id, &format!("CREATE SCHEMA AUTHORIZATION {OWNER}")).unwrap();
        run(&manager, id, "COMMIT").unwrap();
        manager.close(id).unwrap();
    }

    /// A connection of `manager`'s, the owner's over TLS.
    pub fn owner(&self, manager: &ConnectionManager) -> ConnectionId {
        manager.open((&self.spec(), Guards::default()), Some(&self.password()), no_environment).unwrap().connection
    }
}

/// A live test.
type Test = fn(&Live);

/// Every live test, by name.
const TESTS: &[(&str, Test)] = &[
    ("a_grid_across_commit_and_rollback_is_closed", cursors::a_grid_across_commit_and_rollback_is_closed),
    ("studios_reads_keep_a_grids_cursor", cursors::studios_reads_keep_a_grids_cursor),
    ("a_large_object_outlives_a_commit", cursors::a_large_object_outlives_a_commit),
    ("connect_over_tls_by_scram", connect::connect_over_tls_by_scram),
    ("an_untrusted_certificate_is_refused", connect::an_untrusted_certificate_is_refused),
    ("a_password_is_refused_over_plain_tcp", connect::a_password_is_refused_over_plain_tcp),
    ("a_local_socket_is_trusted", connect::a_local_socket_is_trusted),
    ("connect_by_uri", connect::connect_by_uri),
    ("connect_by_link", connect::connect_by_link),
    ("connect_by_service_file", connect::connect_by_service_file),
    ("connect_by_password_file", connect::connect_by_password_file),
    ("connect_by_certificate", connect::connect_by_certificate),
    ("a_certificate_held_in_memory_signs_in", identity::a_certificate_held_in_memory_signs_in),
    ("the_next_host_is_tried", connect::the_next_host_is_tried),
    ("the_application_is_named", connect::the_application_is_named),
    ("a_query_is_paged_through_its_cursor", statements::a_query_is_paged_through_its_cursor),
    ("a_database_is_scripted", statements::a_database_is_scripted),
    ("declared_types_are_shown", statements::declared_types_are_shown),
    ("a_change_tells_its_rows_and_generated_values", statements::a_change_tells_its_rows_and_generated_values),
    ("a_failure_is_kept_whole", statements::a_failure_is_kept_whole),
    ("warnings_come_with_the_outcome", statements::warnings_come_with_the_outcome),
    ("a_statement_not_preparable_runs_directly", statements::a_statement_not_preparable_runs_directly),
    ("a_cursor_fails_or_closes_early", statements::a_cursor_fails_or_closes_early),
    ("a_calls_parameters_have_their_modes", statements::a_calls_parameters_have_their_modes),
    ("parameters_are_given_values_as_text", statements::parameters_are_given_values_as_text),
    ("a_plan_is_explained_and_analyzed", statements::a_plan_is_explained_and_analyzed),
    ("a_large_object_is_read_whole", statements::a_large_object_is_read_whole),
    ("a_result_is_exported", statements::a_result_is_exported),
    ("large_objects_are_exported_as_their_values", statements::large_objects_are_exported_as_their_values),
    ("a_cursor_ends_its_transaction_under_autocommit", statements::a_cursor_ends_its_transaction_under_autocommit),
    ("every_type_is_shown_as_its_text", statements::every_type_is_shown_as_its_text),
    ("a_38_digit_number_round_trips", statements::a_38_digit_number_round_trips),
    ("rows_are_imported_from_a_file", data::rows_are_imported_from_a_file),
    ("json_records_are_imported", data::json_records_are_imported),
    ("a_script_with_its_rows_runs_back", data::a_script_with_its_rows_runs_back),
    ("the_table_dialogs_ddl_runs", data::the_table_dialogs_ddl_runs),
    ("a_comparisons_script_syncs_the_target", data::a_comparisons_script_syncs_the_target),
    ("a_models_script_migrates_the_schema", data::a_models_script_migrates_the_schema),
    ("a_built_query_runs", data::a_built_query_runs),
    ("a_schemas_analysis_finds_what_its_rules_say", analyzer::a_schemas_analysis_finds_what_its_rules_say),
    ("a_what_if_index_changes_the_plan", analyzer::a_what_if_index_changes_the_plan),
    ("a_data_change_is_explained_running_nothing", analyzer::a_data_change_is_explained_running_nothing),
    ("a_tables_statistics_are_read", analyzer::a_tables_statistics_are_read),
    ("a_procedure_is_debugged", debugging::a_procedure_is_debugged),
    ("the_built_in_reports_run", analyzer::the_built_in_reports_run),
    ("the_assistants_tools_run_read_only", assistant::the_assistants_tools_run_read_only),
    ("a_turn_of_the_mock_model_calls_the_server", assistant::a_turn_of_the_mock_model_calls_the_server),
    ("a_conversation_runs_on_its_own_thread", assistant::a_conversation_runs_on_its_own_thread),
    ("no_setting_nor_secret_is_shared", sessions::no_setting_nor_secret_is_shared),
    ("the_monitors_views_are_read", admin::the_monitors_views_are_read),
    ("administration_acts_run", admin::administration_acts_run),
    ("activity_is_recorded", activity::activity_is_recorded),
    ("hot_indexes_are_recorded", activity::hot_indexes_are_recorded),
    ("a_slower_statement_is_told", activity::a_slower_statement_is_told),
    ("the_probes_statements_are_not_counted", activity::the_probes_statements_are_not_counted),
    ("blocking_is_drawn_as_a_tree", activity::blocking_is_drawn_as_a_tree),
    ("the_owners_standing_is_read", standing::the_owners_standing_is_read),
    ("a_monitor_holders_standing_is_read", standing::a_monitor_holders_standing_is_read),
    ("a_users_standing_is_changed", rights::a_users_standing_is_changed),
    ("future_privileges_are_granted", rights::future_privileges_are_granted),
    ("copies_recovery_and_cluster_are_read", rights::copies_recovery_and_cluster_are_read),
    ("a_role_creators_standing_is_read", standing::a_role_creators_standing_is_read),
    ("a_plain_users_standing_is_read", standing::a_plain_users_standing_is_read),
    ("a_plain_users_recording_reads_no_server", standing::a_plain_users_recording_reads_no_server),
    ("set_role_reads_the_standing_again", standing::set_role_reads_the_standing_again),
    ("a_tables_privileges_tell_who_may_grant", standing::a_tables_privileges_tell_who_may_grant),
    ("who_the_session_is_is_shown", standing::who_the_session_is_is_shown),
    ("a_running_statement_is_cancelled", session::a_running_statement_is_cancelled),
    ("a_query_failed_before_its_rows_is_its_error_alone", session::a_query_failed_before_its_rows_is_its_error_alone),
    ("a_file_runs_and_is_cancelled_on_a_server", session::a_file_runs_and_is_cancelled_on_a_server),
    ("the_transaction_is_followed", session::the_transaction_is_followed),
    ("a_lost_connection_is_told_and_reconnected", session::a_lost_connection_is_told_and_reconnected),
    ("each_connection_has_a_named_worker", session::each_connection_has_a_named_worker),
    ("ping_answers", session::ping_answers),
    ("a_read_only_connection_reads_alone", guards::a_read_only_connection_reads_alone),
    ("production_asks_before_a_write", guards::production_asks_before_a_write),
    ("production_writes_locked_read_alone", guards::production_writes_locked_read_alone),
    ("a_drop_asks_first", guards::a_drop_asks_first),
    ("a_watched_query_reads_alone", watching::a_watched_query_reads_alone),
    ("a_watched_query_runs_read_only_where_its_connection_is", watching::a_watched_query_runs_read_only_where_its_connection_is),
    ("the_explorer_reads_a_schema", catalog::the_explorer_reads_a_schema),
    ("routines_and_users_are_read", catalog::routines_and_users_are_read),
    ("dependencies_and_search", catalog::dependencies_and_search),
    ("a_table_is_made_again_of_its_definition", catalog::a_table_is_made_again_of_its_definition),
    ("the_manuals_definition_is_written", catalog::the_manuals_definition_is_written),
    ("partitions_and_index_options_are_read", catalog::partitions_and_index_options_are_read),
    ("types_are_read_and_made_again", catalog::types_are_read_and_made_again),
    ("privileges_and_roles_are_read", catalog::privileges_and_roles_are_read),
    ("property_graphs_are_read", catalog::property_graphs_are_read),
];

fn main() -> ExitCode {
    let Some(spec) = std::env::var(SERVER_VARIABLE).ok().filter(|spec| !spec.is_empty()) else {
        println!("live: {} tests skipped, as {SERVER_VARIABLE} names no server", TESTS.len());
        return ExitCode::SUCCESS;
    };
    let filter = std::env::args().skip(1).find(|a| !a.starts_with('-'));
    let live = Live { server: Server::start(&spec) };
    live.prepare();
    let mut failed = Vec::new();
    for (name, test) in TESTS.iter().filter(|(name, _)| filter.as_deref().is_none_or(|f| name.contains(f))) {
        let passed = catch_unwind(AssertUnwindSafe(|| test(&live))).is_ok();
        println!("live {name} ... {}", if passed { "ok" } else { "FAILED" });
        if !passed {
            failed.push(*name);
        }
    }
    live.server.stop();
    println!("live: {} failed: {failed:?}", failed.len());
    if failed.is_empty() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
