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
