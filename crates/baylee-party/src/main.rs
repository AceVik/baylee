//! `baylee-party`: started by a host's client, never by hand.

#![forbid(unsafe_code)]
// A console of its own would open beside the game.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::process::ExitCode;

fn main() -> ExitCode {
    let ran = tokio::runtime::Builder::new_multi_thread()
        // What the network can make this program do costs two cores at most.
        .worker_threads(2)
        // Codes being made, and the pipes to the client.
        .max_blocking_threads(4)
        .enable_all()
        .build()
        .map(|runtime| {
            let ran = runtime.block_on(async {
                let Ok(engine) = baylee_party::Program::beside_this_one() else {
                    return false;
                };
                baylee_party::run(tokio::io::stdin(), tokio::io::stdout(), engine)
                    .await
                    .is_ok()
            });
            // A read of standard input that never returns is no reason to stay.
            runtime.shutdown_background();
            ran
        });
    if matches!(ran, Ok(true)) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
