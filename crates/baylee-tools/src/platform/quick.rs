//! The host can be a Mac while the product is an APK. Check the actual
//! build script with no tools on PATH, then look at the products present.
use anyhow::{Context, Result, ensure};
use regex::bytes::Regex;
use std::{
    env,
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
    process::Command,
    sync::LazyLock,
};

const ADAPTER: &str = "crates/baylee-quick";
const BUILD: &str = "src/macos/build.rs";
const TARGETS: [(&str, &str); 5] = [
    ("linux", "x86_64-unknown-linux-gnu"),
    ("windows", "x86_64-pc-windows-msvc"),
    ("android", "aarch64-linux-android"),
    ("unknown", "wasm32-unknown-unknown"),
    ("ios", "aarch64-apple-ios"),
];

pub(super) fn check(root: &Path) -> Result<()> {
    let dir = root.join(ADAPTER);
    let manifest: toml::Value = toml::from_str(&fs::read_to_string(dir.join("Cargo.toml"))?)?;
    ensure!(
        manifest["package"]["build"].as_str() == Some(BUILD),
        "Keep the device seal build step in src/macos"
    );
    let lib = fs::read_to_string(dir.join("src/lib.rs"))?;
    let script = fs::read_to_string(dir.join(BUILD))?;
    ensure!(
        script.contains(r#"if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos")"#),
        "Guard the device seal build by Cargo's target OS"
    );
    ensure!(
        lib.contains("#[cfg(target_os = \"macos\")]\nmod macos;"),
        "The Enclave module must be macOS only"
    );
    sources(&dir, &dir.join("src/macos"))?;
    probe(&dir)?;
    let target = env::var_os("CARGO_TARGET_DIR").map_or_else(|| root.join("target"), PathBuf::from);
    products(&target)?;
    let packages = target.join("package");
    if packages.is_dir() {
        for entry in fs::read_dir(packages)? {
            let path = entry?.path();
            let label = path.file_name().unwrap_or_default().to_string_lossy();
            if !label.contains("apple-darwin")
                && !label.contains("macos")
                && !label.ends_with(".dmg")
            {
                package(&path)?;
            }
        }
    }
    Ok(())
}

fn sources(dir: &Path, mac: &Path) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path == mac || entry.file_name() == "target" {
            continue;
        }
        if entry.file_type()?.is_dir() {
            sources(&path, mac)?;
        } else {
            ensure!(
                path.extension().is_none_or(|ext| ext != "swift"),
                "Swift outside src/macos: {}",
                path.display()
            );
            inspect(&path, File::open(&path)?)?;
        }
    }
    Ok(())
}

/// Rust runs the script on the host. Simulate Cargo on each foreign target
/// even on a clean checkout with no cross toolchain installed.
fn probe(dir: &Path) -> Result<()> {
    let temp = tempfile::tempdir()?;
    let exe = temp
        .path()
        .join(format!("check-build{}", env::consts::EXE_SUFFIX));
    let compiled = Command::new("rustc")
        .arg("--edition=2024")
        .arg(dir.join(BUILD))
        .arg("-o")
        .arg(&exe)
        .output()?;
    ensure!(
        compiled.status.success(),
        "Cannot check device seal build script: {}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    for (os, triple) in TARGETS {
        let out = temp.path().join(os);
        fs::create_dir(&out)?;
        let result = Command::new(&exe)
            .current_dir(dir)
            .env("PATH", &out)
            .env("OUT_DIR", &out)
            .env("CARGO_CFG_TARGET_OS", os)
            .env(
                "CARGO_CFG_TARGET_ARCH",
                triple.split('-').next().unwrap_or_default(),
            )
            .env("TARGET", triple)
            .output()?;
        ensure!(
            result.status.success()
                && result.stdout.is_empty()
                && result.stderr.is_empty()
                && fs::read_dir(&out)?.next().is_none(),
            "The device seal build script must do nothing for {triple}"
        );
    }
    Ok(())
}

fn children(dir: &Path) -> Result<Vec<PathBuf>> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    Ok(fs::read_dir(dir)?
        .map(|e| e.map(|e| e.path()))
        .collect::<std::io::Result<_>>()?)
}

fn products(target: &Path) -> Result<()> {
    let mut roots = children(target)?
        .into_iter()
        .filter(|dir| {
            let name = dir.file_name().unwrap_or_default().to_string_lossy();
            dir.is_dir() && name.contains('-') && !name.ends_with("-apple-darwin")
        })
        .collect::<Vec<_>>();
    if !cfg!(target_os = "macos") {
        roots.push(target.to_owned());
    }
    for root in roots {
        for profile in children(&root)? {
            // A library can be built only as a dependency, without a
            // top-level artefact or even a linked executable (cargo check).
            for file in children(&profile.join("deps"))? {
                if named(&file, "libbaylee_quick-") {
                    package(&file)?;
                }
            }
            for build in children(&profile.join("build"))? {
                if named(&build, "baylee-quick-") {
                    let output = build.join("output");
                    if output.is_file() {
                        ensure!(
                            fs::metadata(&output)?.len() == 0,
                            "Unexpected link instructions in {}",
                            output.display()
                        );
                    }
                    for file in children(&build.join("out"))? {
                        package(&file)?;
                    }
                }
            }
            // Cargo puts the script executable, its run, and the library
            // under separate hashes. The executable itself targets the host.
            for build in children(&profile.join("build/baylee-quick"))? {
                let output = build.join("run/stdout");
                if output.is_file() {
                    ensure!(
                        fs::metadata(&output)?.len() == 0,
                        "Unexpected link instructions in {}",
                        output.display()
                    );
                    ensure!(
                        children(&build.join("out"))?.is_empty(),
                        "Unexpected device seal build output in {}",
                        build.display()
                    );
                }
                for file in children(&build.join("out"))? {
                    if !named(&file, "build_script_build") {
                        package(&file)?;
                    }
                }
            }
            for file in children(&profile)? {
                if named(&file, "libbaylee_quick.")
                    || named(&file, "baylee-client.")
                    || named(&file, "libbaylee_client_android.")
                    || named(&file, "baylee-client") && file.is_file()
                    || named(&file, "apk")
                {
                    package(&file)?;
                }
            }
        }
    }
    Ok(())
}

fn named(path: &Path, prefix: &str) -> bool {
    path.file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with(prefix))
}

/// Also usable for a release archive built outside the usual target tree.
pub(super) fn package(path: &Path) -> Result<()> {
    if path.is_symlink() {
        return Ok(());
    }
    if path.is_dir() {
        for child in children(path)? {
            package(&child)?;
        }
        return Ok(());
    }
    let file = File::open(path)?;
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("zip" | "apk") => {
            let mut archive = zip::ZipArchive::new(file)?;
            for i in 0..archive.len() {
                let mut entry = archive.by_index(i)?;
                let name = entry.name()?.into_owned();
                inspect(Path::new(&name), &mut entry)?;
            }
        }
        Some("gz") => inspect(path, flate2::read::MultiGzDecoder::new(file))?,
        _ => inspect(path, file)?,
    }
    Ok(())
}

static APPLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
    r"(?i-u)baylee_enclave_|BayleeEnclave|Enclave\.swift|libswiftCore|swiftc\b|CryptoKit|baylee-quick[/\\]src[/\\]macos[/\\](mod|seal)\.rs"
).expect("constant pattern")
});

fn inspect(path: &Path, mut input: impl Read) -> Result<()> {
    let clean = |bytes: &[u8]| -> Result<()> {
        ensure!(
            !APPLE.is_match(bytes),
            "macOS device seal in {}",
            path.display()
        );
        Ok(())
    };
    clean(path.to_string_lossy().as_bytes())?;
    // Keep an overlap longer than any marker. An archive may be gigabytes.
    let mut data = vec![0; 64 * 1024];
    let mut kept = 0;
    loop {
        let read = input
            .read(&mut data[kept..])
            .with_context(|| format!("reading {}", path.display()))?;
        if read == 0 {
            return Ok(());
        }
        let end = kept + read;
        clean(&data[..end])?;
        kept = end.min(96);
        data.copy_within(end - kept..end, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write as _;

    #[test]
    fn rejects_a_cross_build_link_flag_archive_or_embedded_object() -> Result<()> {
        let root = tempfile::tempdir()?;
        for (_, triple) in TARGETS {
            let deps = root.path().join(triple).join("release/deps");
            fs::create_dir_all(&deps)?;
            let library = deps.join("libbaylee_quick-test.rlib");
            fs::write(&library, "baylee_enclave_unseal")?;
            assert!(products(root.path()).is_err());
            fs::remove_file(library)?;
            let dir = root
                .path()
                .join(triple)
                .join("release/build/baylee-quick/test");
            fs::create_dir_all(dir.join("out"))?;
            fs::create_dir_all(dir.join("run"))?;
            let output = dir.join("run/stdout");
            fs::write(&output, "cargo::rustc-link-lib=static=BayleeEnclave")?;
            assert!(products(root.path()).is_err());
            fs::write(&output, "")?;
            let archive = dir.join("out/libBayleeEnclave.a");
            fs::write(&archive, "")?;
            assert!(products(root.path()).is_err());
            fs::remove_file(archive)?;
            products(root.path())?;
        }
        let path = root.path().join("test.apk");
        let mut zip = zip::ZipWriter::new(File::create(&path)?);
        zip.start_file(
            "lib/arm64-v8a/libclient.so",
            zip::write::SimpleFileOptions::default(),
        )?;
        zip.write_all(&vec![0; 65530])?;
        zip.write_all(b"baylee_enclave_exchange")?;
        zip.finish()?;
        assert!(package(&path).is_err());
        Ok(())
    }
}
