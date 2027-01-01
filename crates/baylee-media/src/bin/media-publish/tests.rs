use super::*;
use baylee_media::{Scene, digest, hex};
use std::{fs, path::PathBuf};

// Public fixture only. No operator secrets are needed for these tests.
fn key() -> SigningKey {
    SigningKey::from_bytes(&[19; 32])
}

fn public() -> [u8; 32] {
    key().verifying_key().to_bytes()
}

struct Fixture {
    root: PathBuf,
    source: PathBuf,
    dir: PathBuf,
    catalog: Catalog,
}

impl Fixture {
    fn new() -> Self {
        let mut id = [0; 16];
        getrandom::fill(&mut id).unwrap();
        let root = env::temp_dir().join(format!("baylee-media-publish-{}", hex(&id)));
        fs::create_dir(&root).unwrap();
        let source = root.join("source");
        fs::create_dir(&source).unwrap();
        fs::write(source.join("private.webp"), b"must stay local").unwrap();
        let scenes = std::array::from_fn(|i| {
            let place = if i < 4 { "world" } else { "tavern" };
            let scale = if i % 4 < 2 { "" } else { "-mobile" };
            let ext = if i % 2 == 0 { "avif" } else { "mp4" };
            let file = format!("{place}{scale}.{ext}");
            fs::write(source.join(&file), file.as_bytes()).unwrap();
            Scene {
                length: file.len() as u32,
                digest: digest(file.as_bytes()),
            }
        });
        Self {
            source,
            dir: root.join("out"),
            root,
            catalog: Catalog {
                revision: 5,
                scenes,
                artwork: vec![digest(b"must stay local")],
                planes: baseline().planes.clone(),
                stickers: Vec::new(),
            },
        }
    }

    fn prepare(&self) -> Result<()> {
        files::prepare(&self.source, &self.dir, &self.catalog)
    }

    fn sign(&self) -> Result<()> {
        publish(&self.dir, &self.catalog, public(), || Ok(key()))
    }

    fn reject_before_key(&self) {
        let result = publish(&self.dir, &self.catalog, public(), || {
            panic!("key requested")
        });
        assert!(result.is_err());
    }

    fn check(&self) -> Result<()> {
        check(&self.dir, &self.catalog, &public())
    }

    fn world(&self) -> PathBuf {
        self.dir
            .join(format!("{}.avif", hex(&self.catalog.scenes[0].digest)))
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}

#[test]
fn signer_uses_only_the_compiled_catalog_and_public_files() {
    let f = Fixture::new();
    f.prepare().unwrap();
    assert_eq!(f.dir.read_dir().unwrap().count(), 8);
    assert_eq!(fs::read(f.world()).unwrap(), b"world.avif");
    assert!(!f.dir.join("private.webp").exists());
    assert!(f.prepare().is_err());
    assert!(f.check().is_err());
    fs::remove_dir_all(&f.source).unwrap();
    f.sign().unwrap();
    f.check().unwrap();
    f.reject_before_key();
    assert_eq!(f.dir.read_dir().unwrap().count(), 11);
    let signed = fs::read(f.dir.join(PLANE_CATALOG)).unwrap();
    assert_eq!(verify(&signed, &public()).unwrap(), f.catalog);
    let legacy = fs::read(f.dir.join(MANIFEST)).unwrap();
    assert_eq!(verify(&legacy, &public()).unwrap(), f.catalog.legacy());
    fs::write(f.dir.join(MANIFEST), &signed).unwrap();
    assert!(f.check().is_err());
    fs::write(f.dir.join(MANIFEST), legacy).unwrap();
    fs::write(f.world(), b"World.avif").unwrap();
    assert!(f.check().is_err());
}

#[test]
fn missing_changed_or_extra_files_never_trigger_signing() {
    let f = Fixture::new();
    let last = f.source.join("tavern-mobile.mp4");
    fs::write(&last, b"Tavern-mobile.mp4").unwrap();
    assert!(f.prepare().is_err());
    assert!(!f.dir.exists());
    fs::write(&last, b"tavern-mobile.mp4").unwrap();
    f.prepare().unwrap();
    let extra = f.dir.join("catalog.unsigned");
    fs::write(&extra, b"do not sign").unwrap();
    f.reject_before_key();
    fs::remove_file(extra).unwrap();
    fs::write(f.world(), b"WORLD.avif").unwrap();
    f.reject_before_key();
    fs::remove_file(f.world()).unwrap();
    f.reject_before_key();
}

#[cfg(unix)]
#[test]
fn even_byte_identical_links_are_disallowed() {
    use std::os::unix::fs::symlink;
    let f = Fixture::new();
    let src = f.source.join("world.avif");
    let other = f.root.join("same-bytes");
    fs::rename(&src, &other).unwrap();
    symlink(&other, &src).unwrap();
    assert!(f.prepare().is_err());
    fs::remove_file(&src).unwrap();
    fs::rename(&other, &src).unwrap();
    f.prepare().unwrap();
    fs::remove_file(f.world()).unwrap();
    symlink(&src, f.world()).unwrap();
    f.reject_before_key();
}

#[test]
fn key_mismatch_signature_damage_or_valid_but_different_catalog_fails() {
    let f = Fixture::new();
    f.prepare().unwrap();
    let wrong = SigningKey::from_bytes(&[31; 32]);
    assert!(matches!(
        publish(&f.dir, &f.catalog, public(), || Ok(wrong)),
        Err(Error::Key)
    ));
    let manifest = f.dir.join(PLANE_CATALOG);
    assert!(!manifest.exists());
    f.sign().unwrap();
    let mut damaged = fs::read(&manifest).unwrap();
    damaged[14] ^= 0x80;
    fs::write(&manifest, damaged).unwrap();
    assert!(f.check().is_err());
    let mut forged = f.catalog.clone();
    forged.artwork = vec![[88; 32]];
    fs::write(&manifest, sign(&forged, &key()).unwrap()).unwrap();
    assert!(matches!(f.check(), Err(Error::Mismatch)));
    let mut old = f.catalog.clone();
    old.revision -= 1;
    fs::write(&manifest, sign(&old, &key()).unwrap()).unwrap();
    assert!(matches!(f.check(), Err(Error::Mismatch)));
    fs::write(&manifest, vec![0; MAX_SIGNED_BYTES + 1]).unwrap();
    assert!(f.check().is_err());
}

#[test]
fn unprovisioned_or_malformed_keys_fail_without_echoing_input() {
    for rejected in ["", "\n", "xyz", &"00".repeat(32)] {
        assert!(matches!(public_key(rejected), Err(Error::Unprovisioned)));
    }
    assert_eq!(public_key(&hex(&public())).unwrap(), public());
    let seed = hex(&[19; 32]);
    for suffix in ["", "\n", "\r\n"] {
        let input = format!("{seed}{suffix}");
        let loaded = from_pipe(input.as_bytes()).unwrap();
        assert_eq!(loaded.verifying_key().to_bytes(), public());
    }
    for suffix in [" ", "\n\n", "\r", "\nmore"] {
        let input = format!("{seed}{suffix}");
        let Err(error) = from_pipe(input.as_bytes()) else {
            panic!("accepted extra input");
        };
        assert!(matches!(error, Error::Key));
        assert!(!error.to_string().contains(&seed));
    }
    assert!(matches!(from_pipe(&[0xff; 64][..]), Err(Error::Key)));
    assert!(matches!(from_pipe(&b""[..]), Err(Error::Key)));
}

#[cfg(unix)]
#[test]
fn local_signer_accepts_a_pipe_and_rejects_regular_files() {
    use std::io::Write;
    let f = Fixture::new();
    f.prepare().unwrap();
    let file = fs::File::open(f.world()).unwrap();
    assert!(matches!(pipe_only(&file), Err(Error::Terminal)));
    let (reader, mut writer) = io::pipe().unwrap();
    writeln!(writer, "{}", hex(&[19; 32])).unwrap();
    drop(writer);
    publish(&f.dir, &f.catalog, public(), || pipe_only(&reader)).unwrap();
    f.check().unwrap();
}
