//! Native macOS hdiutil packaging. No Finder UI is opened.
use anyhow::{Context, Result};
use std::{path::Path, time::Duration};

/// One way the writable image comes off its mount point.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Detach {
    /// `sync`: what was written reaches the image first.
    Sync,
    /// `hdiutil detach`, which refuses a mount something still holds.
    Plain,
    /// `hdiutil detach -force`, the last resort.
    Force,
}

/// The pauses between plain detaches: five tries over 20 seconds. A freshly
/// written mount can still be held for a moment by diskimages-helper or
/// Spotlight, and `hdiutil detach` then exits 16 ("resource busy"): PR
/// #606's run 49958196504 lost its `aarch64-apple-darwin` row so, right after
/// `.background.tiff` was written, on GitHub's macOS image.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const DETACH_PAUSES: [Duration; 4] = [
    Duration::from_secs(1),
    Duration::from_secs(3),
    Duration::from_secs(6),
    Duration::from_secs(10),
];

/// Detaches the writable image by `run`: `sync`, then plain detaches with
/// [`DETACH_PAUSES`] between them, and only after all of them `-force`, which
/// takes the mount from whatever still reads it (what was written is synced
/// by then, and `hdiutil verify` checks the converted image after).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn detach_with(
    run: &mut dyn FnMut(Detach) -> Result<()>,
    pause: &mut dyn FnMut(Duration),
) -> Result<()> {
    run(Detach::Sync)?;
    let mut last = None;
    for attempt in 0..=DETACH_PAUSES.len() {
        match run(Detach::Plain) {
            Ok(()) => return Ok(()),
            Err(why) => {
                eprintln!("detaching the writable image, try {}: {why:#}", attempt + 1);
                last = Some(why);
            }
        }
        if let Some(wait) = DETACH_PAUSES.get(attempt) {
            pause(*wait);
        }
    }
    run(Detach::Force).with_context(|| {
        format!(
            "{} plain detaches failed, the last with {:#}, and so did -force",
            DETACH_PAUSES.len() + 1,
            last.map_or_else(String::new, |why| format!("{why:#}"))
        )
    })
}

#[cfg(target_os = "macos")]
mod native {
    use super::super::layout::{self, BACKGROUND, BackgroundIdentity};
    use super::{Path, Result};
    use anyhow::{Context, ensure};
    use std::fmt::Write as _;
    use std::{
        fs,
        os::unix::fs::{MetadataExt, symlink},
        path::PathBuf,
        process::Command,
        time::UNIX_EPOCH,
    };

    fn command(command: &mut Command) -> Result<()> {
        let output = command
            .output()
            .with_context(|| format!("starting {command:?}"))?;
        // package-installers stdout is a list of paths, never tool chatter.
        eprint!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        ensure!(
            output.status.success(),
            "{command:?} exited {}",
            output.status
        );
        Ok(())
    }
    /// hdiutil/Finder services can create housekeeping folders, even with
    /// -nobrowse. Removes only these known entries on our own mounted image.
    fn housekeeping(mount: &Path) -> Result<()> {
        for name in [".Trashes", ".fseventsd", ".Spotlight-V100"] {
            let path = mount.join(name);
            if path.exists() {
                fs::remove_dir_all(path)?;
            }
        }
        Ok(())
    }
    struct Mount {
        path: PathBuf,
        attached: bool,
    }
    impl Mount {
        fn detach(&mut self) -> Result<()> {
            let path = self.path.clone();
            super::detach_with(
                &mut |step| match step {
                    super::Detach::Sync => command(&mut Command::new("/bin/sync")),
                    super::Detach::Plain => {
                        // What held the mount may have written its folders
                        // back meanwhile, and the image's root must hold
                        // nothing else (`release check-installers`).
                        let _ = housekeeping(&path);
                        command(
                            Command::new("/usr/bin/hdiutil")
                                .args(["detach", "-quiet"])
                                .arg(&path),
                        )
                    }
                    super::Detach::Force => command(
                        Command::new("/usr/bin/hdiutil")
                            .args(["detach", "-force", "-quiet"])
                            .arg(&path),
                    ),
                },
                &mut std::thread::sleep,
            )?;
            self.attached = false;
            Ok(())
        }
    }
    impl Drop for Mount {
        fn drop(&mut self) {
            if self.attached {
                // A failed build must not leave a mounted writable image.
                let _ = command(
                    Command::new("/usr/bin/hdiutil")
                        .args(["detach", "-force", "-quiet"])
                        .arg(&self.path),
                );
            }
        }
    }
    fn created(metadata: &fs::Metadata) -> Result<u32> {
        Ok(u32::try_from(
            metadata
                .created()?
                .duration_since(UNIX_EPOCH)?
                .as_secs()
                .checked_add(2_082_844_800)
                .context("HFS creation time overflow")?,
        )?)
    }
    fn identity(mount: &Path) -> Result<BackgroundIdentity> {
        let volume = fs::metadata(mount)?;
        let file = fs::metadata(mount.join(BACKGROUND))?;
        Ok(BackgroundIdentity {
            volume_created: created(&volume)?,
            root_cnid: u32::try_from(volume.ino())?,
            file_created: created(&file)?,
            file_cnid: u32::try_from(file.ino())?,
        })
    }
    fn tree_size(path: &Path) -> Result<u64> {
        let metadata = fs::symlink_metadata(path)?;
        let mut size = metadata.len();
        if metadata.is_dir() {
            for entry in fs::read_dir(path)? {
                size = size
                    .checked_add(tree_size(&entry?.path())?)
                    .context("app size overflow")?;
            }
        }
        Ok(size)
    }
    fn volume_icon(mount: &Path, icon: &Path) -> Result<()> {
        fs::copy(icon, mount.join(".VolumeIcon.icns"))?;
        // Fresh HFS+ root: preserve existing FinderInfo and set kHasCustomIcon.
        let old = Command::new("/usr/bin/xattr")
            .args(["-px", "com.apple.FinderInfo"])
            .arg(mount)
            .output()?;
        let mut info = [0_u8; 32];
        if old.status.success() {
            let hex: String = String::from_utf8(old.stdout)?.split_whitespace().collect();
            ensure!(hex.len() == 64, "unexpected FinderInfo length");
            for (i, byte) in info.iter_mut().enumerate() {
                *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16)?;
            }
        }
        info[8] |= 4;
        let mut hex = String::with_capacity(64);
        for byte in info {
            write!(hex, "{byte:02x}")?;
        }
        command(
            Command::new("/usr/bin/xattr")
                .args(["-wx", "com.apple.FinderInfo"])
                .arg(hex)
                .arg(mount),
        )?;
        Ok(())
    }
    pub(super) fn build(app: &Path, background: &Path, icon: &Path, output: &Path) -> Result<()> {
        ensure!(
            app.file_name().is_some_and(|n| n == "Baylee.app") && app.is_dir(),
            "expected a staged Baylee.app"
        );
        ensure!(
            background.is_file() && icon.is_file(),
            "missing installer background or volume icon"
        );
        let retina = background.with_file_name(format!(
            "{}@2x.png",
            background
                .file_stem()
                .context("background filename")?
                .to_string_lossy()
        ));
        ensure!(
            retina.is_file(),
            "missing HiDPI background {}",
            retina.display()
        );
        let parent = output.parent().context("DMG output directory")?;
        fs::create_dir_all(parent)?;
        let scratch = tempfile::tempdir_in(parent)?;
        let writable = scratch.path().join("writable.dmg");
        let converted = scratch.path().join("finished.dmg");
        let mount_path = scratch.path().join("mount");
        fs::create_dir(&mount_path)?;
        let kib = tree_size(app)?
            .div_ceil(1024)
            .checked_mul(2)
            .and_then(|n| n.checked_add(32 * 1024))
            .context("DMG size overflow")?;
        command(
            Command::new("/usr/bin/hdiutil")
                .args(["create", "-size"])
                .arg(format!("{kib}k"))
                .args(["-fs", "HFS+", "-volname", "Baylee", "-type", "UDIF"])
                .arg(&writable),
        )?;
        command(
            Command::new("/usr/bin/hdiutil")
                .args(["attach", "-nobrowse", "-noautoopen", "-mountpoint"])
                .arg(&mount_path)
                .arg(&writable),
        )?;
        let mut mounted = Mount {
            path: mount_path,
            attached: true,
        };
        command(
            Command::new("/usr/bin/ditto")
                .arg(app)
                .arg(mounted.path.join("Baylee.app")),
        )?;
        symlink("/Applications", mounted.path.join("Applications"))?;
        command(
            Command::new("/usr/bin/tiffutil")
                .arg("-cathidpicheck")
                .arg(background)
                .arg(&retina)
                .arg("-out")
                .arg(mounted.path.join(BACKGROUND)),
        )?;
        volume_icon(&mounted.path, icon)?;
        let id = identity(&mounted.path)?;
        let store = layout::encode(id)?;
        layout::verify(&store, id)?;
        fs::write(mounted.path.join(".DS_Store"), store)?;
        housekeeping(&mounted.path)?;
        mounted.detach()?;
        command(
            Command::new("/usr/bin/hdiutil")
                .arg("convert")
                .arg(&writable)
                .args(["-format", "ULFO", "-o"])
                .arg(&converted),
        )?;
        command(
            Command::new("/usr/bin/hdiutil")
                .arg("verify")
                .arg(&converted),
        )?;
        fs::rename(converted, output)?;
        Ok(())
    }
    pub(super) fn check_layout(mount: &Path) -> Result<()> {
        layout::verify(&fs::read(mount.join(".DS_Store"))?, identity(mount)?)?;
        let info = Command::new("/usr/bin/xattr")
            .args(["-px", "com.apple.FinderInfo"])
            .arg(mount)
            .output()?;
        ensure!(info.status.success(), "missing custom volume icon flag");
        let hex: String = String::from_utf8(info.stdout)?.split_whitespace().collect();
        ensure!(
            hex.len() == 64 && u8::from_str_radix(&hex[16..18], 16)? & 4 != 0,
            "volume icon flag is absent"
        );
        Ok(())
    }
}

pub(super) fn build(app: &Path, background: &Path, icon: &Path, output: &Path) -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        native::build(app, background, icon, output)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (app, background, icon, output);
        anyhow::bail!("native DMG packaging requires macOS")
    }
}
pub(super) fn check_layout(mount: &Path) -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        native::check_layout(mount)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = mount;
        anyhow::bail!("mounted DMG verification requires macOS")
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests;

#[cfg(test)]
mod detach_tests {
    use super::{DETACH_PAUSES, Detach, detach_with};
    use anyhow::{Result, bail};
    use std::time::Duration;

    /// Runs the policy against a mount that stays busy for `busy` plain
    /// detaches (and refuses `-force` too when `force_fails`); answers what
    /// was run, the pauses and the result.
    fn detach(busy: usize, force_fails: bool) -> (Vec<Detach>, Vec<Duration>, Result<()>) {
        let mut steps = Vec::new();
        let mut pauses = Vec::new();
        let mut plain = 0;
        let result = detach_with(
            &mut |step| {
                steps.push(step);
                match step {
                    Detach::Plain => {
                        plain += 1;
                        if plain <= busy {
                            bail!("hdiutil detach exited exit status: 16")
                        }
                        Ok(())
                    }
                    Detach::Force if force_fails => bail!("still busy"),
                    Detach::Sync | Detach::Force => Ok(()),
                }
            },
            &mut |wait| pauses.push(wait),
        );
        (steps, pauses, result)
    }

    #[test]
    fn a_free_mount_is_synced_and_detached_once() {
        let (steps, pauses, result) = detach(0, false);
        result.unwrap();
        assert_eq!(steps, [Detach::Sync, Detach::Plain]);
        assert!(pauses.is_empty());
    }

    #[test]
    fn a_busy_mount_is_tried_again_with_growing_pauses_before_force() {
        let (steps, pauses, result) = detach(2, false);
        result.unwrap();
        assert_eq!(
            steps,
            [Detach::Sync, Detach::Plain, Detach::Plain, Detach::Plain]
        );
        assert_eq!(pauses, DETACH_PAUSES[..2]);

        // Busy through all five plain tries: `-force` only then, after about
        // 20 seconds of waiting.
        let (steps, pauses, result) = detach(usize::MAX, false);
        result.unwrap();
        let plain = steps.iter().filter(|s| **s == Detach::Plain).count();
        assert_eq!(plain, DETACH_PAUSES.len() + 1);
        assert_eq!(steps.first(), Some(&Detach::Sync));
        assert_eq!(steps.last(), Some(&Detach::Force));
        assert_eq!(steps.iter().filter(|s| **s == Detach::Force).count(), 1);
        assert_eq!(pauses, DETACH_PAUSES);
        assert_eq!(pauses.iter().sum::<Duration>(), Duration::from_secs(20));
    }

    #[test]
    fn a_mount_that_not_even_force_frees_fails_and_says_why() {
        let (_, _, result) = detach(usize::MAX, true);
        let error = format!("{:#}", result.unwrap_err());
        assert!(
            error.contains("exit status: 16") && error.contains("still busy"),
            "{error}"
        );
    }
}
