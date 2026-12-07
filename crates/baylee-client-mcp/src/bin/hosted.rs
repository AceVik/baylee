//! Run one Gateway-authorized MCP seat from a private stdin bootstrap.
#![forbid(unsafe_code)]

#[cfg(any(unix, windows))]
use baylee_cards_pool as _;

#[cfg(any(unix, windows))]
#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() {
    use baylee_client_mcp::seat::hosted;
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    let result = match arguments.as_slice() {
        [] => hosted::run_from_stdin().await,
        [mode] if mode == "--supervised" => hosted::run_supervised().await,
        [mode] if mode == "--ranked" => hosted::run_ranked().await,
        _ => Err("Usage: baylee-mcp-seat-host [--supervised | --ranked]"),
    };
    if let Err(message) = result {
        eprintln!("{message}");
        std::process::exit(1);
    }
}

#[cfg(not(any(unix, windows)))]
fn main() {
    eprintln!("The hosted seat worker requires a native target.");
    std::process::exit(1);
}
