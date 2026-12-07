//! moltcraft L2: CLI binary and MCP stdio server (JSON-RPC on stdout; logs on stderr only).

#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented
)]

mod mcp;
mod schema;

use clap::{Parser, Subcommand};
use moltcraft_core::{default_data_dir, dispatch, Command, Ctx, MoltError};
use serde_json::Value;
use std::fs;
use std::io::{self, Read};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser, Debug)]
#[command(
    name = "moltcraft",
    version,
    about = "Human-supervised Moltbook presence for Inugami"
)]
struct Cli {
    /// Use fixture feed and inspirations (no network).
    #[arg(long, global = true)]
    demo: bool,

    /// Print JSON only (no human summary).
    #[arg(long, global = true)]
    json: bool,

    /// Override data home (default: %LOCALAPPDATA%\\moltcraft).
    #[arg(long, global = true)]
    home: Option<PathBuf>,

    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand, Debug)]
enum Cmd {
    /// Version, persona, budget, draft counts, api_key SET/unset only.
    Status,
    /// Pull and triage feed into SQLite.
    Feed {
        #[arg(long, default_value = "hot")]
        sort: String,
        #[arg(long, default_value_t = 25)]
        limit: u32,
        /// Optional single submolt override (otherwise uses configured allowlist or global feed).
        #[arg(long)]
        submolt: Option<String>,
    },
    /// Remaining posts/comments and cooldown windows.
    Budget,
    /// Agent claim status (`GET /agents/status`, live + API key).
    Agent,
    /// Check watched threads for new replies to Inugami.
    Replies {
        /// Poll for new replies before listing.
        #[arg(long)]
        check: bool,
        /// Only show unseen replies.
        #[arg(long)]
        unread: bool,
    },
    /// Run one command-bus object (`{"cmd":"feed",...}` from arg, file, or stdin).
    Exec {
        #[arg(long)]
        file: Option<PathBuf>,
        /// Inline JSON command object.
        command: Option<String>,
    },
    /// MCP stdio server (JSON-RPC on stdout; logs on stderr only).
    Mcp {
        /// Block all mutating/actuator tools (queue writes, mute, kill, LLM config writes).
        #[arg(long)]
        readonly: bool,
    },
}

fn read_command_text(file: Option<PathBuf>, inline: Option<String>) -> Result<String, MoltError> {
    if let Some(p) = file {
        return fs::read_to_string(&p)
            .map_err(|e| MoltError::Invalid(format!("read {}: {e}", p.display())));
    }
    if let Some(s) = inline {
        if !s.trim().is_empty() {
            return Ok(s);
        }
    }
    let mut buf = String::new();
    io::stdin()
        .read_to_string(&mut buf)
        .map_err(|e| MoltError::Invalid(format!("read stdin: {e}")))?;
    if buf.trim().is_empty() {
        return Err(MoltError::Invalid(
            "exec needs --file, a JSON argument, or stdin".into(),
        ));
    }
    Ok(buf)
}

fn parse_command(text: &str) -> Result<Command, MoltError> {
    serde_json::from_str(text).map_err(|e| MoltError::Invalid(format!("bad command json: {e}")))
}

fn emit_json(v: &Value) -> String {
    match serde_json::to_string(v) {
        Ok(s) => s,
        Err(_) => r#"{"ok":false,"error":"serialize failed"}"#.into(),
    }
}

fn emit_pretty(v: &Value) -> String {
    match serde_json::to_string_pretty(v) {
        Ok(s) => s,
        Err(_) => "{}".into(),
    }
}

fn print_out(v: &Value, json_mode: bool) {
    if json_mode {
        println!("{}", emit_json(v));
        return;
    }
    if v["ok"].as_bool() == Some(false) {
        let msg = v["error"].as_str().unwrap_or("unknown");
        eprintln!("error: {msg}");
        return;
    }
    println!("{}", emit_pretty(v));
}

fn open_ctx(cli: &Cli) -> Result<Ctx, MoltError> {
    let dir = cli.home.clone().unwrap_or_else(default_data_dir);
    Ctx::open(dir, cli.demo)
}

fn run_cli(cli: Cli) -> Result<Value, MoltError> {
    let demo = cli.demo;
    let home = cli.home.clone();
    let cmd = match cli.command {
        Cmd::Mcp { .. } => {
            return Err(MoltError::Invalid(
                "internal: mcp subcommand should be handled in main".into(),
            ));
        }
        Cmd::Status => Command::Status,
        Cmd::Feed {
            sort,
            limit,
            submolt,
        } => Command::Feed {
            sort,
            limit,
            submolt,
        },
        Cmd::Budget => Command::Budget,
        Cmd::Agent => Command::AgentStatus,
        Cmd::Replies { check, unread } => {
            if check {
                Command::CheckReplies
            } else {
                Command::Replies {
                    unread_only: unread,
                    limit: 25,
                }
            }
        }
        Cmd::Exec { file, command } => parse_command(&read_command_text(file, command)?)?,
    };
    let dir = home.unwrap_or_else(default_data_dir);
    let ctx = Ctx::open(dir, demo)?;
    Ok(dispatch(&ctx, cmd))
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if let Cmd::Mcp { readonly } = cli.command {
        match open_ctx(&cli).and_then(|ctx| {
            mcp::run_mcp_stdio(&ctx, readonly).map_err(|e| MoltError::Io(e.to_string()))
        }) {
            Ok(()) => return ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("moltcraft mcp: {e}");
                return ExitCode::FAILURE;
            }
        }
    }
    let json_mode = cli.json;
    match run_cli(cli) {
        Ok(v) => {
            let ok = v["ok"].as_bool().unwrap_or(false);
            print_out(&v, json_mode);
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(e) => {
            let v = serde_json::json!({"ok": false, "error": e.to_string()});
            print_out(&v, json_mode);
            ExitCode::FAILURE
        }
    }
}
