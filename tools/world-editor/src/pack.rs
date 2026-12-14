//! Exact bytes and digest, shared with the Adventure simulation.
use std::fs::{self, File};
use std::io::{ErrorKind, Read, Write};
use std::path::Path;

use axum::http::StatusCode;
use baylee_world_engine::World;
use tempfile::NamedTempFile;

use super::Failure;

pub(super) const LIMIT: usize = 512 * 1024;
const STARTER: &[u8] =
    include_bytes!("../../../crates/baylee-world-engine/content/sonnenhain.json");

fn io_failure(_: impl std::fmt::Display) -> Failure {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        "Datei nicht verfügbar. Pfad und Schreibrechte prüfen.".into(),
    )
}

pub(super) fn validate(bytes: &[u8]) -> Result<String, Failure> {
    World::from_json(bytes)
        .map(|w| w.digest())
        .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))
}

pub(super) fn read(file: &Path) -> Result<(String, String), Failure> {
    let mut bytes = Vec::new();
    let revision = match File::open(file) {
        Ok(f) => {
            f.take((LIMIT + 1) as u64)
                .read_to_end(&mut bytes)
                .map_err(io_failure)?;
            validate(&bytes)?
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {
            validate(STARTER)?;
            bytes.extend_from_slice(STARTER);
            "new".to_owned()
        }
        Err(e) => return Err(io_failure(e)),
    };
    Ok((String::from_utf8(bytes).map_err(io_failure)?, revision))
}

pub(super) fn save(file: &Path, bytes: &[u8], expected: &str) -> Result<String, Failure> {
    let revision = validate(bytes)?;
    let parent = file
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent).map_err(io_failure)?;
    let mut temp = NamedTempFile::new_in(parent).map_err(io_failure)?;
    temp.write_all(bytes).map_err(io_failure)?;
    temp.as_file_mut().sync_all().map_err(io_failure)?;
    if read(file)?.1 != expected {
        return Err((StatusCode::CONFLICT,
            "Die Datei wurde außerhalb des Editors geändert. Entwurf exportieren und Seite neu laden.".into()));
    }
    if expected == "new" {
        temp.persist_noclobber(file).map_err(io_failure)?;
    } else {
        temp.persist(file).map_err(io_failure)?;
    }
    Ok(revision)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_pack_is_valid_and_bad_or_stale_edits_cannot_replace_it() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("draft.json");
        let (source, revision) = read(&file).unwrap();
        assert_eq!(source.as_bytes(), STARTER);
        assert!(!file.exists());
        let hash = save(&file, STARTER, &revision).unwrap();
        assert_eq!(hash, World::builtin().unwrap().digest());
        assert_eq!(
            save(&file, b"{}", &hash).unwrap_err().0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        let altered = format!("{source}\n");
        assert_eq!(
            save(&file, altered.as_bytes(), &revision).unwrap_err().0,
            StatusCode::CONFLICT
        );
        assert_eq!(fs::read(&file).unwrap(), STARTER);
        let next = save(&file, altered.as_bytes(), &hash).unwrap();
        assert_ne!(hash, next);
        assert_eq!(fs::read(&file).unwrap(), altered.as_bytes());
    }
}
