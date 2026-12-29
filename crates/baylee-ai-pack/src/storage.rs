//! Exclusive creation and failure cleanup. Nothing in the download supplies
//! a filesystem path. Only the caller chooses the parent directory.

use std::fs::{self, File, OpenOptions};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, bail};

pub(super) fn create_file(path: &Path) -> Result<File> {
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600);
    }
    Ok(options.read(true).write(true).create_new(true).open(path)?)
}

pub(super) struct NewPack<'a>(Option<&'a Path>);

pub(super) fn new_pack(path: &Path) -> Result<(NewPack<'_>, File)> {
    let file = create_file(path)?;
    Ok((NewPack(Some(path)), file))
}

impl NewPack<'_> {
    pub(super) fn keep(mut self) {
        self.0 = None;
    }
}

impl Drop for NewPack<'_> {
    fn drop(&mut self) {
        if let Some(path) = self.0 {
            let _ = fs::remove_file(path);
        }
    }
}

fn absent(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
        Ok(_) => bail!("installation destination already exists"),
    }
}

pub(super) struct Stage {
    path: PathBuf,
    published: bool,
}

impl Stage {
    pub(super) fn new(destination: &Path) -> Result<Self> {
        let mut name = destination
            .file_name()
            .context("missing installation name")?
            .to_owned();
        name.push(".installing");
        let path = destination.with_file_name(name);
        absent(destination)?;
        // Exclusive creation serializes installers for this destination.
        // Never reuse or clean up someone else's staging directory.
        let builder = &mut fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt as _;
            builder.mode(0o700);
        }
        builder.create(&path)?;
        Ok(Self {
            path,
            published: false,
        })
    }

    pub(super) fn path(&self) -> &Path {
        &self.path
    }

    pub(super) fn publish(mut self, destination: &Path) -> Result<()> {
        absent(destination)?;
        fs::rename(&self.path, destination)?;
        self.published = true;
        Ok(())
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        if !self.published {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}
