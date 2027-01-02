//! Every start of this program that opens no window: a question, a refused argument, and
//! the helpers the client starts itself as.
use baylee_client_core::deployment::{self, Deployment};
use baylee_client_core::{say, say_err};
use baylee_update::question::{self, Question};
use baylee_update::staging;
use std::ffi::{OsStr, OsString};

mod arguments;
use arguments::Asked;

/// Does what this process was started for when that is not the game, and says so: `main`
/// then ends before the client opens, reads or writes anything of the player's.
#[must_use]
pub fn for_something_else() -> bool {
    let mut args: Vec<OsString> = std::env::args_os().skip(1).collect();
    // First of all: where this process reads and writes hangs on it, a helper's too.
    if staging::take(&mut args) || staging::STAMP.is_some() {
        deployment::choose(Deployment::Staging);
        baylee_keyring::stand_apart(Deployment::Staging.name());
    }
    match arguments::read(&args) {
        Asked::Start => {}
        Asked::Answer(question) => {
            baylee_client::console::join_callers();
            match question {
                Question::Help => say!("{}", arguments::HELP),
                Question::Version => say!(
                    "baylee-client {}",
                    staging::STAMP.unwrap_or(baylee_build::short())
                ),
            }
            return true;
        }
        Asked::Refuse(argument) => {
            baylee_client::console::join_callers();
            say_err!("baylee-client: unexpected argument {argument}; --help lists what it takes");
            std::process::exit(i32::from(question::REFUSED));
        }
    }
    if args == [arguments::CHECK_LOCAL_ENGINE] {
        if let Err(error) = baylee_local_host::check_engine() {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return true;
    }
    if mcp_if_requested(args) {
        return true;
    }
    // Network AVIFs are decoded by this executable started again as a
    // child. Neither helper opens the client, the updater or a window.
    if baylee_client::portraits::helper::helper_if_asked()
        || baylee_client::cosmetic_frames::helper_if_asked()
        || baylee_client::social::picture_helper_if_asked()
        || baylee_client::social::video_helper_if_asked()
    {
        return true;
    }
    // What the updater's first check is timed from.
    baylee_client::update::native::mark_start();
    // "Restart now" leaves this executable behind as a helper that starts
    // the client again once this one has ended; that process is nothing
    // else.
    baylee_client::update::native::helper_if_asked()
}

fn mcp_if_requested(args: Vec<OsString>) -> bool {
    let mut args = args.into_iter();
    let flag = args.next();
    let result = match flag.as_deref().and_then(OsStr::to_str) {
        Some(arguments::MCP_SEAT) => {
            mcp_argument(args).and_then(|id| baylee_client_mcp::seat::serve(&id))
        }
        #[cfg(feature = "dev-control")]
        Some(arguments::MCP_DEV) => mcp_argument(args)
            .and_then(|port| {
                port.parse()
                    .map_err(|_| "Specify a loopback fixture port.".into())
            })
            .and_then(baylee_client_mcp::dev::serve),
        _ => return false,
    };
    if let Err(message) = result {
        eprintln!("{message}");
        std::process::exit(1);
    }
    true
}

fn mcp_argument(mut args: impl Iterator<Item = OsString>) -> Result<String, String> {
    match (args.next(), args.next()) {
        (Some(arg), None) => arg
            .into_string()
            .map_err(|_| "Invalid MCP argument.".into()),
        _ => Err("Specify exactly one MCP argument.".into()),
    }
}
