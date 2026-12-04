use super::*;

#[test]
fn release_engine_inputs_read_the_workspace_manifests() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    workspace_inputs(&root, &mut Sha256::new()).unwrap();
}

#[test]
fn a_signed_worker_can_be_reused_only_for_its_recorded_inputs() {
    use baylee_update::sign::{SigningKey, sign};
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("worker.zip");
    let sig = temp.path().join("worker.sig");
    let bin = temp.path().join(PACKAGE);
    let key = SigningKey::from_bytes(&[7; 32]);
    let keys = [key.verifying_key()];
    let component = Component {
        target: "x86_64-unknown-linux-gnu",
        inputs: "original",
    };
    pack(
        &component,
        fs::File::create(&file).unwrap(),
        &mut b"the original worker".as_slice(),
    )
    .unwrap();
    fs::write(&sig, sign(&key, &fs::read(&file).unwrap())).unwrap();
    let changed = Component {
        inputs: "changed engine",
        ..component
    };
    assert!(extract(&changed, &file, &sig, &bin, &keys).is_err());
    assert!(!bin.exists());
    extract(&component, &file, &sig, &bin, &keys).unwrap();
    assert_eq!(fs::read(&bin).unwrap(), b"the original worker");
    fs::write(&file, b"changed bytes").unwrap();
    assert!(extract(&component, &file, &sig, &bin, &keys).is_err());
    assert_eq!(fs::read(&bin).unwrap(), b"the original worker");
}

/// A renderer crate's sources stay out of the engine's key only because no
/// engine links it: walk `baylee-engine-local`'s workspace dependencies (every
/// normal table, target-specific ones included) and find none of them.
#[test]
fn renderer_crates_are_outside_the_engine() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut seen = std::collections::BTreeSet::new();
    let mut queue = vec!["baylee-engine-local".to_owned()];
    while let Some(name) = queue.pop() {
        if !seen.insert(name.clone()) {
            continue;
        }
        let manifest = fs::read_to_string(root.join("crates").join(&name).join("Cargo.toml"))
            .unwrap_or_default();
        let mut normal = false;
        for line in manifest.lines() {
            if line.starts_with('[') {
                normal = line.ends_with("dependencies]")
                    && !line.contains("dev-dependencies")
                    && !line.contains("build-dependencies");
            } else if normal {
                let key = line.split(['.', ' ', '=']).next().unwrap_or_default();
                if key.starts_with("baylee-") {
                    queue.push(key.to_owned());
                }
            }
        }
    }
    assert!(seen.contains("baylee-engine"), "the walk found {seen:?}");
    for name in RENDERER_CRATES {
        assert!(!seen.contains(name), "the engine links {name}");
        assert!(!engine_input(
            format!("crates/{name}/src/lib.rs").as_bytes()
        ));
        assert!(engine_input(format!("crates/{name}/Cargo.toml").as_bytes()));
    }
    assert!(engine_input(b"crates/baylee-engine/src/lib.rs"));
}
