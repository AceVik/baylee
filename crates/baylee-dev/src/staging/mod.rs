//! `cargo dev staging`: a commit onto the staging machine within minutes
//! (`docs/staging.md`).
//!
//! ```text
//! cargo dev staging push [--force]   the committed HEAD, built, sent, deployed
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
mod push;
mod queue;
mod remote;
mod status;

use anyhow::Result;
use clap::Subcommand;

#[derive(Subcommand)]
pub enum Staging {
    /// Builds the committed HEAD and deploys it to the staging machine.
    Push {
        /// End open games there instead of waiting for them.
        #[arg(long)]
        force: bool,
    },
    /// Prints the staging key's public half, as `server-release-keys` lists
    /// it; makes the key on the builder where there is none.
    Key,
    /// What the staging machine runs and has staged, and the last push.
    Status,
}

pub fn run(which: &Staging) -> Result<i32> {
    let hosts = hosts::Hosts::read()?;
    match which {
        Staging::Push { force } => push::push(&hosts, *force),
        Staging::Key => push::key(&hosts),
        Staging::Status => status::status(&hosts),
    }
}
