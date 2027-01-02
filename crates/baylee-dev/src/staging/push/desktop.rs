//! A commit, one sequence number and the targets this push needs to build.
use super::{
    Builder, Hosts, Local, PROFILE, Push, Steps, Turn,
    publish::{Folder, SITE},
};
use anyhow::{Context, Result, ensure};
use baylee_update::{
    sign,
    staging::{Index, LINUX, MAC, Package, Pin, build, index_name, version},
};
use sha2::{Digest as _, Sha256};
use std::{fs, io::Read as _, path::Path, process::Command};

pub(super) struct Targets {
    pin: Pin,
    harness: bool,
    wanted: Vec<&'static str>,
}

impl Targets {
    pub fn new(hosts: &Hosts, options: &Push) -> Result<Self> {
        let mut wanted = Vec::new();
        if !options.no_mac && cfg!(target_os = "macos") {
            wanted.push(MAC);
        }
        if !options.no_linux {
            wanted.push(LINUX);
        }
        ensure!(
            !wanted.is_empty(),
            "no desktop target selected on this machine"
        );
        Ok(Self {
            pin: hosts.pin()?,
            harness: options.harness,
            wanted,
        })
    }

    fn changed(
        &self,
        site: &Folder<'_>,
        previous: Option<&Index>,
        head: &str,
    ) -> Result<Vec<&'static str>> {
        let Some(old) = previous.filter(|old| {
            old.commit == head && build(&old.version).is_some_and(|(_, dev)| dev == self.harness)
        }) else {
            return Ok(self.wanted.clone());
        };
        let mut changed = Vec::new();
        for &target in &self.wanted {
            if let Some(package) = old.package(target)
                && site.present(package)?
            {
                println!("staging: {target} unchanged ({})", package.version);
                continue;
            }
            changed.push(target);
        }
        Ok(changed)
    }

    pub fn publish(
        &self,
        hosts: &Hosts,
        builder: &Builder<'_>,
        local: &Local,
        head: &str,
        steps: &mut Steps,
    ) -> Result<String> {
        let site = Folder {
            host: &hosts.machine,
            path: SITE,
        };
        let _lock =
            Turn::take(site.host, SITE).context("locking the desktop directory on staging")?;
        let previous = site.read(index_name(self.harness))?;
        let old = previous
            .as_deref()
            .map(|s| self.pin.verify_for(s.as_bytes(), self.harness))
            .transpose()?;
        let revision = old.as_ref().map_or(head, |old| {
            if old.commit != head && same_desktop(local, &old.commit, head) {
                &old.commit
            } else {
                head
            }
        });
        let targets = steps.run("check desktop targets", || {
            self.changed(&site, old.as_ref(), revision)
        })?;
        if targets.is_empty() {
            return Ok(format!("unchanged ({})", self.wanted.join(", ")));
        }
        let root = Folder {
            host: builder.host,
            path: builder.dir,
        };
        let stamp = reserve(&root, old.as_ref(), self.harness)?;
        let out = format!("{}/desktop", builder.dir);
        let source = Folder {
            host: builder.host,
            path: &out,
        };
        steps.run("checkout for desktop", || {
            builder.checkout(head)?;
            builder
                .host
                .must("clearing desktop output", &["rm", "-rf", "--", &out])?;
            builder
                .host
                .must("making desktop output", &["mkdir", "--", &out])?;
            if let Some(previous) = &previous
                && old.as_ref().is_some_and(|index| index.commit == revision)
            {
                source.write("previous.json", previous)?;
            }
            Ok(())
        })?;
        let target = format!("{}/{}", builder.dir, hosts.client_target);
        let bin = format!("{target}/{LINUX}/{PROFILE}");
        let tool = format!("{bin}/baylee-tools");
        let linux = targets.contains(&LINUX);
        let work = Self {
            wanted: targets,
            ..*self
        };
        work.compile(builder, local, head, &hosts.client_target, &stamp, steps)?;
        if linux {
            steps.run("pack Linux x86-64", || {
                builder.work(
                    "packing Linux",
                    &[&tool, "package", "staging", &bin, LINUX, &stamp, &out],
                    |_| {},
                )
            })?;
        }
        let text = steps.run("sign desktop packages and index", || {
            let key = builder.key();
            let mut words = vec![
                tool.as_str(),
                "package",
                "sign-staging",
                out.as_str(),
                key.as_str(),
                &stamp,
                head,
            ];
            words.extend(work.wanted.iter().copied());
            let text = builder
                .host
                .must("signing staging packages", &builder.words(&words))?;
            let index = self.pin.verify(text.as_bytes())?;
            ensure!(
                index.version == stamp
                    && index.commit == head
                    && work
                        .wanted
                        .iter()
                        .all(|target| index.package(target).is_some_and(|p| p.version == stamp)),
                "builder signed another build"
            );
            Ok(text)
        })?;
        site.publish(&source, self.pin, previous.as_deref(), &text, steps)?;
        Ok(format!("built {stamp} for {}", work.wanted.join(", ")))
    }

    fn compile(
        &self,
        builder: &Builder<'_>,
        local: &Local,
        head: &str,
        folder: &str,
        stamp: &str,
        steps: &mut Steps,
    ) -> Result<()> {
        let linux = self.wanted.contains(&LINUX);
        let mut mac_steps = Steps::default();
        let archive = std::thread::scope(|scope| {
            let mac = self
                .wanted
                .contains(&MAC)
                .then(|| scope.spawn(|| self.mac(local, head, folder, stamp, &mut mac_steps)));
            let built = steps.run(
                if linux {
                    "build Linux x86-64"
                } else {
                    "build signer"
                },
                || {
                    let mut words = vec![
                        "env",
                        "-u",
                        "BAYLEE_RELEASE_BUILD",
                        "-u",
                        "RUSTFLAGS",
                        "-u",
                        "CARGO_ENCODED_RUSTFLAGS",
                        "-u",
                        "RUSTC_WRAPPER",
                        "CARGO_INCREMENTAL=1",
                        "CARGO_PROFILE_QUICK_LTO=off",
                    ];
                    let public = format!("BAYLEE_STAGING_PUBLIC={}", self.pin.text());
                    let version = format!("BAYLEE_STAGING_VERSION={stamp}");
                    if linux {
                        words.extend([public.as_str(), version.as_str()]);
                    }
                    words.push("cargo");
                    let target = format!("{}/{folder}", builder.dir);
                    words.extend(arguments(&target, LINUX, linux, self.harness));
                    builder.work("building desktop programs", &words, |_| {})
                },
            );
            let mac = mac
                .map(|job| job.join().map_err(|_| anyhow::anyhow!("Mac build stopped")))
                .transpose()?;
            built?;
            mac.transpose()
        })?;
        if let Some(archive) = archive {
            steps.0.append(&mut mac_steps.0);
            let source = Folder {
                host: builder.host,
                path: &format!("{}/desktop", builder.dir),
            };
            steps.run("send Mac archive to builder", || {
                let mut from = Command::new("cat");
                from.arg(&archive);
                let mut hash = Sha256::new();
                let mut file = fs::File::open(&archive)?;
                let mut buffer = [0; 8192];
                loop {
                    let read = file.read(&mut buffer)?;
                    if read == 0 {
                        break;
                    }
                    hash.update(&buffer[..read]);
                }
                source.receive(
                    from,
                    &Package::name(stamp, MAC),
                    &sign::hex_of(&hash.finalize()),
                )?;
                fs::remove_file(archive)?;
                Ok(())
            })?;
        }
        Ok(())
    }

    /// Keep a private, detached copy. Building the caller's working tree
    /// would send uncommitted changes to the signer.
    fn mac(
        &self,
        local: &Local,
        head: &str,
        target: &str,
        stamp: &str,
        steps: &mut Steps,
    ) -> Result<std::path::PathBuf> {
        let cache = std::env::home_dir()
            .context("no home folder")?
            .join("Library/Caches/baylee-staging");
        let checkout = cache.join("src");
        let folder = cache.join(target);
        let bin = folder.join(MAC).join(PROFILE);
        let out = cache.join("desktop");
        steps.run("Mac checkout", || {
            fs::create_dir_all(&cache)?;
            if !checkout.join(".git").exists() {
                run(Command::new("git")
                    .args(["clone", "-q", "--no-checkout"])
                    .arg(&local.root)
                    .arg(&checkout))?;
            }
            let git = || {
                let mut cmd = Command::new("git");
                cmd.current_dir(&checkout);
                cmd
            };
            run(git()
                .args(["fetch", "-q", "--no-tags"])
                .arg(&local.root)
                .arg(head))?;
            run(git().args(["checkout", "-q", "-f", "--detach", head]))?;
            run(git().args(["clean", "-q", "-fdx"]))?;
            if out.try_exists()? {
                fs::remove_dir_all(&out)?;
            }
            Ok(())
        })?;
        steps.run("build macOS arm64", || {
            let mut cargo = crate::run::cargo();
            cargo
                .current_dir(&checkout)
                .env_remove("BAYLEE_RELEASE_BUILD")
                .env_remove("RUSTFLAGS")
                .env_remove("CARGO_ENCODED_RUSTFLAGS")
                .env_remove("RUSTC_WRAPPER")
                .env("BAYLEE_STAGING_VERSION", stamp)
                .env("BAYLEE_STAGING_PUBLIC", self.pin.text())
                .env("CARGO_INCREMENTAL", "1")
                .env("CARGO_PROFILE_QUICK_LTO", "off")
                .args(arguments(utf8(&folder)?, MAC, true, self.harness));
            run(&mut cargo)
        })?;
        steps.run("pack and ad hoc sign macOS arm64", || {
            run(Command::new(bin.join("baylee-tools"))
                .current_dir(&checkout)
                .args(["package", "staging"])
                .arg(&bin)
                .args([MAC, stamp])
                .arg(&out))
        })?;
        Ok(out.join(Package::name(stamp, MAC)))
    }
}

/// Unknown history or an unrecognised input means build. The signed
/// commit stays the one from which the unchanged packages were made.
fn same_desktop(local: &Local, old: &str, head: &str) -> bool {
    local
        .git(&[
            "diff",
            "--no-ext-diff",
            "--no-renames",
            "--name-only",
            old,
            head,
            "--",
        ])
        .is_ok_and(|paths| {
            paths.lines().all(|path| {
                [
                    ".github/",
                    "docs/dev/",
                    "docs/client/",
                    "docs/history/",
                    "crates/baylee-gateway/src/",
                    "crates/baylee-engine-server/src/",
                    "crates/baylee-feedback/src/",
                ]
                .iter()
                .any(|prefix| path.starts_with(prefix))
            })
        })
}

fn utf8(path: &Path) -> Result<&str> {
    path.to_str().context("non-UTF-8 build path")
}

fn run(command: &mut Command) -> Result<()> {
    ensure!(
        command.status()?.success(),
        "desktop command failed: {}",
        command.get_program().display()
    );
    Ok(())
}

fn arguments<'a>(folder: &'a str, target: &'a str, client: bool, harness: bool) -> Vec<&'a str> {
    let mut args = vec![
        "build",
        "--locked",
        "--profile",
        PROFILE,
        "--target-dir",
        folder,
        "--target",
        target,
        "-p",
        "baylee-tools",
        "--bin",
        "baylee-tools",
    ];
    if client {
        for name in [
            "baylee-client",
            "baylee-seat",
            "baylee-party",
            "baylee-engine-local",
        ] {
            args.extend(["-p", name, "--bin", name]);
        }
        args.extend(["-p", "baylee-update", "--bin", "baylee-launch"]);
        if harness {
            args.extend(["--features", "dev-control"]);
        }
    }
    args
}

/// Reserve first. A failed transfer can cost a number but never reuse one.
fn reserve(root: &Folder<'_>, previous: Option<&Index>, harness: bool) -> Result<String> {
    let last = root
        .read("desktop-number")?
        .map(|s| s.parse::<u64>())
        .transpose()?
        .unwrap_or(0);
    let published = previous
        .and_then(|i| build(&i.version))
        .map_or(0, |(n, _)| n);
    let next = last
        .max(published)
        .checked_add(1)
        .context("build number exhausted")?;
    root.write("desktop-number", &next.to_string())?;
    Ok(version(next, harness))
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::super::Host;
    use super::*;

    #[test]
    fn only_a_whole_transfer_replaces_the_index_and_three_builds_survive() -> Result<()> {
        let builder = tempfile::tempdir()?;
        let machine = tempfile::tempdir()?;
        let source = Folder {
            host: &Host::here("builder"),
            path: utf8(builder.path())?,
        };
        let site = Folder {
            host: &Host::here("machine"),
            path: utf8(machine.path())?,
        };
        let _turn = Turn::take(site.host, site.path)?;
        let key = sign::SigningKey::from_bytes(&[16; 32]);
        let pin = Pin::parse(&sign::public_text(&key.verifying_key()))?;
        let mut targets = Targets {
            pin,
            harness: false,
            wanted: vec![LINUX],
        };
        let mut steps = Steps::default();
        for n in 1..=5 {
            let previous = site.read("index.json")?;
            let old = previous
                .as_deref()
                .map(|t| pin.verify(t.as_bytes()))
                .transpose()?;
            let stamp = reserve(&source, old.as_ref(), false)?;
            assert_eq!(stamp, version(n, false));
            let commit = format!("{:040x}", if n == 4 { 1 } else { n });
            let data = stamp.as_bytes();
            let package = Package::sign(&stamp, LINUX, data, &key);
            let name = &package.file;
            fs::write(
                builder.path().join(name),
                if n == 5 { &data[..2] } else { data },
            )?;
            let index = Index {
                version: stamp.clone(),
                commit: commit.clone(),
                published_at: Some(n),
                packages: vec![package.clone()],
            };
            let text = serde_json::to_string(&index.clone().sign(&key)?)?;
            let result = site.publish(&source, pin, previous.as_deref(), &text, &mut steps);
            if n == 5 {
                assert!(result.is_err());
                assert_eq!(site.read("index.json")?, previous);
                assert!(!machine.path().join(name).exists());
                assert_eq!(reserve(&source, old.as_ref(), false)?, version(6, false));
                break;
            }
            result?;
            assert_eq!(site.read("index.json")?, Some(text));
            assert_eq!(fs::read(machine.path().join(name))?, data);
            assert!(targets.changed(&site, Some(&index), &commit)?.is_empty());
            targets.harness = true;
            assert_eq!(targets.changed(&site, Some(&index), &commit)?, [LINUX]);
            targets.harness = false;
        }
        for n in 1..=5 {
            assert_eq!(
                machine
                    .path()
                    .join(Package::name(&version(n, false), LINUX))
                    .is_file(),
                (2..=4).contains(&n)
            );
        }
        assert_eq!(steps.0.len(), 12);
        let ordinary = site.read("index.json")?;
        for n in 7..=10 {
            let stamp = version(n, true);
            let package = Package::sign(&stamp, LINUX, b"filming", &key);
            fs::write(builder.path().join(&package.file), b"filming")?;
            let index = Index {
                version: stamp,
                commit: format!("{n:040x}"),
                published_at: Some(n),
                packages: vec![package],
            };
            let text = serde_json::to_string(&index.sign(&key)?)?;
            let previous = site.read("index-harness.json")?;
            site.publish(&source, pin, previous.as_deref(), &text, &mut steps)?;
            assert_eq!(site.read("index-harness.json")?, Some(text));
        }
        assert_eq!(site.read("index.json")?, ordinary);
        for (harness, newest) in [(true, 10), (false, 4)] {
            for n in newest - 3..=newest {
                let file = Package::name(&version(n, harness), LINUX);
                assert_eq!(machine.path().join(file).is_file(), n > newest - 3);
            }
        }
        assert!(site.read(".index-3.json")?.is_some());
        assert!(site.read(".index-harness-9.json")?.is_some());
        Ok(())
    }
}
