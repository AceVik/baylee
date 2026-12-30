//! Compile and link the `CryptoKit` bridge for a macOS target only.
use std::{env, io, path::PathBuf, process::Command};

fn main() -> io::Result<()> {
    // Build scripts run on the host even when targeting Android or wasm.
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return Ok(());
    }

    build()
}

fn build() -> io::Result<()> {
    let source = "src/macos/Enclave.swift";
    println!("cargo::rerun-if-changed={source}");
    println!("cargo::rerun-if-env-changed=MACOSX_DEPLOYMENT_TARGET");
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or_else(|| io::Error::other("OUT_DIR"))?);
    let arch = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("aarch64") => "arm64",
        Ok("x86_64") => "x86_64",
        _ => return Err(io::Error::other("unsupported macOS architecture")),
    };
    let version = env::var("MACOSX_DEPLOYMENT_TARGET").unwrap_or_else(|_| "11.0".into());
    let sdk = xcrun(&["--show-sdk-path"])?;
    let swiftc = xcrun(&["--find", "swiftc"])?;
    let status = Command::new(&swiftc)
        .args([
            "-parse-as-library",
            "-emit-library",
            "-static",
            "-O",
            "-warnings-as-errors",
        ])
        .arg("-target")
        .arg(format!("{arch}-apple-macosx{version}"))
        .arg("-sdk")
        .arg(&sdk)
        .arg("-module-cache-path")
        .arg(out.join("modules"))
        .args(["-module-name", "BayleeEnclave", source, "-o"])
        .arg(out.join("libBayleeEnclave.a"))
        .status()?;
    if !status.success() {
        return Err(io::Error::other(format!("swiftc {status}")));
    }
    // The object autolinks frameworks and Swift runtime stubs from the SDK.
    // Back-deployment support, when needed, is static in the selected toolchain.
    let usr = swiftc
        .ancestors()
        .nth(2)
        .ok_or_else(|| io::Error::other("swiftc path"))?;
    for path in [out, sdk.join("usr/lib/swift"), usr.join("lib/swift/macosx")] {
        println!("cargo::rustc-link-search=native={}", path.display());
    }
    println!("cargo::rustc-link-lib=static=BayleeEnclave");
    Ok(())
}

fn xcrun(args: &[&str]) -> io::Result<PathBuf> {
    let result = Command::new("xcrun")
        .args(["--sdk", "macosx"])
        .args(args)
        .output()?;
    if !result.status.success() {
        return Err(io::Error::other(
            String::from_utf8_lossy(&result.stderr).into_owned(),
        ));
    }
    Ok(PathBuf::from(
        String::from_utf8_lossy(&result.stdout).trim(),
    ))
}
