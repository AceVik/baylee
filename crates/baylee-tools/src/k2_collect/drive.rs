//! Where a block's files live once collected: `REMOTE/ROUND/records/BLOCK/`.
//! The block's own folder is the only place this module writes or reads, and a
//! block is done when its `manifest.json` is there and every file it lists has
//! the listed size. Files go up first, the manifest last, so a cut upload is
//! never mistaken for a finished block and a rerun only fills what is missing.

use std::path::Path;
use std::process::Command;

use anyhow::{Context as _, Result, bail, ensure};
use serde_json::Value;

/// A file under a block's folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteFile {
    /// Path below the block folder.
    pub path: String,
    /// Size in bytes.
    pub size: u64,
}

/// A store of blocks.
pub trait Remote {
    /// Every file below the block's folder (none when the folder is absent).
    ///
    /// # Errors
    /// The store cannot be listed.
    fn list(&self, block: &str) -> Result<Vec<RemoteFile>>;
    /// The bytes of `name` in the block's folder, `None` when it is absent.
    ///
    /// # Errors
    /// The store cannot be read.
    fn read(&self, block: &str, name: &str) -> Result<Option<Vec<u8>>>;
    /// Copies the directory `local` to `sub` in the block's folder; nothing is deleted.
    ///
    /// # Errors
    /// The copy failed.
    fn put_dir(&self, local: &Path, block: &str, sub: &str) -> Result<()>;
    /// Copies the file `local` to `name` in the block's folder.
    ///
    /// # Errors
    /// The copy failed.
    fn put_file(&self, local: &Path, block: &str, name: &str) -> Result<()>;
}

/// A block id is one safe path component.
///
/// # Errors
/// An empty id, one with a character outside `[A-Za-z0-9._-]`, or `.`/`..`.
pub fn check_id(id: &str) -> Result<()> {
    ensure!(
        !id.is_empty()
            && id != "."
            && id != ".."
            && id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)),
        "block id {id:?} is not one path component of [A-Za-z0-9._-]"
    );
    Ok(())
}

/// A relative path below a block folder: no `..`, no root.
fn check_rel(rel: &str) -> Result<()> {
    ensure!(
        !rel.is_empty()
            && !rel.starts_with('/')
            && rel
                .split('/')
                .all(|part| !part.is_empty() && part != ".." && part != "."),
        "path {rel:?} leaves the block folder"
    );
    Ok(())
}

/// `rclone` against `BASE/ROUND/records` (`gdrive:Baylee/AI/k2/r0/records`).
pub struct Rclone {
    base: String,
}

impl Rclone {
    /// The records folder `base` (a remote path).
    #[must_use]
    pub fn new(base: &str) -> Self {
        Self {
            base: base.trim_end_matches('/').to_owned(),
        }
    }

    fn at(&self, block: &str, rel: &str) -> Result<String> {
        check_id(block)?;
        if rel.is_empty() {
            return Ok(format!("{}/{block}", self.base));
        }
        check_rel(rel)?;
        Ok(format!("{}/{block}/{rel}", self.base))
    }
}

/// rclone exits 3 for a directory and 4 for a file that is not there.
fn missing(code: Option<i32>) -> bool {
    matches!(code, Some(3 | 4))
}

impl Remote for Rclone {
    fn list(&self, block: &str) -> Result<Vec<RemoteFile>> {
        let out = Command::new("rclone")
            .args([
                "lsjson",
                "-R",
                "--files-only",
                "--no-mimetype",
                "--no-modtime",
            ])
            .arg(self.at(block, "")?)
            .output()
            .context("starting rclone")?;
        if missing(out.status.code()) {
            return Ok(Vec::new());
        }
        ensure!(
            out.status.success(),
            "rclone lsjson {block}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        parse_lsjson(&out.stdout)
    }

    fn read(&self, block: &str, name: &str) -> Result<Option<Vec<u8>>> {
        let out = Command::new("rclone")
            .arg("cat")
            .arg(self.at(block, name)?)
            .output()
            .context("starting rclone")?;
        if missing(out.status.code()) {
            return Ok(None);
        }
        ensure!(
            out.status.success(),
            "rclone cat {block}/{name}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        Ok(Some(out.stdout))
    }

    fn put_dir(&self, local: &Path, block: &str, sub: &str) -> Result<()> {
        let status = Command::new("rclone")
            .args([
                "copy",
                "--transfers",
                "8",
                "--checkers",
                "16",
                "--retries",
                "5",
                "--low-level-retries",
                "10",
            ])
            .arg(local)
            .arg(self.at(block, sub)?)
            .status()
            .context("starting rclone")?;
        ensure!(
            status.success(),
            "rclone copy {} to {block}/{sub}: {status}",
            local.display()
        );
        Ok(())
    }

    fn put_file(&self, local: &Path, block: &str, name: &str) -> Result<()> {
        let status = Command::new("rclone")
            .args(["copyto", "--retries", "5"])
            .arg(local)
            .arg(self.at(block, name)?)
            .status()
            .context("starting rclone")?;
        ensure!(
            status.success(),
            "rclone copyto {} to {block}/{name}: {status}",
            local.display()
        );
        Ok(())
    }
}

/// The files of `rclone lsjson`.
fn parse_lsjson(bytes: &[u8]) -> Result<Vec<RemoteFile>> {
    let list: Value = serde_json::from_slice(bytes).context("rclone lsjson output")?;
    list.as_array()
        .context("rclone lsjson output is no array")?
        .iter()
        .map(|e| {
            Ok(RemoteFile {
                path: e["Path"]
                    .as_str()
                    .context("lsjson entry without Path")?
                    .to_owned(),
                size: e["Size"].as_u64().context("lsjson entry without Size")?,
            })
        })
        .collect()
}

/// A directory as a store (`--remote /some/dir`), the same layout as Drive.
pub struct DirRemote {
    root: std::path::PathBuf,
}

impl DirRemote {
    /// The records folder `root`.
    #[must_use]
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_owned(),
        }
    }
}

fn copy_tree(from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

fn walk(dir: &Path, prefix: &str, out: &mut Vec<RemoteFile>) -> Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            walk(&entry.path(), &format!("{name}/"), out)?;
        } else {
            out.push(RemoteFile {
                path: name,
                size: entry.metadata()?.len(),
            });
        }
    }
    Ok(())
}

impl Remote for DirRemote {
    fn list(&self, block: &str) -> Result<Vec<RemoteFile>> {
        check_id(block)?;
        let dir = self.root.join(block);
        let mut out = Vec::new();
        if dir.is_dir() {
            walk(&dir, "", &mut out)?;
        }
        out.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(out)
    }

    fn read(&self, block: &str, name: &str) -> Result<Option<Vec<u8>>> {
        check_id(block)?;
        check_rel(name)?;
        match std::fs::read(self.root.join(block).join(name)) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    fn put_dir(&self, local: &Path, block: &str, sub: &str) -> Result<()> {
        check_id(block)?;
        check_rel(sub)?;
        copy_tree(local, &self.root.join(block).join(sub))
    }

    fn put_file(&self, local: &Path, block: &str, name: &str) -> Result<()> {
        check_id(block)?;
        check_rel(name)?;
        let to = self.root.join(block).join(name);
        std::fs::create_dir_all(to.parent().context("a file has a parent")?)?;
        std::fs::copy(local, to)?;
        Ok(())
    }
}

/// The files a manifest lists: `(path below the block folder, size)`.
///
/// # Errors
/// A manifest without a `files` list of `{path, size}`.
pub fn manifest_files(manifest: &Value) -> Result<Vec<RemoteFile>> {
    manifest["files"]
        .as_array()
        .context("manifest without files")?
        .iter()
        .map(|f| {
            Ok(RemoteFile {
                path: f["path"].as_str().context("file without path")?.to_owned(),
                size: f["size"].as_u64().context("file without size")?,
            })
        })
        .collect()
}

/// The block's manifest when the block is done on `remote`: manifest present
/// and every file it lists there with the listed size.
///
/// # Errors
/// The store cannot be read.
pub fn remote_done(remote: &dyn Remote, block: &str) -> Result<Option<Value>> {
    let Some(bytes) = remote.read(block, "manifest.json")? else {
        return Ok(None);
    };
    let Ok(manifest) = serde_json::from_slice::<Value>(&bytes) else {
        return Ok(None);
    };
    let Ok(listed) = manifest_files(&manifest) else {
        return Ok(None);
    };
    let there = remote.list(block)?;
    let complete = listed
        .iter()
        .all(|f| there.iter().any(|t| t.path == f.path && t.size == f.size));
    Ok(complete.then_some(manifest))
}

/// Uploads a staged block (`local/records`, `local/eval.json`, `local/manifest.json`)
/// and checks it is done afterwards.
///
/// # Errors
/// A failed copy, or a block that is not complete after the upload.
pub fn upload_block(remote: &dyn Remote, block: &str, local: &Path) -> Result<()> {
    check_id(block)?;
    remote.put_dir(&local.join("records"), block, "records")?;
    remote.put_file(&local.join("eval.json"), block, "eval.json")?;
    remote.put_file(&local.join("manifest.json"), block, "manifest.json")?;
    if remote_done(remote, block)?.is_none() {
        bail!("block {block} is not complete on the remote after the upload");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_paths_cannot_leave_the_block_folder() {
        assert!(check_id("std-expert-t07-s2-000").is_ok());
        for bad in ["", ".", "..", "a/b", "a b", "../x", "x\\y"] {
            assert!(check_id(bad).is_err(), "{bad}");
        }
        let r = Rclone::new("gdrive:Baylee/AI/k2/r0/records/");
        assert_eq!(
            r.at("b1", "manifest.json").unwrap(),
            "gdrive:Baylee/AI/k2/r0/records/b1/manifest.json"
        );
        assert_eq!(r.at("b1", "").unwrap(), "gdrive:Baylee/AI/k2/r0/records/b1");
        assert!(r.at("b1", "../b2/x").is_err());
        assert!(r.at("../b2", "x").is_err());
        assert!(r.at("b1", "/etc").is_err());
    }

    #[test]
    fn lsjson_lists_files_and_missing_means_exit_three() {
        let l = parse_lsjson(br#"[{"Path":"records/games.jsonl","Size":12,"Name":"games.jsonl"}]"#)
            .unwrap();
        assert_eq!(
            l,
            [RemoteFile {
                path: "records/games.jsonl".into(),
                size: 12
            }]
        );
        assert!(missing(Some(3)) && missing(Some(4)) && !missing(Some(1)) && !missing(None));
    }
}
