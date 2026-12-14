//! Link the embedded decoder's ARM64 lookup tables inside the Android library.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android")
        && std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("aarch64")
    {
        // rav1d's NEON routines address dav1d_* tables with ADRP/ADD. They must
        // bind to this cdylib's own definitions for those PC-relative offsets
        // to be valid. This leaves Android's exported entry points visible.
        println!("cargo::rustc-link-arg-cdylib=-Wl,-Bsymbolic");
    }
}
