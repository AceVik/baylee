//! Publish only the verification key. Keep the directory locked across
//! enrollment so two local operators cannot both pass the initial check.
use super::{Hex, Result};
use std::{
    fs::{self, File, OpenOptions},
    io::{ErrorKind, Read, Write},
    os::unix::fs::OpenOptionsExt,
    path::Path,
};

const READ: &str = "Öffentlicher Schlüssel unlesbar oder ungültig. Keine Änderung.";
const SAVE: &str = "Öffentlicher Schlüssel konnte nicht gespeichert werden. Kein Upload.";
const CONFLICT: &str = "Ein anderer öffentlicher Schlüssel ist vorhanden. Kein Upload.";

pub(super) fn lock(root: &Path) -> Result<File> {
    let dir = File::open(root).map_err(|_| READ)?;
    dir.try_lock()
        .map_err(|_| "Einrichtung läuft bereits oder Ordner nicht sperrbar.")?;
    Ok(dir)
}

pub(super) fn read(path: &Path) -> Result<Option<Hex>> {
    let file = match OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
    {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(READ),
    };
    if !file.metadata().map_err(|_| READ)?.is_file() {
        return Err(READ);
    }
    let mut bytes = Vec::new();
    file.take(1025).read_to_end(&mut bytes).map_err(|_| READ)?;
    if bytes.len() < 1025 && bytes.trim_ascii().is_empty() {
        return Ok(None);
    }
    let key = bytes.strip_suffix(b"\n").unwrap_or(&bytes);
    let key: Hex = key.try_into().map_err(|_| READ)?;
    super::decode(&key).map_err(|_| READ)?;
    Ok(Some(key))
}

pub(super) fn save(path: &Path, key: &Hex) -> Result<()> {
    if let Some(existing) = read(path)? {
        return if &existing == key {
            Ok(())
        } else {
            Err(CONFLICT)
        };
    }
    let temporary = path.with_extension(format!("hex.{}.part", std::process::id()));
    let mut out = File::create_new(&temporary).map_err(|_| SAVE)?;
    let result = (|| {
        out.write_all(key).map_err(|_| SAVE)?;
        out.write_all(b"\n").map_err(|_| SAVE)?;
        out.sync_all().map_err(|_| SAVE)?;
        if read(path)?.is_some() {
            return Err(CONFLICT);
        }
        fs::rename(&temporary, path).map_err(|_| SAVE)
    })();
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_placeholder_is_replaced_once_and_a_different_key_never_overwrites_it() {
        let dir = std::env::temp_dir().join(format!("media-key-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let guard = lock(&dir).unwrap();
        assert!(lock(&dir).is_err());
        let path = dir.join("public.hex");
        assert_eq!(read(&path), Ok(None));
        fs::write(&path, b"\n").unwrap();
        let key = super::super::verification_key(&[3; 32]);
        save(&path, &key).unwrap();
        assert_eq!(read(&path), Ok(Some(key)));
        assert_eq!(fs::metadata(&path).unwrap().len(), 65);
        save(&path, &key).unwrap();
        assert_eq!(save(&path, &[b'0'; 64]), Err(CONFLICT));
        assert_eq!(read(&path), Ok(Some(key)));
        fs::write(&path, b"bad").unwrap();
        assert!(save(&path, &key).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"bad");
        fs::remove_file(path).unwrap();
        drop(guard);
        fs::remove_dir(dir).unwrap();
    }
}
