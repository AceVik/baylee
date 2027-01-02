//! Two compile-time fallbacks, the Windows icon resource, and the stack
//! Windows on Arm's software rasteriser needs (`stack_for_warp`).
//!
//! On a phone there is no environment: an app started by `am start` or by a
//! tap on an icon inherits nothing, so `BAYLEE_GATEWAY` and
//! `BAYLEE_DEV_CONTROL` cannot be read at runtime there and are baked in by
//! `option_env!` instead (`settings::gateway_url`, `devctl::baked_port`).
//!
//! `option_env!` reads the variable **when the crate is compiled**, and cargo
//! does not know that — without the lines below, changing the gateway address
//! and rebuilding would hand the phone the address from two days ago, with
//! nothing anywhere saying so. Only for the two targets that need it: a
//! desktop build that declared the same dependency would recompile the whole
//! client every time somebody exported `BAYLEE_GATEWAY` to *run* it.
//!
//! On Windows the client's executable (`baylee-runtime.exe` in a package)
//! carries the icon as resource 1: Explorer shows it, and `window_icon.rs`
//! loads it for the title bar and the taskbar button. An executable without
//! one shows Windows' generic icon, which is what 0.1.0-beta.3 did (owner,
//! 08.10.2026). `winresource` is a build-dependency only on a Windows *host*
//! (Cargo evaluates a build-dependency's `cfg` for the machine the build
//! script runs on), so it is named only there; the shipped executables are
//! built on Windows (`client-packages.yml`), and the launcher's `build.rs`
//! (`baylee-update`) does the same for `baylee-launch.exe`.

fn main() {
    println!("cargo::rerun-if-env-changed=BAYLEE_RELEASE_BUILD");
    println!("cargo::rerun-if-env-changed=BAYLEE_STAGING_VERSION");
    println!("cargo::rerun-if-env-changed=BAYLEE_STAGING_PUBLIC");
    let staging = std::env::var("BAYLEE_STAGING_VERSION").ok();
    assert_eq!(
        staging.is_some(),
        std::env::var_os("BAYLEE_STAGING_PUBLIC").is_some(),
        "a staging build needs its public key and version together"
    );
    let harness = std::env::var_os("CARGO_FEATURE_DEV_CONTROL").is_some();
    assert!(
        std::env::var("BAYLEE_RELEASE_BUILD").as_deref() != Ok("1")
            || (!harness && staging.is_none()),
        "a release cannot carry staging or dev-control"
    );
    if let Some(version) = staging {
        assert_eq!(
            version.ends_with(".dev-control"),
            harness,
            "wrong staging harness stamp"
        );
    }
    println!("cargo::rustc-check-cfg=cfg(baylee_mobile_pgo)");
    let target = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target == "android" || target == "ios" {
        println!("cargo::rerun-if-env-changed=BAYLEE_GATEWAY");
        println!("cargo::rerun-if-env-changed=BAYLEE_DEV_CONTROL");
    }
    if target == "windows" {
        icon();
    }
    let arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target == "windows" && arch == "aarch64" && env == "msvc" {
        stack_for_warp();
    }
}

/// Windows on Arm without a GPU driver (a VM, 04.12.2026) draws through WARP,
/// the "Microsoft Basic Render Driver", and WARP overflowed its threads'
/// stacks in a whole game: threads it starts itself, which take the size the
/// executable's header names because they name none, as no Rust thread does
/// (std names 2 MiB). Measured on the owner's Windows 11 on Arm VM, the
/// training's game scene: the header's 1 MiB ran over after about 23 s, 8 MiB
/// after about 45 s, 64 MiB not in 16 minutes. So the renderer's executable
/// names 64 MiB. It is reserved address space, committed a page at a time as
/// a thread goes deeper. Only this target and only this binary: no other
/// target was seen to run over, and the client's other programs draw nothing.
fn stack_for_warp() {
    println!("cargo::rustc-link-arg-bin=baylee-client=/STACK:67108864");
}

#[cfg(windows)]
fn icon() {
    let ico = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/installers/windows/baylee.ico"
    );
    println!("cargo::rerun-if-changed={ico}");
    println!("cargo::rerun-if-changed=build.rs");
    let mut resource = winresource::WindowsResource::new();
    // Ordinal 1: Explorer's choice, and `window_icon::RESOURCE`.
    resource.set_icon(ico);
    // Task Manager and the taskbar's menu name a program by these.
    resource.set("FileDescription", "Baylee");
    resource.set("ProductName", "Baylee");
    if let Err(err) = resource.compile() {
        panic!("could not embed the Windows icon ({ico}): {err}");
    }
}

#[cfg(not(windows))]
fn icon() {
    println!(
        "cargo::warning=baylee-client: a Windows build from a non-Windows host carries no icon resource"
    );
}
