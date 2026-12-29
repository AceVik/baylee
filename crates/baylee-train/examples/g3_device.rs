//! Measure the installed G3 export offline, without opening a game or a seat.

use anyhow::{Context as _, ensure};
use baylee_cards_pool as _;
use baylee_driver::{AcceleratorKind, HardwareConfig};
use baylee_train::netplay4::{BatchLimits4, BatchedNet4, CatalogPolicy4};
use std::path::Path;

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let path = args.next().context("expected G3 directory")?;
    let depth = args.next().context("expected decision depth")?;
    let depth = depth.to_str().context("invalid depth")?.parse::<u8>()?;
    let report = args.next();
    ensure!(
        args.next().is_none(),
        "usage: g3_device DIRECTORY DEPTH [REPORT]"
    );
    let hardware = HardwareConfig {
        accelerator: AcceleratorKind::Auto,
        ..HardwareConfig::default()
    };
    let winner = BatchedNet4::benchmark_g3(
        Path::new(&path),
        BatchLimits4::for_rows(1),
        CatalogPolicy4::Exact,
        &hardware,
        1,
        depth,
    )?;
    let result = serde_json::json!({
        "depth": depth,
        "selected": winner.target,
        "measured": winner.measured,
        "rejected": winner.rejected,
    });
    // Vendor libraries may also write diagnostics to stdout. Keep the
    // machine-readable receipt independent of their output when requested.
    if let Some(report) = report {
        let file = std::fs::File::create_new(report)?;
        serde_json::to_writer_pretty(file, &result)?;
    } else {
        println!("{}", serde_json::to_string_pretty(&result)?);
    }
    Ok(())
}
