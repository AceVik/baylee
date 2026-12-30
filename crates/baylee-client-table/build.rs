//! A compile-time fallback the table's settings read on a phone.
//!
//! On a phone there is no environment: an app started by `am start` or by a
//! tap on an icon inherits nothing, so `BAYLEE_GATEWAY` cannot be read at
//! runtime there and is baked in by `option_env!` instead
//! (`settings::gateway_url`).
//!
//! `option_env!` reads the variable **when the crate is compiled**, and cargo
//! does not know that — without the line below, changing the gateway address
//! and rebuilding would hand the phone the address from two days ago, with
//! nothing anywhere saying so. Only for the two targets that need it: a
//! desktop build that declared the same dependency would recompile the whole
//! table every time somebody exported `BAYLEE_GATEWAY` to *run* it. The
//! binary's own `build.rs` (`baylee-client`) does the same for
//! `BAYLEE_DEV_CONTROL`.

fn main() {
    // The artwork revision can follow the client. A release built before
    // the manifest exists draws the ordinary table on every plane.
    println!("cargo::rerun-if-changed=../../media");
    let pins = std::path::Path::new("../../media/planes.tsv");
    let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo output"));
    let contents = if pins.exists() {
        std::fs::read_to_string(pins).expect("plane artwork manifest")
    } else {
        String::new()
    };
    std::fs::write(output.join("planes.tsv"), contents).expect("stage plane manifest");
    let target = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target == "android" || target == "ios" {
        println!("cargo::rerun-if-env-changed=BAYLEE_GATEWAY");
    }
}
