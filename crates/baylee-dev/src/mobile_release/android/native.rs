//! Validate the ELF files independently of the APK's ZIP alignment. Both
//! the LOAD segments and the ZIP offsets must suit a 16 KiB page device.
use super::{ABI, MIN_API, Sdk, checked, dex};
use anyhow::{Context, Result, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
};

const CXX: &str = "libc++_shared.so";
const JNI: &str = "libbaylee_client_android.so";

pub(super) fn stage(sdk: &Sdk, work: &Path, binary: &Path) -> Result<PathBuf> {
    let relative = Path::new("lib").join(ABI);
    let dir = work.join(&relative);
    fs::create_dir_all(&dir)?;
    let client = dir.join(JNI);
    // Keep the original with its debug information for symbolication.
    checked(
        sdk.command(sdk.llvm.join("bin/llvm-strip"))
            .args(["--strip-debug", "-o"])
            .arg(&client)
            .arg(binary),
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
        let missing = missing(&report);
        ensure!(
            missing.is_empty(),
            "the Android client lacks what Android calls in it: {missing:?}"
        );
    }
    let platform = sysroot.join(MIN_API);
    needs_cxx(&report, |lib| platform.join(lib).is_file())
        .with_context(|| format!("checking {}", path.display()))
}

/// The functions Android looks for in the library and does not find: where
/// `NativeActivity` begins, and what its class here leaves to native code.
/// Without one of the latter the app would end the moment Android calls it.
fn missing(report: &str) -> Vec<String> {
    let class = dex::CLASS.replace('.', "_");
    // The listener is dormant until the client links the seal. As soon as
    // one callback is linked, Android must be able to call all five.
    let listener = format!("Java_{}_", dex::BIOMETRIC_CLASS.replace('.', "_"));
    let linked = report.contains(&listener);
    std::iter::once("ANativeActivity_onCreate".to_owned())
        .chain(dex::NATIVE.map(|method| format!("Java_{class}_{method}")))
        .chain(
            dex::BIOMETRIC_NATIVE
                .into_iter()
                .filter(|_| linked)
                .map(|method| format!("{listener}{method}")),
        )
        .filter(|name| {
            !report.lines().any(|line| {
                line.split_whitespace().next_back() == Some(name) && !line.contains(" UND ")
            })
        })
        .collect()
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
    fn every_function_android_calls_has_to_be_in_the_library() {
        let symbols = [
            "ANativeActivity_onCreate",
            "Java_app_baylee_client_BayleeActivity_onActivityResult",
            "Java_app_baylee_client_BayleeActivity_onCreate",
            "Java_app_baylee_client_BayleeActivity_onDestroy",
            "Java_app_baylee_client_BayleeActivity_onNewIntent",
            "Java_app_baylee_client_BayleeActivity_onTrimMemory",
        ];
        let line =
            |name: &str, place: &str| format!("  7: 0 4 FUNC GLOBAL DEFAULT {place} {name}\n");
        let whole: String = symbols.iter().map(|name| line(name, "14")).collect();
        assert!(missing(&whole).is_empty());
        let callbacks = dex::BIOMETRIC_NATIVE
            .map(|name| format!("Java_app_baylee_client_BayleeBiometric_{name}"));
        let linked = whole.clone()
            + &callbacks
                .iter()
                .map(|name| line(name, "14"))
                .collect::<String>();
        assert!(missing(&linked).is_empty());
        for callback in callbacks {
            assert_eq!(
                missing(&linked.replace(&line(&callback, "14"), "")),
                [callback]
            );
        }
        for name in symbols {
            assert_eq!(missing(&whole.replace(&line(name, "14"), "")), [name]);
            let asked_for = whole.replace(&line(name, "14"), &line(name, "UND"));
            assert_eq!(missing(&asked_for), [name]);
        }
    }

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
