//! Run one Gateway-authorized MCP seat from a private stdin bootstrap.
#![forbid(unsafe_code)]

#[cfg(any(unix, windows))]
use baylee_cards_pool as _;

#[cfg(any(unix, windows))]
#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() {
    if let Err(message) = baylee_client_mcp::seat::hosted::run_from_stdin().await {
        eprintln!("{message}");
        std::process::exit(1);
    }
}

#[cfg(not(any(unix, windows)))]
fn main() {
    eprintln!("The hosted seat worker requires a native target.");
    std::process::exit(1);
}
