//! Validate the ELF files independently of the APK's ZIP alignment. Both
//! the LOAD segments and the ZIP offsets must suit a 16 KiB page device.
use super::{ABI, MIN_API, Package, Sdk, checked};
use anyhow::{Context, Result, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
};

const CXX: &str = "libc++_shared.so";
const JNI: &str = "libbaylee_client_android.so";

pub(super) fn stage(sdk: &Sdk, input: &Package<'_>) -> Result<PathBuf> {
    let relative = Path::new("lib").join(ABI);
    let dir = input.work.join(&relative);
    fs::create_dir_all(&dir)?;
    let client = dir.join(JNI);
    // Keep the original with its debug information for symbolication.
    checked(
        sdk.command(sdk.llvm.join("bin/llvm-strip"))
            .args(["--strip-debug", "-o"])
            .arg(&client)
            .arg(input.binary),
    )?;
    let sysroot = sdk.llvm.join("sysroot/usr/lib/aarch64-linux-android");
    if inspect(sdk, &client, &sysroot)? {
        let cxx = dir.join(CXX);
        fs::copy(sysroot.join(CXX), &cxx).context("copying the NDK C++ runtime")?;
        ensure!(
            !inspect(sdk, &cxx, &sysroot)?,
            "recursive C++ runtime dependency"
        );
    }
    Ok(relative)
}

fn inspect(sdk: &Sdk, path: &Path, sysroot: &Path) -> Result<bool> {
    let report = checked(
        sdk.command(sdk.llvm.join("bin/llvm-readelf"))
            .args(["--wide", "-h", "-l", "-d", "--dyn-syms"])
            .arg(path),
    )?;
    if path.ends_with(JNI) {
        ensure!(
            report
                .lines()
                .any(|line| line.split_whitespace().next_back()
                    == Some("ANativeActivity_onCreate")
                    && !line.contains(" UND ")),
            "the Android client lacks its NativeActivity entry point"
        );
    }
    let platform = sysroot.join(MIN_API);
    needs_cxx(&report, |lib| platform.join(lib).is_file())
        .with_context(|| format!("checking {}", path.display()))
}

fn needs_cxx(report: &str, is_platform: impl Fn(&str) -> bool) -> Result<bool> {
    let mut load = false;
    let mut shared = false;
    let mut arm64 = false;
    let mut cxx = false;
    for line in report.lines() {
        let mut fields = line.split_whitespace();
        match fields.next() {
            Some("Type:") => shared = fields.next() == Some("DYN"),
            Some("Machine:") => arm64 = fields.next() == Some("AArch64"),
            Some("LOAD") => {
                let align = fields
                    .next_back()
                    .and_then(|n| n.strip_prefix("0x"))
                    .and_then(|n| u64::from_str_radix(n, 16).ok());
                ensure!(
                    align.is_some_and(|n| n >= 16_384 && n.is_power_of_two()),
                    "ELF segment lacks 16 KiB alignment (link with -Wl,-z,max-page-size=16384)"
                );
                load = true;
            }
            _ if line.contains("(NEEDED)") => {
                let (_, name) = line.split_once('[').context("missing library name")?;
                let lib = name
                    .trim()
                    .strip_suffix(']')
                    .context("malformed library name")?;
                if lib == CXX {
                    cxx = true;
                } else {
                    ensure!(
                        lib.starts_with("lib")
                            && Path::new(lib).extension().is_some_and(|ext| ext == "so")
                            && !lib.contains(['/', '\\'])
                            && is_platform(lib),
                        "unpackaged Android API {MIN_API} dependency {lib}"
                    );
                }
            }
            _ => {}
        }
    }
    ensure!(
        load && arm64 && shared,
        "expected an Android arm64 shared library"
    );
    Ok(cxx)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ELF: &str = "Type: DYN (Shared object file)\nMachine: AArch64\n  LOAD 0x0 R E 0x4000\n 0x1 (NEEDED) Shared library: [liblog.so]\n";

    #[test]
    fn only_a_needed_ndk_runtime_is_added() {
        let available = |name: &str| name == "liblog.so";
        assert!(!needs_cxx(ELF, available).unwrap());
        let plus = format!("{ELF} 0x1 (NEEDED) Shared library: [libc++_shared.so]");
        assert!(needs_cxx(&plus, available).unwrap());
        assert!(needs_cxx(&plus, |_| false).is_err());
    }

    #[test]
    fn reject_other_architectures_and_any_unaligned_segment() {
        assert!(needs_cxx("", |_| true).is_err());
        assert!(needs_cxx(&ELF.replace("AArch64", "X86-64"), |_| true).is_err());
        assert!(needs_cxx(&format!("{ELF} LOAD 0x0 RW 0x1000"), |_| true).is_err());
    }
}
