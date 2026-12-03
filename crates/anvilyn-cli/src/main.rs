//! Owner CLI. MCP never exposes installation or permission-changing commands.
mod audit_owner;
mod client_preview;
mod context_planning;
mod doctor;
mod onboarding;
mod simulation;
use anvilyn_core::{Config, Error};
use anvilyn_mcp::{AnvilynServer, Runtime};
use clap::{Parser, Subcommand};
use serde_json::{Value, json};
use std::{
    io::Write,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

#[derive(Parser)]
#[command(
    name = "anvilyn",
    version,
    about = "Local AI Agent Infrastructure: controlled, read-only project capabilities"
)]
struct Cli {
    /// Owner-selected TOML file. Defaults to ./anvilyn.toml when present.
    #[arg(long, global = true)]
    config: Option<PathBuf>,
    /// Emit compact JSON; all non-MCP command results are structured JSON.
    #[arg(long, global = true)]
    json: bool,
    /// Additional diagnostics on stderr; never logs request bodies or environment values.
    #[arg(long, short, global = true)]
    verbose: bool,
    #[command(subcommand)]
    command: Commands,
}
#[derive(Subcommand)]
enum Commands {
    /// Create a read-only project configuration; refuse to overwrite.
    Init,
    /// Run the MCP STDIO runtime until EOF or a termination signal.
    Start,
    /// Run the MCP STDIO server (alias of start).
    Mcp,
    /// Diagnose local readiness with PASS/WARN/FAIL findings; initializes private audit state.
    Doctor,
    /// Guide project setup with actual Doctor checks; writes private lifecycle audit records.
    Onboard,
    /// Preview a client entry without launching a client or changing settings/audit state.
    #[command(subcommand)]
    Client(ClientCommand),
    /// Report the health of a newly initialized local runtime; no daemon is queried.
    Status,
    /// Inspect recognized manifests and technologies.
    Inspect,
    /// Summarize bounded local project context.
    Context {
        #[command(subcommand)]
        command: Option<ContextCommand>,
    },
    #[command(subcommand)]
    Skills(Skills),
    /// Query audit metadata, inspect health, or explicitly preserve history and reset.
    #[command(args_conflicts_with_subcommands = true)]
    Audit {
        #[arg(long, default_value_t = 20)]
        limit: usize,
        #[command(subcommand)]
        command: Option<AuditCommand>,
    },
    /// Inspect configured capability policy without starting a runtime or writing audit state.
    #[command(subcommand)]
    Security(SecurityCommand),
    /// Evaluate bounded capability requests without runtime startup or execution.
    #[command(subcommand)]
    Policy(PolicyCommand),
    #[command(subcommand)]
    Config(ConfigCommand),
}
#[derive(Subcommand)]
enum AuditCommand {
    /// Verify explicitly selected private history offline without exposing record contents.
    Verify {
        /// Include active history; no source is selected by default.
        #[arg(long)]
        active: bool,
        /// Include this recovery label; repeat for multiple snapshots (16 total sources).
        #[arg(long, allow_hyphen_values = true)]
        archive: Vec<String>,
    },
    /// Inspect existing private audit bytes without creating storage or appending events.
    Health {
        #[arg(long, allow_hyphen_values = true)]
        archive: Option<String>,
    },
    /// Preserve raw history in a new private snapshot before resetting the active log.
    Recover {
        #[arg(long, allow_hyphen_values = true)]
        archive: String,
        #[arg(long, allow_hyphen_values = true)]
        expect_sha256: String,
        /// Explicit owner consent; never available through MCP.
        #[arg(long)]
        allow_write: bool,
    },
}
#[derive(Subcommand)]
enum SecurityCommand {
    /// List actual configured tool decisions; does not query agents or MCP connections.
    Inspect,
    /// Explain the capability gate; does not execute the operation or validate a resource.
    Explain { operation: String },
}
#[derive(Subcommand)]
enum PolicyCommand {
    /// Simulate a confined relative JSON file, or bounded stdin with '-'; requires configuration.
    Simulate { workflow: String },
}
#[derive(Subcommand)]
enum ConfigCommand {
    Show,
}
#[derive(Subcommand)]
enum ClientCommand {
    /// Emit a mergeable entry: codex, claude-code, cursor, gemini-cli, opencode-v1, opencode-v2.
    Preview { client: String },
}
#[derive(Subcommand)]
enum ContextCommand {
    /// Select bounded local excerpts and sanitized-source receipts; private audit is mandatory.
    Plan {
        #[arg(long)]
        task: String,
        /// Total UTF-8 excerpt bytes (1..32768); complete JSON separately capped at 64 KiB.
        #[arg(long, default_value_t = 16384)]
        max_bytes: usize,
        /// Selected files (1..32), also bounded by configured max_results. Defaults to min(8, owner limit).
        #[arg(long)]
        max_files: Option<usize>,
    },
    /// Recheck a confined relative plan file or bounded stdin '-'; changed/unavailable exits 1.
    Verify { plan: String },
}
#[derive(Subcommand)]
enum Skills {
    List,
    Validate,
    Inspect {
        name: String,
    },
    /// Detect installed changes or compare an owner-selected local source; no network access.
    Updates {
        /// Local skill source to compare against its installed receipt, without installing it.
        #[arg(long)]
        source: Option<PathBuf>,
    },
    /// Install an untrusted skill without running scripts. Owner flags required.
    Install {
        source: String,
        #[arg(long)]
        allow_write: bool,
        #[arg(long)]
        git: bool,
        #[arg(long, requires = "git")]
        revision: Option<String>,
        #[arg(long, requires = "git")]
        allow_network: bool,
    },
}
fn main() {
    let cli = Cli::parse();
    let filter = if cli.verbose {
        "anvilyn_cli=debug,anvilyn_mcp=debug"
    } else {
        "anvilyn_cli=info,anvilyn_mcp=info"
    };
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .with_target(false)
        .init();
    let json_output = cli.json;
    let result = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => {
            let result = rt.block_on(run(cli));
            // Tokio's platform STDIN fallback can retain a blocking read after cancellation.
            // A bounded teardown allows the owner process to exit even with stdin still open.
            rt.shutdown_timeout(Duration::from_secs(1));
            result
        }
        Err(_) => Err(anyhow::anyhow!("runtime initialization failed")),
    };
    if let Err(error) = result {
        if error.is::<context_planning::SourcesNotFresh>()
            || error.is::<audit_owner::HealthFailed>()
        {
            std::process::exit(1);
        }
        let (code, message) = if let Some(e) = error.downcast_ref::<Error>() {
            (e.code(), e.safe_message())
        } else {
            ("runtime_error", "Runtime operation failed")
        };
        if json_output {
            eprintln!("{}", json!({"error":{"code":code,"message":message}}));
        } else {
            eprintln!(
                "anvilyn: {message} ({code}). Check --config, project permissions, configured limits and command --help."
            );
        }
        std::process::exit(1);
    }
}
async fn run(cli: Cli) -> anyhow::Result<()> {
    if let Commands::Audit {
        command: Some(command),
        ..
    } = &cli.command
    {
        let (report, ready) = audit_owner::run(cli.config.as_deref(), command)?;
        print(report, cli.json)?;
        return if ready {
            Ok(())
        } else {
            Err(audit_owner::HealthFailed.into())
        };
    }
    if matches!(cli.command, Commands::Onboard) {
        let diagnosis = onboarding::diagnose(cli.config.as_deref());
        print(diagnosis.report, cli.json)?;
        return match diagnosis.failure {
            Some(error) => Err(error.into()),
            None => Ok(()),
        };
    }
    if let Commands::Client(ClientCommand::Preview { client }) = &cli.command {
        return print(
            client_preview::preview(cli.config.as_deref(), client)?,
            cli.json,
        );
    }
    if matches!(cli.command, Commands::Init) {
        let target = cli.config.unwrap_or_else(|| PathBuf::from("anvilyn.toml"));
        initialize(&target)?;
        return print(
            json!({"initialized":true,"config":target,"read_only":true}),
            cli.json,
        );
    }
    if matches!(cli.command, Commands::Doctor) {
        let diagnosis = doctor::diagnose(load(cli.config.as_deref()));
        print(diagnosis.report, cli.json)?;
        return match diagnosis.failure {
            Some(error) => Err(error.into()),
            None => Ok(()),
        };
    }
    if let Commands::Policy(PolicyCommand::Simulate { workflow }) = &cli.command {
        let report = simulation::run(cli.config.as_deref(), workflow)?;
        let denied = report.summary.denied > 0;
        print(serde_json::to_value(report)?, cli.json)?;
        return if denied {
            Err(Error::Denied("simulated capability requests were denied".into()).into())
        } else {
            Ok(())
        };
    }
    let detailed_context = matches!(&cli.command, Commands::Context { command: Some(_) });
    let verifying_context = matches!(
        &cli.command,
        Commands::Context {
            command: Some(ContextCommand::Verify { .. })
        }
    );
    let config = if detailed_context {
        Config::load(cli.config.as_deref().unwrap_or(Path::new("anvilyn.toml")))?
    } else {
        load(cli.config.as_deref())?
    };
    if matches!(cli.command, Commands::Config(ConfigCommand::Show)) {
        return print(serde_json::to_value(config)?, cli.json);
    }
    if let Commands::Security(command) = &cli.command {
        let policy = anvilyn_policy::Policy::new(&config)?;
        let value = match command {
            SecurityCommand::Inspect => {
                let tools = anvilyn_core::TOOLS.iter().map(|operation| {
                    json!({"operation":operation,"authorization":policy.explain_capability(operation)})
                }).collect::<Vec<_>>();
                json!({"schema_version":1,"scope":"configured_capability_policy","tools":tools,
                    "mcp_file_write":false,"mcp_network":false,"mcp_shell":false,
                    "not_implemented":["agent_registry","pending_approvals","executable_plugins"],
                    "limitation":"Does not inspect running clients, OS sandboxing, resource access or audit readiness."})
            }
            SecurityCommand::Explain { operation } => {
                let known = anvilyn_core::TOOLS
                    .iter()
                    .find(|name| **name == operation)
                    .copied();
                json!({"schema_version":1,"scope":"capability_gate_only","operation":known,
                    "authorization":policy.explain_capability(operation)})
            }
        };
        return print(value, cli.json);
    }
    let runtime = Arc::new(Runtime::new(config)?);
    if matches!(cli.command, Commands::Start | Commands::Mcp) {
        return serve(runtime).await;
    }
    let result: anvilyn_core::Result<Value> = match cli.command {
        Commands::Status => Ok(
            json!({"health":runtime.health(),"scope":"this local runtime initialization","daemon":false}),
        ),
        Commands::Inspect => runtime.invoke("project_inspect", json!({})),
        Commands::Context { command: None } => runtime.invoke("project_context", json!({})),
        Commands::Context {
            command: Some(command),
        } => owner_operation(&runtime, "project_context", || {
            context_planning::run(&runtime.policy, &command)
        }),
        Commands::Audit {
            limit,
            command: None,
        } => runtime.invoke("audit_recent", json!({"limit":limit})),
        Commands::Skills(Skills::List) => runtime.invoke("skills_list", json!({})),
        Commands::Skills(Skills::Validate) => runtime.invoke("skills_validate", json!({})),
        Commands::Skills(Skills::Inspect { name }) => {
            owner_operation(&runtime, "skills_inspect", || {
                anvilyn_skills::inspect(&runtime.policy, &name)
            })
        }
        Commands::Skills(Skills::Updates { source }) => {
            owner_operation(&runtime, "skills_updates", || match source {
                Some(source) => anvilyn_skills::updates_from_local(&runtime.policy, &source),
                None => anvilyn_skills::updates(&runtime.policy),
            })
        }
        Commands::Skills(Skills::Install {
            source,
            allow_write,
            git,
            revision,
            allow_network,
        }) => owner_operation(&runtime, "skills_install", || {
            if git {
                let revision = revision.ok_or_else(|| {
                    Error::InvalidInput(
                        "Git install requires --revision with an immutable 40-character pin".into(),
                    )
                })?;
                anvilyn_skills::install_git(
                    &runtime.policy,
                    &source,
                    &revision,
                    allow_write,
                    allow_network,
                )
            } else {
                anvilyn_skills::install_local(&runtime.policy, Path::new(&source), allow_write)
            }
        }),
        _ => Err(Error::InvalidInput("unsupported command".into())),
    };
    let shutdown = runtime.shutdown();
    let value = result?;
    shutdown?;
    let stale = verifying_context && value["all_fresh"] == false;
    print(value, cli.json)?;
    if stale {
        Err(context_planning::SourcesNotFresh.into())
    } else {
        Ok(())
    }
}
fn owner_operation(
    runtime: &Runtime,
    name: &str,
    operation: impl FnOnce() -> anvilyn_core::Result<Value>,
) -> anvilyn_core::Result<Value> {
    use anvilyn_audit::Outcome;
    runtime.audit.record(name, Outcome::Started, 0)?;
    let result = operation();
    let outcome = match &result {
        Ok(_) => Outcome::Success,
        Err(Error::Denied(_)) => Outcome::Denied,
        Err(Error::InvalidInput(_)) => Outcome::Invalid,
        Err(_) => Outcome::Error,
    };
    runtime.audit.record(name, outcome, 0)?;
    result
}
fn initialize(path: &Path) -> anvilyn_core::Result<()> {
    let config = Config::default();
    let text = toml::to_string_pretty(&config)
        .map_err(|_| Error::Config("cannot serialize defaults".into()))?;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .map_err(|_| Error::Config("init refuses to overwrite an existing configuration".into()))?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    Ok(())
}
fn load(path: Option<&Path>) -> anvilyn_core::Result<Config> {
    match path {
        Some(path) => Config::load(path),
        None => match std::fs::symlink_metadata("anvilyn.toml") {
            Ok(_) => Config::load(Path::new("anvilyn.toml")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                Config::default_at(&std::env::current_dir()?)
            }
            Err(e) => Err(e.into()),
        },
    }
}
fn print(value: Value, compact: bool) -> anyhow::Result<()> {
    let stdout = std::io::stdout();
    let mut output = stdout.lock();
    if compact {
        serde_json::to_writer(&mut output, &value)?;
    } else {
        serde_json::to_writer_pretty(&mut output, &value)?;
    }
    writeln!(output)?;
    Ok(())
}
async fn serve(runtime: Arc<Runtime>) -> anyhow::Result<()> {
    use rmcp::{
        ServiceExt,
        service::ServerInitializeError,
        transport::{async_rw::AsyncRwTransport, stdio_pipes},
    };
    let server = AnvilynServer::new(runtime.clone());
    let (reader, writer) = stdio_pipes();
    let transport = AsyncRwTransport::new_server(reader, writer).with_max_line_length(64 * 1024);
    let signal = shutdown_signal();
    tokio::pin!(signal);
    tracing::info!(target:"anvilyn_cli","MCP runtime ready");
    let initialized = tokio::select! {
        result=tokio::time::timeout(Duration::from_secs(30),server.serve(transport))=>Some(result),
        _=&mut signal=>None,
    };
    let result = match initialized {
        None => Ok(()),
        Some(Ok(Err(ServerInitializeError::ConnectionClosed(_)))) => Ok(()),
        Some(Ok(Err(_))) => Err(anyhow::anyhow!("MCP initialization failed")),
        Some(Err(_)) => Err(anyhow::anyhow!("MCP initialization timed out")),
        Some(Ok(Ok(service))) => {
            let cancel = service.cancellation_token();
            let waiting = service.waiting();
            tokio::pin!(waiting);
            tokio::select! {
                result=&mut waiting=>result.map(|_|()).map_err(|_|anyhow::anyhow!("MCP worker failed")),
                _=&mut signal=>{
                    cancel.cancel();
                    tokio::time::timeout(Duration::from_secs(5),&mut waiting).await
                        .map_err(|_|anyhow::anyhow!("MCP shutdown timed out"))?
                        .map(|_|()).map_err(|_|anyhow::anyhow!("MCP worker failed"))
                }
            }
        }
    };
    let shutdown = runtime.shutdown();
    result?;
    shutdown?;
    Ok(())
}
#[cfg(unix)]
fn shutdown_signal() -> impl std::future::Future<Output = ()> {
    let terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate());
    async move {
        if let Ok(mut terminate) = terminate {
            tokio::select! {_=tokio::signal::ctrl_c()=>{},_=terminate.recv()=>{}};
        } else {
            let _ = tokio::signal::ctrl_c().await;
        }
    }
}
#[cfg(not(unix))]
async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}
