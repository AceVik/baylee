//! `baylee-seat ranked`: an AI account that plays Ranked
//! (`baylee_seat::ranked::cli`, `docs/llm-seat.md` §"The ranked runner"):
//! the runner's own flags, and this program's pilots, the house at a fair
//! level or a language model on its chain of access paths.

use super::ranked_league::{LeaguePilot, Machine, Setup as LeagueSetup};
use super::ranked_llm::{LlmPilot, Setup};
use baylee_account::ranked::ai::league::Provider;
use baylee_client_core::llmseat::keys::KeyStore;
use baylee_seat::ranked::cli::{self, RankedArgs};
use baylee_seat::ranked::{HousePilot, Pilot, league::Purse, mcp::McpPilot};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(clap::Args)]
pub struct RankedCommand {
    #[command(flatten)]
    ranked: RankedArgs,
    /// The house's level (`novice` … `expert`); never `seer`. Central's
    /// settings for the account must name it (`house:<level>`).
    #[arg(long, default_value = "expert", conflicts_with_all = ["profile", "mcp_profile"])]
    level: String,
    /// Or a language model: the settings file's profile the account plays,
    /// its `fallback` the chain of access paths to the same model and
    /// effort (`docs/llm-seat.md` §"The ranked runner"). Central's settings
    /// for the account must name it (`model:<profile>`).
    #[arg(long)]
    profile: Option<String>,
    /// Or an AI of the upper leagues, whose model, ways to it and
    /// substitutes Central names: this machine's file of what they need
    /// here (`docs/llm-seat.md` §"The AIs of the upper leagues"). Needs
    /// `--state`.
    #[arg(long, conflicts_with_all = ["level", "profile", "mcp_profile"], requires = "state")]
    league: Option<PathBuf>,
    /// The settings file the profile is read from [default:
    /// <state>/llm-seat.json].
    #[arg(long, requires = "profile")]
    config: Option<PathBuf>,
    /// The spend book every path's game is counted in [default:
    /// <state>/llm-spend.json].
    #[arg(long, requires = "profile")]
    ledger: Option<PathBuf>,
    /// Central's model profile name for an external MCP controller.
    #[arg(long, conflicts_with = "profile", requires_all = ["mcp_worker", "mcp_controller"])]
    mcp_profile: Option<String>,
    /// Absolute path of the installed Ranked MCP seat worker.
    #[arg(long, requires = "mcp_profile")]
    mcp_worker: Option<PathBuf>,
    /// Trusted local executable that reads the MCP invitation from stdin.
    #[arg(long, requires = "mcp_profile")]
    mcp_controller: Option<PathBuf>,
    /// An argument for the controller process only (repeatable; the worker
    /// and the environment are unchanged).
    #[arg(long, requires = "mcp_profile", allow_hyphen_values = true)]
    mcp_controller_arg: Vec<String>,
    /// The agent CLI that drives the seat (for example `codex`); the game
    /// record then names the model (needs `--mcp-declare-model`).
    #[arg(long, requires_all = ["mcp_profile", "mcp_declare_model"])]
    mcp_declare_tool: Option<String>,
    /// The model id the controller CLI runs (needs `--mcp-declare-tool`).
    #[arg(long, requires_all = ["mcp_profile", "mcp_declare_tool"])]
    mcp_declare_model: Option<String>,
    /// The reasoning effort the controller runs with (optional).
    #[arg(long, requires = "mcp_declare_tool")]
    mcp_declare_effort: Option<String>,
    /// The directory the league AIs of this machine share (`shared` in their
    /// `--league` file), where this AI plays under the same sign-in: its
    /// matches then take a place among theirs.
    #[arg(long, requires = "mcp_declare_tool")]
    mcp_places: Option<PathBuf>,
}

/// Builds the pilot and runs the runner with it.
pub async fn run(command: &RankedCommand, keys: Arc<dyn KeyStore>) -> anyhow::Result<()> {
    let args = &command.ranked;
    if let Some(league) = &command.league {
        let state = args
            .state
            .clone()
            .ok_or_else(|| anyhow::anyhow!("Missing --state"))?;
        let setup = LeagueSetup {
            machine: Machine::load(league)?,
            state,
            transcripts: args.transcripts_dir(),
            house_level: args.fallback_level.clone(),
        };
        return cli::run(args, Arc::new(LeaguePilot::new(setup, keys)?)).await;
    }
    let pilot: Arc<dyn Pilot> = match (&command.profile, &command.mcp_profile) {
        (Some(profile), _) => Arc::new(LlmPilot::new(
            &Setup {
                profile: profile.clone(),
                config: args.beneath(command.config.as_ref(), "llm-seat.json"),
                ledger: args.beneath(command.ledger.as_ref(), "llm-spend.json"),
                transcripts: args.transcripts_dir(),
                house_level: args.fallback_level.clone(),
            },
            keys,
        )?),
        (None, Some(profile)) => {
            let pilot = McpPilot::new(
                command
                    .mcp_worker
                    .clone()
                    .ok_or_else(|| anyhow::anyhow!("Missing --mcp-worker"))?,
                command
                    .mcp_controller
                    .clone()
                    .ok_or_else(|| anyhow::anyhow!("Missing --mcp-controller"))?,
                command.mcp_controller_arg.clone(),
                profile.clone(),
            )?;
            let pilot = match (&command.mcp_declare_tool, &command.mcp_declare_model) {
                (Some(tool), Some(model)) => {
                    pilot.declaring(tool, model, command.mcp_declare_effort.as_deref())?
                }
                _ => pilot,
            };
            Arc::new(match &command.mcp_places {
                Some(dir) => pilot.sharing(
                    Purse::open(dir)?,
                    signed_in(command.mcp_declare_tool.as_deref())?,
                ),
                None => pilot,
            })
        }
        (None, None) => Arc::new(HousePilot::new(&command.level)?),
    };
    cli::run(args, pilot).await
}

/// Whose sign-in the controller's program plays under.
fn signed_in(tool: Option<&str>) -> anyhow::Result<Provider> {
    match tool {
        Some("codex") => Ok(Provider::Openai),
        Some("claude") => Ok(Provider::Anthropic),
        _ => anyhow::bail!("--mcp-places knows the sign-ins of codex and claude"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser as _;

    #[derive(clap::Parser)]
    struct Wrap {
        #[command(flatten)]
        ranked: RankedCommand,
    }

    const BASE: [&str; 11] = [
        "x",
        "--account",
        "a",
        "--token-file",
        "/t",
        "--mcp-profile",
        "terra",
        "--mcp-worker",
        "/w",
        "--mcp-controller",
        "/c",
    ];

    fn parse(extra: &[&str]) -> Result<Wrap, clap::Error> {
        Wrap::try_parse_from(BASE.iter().chain(extra))
    }

    #[test]
    fn the_declare_flags_come_together_and_need_a_profile() {
        let ok = parse(&[
            "--mcp-declare-tool",
            "codex",
            "--mcp-declare-model",
            "gpt-6.1-terra",
            "--mcp-declare-effort",
            "low",
        ])
        .unwrap();
        assert_eq!(ok.ranked.mcp_declare_tool.as_deref(), Some("codex"));
        assert_eq!(ok.ranked.mcp_declare_effort.as_deref(), Some("low"));
        assert!(parse(&[]).unwrap().ranked.mcp_declare_tool.is_none());
        assert!(parse(&["--mcp-declare-tool", "codex"]).is_err());
        assert!(parse(&["--mcp-declare-model", "m"]).is_err());
        assert!(parse(&["--mcp-declare-effort", "low"]).is_err());
        assert!(parse(&["--mcp-places", "/shared"]).is_err());
        assert!(signed_in(Some("codex")).is_ok() && signed_in(Some("other")).is_err());
        assert!(
            Wrap::try_parse_from(["x", "--mcp-declare-tool", "c", "--mcp-declare-model", "m"])
                .is_err()
        );
    }
}
