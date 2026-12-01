use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "libertai",
    version,
    about = "LibertAI CLI — inference, images, and agent-tool launchers.",
    propagate_version = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Log in (browser sign-in or paste an API key).
    Login,
    /// Clear saved credentials (secrets removed; other settings kept).
    Logout,
    /// Show current auth state and defaults.
    Status {
        /// Emit JSON (auth state, base URLs, defaults) instead of the
        /// human summary.
        #[arg(long)]
        json: bool,
    },

    /// Show plan tier, allowance windows (5h + weekly), and prepaid credits.
    Usage {
        /// Emit the raw subscription JSON instead of the human summary.
        #[arg(long)]
        json: bool,
    },

    /// Manage API keys.
    Keys {
        #[command(subcommand)]
        action: KeysAction,
    },

    /// List available models.
    Models {
        /// Emit the `/v1/models` listing as JSON instead of the table.
        #[arg(long)]
        json: bool,
    },

    /// One-shot prompt, non-streaming.
    Ask {
        /// The prompt (rest of the args are joined with spaces).
        #[arg(required = true)]
        prompt: Vec<String>,
        #[arg(long)]
        model: Option<String>,
        /// Attach an image (repeatable): a local file (.png, .jpg, .jpeg,
        /// .gif, .webp — inlined as base64) or an http(s) URL (passed
        /// through for the server to fetch). Requires a vision model.
        #[arg(long)]
        image: Vec<String>,
    },

    /// Streaming chat REPL (Ctrl-D to exit).
    Chat {
        #[arg(long)]
        model: Option<String>,
        /// Optional system prompt.
        #[arg(long)]
        system: Option<String>,
    },

    /// Web search via LibertAI's search API (search.libertai.io).
    Search {
        /// The search query.
        #[arg(required = true)]
        query: Vec<String>,
        /// Engines to query (comma-separated). Defaults to google,bing,duckduckgo.
        #[arg(long, value_delimiter = ',')]
        engines: Option<Vec<String>>,
        #[arg(long)]
        max_results: Option<u32>,
        /// web | news | images (defaults to web).
        #[arg(long = "type", alias = "search-type")]
        search_type: Option<String>,
        /// Dump the raw JSON response instead of a pretty list.
        #[arg(long)]
        json: bool,
    },

    /// Fetch a URL and return cleaned article text via search.libertai.io.
    Fetch {
        /// The URL to fetch.
        #[arg(required = true)]
        url: String,
        /// Dump the raw JSON response instead of pretty-printed text.
        #[arg(long)]
        json: bool,
    },

    /// Generate an image.
    Image {
        #[arg(required = true)]
        prompt: Vec<String>,
        #[arg(long)]
        model: Option<String>,
        /// WIDTHxHEIGHT, e.g. 1024x1024
        #[arg(long, default_value = "1024x1024")]
        size: String,
        #[arg(long, short = 'n', default_value_t = 1)]
        n: u32,
        /// Output file (single image) or prefix (multi, e.g. `out` → out-0.png, out-1.png).
        #[arg(long, short = 'o', default_value = "libertai-image.png")]
        out: String,
        /// Overwrite `--out` if it already exists.
        #[arg(long, short = 'f')]
        force: bool,
    },

    /// Launch an arbitrary command with LibertAI env vars injected.
    Run {
        #[arg(long)]
        model: Option<String>,
        /// Command and its arguments after `--`.
        #[arg(trailing_var_arg = true, required = true, allow_hyphen_values = true)]
        argv: Vec<String>,
    },

    /// Launch Claude Code against LibertAI.
    Claude {
        /// Override all three model tiers at once.
        #[arg(long)]
        model: Option<String>,
        #[arg(long)]
        opus: Option<String>,
        #[arg(long)]
        sonnet: Option<String>,
        #[arg(long)]
        fable: Option<String>,
        #[arg(long)]
        haiku: Option<String>,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },

    /// Launch OpenCode against LibertAI.
    Opencode {
        #[arg(long)]
        model: Option<String>,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },

    /// Launch Aider against LibertAI.
    Aider {
        #[arg(long)]
        model: Option<String>,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },

    /// Launch Claw Code (ultraworkers/claw-code) against LibertAI.
    Claw {
        #[arg(long)]
        model: Option<String>,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },

    /// Launch Hermes Agent against LibertAI.
    ///
    /// Sets up LibertAI credentials (OPENAI_API_KEY, ANTHROPIC_AUTH_TOKEN, etc.)
    /// in the environment before exec'ing `hermes`.
    Hermes {
        /// Override the default model.
        #[arg(long)]
        model: Option<String>,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },

    /// LibertAI's own coding agent, powered by alforria.
    ///
    /// Alias: `lcode` (as a separate binary).
    Code {
        /// Model override (defaults to `default_code_model` from config).
        #[arg(long)]
        model: Option<String>,
        /// Provider override (defaults to `default_code_provider` from config, or "libertai").
        #[arg(long)]
        provider: Option<String>,
        /// Start in plan mode: the agent can read/grep/find/ls but
        /// cannot run bash, write, or edit files until you toggle
        /// back to normal (Shift+Tab or /plan).
        #[arg(long)]
        plan: bool,
        /// Initial permission mode (`normal`, `accept-edits`, or `plan`).
        #[arg(long)]
        mode: Option<String>,
        /// Resume a saved session. With a path, resume that specific
        /// JSONL file (see `--list-sessions` to find one). Bare
        /// `--resume` (no path) opens an interactive picker of recent
        /// sessions for the current cwd; in headless/non-TTY contexts
        /// it falls back to the most recent session.
        #[arg(long, value_name = "PATH", num_args = 0..=1, default_missing_value = "", conflicts_with_all = ["continue_recent", "list_sessions"])]
        resume: Option<String>,
        /// Resume the most recent session for the current working directory.
        #[arg(long = "continue", conflicts_with_all = ["resume", "list_sessions"])]
        continue_recent: bool,
        /// Print recent sessions (most recent first) and exit, without
        /// starting the agent. Filters to the current cwd by default;
        /// pass `--all` to list every project.
        #[arg(long, conflicts_with_all = ["resume", "continue_recent"])]
        list_sessions: bool,
        /// With `--list-sessions`, show sessions across every project.
        #[arg(long, requires = "list_sessions")]
        all: bool,
        /// With `--list-sessions`, emit a JSON array (path, name,
        /// message_count, …) instead of the human list.
        #[arg(long, requires = "list_sessions")]
        json: bool,
        /// Accepted for backwards compatibility; the alforria engine
        /// has no sandbox mode, so this only prints a warning.
        #[arg(long)]
        sandbox: bool,
        /// Approve every tool call that would otherwise ask, including
        /// those a `permission` rule sets to `"ask"` — like Codex's
        /// `--ask-for-approval never` / Claude Code's
        /// `--dangerously-skip-permissions`. DANGEROUS: the model can run
        /// arbitrary commands and rewrite files with no gate; only use it
        /// against a repo you control. Applies to `--print` too. Also
        /// honours the `LIBERTAI_DANGEROUSLY_SKIP_PERMISSIONS` env var.
        #[arg(long, env = "LIBERTAI_DANGEROUSLY_SKIP_PERMISSIONS")]
        dangerously_skip_permissions: bool,
        /// Print mode (like `claude -p`): run a single agent turn
        /// headlessly and exit — no TUI, no interactive prompts. The
        /// assistant's text streams to stdout; turn/tool noise goes to
        /// stderr. A tool call that would ask for approval is rejected
        /// instead, so scripts never hang. By default most tools,
        /// `bash`, `edit` and `write` included, run without asking:
        /// set `"permission"` in `opencode.json` (project, or the
        /// engine's global config dir) to `"ask"` or `"deny"` to restrict
        /// them. The prompt comes from the trailing args, piped stdin, or
        /// both (stdin becomes context above the args prompt). Composes
        /// with `--continue` to run one more headless turn against the
        /// latest session.
        #[arg(long, short = 'p', conflicts_with = "list_sessions")]
        print: bool,
        /// Start the session in the background: spawn a detached
        /// `libertai code` process for the given prompt, print its run
        /// id, and return to the shell. Inspect/attach with `libertai
        /// agents`. Implies a one-shot prompt (the trailing args) and
        /// is incompatible with `--print` and the interactive REPL.
        #[arg(long, conflicts_with_all = ["list_sessions", "print"])]
        bg: bool,
        /// Display name for a `--bg` run (shown in `libertai agents`).
        /// Defaults to a slug derived from the prompt.
        #[arg(long, value_name = "NAME")]
        name: Option<String>,
        /// Run the session as the named sub-agent (from `.claude/agents`
        /// etc.) instead of the default agent. With `--bg`, dispatches
        /// that sub-agent in the background.
        #[arg(long, value_name = "AGENT")]
        agent: Option<String>,
        /// Team name this session belongs to. When set with
        /// `--teammate`, registers the `team_task` tool so the session
        /// can read/update the shared task list. Usually set
        /// automatically by `--bg` team spawns; use manually to run a
        /// teammate interactively.
        #[arg(long, value_name = "TEAM")]
        team: Option<String>,
        /// Teammate name within the team. Paired with `--team`.
        #[arg(long, value_name = "NAME", requires = "team")]
        teammate: Option<String>,
        /// Speak the Agent Client Protocol (ACP) on stdin/stdout instead
        /// of starting a terminal session, so an editor can drive the
        /// agent. ACP is Zed's editor↔agent standard (also supported by
        /// the JetBrains IDEs); it is line-delimited JSON-RPC 2.0, so
        /// stdout carries protocol frames and nothing else — logs and
        /// warnings go to stderr. Refuses to start under `--sandbox`
        /// (or `LIBERTAI_SANDBOX`): the protocol server builds its own
        /// tools and cannot wrap bash. Not for interactive use: point your
        /// editor at `libertai code --acp`. See the README for Zed and
        /// JetBrains setup.
        #[arg(
            long,
            conflicts_with_all = ["print", "bg", "list_sessions", "plan", "resume", "continue_recent"]
        )]
        acp: bool,
        /// Initial prompt. When given, runs a single one-shot turn and
        /// exits, the same as `--print` (a tool call that would ask for
        /// approval is rejected). Without a prompt and without
        /// `--print`, starts the interactive REPL.
        ///
        /// `migrate [--dry-run|--copy|--fresh|--force]` instead moves
        /// sessions out of the directories shared with OpenCode into the
        /// engine's own (`libertai code migrate --help`).
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },

    /// One screen for all your coding-agent sessions.
    ///
    /// Shows what's running, what needs input, and what's done across
    /// background `libertai code --bg` runs and `/bg` backgrounded
    /// sessions. Dispatch new sessions from the input, peek at output
    /// without attaching, and attach when one needs you. Run without
    /// flags for the full-screen interactive view; pass `--json` for a
    /// machine-readable listing that exits without a TUI.

    /// Run an MCP server exposing LibertAI web search and page fetch over stdio.
    ///
    /// Speaks the Model Context Protocol (line-delimited JSON-RPC 2.0 on
    /// stdin/stdout) so MCP clients — Claude Code, Claude Desktop, Cursor,
    /// Cline — can call LibertAI's search API as tools. Register it with
    /// e.g. `claude mcp add libertai -- libertai mcp`.
    Mcp,

    /// Config file operations.
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },

    /// Install/list/uninstall the bundled agent skills (image gen etc).
    Skills {
        #[command(subcommand)]
        action: SkillsAction,
    },

    /// Print a shell completion script to stdout.
    ///
    /// Examples:
    ///   libertai completions bash > ~/.local/share/bash-completion/completions/libertai
    ///   libertai completions zsh  > "${fpath[1]}/_libertai"
    ///   libertai completions fish > ~/.config/fish/completions/libertai.fish
    #[command(verbatim_doc_comment)]
    Completions {
        /// Shell to generate the script for.
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },

    /// Render the top-level man page (roff) to stdout.
    ///
    /// Hidden: exists so packaging can capture it at build time
    /// (`libertai man > libertai.1`); see packaging/generate-assets.sh
    /// and the brew formula template.
    #[command(hide = true)]
    Man,
}

#[derive(Debug, Subcommand)]
pub enum KeysAction {
    /// List all API keys for the current account.
    List {
        /// Emit the key rows as JSON (mirrors the `/api-keys` response)
        /// instead of the table.
        #[arg(long)]
        json: bool,
    },
    /// Create a new API key.
    Create {
        name: String,
        /// Monthly spending limit in USD.
        #[arg(long)]
        limit: Option<f64>,
    },
    /// Delete an API key by id.
    Delete { id: String },
}

#[derive(Debug, Subcommand)]
pub enum SkillsAction {
    /// List the bundled skills this CLI knows how to install.
    List,
    /// Install (or refresh) the bundled skills into Claude Code's skill dir.
    /// Defaults to the user-wide location (`~/.claude/skills/`); pass
    /// `--project` to install into `.claude/skills/` in the current directory.
    Install {
        #[arg(long)]
        project: bool,
    },
    /// Remove the bundled skills installed by this CLI, from both Claude
    /// Code's and OpenCode's skill dirs.
    Uninstall {
        #[arg(long)]
        project: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum ConfigAction {
    /// Print current config.
    Show,
    /// Print config file path.
    Path,
    /// Set a single dotted key, e.g. `default_chat_model gemma-3-27b`.
    Set { key: String, value: String },
    /// Reset a key to its current built-in default so future bumps propagate.
    /// Use `all` to reset every non-auth field.
    Unset { key: String },
}

pub fn dispatch(cli: Cli) -> Result<()> {
    let subcommand = command_name(&cli.command);
    // Stdio-protocol commands own stdout byte-for-byte: any banner, even a
    // stderr one whose background refresh thread could later misbehave, is
    // skipped outright. `should_check` already excludes these by name, but
    // the check is cheap and the failure mode (a dead JSON-RPC handshake)
    // is silent and confusing, so it is asserted here too.
    if !is_stdio_protocol_command(&cli.command) {
        if let Ok(cfg) = crate::config::load() {
            crate::update_check::maybe_notify(&cfg, subcommand);
        }
    }
    match cli.command {
        Command::Login => crate::commands::login::run(),
        Command::Logout => crate::commands::logout::run(),
        Command::Status { json } => crate::commands::status::run(json),
        Command::Usage { json } => crate::commands::usage::run(json),
        Command::Keys { action } => crate::commands::keys::run(action),
        Command::Models { json } => crate::commands::models::run(json),
        Command::Ask {
            prompt,
            model,
            image,
        } => crate::commands::ask::run(prompt.join(" "), model, image),
        Command::Search {
            query,
            engines,
            max_results,
            search_type,
            json,
        } => crate::commands::search::run(query.join(" "), engines, max_results, search_type, json),
        Command::Fetch { url, json } => crate::commands::fetch::run(url, json),
        Command::Chat { model, system } => crate::commands::chat::run(model, system),
        Command::Image {
            prompt,
            model,
            size,
            n,
            out,
            force,
        } => crate::commands::image::run(prompt.join(" "), model, size, n, out, force),
        Command::Run { model, argv } => crate::commands::run::run(model, argv),
        Command::Claude {
            model,
            opus,
            sonnet,
            fable,
            haiku,
            args,
        } => crate::commands::launchers::claude(model, opus, sonnet, fable, haiku, args),
        Command::Opencode { model, args } => crate::commands::launchers::opencode(model, args),
        Command::Aider { model, args } => crate::commands::launchers::aider(model, args),
        Command::Claw { model, args } => crate::commands::launchers::claw(model, args),
        Command::Hermes { model, args } => crate::commands::launchers::hermes(model, args),
        Command::Code {
            model,
            provider,
            plan,
            mode,
            resume,
            continue_recent,
            list_sessions,
            all,
            json,
            sandbox,
            print,
            bg,
            name,
            agent,
            team,
            teammate,
            acp,
            args,
            dangerously_skip_permissions,
        } => std::process::exit(crate::commands::code_alforria::run(
            crate::commands::code_alforria::CodeArgs {
                model,
                provider,
                plan,
                mode,
                resume,
                continue_recent,
                list_sessions,
                all,
                json,
                sandbox,
                print,
                bg,
                name,
                agent,
                team,
                teammate,
                acp,
                dangerously_skip_permissions,
                args,
            },
        )),
        Command::Mcp => crate::commands::mcp::run(),
        Command::Config { action } => crate::commands::config_cmd::run(action),
        Command::Skills { action } => crate::commands::skills::run(action),
        Command::Completions { shell } => crate::commands::completions::run(shell),
        Command::Man => crate::commands::completions::man(),
    }
}

/// True for commands whose stdout is a machine protocol rather than human
/// output: `libertai mcp` (MCP over stdio) and `libertai code --acp` (ACP
/// over stdio). Nothing may write to stdout on these paths except the
/// protocol itself.
pub fn is_stdio_protocol_command(cmd: &Command) -> bool {
    matches!(cmd, Command::Mcp) || matches!(cmd, Command::Code { acp: true, .. })
}

fn command_name(cmd: &Command) -> &'static str {
    match cmd {
        Command::Login => "login",
        Command::Logout => "logout",
        Command::Status { .. } => "status",
        Command::Usage { .. } => "usage",
        Command::Keys { .. } => "keys",
        Command::Models { .. } => "models",
        Command::Ask { .. } => "ask",
        Command::Chat { .. } => "chat",
        Command::Search { .. } => "search",
        Command::Fetch { .. } => "fetch",
        Command::Image { .. } => "image",
        Command::Run { .. } => "run",
        Command::Claude { .. } => "claude",
        Command::Opencode { .. } => "opencode",
        Command::Aider { .. } => "aider",
        Command::Claw { .. } => "claw",
        Command::Hermes { .. } => "hermes",
        Command::Code { .. } => "code",
        Command::Mcp => "mcp",
        Command::Config { .. } => "config",
        Command::Skills { .. } => "skills",
        Command::Completions { .. } => "completions",
        Command::Man => "man",
    }
}
