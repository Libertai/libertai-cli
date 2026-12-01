//! `lcode` — short alias binary for `libertai code`.
//!
//! Re-enters the same dispatch that `libertai code ...` would hit, sparing
//! users a two-token invocation for the most-used subcommand.

use clap::Parser;
use libertai_cli::cli::{Cli, Command};

#[derive(Debug, Parser)]
#[command(
    name = "lcode",
    version,
    about = "LibertAI coding agent (alias of `libertai code`).",
    propagate_version = true
)]
struct LcodeCli {
    /// Model override (defaults to `default_code_model` from config).
    #[arg(long)]
    model: Option<String>,
    /// Provider override (defaults to `default_code_provider` from config).
    #[arg(long)]
    provider: Option<String>,
    /// Start in plan mode (read-only tools; toggle with Shift+Tab or /plan).
    #[arg(long)]
    plan: bool,
    /// Initial permission mode (`normal`, `accept-edits`, or `plan`).
    #[arg(long)]
    mode: Option<String>,
    /// Resume a saved session. With a path, resume that JSONL file;
    /// bare `--resume` opens an interactive picker (or resumes the most
    /// recent session when non-interactive).
    #[arg(long, value_name = "PATH", num_args = 0..=1, default_missing_value = "", conflicts_with_all = ["continue_recent", "list_sessions"])]
    resume: Option<String>,
    /// Resume the most recent session for the current cwd.
    #[arg(long = "continue", conflicts_with_all = ["resume", "list_sessions"])]
    continue_recent: bool,
    /// Print recent sessions and exit.
    #[arg(long, conflicts_with_all = ["resume", "continue_recent"])]
    list_sessions: bool,
    /// With `--list-sessions`, list every project (not just cwd).
    #[arg(long, requires = "list_sessions")]
    all: bool,
    /// With `--list-sessions`, emit a JSON array instead of the human list.
    #[arg(long, requires = "list_sessions")]
    json: bool,
    /// Accepted for backwards compatibility; the alforria engine has
    /// no sandbox mode, so this only prints a warning.
    #[arg(long)]
    sandbox: bool,
    /// Print mode: one headless agent turn, then exit. See
    /// `libertai code --help` for full details.
    #[arg(long, short = 'p', conflicts_with = "list_sessions")]
    print: bool,
    /// Skip ALL tool approvals (DANGEROUS). See `libertai code --help`.
    #[arg(long, env = "LIBERTAI_DANGEROUSLY_SKIP_PERMISSIONS")]
    dangerously_skip_permissions: bool,
    /// Speak the Agent Client Protocol on stdin/stdout for an editor
    /// (Zed, JetBrains). See `libertai code --help` and the README.
    #[arg(long, conflicts_with_all = ["print", "list_sessions", "plan", "resume", "continue_recent"])]
    acp: bool,
    /// Initial prompt (one-shot turn); none starts the interactive REPL.
    /// `migrate [--dry-run|--copy|--fresh|--force]` instead moves sessions
    /// out of the directories shared with OpenCode.
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    args: Vec<String>,
}

fn main() {
    let parsed = LcodeCli::parse();
    let cli = Cli {
        command: Command::Code {
            model: parsed.model,
            provider: parsed.provider,
            plan: parsed.plan,
            mode: parsed.mode,
            resume: parsed.resume,
            continue_recent: parsed.continue_recent,
            list_sessions: parsed.list_sessions,
            all: parsed.all,
            json: parsed.json,
            sandbox: parsed.sandbox,
            print: parsed.print,
            bg: false,
            name: None,
            agent: None,
            team: None,
            teammate: None,
            acp: parsed.acp,
            args: parsed.args,
            dangerously_skip_permissions: parsed.dangerously_skip_permissions,
        },
    };
    if let Err(e) = libertai_cli::cli::dispatch(cli) {
        eprintln!("error: {e:#}");
        // Same exit-code contract as the `libertai` binary (1 generic,
        // 2 usage via clap, 3 auth, 4 network, 5 API).
        std::process::exit(libertai_cli::client::exit_code(&e));
    }
}
