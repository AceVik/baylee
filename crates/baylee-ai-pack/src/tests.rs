//! Synthetic exports only. The test graphs are opaque non-executable bytes.

use std::fs;
use std::io::Cursor;
use std::path::Path;

use anyhow::Result;
use serde_json::{Value, json};

use super::{FILES, MAGIC, MAX_MANIFEST, copy_verified_file, digest, pack, unpack, verify};

fn fixture(dir: &Path) -> Result<()> {
    let catalog = json!({
        "dsl_source_sha256": "1".repeat(64),
        "nodes": [{"bytes": [], "children": [], "tag": 0},
                  {"bytes": [1, 2, 255], "children": [0], "tag": 1}],
        "roots": {"b": 1}, "tags": ["Unknown", "Example"], "version": 1,
    });
    let metadata = json!({
        "structure_sha256": digest(&serde_json::to_vec(&catalog)?),
        "source_checkpoint_sha256": "a".repeat(64),
        "model_version": 5, "encoder_version": 11, "structure_version": 1,
        "sampling_version": 2, "trajectory_version": 2, "thinking_steps": 3,
        "architecture": "baylee_ai_v5_relational_v2_candidate_v3",
        "d_model": 16, "n_heads": 4, "n_layers": 1, "entity_feat_width": 169, "cand_feat_width": 53,
        "config": {
            "thinking_revision": 3, "max_thinking_steps": 11, "default_thinking_steps": 3,
            "deliberation_steps": 11, "scratchpad_steps": 2, "candidate_context_revision": 3,
            "relational_revision": 2, "global_feat_width": 80,
            "d_model": 16, "n_heads": 4, "n_layers": 1, "entity_feat_width": 169, "cand_feat_width": 53
        },
        "thinking_outputs": {"contract": "deliberation_v2", "names": ["think_confidence"],
            "depth": "deliberation_steps", "trained_steps": 11, "scratchpad_steps": 2},
        "graphs": {"0": "model.k0.onnx", "3": "model.k3.onnx", "5": "model.k5.onnx",
                   "7": "model.k7.onnx", "11": "model.k11.onnx"}
    });
    fs::write(dir.join(FILES[0].0), serde_json::to_vec(&metadata)?)?;
    // Whitespace is preserved on disk, but omitted from the structure hash.
    fs::write(dir.join(FILES[1].0), serde_json::to_vec_pretty(&catalog)?)?;
    for (name, _) in &FILES[2..7] {
        fs::write(dir.join(name), name.as_bytes())?;
    }
    fs::copy(dir.join(FILES[3].0), dir.join(FILES[7].0))?;
    fs::write(dir.join("net.pt"), b"never-include-this")?;
    Ok(())
}

#[test]
fn shifted_graphs_share_chunks_and_restore_all_original_bytes() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let src = dir.path();
    fixture(src)?;
    let mut counter = 47_u32;
    let mut shared = vec![0; 1024 * 1024];
    for byte in &mut shared {
        counter = counter.wrapping_mul(22_695_477).wrapping_add(1);
        *byte = counter.to_be_bytes()[0];
    }
    for (i, (name, _)) in FILES[2..7].iter().enumerate() {
        let mut graph = vec![1; 19 * (i + 1)];
        graph.extend_from_slice(&shared);
        graph.extend_from_slice(name.as_bytes());
        fs::write(src.join(name), graph)?;
    }
    fs::copy(src.join(FILES[3].0), src.join(FILES[7].0))?;
    let path = src.join("release.pack");
    let receipt = pack(src, &path)?;
    assert!(receipt.pack_bytes < receipt.unpacked_bytes / 2);
    assert_eq!(receipt.files.len(), 8);
    let bytes = fs::read(&path)?;
    assert_eq!(u64::try_from(bytes.len())?, receipt.pack_bytes);
    assert!(!bytes.windows(18).any(|s| s == b"never-include-this"));
    let pin = &receipt.manifest_sha256;
    assert_eq!(verify(Cursor::new(&bytes), pin)?, receipt);
    let output = src.join("release");
    assert_eq!(unpack(fs::File::open(&path)?, pin, &output)?, receipt);
    assert_eq!(fs::read_dir(&output)?.count(), 8);
    for (name, _) in FILES {
        assert_eq!(fs::read(src.join(name))?, fs::read(output.join(name))?);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        assert_eq!(fs::metadata(&output)?.permissions().mode() & 0o077, 0);
        assert_eq!(
            fs::metadata(output.join("model.onnx"))?
                .permissions()
                .mode()
                & 0o077,
            0
        );
    }
    let other = src.join("repacked");
    assert_eq!(pack(&output, &other)?, receipt);
    assert_eq!(fs::read(other)?, bytes);
    Ok(())
}

fn manifest_start(data: &[u8]) -> usize {
    let end = data.len() - 12;
    end - u32::from_le_bytes(data[end..end + 4].try_into().unwrap()) as usize
}

#[test]
fn selected_file_streams_to_memory_with_no_implicit_trust_in_other_graphs() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let src = dir.path();
    fixture(src)?;
    let path = src.join("release.pack");
    let receipt = pack(src, &path)?;
    let pin = &receipt.manifest_sha256;
    let mut bytes = fs::read(&path)?;
    for file in &receipt.files {
        let mut output = Vec::new();
        let actual = copy_verified_file(Cursor::new(&bytes), pin, &file.name, &mut output)?;
        assert_eq!(&actual, file);
        assert_eq!(output, fs::read(src.join(&file.name))?);
    }
    let mut sink = Vec::new();
    for name in ["net.pt", "../model.onnx", "model.k1.onnx"] {
        assert!(copy_verified_file(Cursor::new(&bytes), pin, name, &mut sink).is_err());
    }
    let mut full = [0; 1];
    assert!(copy_verified_file(Cursor::new(&bytes), pin, "model.onnx", &mut full[..]).is_err());
    assert_eq!(full, [b'm']);
    let corrupt = manifest_start(&bytes) - 1;
    bytes[corrupt] ^= 1;
    assert!(copy_verified_file(Cursor::new(&bytes), pin, "model.k11.onnx", &mut sink).is_err());
    assert!(sink.is_empty());
    copy_verified_file(Cursor::new(&bytes), pin, "model.onnx", &mut sink)?;
    assert_eq!(sink, fs::read(src.join("model.onnx"))?);
    assert!(verify(Cursor::new(&bytes), pin).is_err());
    Ok(())
}

#[test]
fn pin_precedes_parsing_and_late_corruption_never_publishes() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let src = dir.path();
    fixture(src)?;
    let archive = src.join("release.pack");
    let pin = pack(src, &archive)?.manifest_sha256;
    let original = fs::read(archive)?;
    let start = manifest_start(&original);
    let mut bytes = original.clone();
    bytes[start] = 0xff;
    let error = verify(Cursor::new(&bytes), &pin).unwrap_err();
    assert!(error.to_string().contains("manifest SHA-256 mismatch"));
    let out = src.join("release");
    for offset in [0, start - 1, start, bytes.len() - 1] {
        bytes.clone_from(&original);
        bytes[offset] ^= 1;
        assert!(unpack(Cursor::new(&bytes), &pin, &out).is_err());
        assert!(!out.exists());
        assert!(!src.join("release.installing").exists());
    }
    let mut bytes = original;
    bytes.extend_from_slice(b"x");
    assert!(verify(Cursor::new(&bytes), &pin).is_err());
    bytes.truncate(bytes.len() - 2);
    assert!(verify(Cursor::new(&bytes), &pin).is_err());
    let mut oversized = u32::try_from(MAX_MANIFEST + 1)?.to_le_bytes().to_vec();
    oversized.extend_from_slice(MAGIC);
    assert!(verify(Cursor::new(oversized), &pin).is_err());
    Ok(())
}

#[test]
fn even_a_pinned_manifest_must_obey_the_format() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let src = dir.path();
    fixture(src)?;
    let archive = src.join("release.pack");
    pack(src, &archive)?;
    let bytes = fs::read(archive)?;
    let start = manifest_start(&bytes);
    let original: Value = serde_json::from_slice(&bytes[start..bytes.len() - 12])?;
    for (pointer, replacement) in [
        ("/version", json!(2)),
        ("/files/0/name", json!("../bad")),
        ("/files/1/name", json!("model.onnx.json")),
        ("/files/4/chunks", json!([u32::MAX])),
        ("/files/4/sha256", json!("0".repeat(64))),
        ("/files/4/bytes", json!(u64::MAX)),
        ("/files/7/chunks", json!([2])),
        ("/chunks/0/bytes", json!(0)),
        ("/chunks/1/bytes", json!(u32::MAX)),
    ] {
        let mut manifest = original.clone();
        *manifest.pointer_mut(pointer).unwrap() = replacement;
        let json = serde_json::to_vec(&manifest)?;
        let mut changed = bytes[..start].to_vec();
        changed.extend_from_slice(&json);
        changed.extend_from_slice(&u32::try_from(json.len())?.to_le_bytes());
        changed.extend_from_slice(MAGIC);
        assert!(
            verify(Cursor::new(changed), &digest(&json)).is_err(),
            "{pointer}"
        );
    }
    Ok(())
}

#[test]
fn inconsistent_fp32_export_is_rejected_and_partial_pack_removed() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let src = dir.path();
    fixture(src)?;
    let path = src.join("model.onnx.json");
    let original: Value = serde_json::from_slice(&fs::read(&path)?)?;
    let archive = src.join("release.pack");
    for (key, value) in [
        ("precision", json!("float16")),
        ("structure_sha256", json!("b".repeat(64))),
        ("thinking_steps", json!(11)),
        ("graphs", json!({"3": "../other"})),
        ("model_version", json!(4)),
    ] {
        let mut bad = original.clone();
        bad[key] = value;
        fs::write(&path, serde_json::to_vec(&bad)?)?;
        assert!(pack(src, &archive).is_err(), "{key}");
        assert!(!archive.exists());
    }
    fs::write(path, serde_json::to_vec(&original)?)?;
    fs::write(src.join("model.onnx"), b"different")?;
    assert!(pack(src, &archive).is_err());
    assert!(!archive.exists());
    Ok(())
}

#[test]
fn refuses_overwrites_and_unowned_staging_directories() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let src = dir.path();
    fixture(src)?;
    let archive = src.join("release.pack");
    let pin = pack(src, &archive)?.manifest_sha256;
    let bytes = fs::read(&archive)?;
    assert!(pack(src, &archive).is_err());
    assert_eq!(fs::read(&archive)?, bytes);
    let out = src.join("existing");
    fs::create_dir(&out)?;
    assert!(unpack(Cursor::new(&bytes), &pin, &out).is_err());
    let staging = src.join("other.installing");
    fs::create_dir(&staging)?;
    assert!(unpack(Cursor::new(&bytes), &pin, &src.join("other")).is_err());
    assert!(staging.exists());
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let path = src.join("model.onnx");
        fs::remove_file(&path)?;
        symlink(src.join("model.k3.onnx"), &path)?;
        assert!(pack(src, &src.join("second.pack")).is_err());
        let link = src.join("dangling");
        symlink(src.join("missing"), &link)?;
        assert!(unpack(Cursor::new(&bytes), &pin, &link).is_err());
        assert!(link.is_symlink());
    }
    Ok(())
}
