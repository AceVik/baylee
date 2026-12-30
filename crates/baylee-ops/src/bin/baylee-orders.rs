//! `baylee-orders`: see `baylee_ops::orders`.
use std::process::ExitCode;

#[cfg(unix)]
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = baylee_ops::orders::main(&args);
    ExitCode::from(u8::try_from(code).unwrap_or(1))
}

/// It belongs to systemd.
#[cfg(not(unix))]
fn main() -> ExitCode {
    ExitCode::FAILURE
}
