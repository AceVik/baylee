//! `cargo dev staging`: a commit onto the staging machine within minutes
//! (`docs/staging.md`).
//!
//! ```text
//! cargo dev staging push [--force] [--client | --client-only] [--harness]
//! cargo dev staging client [--harness]   install and open the newest staging client
//! cargo dev staging key              the staging key's public half
//! cargo dev staging status           what runs there, and the last push
//! ```
//!
//! Two machines, named in a file outside the repository ([`hosts`]): the
//! builder has the processors and a warm target folder, the staging machine
//! is set up like a live server and only deploys. Neither knows the other:
//! every byte between them goes through this computer, over its own ssh.
//! What runs there is one program per call with its arguments ([`remote`]),
//! never a script; the steps with decisions of their own are programs of the
//! commit being pushed (`baylee-server-package quick`, `baylee-deploy stage`).
//!
//! What a command is asked for goes to stdout, and how it gets there to
//! stderr: `key`'s output is lines of a key file, which takes no others.
mod commits;
mod hosts;
mod install;
mod push;
mod queue;
mod remote;
mod review;
mod status;

use anyhow::Result;
use clap::Subcommand;

#[derive(Subcommand)]
pub enum Staging {
    /// Builds the committed HEAD and deploys it to the staging machine.
    Push(Push),
    /// Fetch, verify and open the newest desktop build for this machine.
    Client {
        /// Install the filming build beside Baylee Staging.
        #[arg(long)]
        harness: bool,
    },
    /// Prints the staging key's public half, as `server-release-keys` lists
    /// it; makes the key on the builder where there is none.
    Key,
    /// What the staging machine runs and has staged, and the last push.
    Status,
}

#[derive(clap::Args)]
#[allow(clippy::struct_excessive_bools)] // independent command-line switches
pub struct Push {
    /// End open games there instead of waiting for them.
    #[arg(long, conflicts_with = "client_only")]
    force: bool,
    /// Publish desktop packages as well as the servers.
    #[arg(long, group = "desktop")]
    client: bool,
    /// Publish only the desktop packages.
    #[arg(long, group = "desktop")]
    client_only: bool,
    /// Include dev-control in this staging client.
    #[arg(long, requires = "desktop")]
    harness: bool,
    /// Skip the local Apple Silicon package.
    #[arg(long, requires = "desktop")]
    no_mac: bool,
    /// Skip the builder's Linux x86-64 package.
    #[arg(long, requires = "desktop")]
    no_linux: bool,
}

pub fn run(which: &Staging) -> Result<i32> {
    match which {
        Staging::Push(options) => push::push(&hosts::Hosts::read()?, options),
        Staging::Client { harness } => install::open(hosts::client_pin()?, *harness),
        Staging::Key => push::key(&hosts::Hosts::read()?),
        Staging::Status => status::status(&hosts::Hosts::read()?),
    }
}

#[test]
fn filming_needs_a_client_and_client_only_cannot_force_a_deploy() {
    use clap::Parser as _;
    let push = |flags: &[&str]| {
        crate::Cli::try_parse_from(
            ["dev", "staging", "push"]
                .into_iter()
                .chain(flags.iter().copied()),
        )
    };
    assert!(push(&["--client", "--harness"]).is_ok());
    assert!(crate::Cli::try_parse_from(["dev", "staging", "client", "--harness"]).is_ok());
    assert!(push(&["--client-only", "--no-linux"]).is_ok());
    assert!(push(&["--harness"]).is_err());
    assert!(push(&["--client", "--client-only"]).is_err());
    assert!(push(&["--client-only", "--force"]).is_err());
}
