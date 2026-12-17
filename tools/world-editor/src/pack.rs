//! Exact bytes and digest, shared with the Adventure simulation.
use std::fs::{self, File};
use std::io::{ErrorKind, Read, Write};
use std::path::Path;

use axum::http::StatusCode;
use baylee_world_engine::{MAX_PACK_BYTES, PackFormat, STARTER_PACK, pack_digest};
use baylee_world_protocol::{Point, Zone};
use serde::Serialize;
use tempfile::NamedTempFile;

use super::Failure;

pub(super) const LIMIT: usize = MAX_PACK_BYTES;

fn io_failure(_: impl std::fmt::Display) -> Failure {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        "Datei nicht verfügbar. Pfad und Schreibrechte prüfen.".into(),
    )
}

fn format(file: &Path) -> PackFormat {
    if file
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("json"))
    {
        PackFormat::Json
    } else {
        PackFormat::Binary
    }
}

fn convert(bytes: &[u8], target: PackFormat) -> Result<Vec<u8>, Failure> {
    target
        .convert(bytes)
        .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))
}

pub(super) fn import(bytes: &[u8]) -> Result<String, Failure> {
    String::from_utf8(convert(bytes, PackFormat::Json)?).map_err(io_failure)
}

pub(super) fn export(bytes: &[u8]) -> Result<Vec<u8>, Failure> {
    convert(bytes, PackFormat::Binary)
}

/// Computed data travels only in the validation response. Authored content
/// never supplies a portal location or a player's travel history.
#[derive(Serialize)]
pub(super) struct Validation {
    pub(super) digest: String,
    waypoints: Vec<(Zone, Point)>,
}

pub(super) fn validate(file: &Path, bytes: &[u8]) -> Result<Validation, Failure> {
    let (_, world) = format(file)
        .convert_with_world(bytes)
        .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
    Ok(Validation {
        digest: world.digest(),
        waypoints: world
            .regions()
            .iter()
            .map(|&zone| (zone, world.waypoint(zone)))
            .collect(),
    })
}

pub(super) fn read(file: &Path) -> Result<(String, String), Failure> {
    let mut bytes = Vec::new();
    let revision = match File::open(file) {
        Ok(f) => {
            f.take((LIMIT + 1) as u64)
                .read_to_end(&mut bytes)
                .map_err(io_failure)?;
            pack_digest(&bytes)
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {
            bytes.extend_from_slice(STARTER_PACK);
            "new".to_owned()
        }
        Err(e) => return Err(io_failure(e)),
    };
    Ok((import(&bytes)?, revision))
}

pub(super) fn save(file: &Path, bytes: &[u8], expected: &str) -> Result<String, Failure> {
    let output = convert(bytes, format(file))?;
    let revision = pack_digest(&output);
    let parent = file
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent).map_err(io_failure)?;
    let mut temp = NamedTempFile::new_in(parent).map_err(io_failure)?;
    temp.write_all(&output).map_err(io_failure)?;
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
    use baylee_world_engine::World;

    #[test]
    fn preview_uses_the_export_digest_and_one_runtime_waypoint_per_present_region() {
        let legacy = include_bytes!("../../../crates/baylee-world-engine/content/sonnenhain.json");
        for bytes in [legacy.as_slice(), STARTER_PACK] {
            let worker = World::from_bytes(bytes).unwrap();
            for name in ["draft.json", "draft.bayworld"] {
                let path = Path::new(name);
                let verified = validate(path, bytes).unwrap();
                let output = convert(bytes, format(path)).unwrap();
                assert_eq!(verified.digest, pack_digest(&output));
                assert_eq!(verified.waypoints.len(), worker.regions().len());
                for (&zone, entry) in worker.regions().iter().zip(&verified.waypoints) {
                    assert_eq!(*entry, (zone, worker.waypoint(zone)));
                }
                assert!(baylee_world_protocol::wire::encode(&verified).is_ok());
            }
        }
    }

    #[test]
    fn every_starter_region_is_editable_and_the_worker_reads_the_changes() {
        let draft = tempfile::tempdir().unwrap();
        let file = draft.path().join("districts.bayworld");
        let (source, revision) = read(&file).unwrap();
        let mut world: serde_json::Value = serde_json::from_str(&source).unwrap();
        assert_eq!(world["version"], 4);
        for zone in Zone::ALL {
            let key = serde_json::to_value(zone).unwrap();
            let region = &mut world[key.as_str().unwrap().to_ascii_lowercase()];
            assert!(region["exits"].as_array().is_some_and(|g| !g.is_empty()));
            region["npcs"][0]["name"]["de"] = format!("Gast aus {zone:?}").into();
        }
        let bytes = serde_json::to_vec(&world).unwrap();
        let hash = save(&file, &bytes, &revision).unwrap();
        let worker = World::load(&file).unwrap();
        assert_eq!(worker.digest(), hash);
        assert_eq!(worker.regions(), &Zone::ALL);
        for zone in Zone::ALL {
            assert_eq!(worker.zone(zone).radius(), zone.radius());
            assert_eq!(
                worker.zone(zone).npcs[0].name.de,
                format!("Gast aus {zone:?}")
            );
        }
        world.as_object_mut().unwrap().remove("summit");
        let invalid = serde_json::to_vec(&world).unwrap();
        assert_eq!(
            save(&file, &invalid, &hash).unwrap_err().0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(read(&file).unwrap().1, hash);
    }

    #[test]
    fn binary_save_export_import_and_worker_agree_on_exact_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("draft.bayworld");
        let (source, revision) = read(&file).unwrap();
        assert_eq!(revision, "new");
        assert!(!file.exists());
        let checked = validate(&file, source.as_bytes()).unwrap().digest;
        assert_eq!(save(&file, source.as_bytes(), &revision).unwrap(), checked);
        assert_eq!(checked, World::builtin().unwrap().digest());
        assert_eq!(checked, World::load(&file).unwrap().digest());
        assert_eq!(read(&file).unwrap(), (source.clone(), checked));
        let bytes = export(source.as_bytes()).unwrap();
        assert_eq!(bytes, fs::read(&file).unwrap());
        assert_eq!(import(&bytes).unwrap(), source);
        assert_eq!(
            save(&file, source.as_bytes(), "new").unwrap_err().0,
            StatusCode::CONFLICT
        );
        assert!(import(&bytes[1..]).is_err());
        assert!(import(&vec![0; LIMIT + 1]).is_err());
    }

    #[test]
    fn default_pack_is_valid_and_bad_or_stale_edits_cannot_replace_it() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("draft.json");
        let (source, revision) = read(&file).unwrap();
        let starter = include_bytes!("../../../crates/baylee-world-engine/content/sonnenhain.json");
        assert!(!file.exists());
        let hash = save(&file, starter, &revision).unwrap();
        assert_eq!(hash, World::from_json(starter).unwrap().digest());
        assert_eq!(
            save(&file, b"{}", &hash).unwrap_err().0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        let altered = format!("{source}\n");
        assert_eq!(
            save(&file, altered.as_bytes(), &revision).unwrap_err().0,
            StatusCode::CONFLICT
        );
        assert_eq!(fs::read(&file).unwrap().as_slice(), starter);
        let next = save(&file, altered.as_bytes(), &hash).unwrap();
        assert_ne!(hash, next);
        assert_eq!(fs::read(&file).unwrap(), altered.as_bytes());
    }
}
