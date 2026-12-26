//! `libertai code` — the alforria engine, linked in-process.
//!
//! `libertai code` maps its flags onto the alforria (opencode-compatible)
//! command surface and runs the engine in the same binary: no separate
//! `alforria` install needed.
//!
//! Mapping table (libertai flag → alforria argv):
//! - default / interactive REPL → `alforria tui`
//! - one-shot prompt args → `alforria run`
//! - `--acp` → `alforria acp`
//! - `--model` → `-m <provider>/<model>` (provider defaults to `libertai`)
//! - `--continue` → `--continue`
//! - `--dangerously-skip-permissions` → `--auto`
//! - `--agent`, trailing prompt args → passed through
//!
//! Flags with no alforria equivalent emit a warning and are dropped:
//! `--resume <path>`, `--sandbox`, `--plan`, `--bg`,
//! `--name`, `--team`, `--teammate`.
//!
//! `migrate [--dry-run|--copy|--fresh|--force]` → `alforria migrate`.

use std::path::Path;

use alforria::cmd::migrate::{DataMode, Options};
use alforria_core::paths::{APP_DIR, LEGACY_DIR};
use alforria_core::GlobalPaths;

pub fn run(args: CodeArgs) -> i32 {
    if !is_migrate(&args.args) {
        start_own_store_if_opencode_v2_owns_the_shared_one();
    }
    let argv = match build_argv(&args) {
        Ok(argv) => argv,
        Err(message) => {
            eprintln!("Error: {message}");
            return 1;
        }
    };
    // Export the session's inference key for alforria's `libertai` provider
    // env leg; users may also have authenticated via `alforria auth login`.
    if let Ok(config) = crate::config::load() {
        if let Ok(key) = crate::client::require_api_key(&config) {
            std::env::set_var("LIBERTAI_API_KEY", key);
        }
    }
    let built: Vec<std::ffi::OsString> = argv.into_iter().map(Into::into).collect();
    let mut ui = alforria::ui::Ui::production();
    let code = alforria::run(&mut ui, &built);
    // `alforria::run` leaves the agent's background processes to its caller.
    alforria_core::process_group::kill_all();
    code
}

pub struct CodeArgs {
    pub model: Option<String>,
    pub provider: Option<String>,
    pub plan: bool,
    pub mode: Option<String>,
    pub resume: Option<String>,
    pub continue_recent: bool,
    pub list_sessions: bool,
    pub all: bool,
    pub json: bool,
    pub sandbox: bool,
    pub print: bool,
    pub bg: bool,
    pub name: Option<String>,
    pub agent: Option<String>,
    pub team: Option<String>,
    pub teammate: Option<String>,
    pub acp: bool,
    pub dangerously_skip_permissions: bool,
    pub args: Vec<String>,
}

/// `libertai code migrate [flags]`. Only flags may follow, so a one-shot
/// prompt that merely starts with the word ("migrate the db to …") still
/// runs as a prompt.
fn is_migrate(args: &[String]) -> bool {
    args.split_first()
        .is_some_and(|(first, rest)| first == "migrate" && rest.iter().all(|a| a.starts_with('-')))
}

/// alforria uses the shared `opencode` directories until its own exist, and
/// refuses a database opencode v2 has migrated, which would leave
/// `libertai code` unable to start (its error points at an `alforria`
/// binary libertai users don't have). In that case start alforria's own
/// store the way `alforria migrate` does: fresh, saved logins carried over,
/// opencode's data untouched. Writes to stderr only: stdout may be ACP.
fn start_own_store_if_opencode_v2_owns_the_shared_one() {
    let Some(home) = dirs::home_dir() else {
        return;
    };
    let legacy = GlobalPaths::named(home.clone(), LEGACY_DIR);
    let own = GlobalPaths::named(home, APP_DIR);
    if own.data.exists() || !migrated_by_opencode_v2(&legacy.data.join("opencode.db")) {
        return;
    }
    let options = Options {
        data: DataMode::Fresh,
        dry_run: false,
        force: false,
    };
    match alforria::cmd::migrate::migrate(&legacy, &own, options) {
        Ok(_) => eprintln!(
            "Note: OpenCode v2 has taken over {}, so `libertai code` now keeps its sessions in {} \
             (saved logins carried over). Earlier sessions stay with OpenCode.",
            legacy.data.display(),
            own.data.display()
        ),
        Err(err) => eprintln!(
            "Warning: could not create {} ({err}); try `libertai code migrate --fresh`.",
            own.data.display()
        ),
    }
}

/// Whether the database carries opencode v2's schema, the marker alforria's
/// storage refuses to open.
fn migrated_by_opencode_v2(db: &Path) -> bool {
    if !db.is_file() {
        return false;
    }
    rusqlite::Connection::open_with_flags(db, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .and_then(|conn| {
            conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master \
                 WHERE type = 'table' AND name = 'session_v2')",
                [],
                |row| row.get::<_, bool>(0),
            )
        })
        .unwrap_or(false)
}

fn build_argv(code: &CodeArgs) -> Result<Vec<String>, String> {
    if is_migrate(&code.args) {
        return Ok(code.args.clone());
    }
    let mut warnings = Vec::new();

    if code.acp {
        // alforria's `acp` accepts no --model/--agent: the session starts on
        // the default model and switches via `session/set_model`.
        if code.model.is_some() || code.provider.is_some() || code.agent.is_some() {
            warnings.push(
                "`--model`, `--provider` and `--agent` cannot be forwarded to an ACP session; it starts on the configured default model (switchable via `session/set_model`)".to_string(),
            );
        }
        for warning in warnings {
            eprintln!("Warning: {warning}");
        }
        return Ok(vec!["acp".to_string()]);
    }

    if code.resume.is_some() {
        warnings.push(
            "`--resume <path>` is not supported by the alforria engine — sessions live in its SQLite store; use `--continue`".to_string(),
        );
    }
    if code.list_sessions {
        // alforria's session list covers this; keep the output shape close.
        return Ok(vec![
            "session".to_string(),
            "list".to_string(),
            "--format".to_string(),
            if code.json {
                "json".into()
            } else {
                "table".into()
            },
        ]);
    }
    if code.sandbox {
        warnings.push(
            "`--sandbox` is not supported by the alforria engine (alforria manages bash permissions itself)".to_string(),
        );
    }
    if code.plan {
        warnings.push("`--plan` is not supported by the alforria engine yet".to_string());
    }
    if code.bg || code.name.is_some() {
        warnings.push(
            "`--bg` background runs are not supported by the alforria engine yet".to_string(),
        );
    }
    if code.team.is_some() || code.teammate.is_some() {
        warnings.push(
            "the team system is not available on the alforria engine yet — it will be redeveloped (see ALFORRIA-MIGRATION-PLAN.md)".to_string(),
        );
    }
    if code.mode.is_some() {
        warnings.push(format!(
            "`--mode {}` is not supported by the alforria engine yet",
            code.mode.as_deref().unwrap_or_default()
        ));
    }

    let interactive = !code.print && code.args.is_empty();
    // Bare alforria (no subcommand) launches the default TUI command; there
    // is no "tui" subcommand, and an unknown first token falls through to
    // the `project` positional (i.e. `alforria tui` would chdir into ./tui).
    let mut argv: Vec<String> = if interactive {
        vec![]
    } else {
        vec!["run".to_string()]
    };
    if code.model.is_some() || !interactive {
        argv.push("--model".to_string());
        argv.push(qualified_model(code)?);
    }
    if code.continue_recent {
        argv.push("--continue".to_string());
    }
    if code.dangerously_skip_permissions {
        argv.push("--auto".to_string());
    }
    if let Some(agent) = &code.agent {
        argv.push("--agent".to_string());
        argv.push(agent.clone());
    }
    if !interactive {
        argv.extend(code.args.iter().cloned());
    }
    for warning in warnings {
        eprintln!("Warning: {warning}");
    }
    Ok(argv)
}

/// `<provider>/<model>` with the provider defaulting to the configured one.
fn qualified_model(code: &CodeArgs) -> Result<String, String> {
    let provider = code
        .provider
        .clone()
        .or_else(|| {
            crate::config::load()
                .ok()
                .map(|config| config.default_code_provider.clone())
        })
        .unwrap_or_else(|| "libertai".to_string());
    let model = code
        .model
        .clone()
        .or_else(|| {
            crate::config::load()
                .ok()
                .map(|config| config.default_code_model.clone())
        })
        .ok_or_else(|| "no default code model configured".to_string())?;
    if model.contains('/') {
        Ok(model)
    } else {
        Ok(format!("{provider}/{model}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code_args() -> CodeArgs {
        CodeArgs {
            model: Some("test-model".into()),
            provider: Some("libertai".into()),
            plan: false,
            mode: None,
            resume: None,
            continue_recent: false,
            list_sessions: false,
            all: false,
            json: false,
            sandbox: false,
            print: false,
            bg: false,
            name: None,
            agent: None,
            team: None,
            teammate: None,
            acp: false,
            dangerously_skip_permissions: false,
            args: Vec::new(),
        }
    }

    #[test]
    fn interactive_becomes_tui() {
        let mut code = code_args();
        code.model = None;
        code.provider = None;
        let argv = build_argv(&code).unwrap();
        assert!(argv.is_empty());
    }

    #[test]
    fn sandbox_warns() {
        let mut code = code_args();
        code.model = None;
        code.provider = None;
        code.sandbox = true;
        let argv = build_argv(&code).unwrap();
        assert!(argv.is_empty());
    }

    #[test]
    fn prompt_args_become_run() {
        let mut code = code_args();
        code.args = vec!["fix".into(), "it".into()];
        let argv = build_argv(&code).unwrap();
        assert_eq!(
            argv,
            vec!["run", "--model", "libertai/test-model", "fix", "it"]
        );
    }

    #[test]
    fn qualified_model_prefixes_provider() {
        let mut code = code_args();
        code.model = Some("glm-5.3-thinking".into());
        code.provider = Some("libertai".into());
        assert_eq!(
            build_argv(&code).unwrap(),
            vec![
                "--model".to_string(),
                "libertai/glm-5.3-thinking".to_string()
            ]
        );
    }

    #[test]
    fn skip_permissions_maps_to_auto() {
        let mut code = code_args();
        code.model = None;
        code.provider = None;
        code.dangerously_skip_permissions = true;
        let argv = build_argv(&code).unwrap();
        assert_eq!(argv, vec!["--auto".to_string()]);
    }

    #[test]
    fn acp_maps_to_acp() {
        let mut code = code_args();
        code.acp = true;
        let argv = build_argv(&code).unwrap();
        assert_eq!(argv, vec!["acp"]);
    }

    #[test]
    fn list_sessions_maps_to_session_list() {
        let mut code = code_args();
        code.model = None;
        code.provider = None;
        code.list_sessions = true;
        let argv = build_argv(&code).unwrap();
        assert_eq!(argv, vec!["session", "list", "--format", "table"]);
        code.json = true;
        let argv = build_argv(&code).unwrap();
        assert_eq!(argv, vec!["session", "list", "--format", "json"]);
    }

    #[test]
    fn team_warns() {
        let mut code = code_args();
        code.model = None;
        code.provider = None;
        code.team = Some("alpha".into());
        let argv = build_argv(&code).unwrap();
        assert!(argv.is_empty());
    }

    #[test]
    fn migrate_passes_through_with_flags_only() {
        let mut code = code_args();
        code.args = vec!["migrate".into(), "--dry-run".into()];
        assert_eq!(build_argv(&code).unwrap(), vec!["migrate", "--dry-run"]);
        code.args = vec!["migrate".into()];
        assert_eq!(build_argv(&code).unwrap(), vec!["migrate"]);
        code.args = vec!["migrate".into(), "the".into(), "db".into()];
        assert_eq!(build_argv(&code).unwrap()[0], "run");
    }

    #[test]
    fn detects_a_database_opencode_v2_migrated() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("opencode.db");
        assert!(!migrated_by_opencode_v2(&db));
        let conn = rusqlite::Connection::open(&db).unwrap();
        conn.execute_batch("CREATE TABLE session (id TEXT)")
            .unwrap();
        assert!(!migrated_by_opencode_v2(&db));
        conn.execute_batch("CREATE TABLE session_v2 (id TEXT)")
            .unwrap();
        assert!(migrated_by_opencode_v2(&db));
    }

    #[test]
    fn model_only_defaults_to_config() {
        let mut code = code_args();
        code.model = Some("other/any".into());
        code.provider = None;
        let argv = build_argv(&code).unwrap();
        assert_eq!(argv, vec!["--model".to_string(), "other/any".to_string()]);
    }
}
