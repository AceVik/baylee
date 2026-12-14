//! Native development tools, independent of the game engine and renderer.
mod art;
mod colab_seal;
mod forge;
mod gpu_launch;
mod h2b_launch;
mod highlander;
mod hooks;
mod installers;
mod gate_play;
mod k2_collect;
mod package;
mod perf;
mod pgo;
mod prints;
mod recording;
mod release;
mod shell;
mod site;
mod stream_pack;

use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(about = "Baylee's native development tools", version)]
struct Cli {
    /// Repository checkout to operate on (the launcher supplies its own root).
    #[arg(long)]
    root: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Compare the European Highlander council's current bans with this checkout.
    Highlander,
    /// Resolve exact-edition German print IDs for the frozen Tower palette.
    Prints(prints::Args),
    /// Capture and inspect dev-control recordings (GIF, WebP, contact sheets).
    #[command(disable_help_flag = true)]
    Recording {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Drive and inspect an isolated development client.
    #[command(disable_help_flag = true)]
    Shell {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Verify CI provenance, release assets and Windows icons.
    #[command(disable_help_flag = true)]
    Release {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Pack a built client into its release archive and installers.
    #[command(disable_help_flag = true)]
    Package {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Build native installer artwork and disk images.
    #[command(disable_help_flag = true)]
    Installers {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Generate and check website data, stamps and private Impressum blobs.
    #[command(disable_help_flag = true)]
    Site {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Read external adventure saves and resolve deck printing choices.
    #[command(disable_help_flag = true)]
    Forge {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Build original scene assets and the pinned orchestra sample bank.
    #[command(disable_help_flag = true)]
    Art {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Seal the `colab` rclone remote to an age recipient (prints only the armored ciphertext).
    ColabSeal(colab_seal::Args),
    /// Claude's card-test debt bookkeeping hooks.
    #[command(disable_help_flag = true)]
    Hooks {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Read what a profiler exported: sum a GPU trace per process and channel.
    #[command(disable_help_flag = true)]
    Perf {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Cut a training dataset into stratified, checksummed shards for streaming to a Colab runtime.
    #[command(disable_help_flag = true)]
    StreamPack {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Launch, watch and delete a fit VM on GCP (G4): `--job h2b|k2-learner`, kit upload, sealed Drive access.
    #[command(disable_help_flag = true)]
    GpuLaunch {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// The old spelling of `gpu-launch --job h2b`.
    #[command(disable_help_flag = true)]
    H2bLaunch {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Build from a profile of this checkout and prove it plays the same games.
    #[command(disable_help_flag = true)]
    Pgo {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Mirror-pair play gate: eval4 chunks of nets against the house, resumable (the H2 play gate's flags, other seeds).
    #[command(name = "gate-play", disable_help_flag = true)]
    GatePlay {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Kritiker 2 collection control: blocks of eval4 games, resumable, filed on Drive.
    #[command(name = "k2-collect", disable_help_flag = true)]
    K2Collect {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
}

fn checkout(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .find(|path| {
            path.join("Cargo.toml").is_file()
                && path.join("crates/baylee-core/Cargo.toml").is_file()
        })
        .map(Path::to_owned)
}

fn main() -> anyhow::Result<()> {
    // `cargo` starts this in rustc's place during a profile-guided build.
    if let Some(code) = baylee_pgo::wrap_rustc() {
        std::process::exit(code);
    }
    let cli = Cli::parse();
    let root = cli
        .root
        .or_else(|| std::env::current_dir().ok().and_then(|cwd| checkout(&cwd)))
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .and_then(Path::parent)
                .expect("baylee-tools lives in crates/baylee-tools")
                .to_owned()
        });
    let root = root.as_path();
    let result = match cli.command {
        Command::Highlander => highlander::run(root),
        Command::Recording { args } => recording::run(root, &args),
        Command::Shell { args } => shell::run(root, &args),
        Command::Release { args } => release::run(root, &args),
        Command::Package { args } => package::run(root, &args),
        Command::Installers { args } => installers::run(root, &args),
        Command::Site { args } => site::run(root, &args),
        Command::Forge { args } => forge::run(root, &args),
        Command::Prints(args) => prints::run(&args),
        Command::Art { args } => art::run(root, &args),
        Command::ColabSeal(args) => colab_seal::run(&args),
        Command::Hooks { args } => hooks::run(root, &args),
        Command::Perf { args } => perf::run(root, &args),
        Command::StreamPack { args } => stream_pack::run(root, &args),
        Command::GpuLaunch { args } => gpu_launch::run(root, &args),
        Command::H2bLaunch { args } => gpu_launch::run_h2b(root, &args),
        Command::Pgo { args } => pgo::run(root, &args),
        Command::GatePlay { args } => gate_play::run(&args),
        Command::K2Collect { args } => k2_collect::run(root, &args),
    };
    if let Err(error) = &result
        && let Some(cli_error) = error.downcast_ref::<clap::Error>()
    {
        cli_error.exit();
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_checkout_does_not_consume_child_flags() {
        let cli = Cli::try_parse_from([
            "baylee-tools",
            "--root",
            "/selected/checkout",
            "recording",
            "status",
            "--port",
            "29234",
        ])
        .unwrap();
        assert_eq!(cli.root, Some(PathBuf::from("/selected/checkout")));
        let Command::Recording { args } = cli.command else {
            panic!("wrong command");
        };
        assert_eq!(args, ["status", "--port", "29234"]);
    }

    #[test]
    fn default_checkout_is_the_callers_nearest_baylee_workspace() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("other checkout");
        std::fs::create_dir_all(root.join("crates/baylee-core")).unwrap();
        std::fs::write(root.join("Cargo.toml"), "[workspace]").unwrap();
        std::fs::write(root.join("crates/baylee-core/Cargo.toml"), "[package]").unwrap();
        let cwd = root.join("nested/work");
        std::fs::create_dir_all(&cwd).unwrap();
        assert_eq!(checkout(&cwd), Some(root));
        assert_eq!(checkout(dir.path()), None);
    }
}
