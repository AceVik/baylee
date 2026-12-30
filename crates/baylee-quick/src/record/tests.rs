use super::*;

fn binding() -> Binding {
    Binding {
        origin: "https://central.example".into(),
        account: *uuid::uuid!("01941601-2345-7123-8000-0123456789ab").as_bytes(),
        epoch: 17,
        name: "ëxample".into(),
        device: *uuid::uuid!("01941601-2346-7456-9abc-123456789abc").as_bytes(),
    }
}

fn wrap(binding: Binding) -> Record {
    Record::wrap(
        binding,
        Blob(vec![11; 256]),
        &Secret::copy(&[1; 32]),
        &Secret::copy(&[2; 32]),
        &[3; 32],
    )
    .unwrap()
}

#[test]
fn authenticates_every_byte_including_the_seal_and_metadata() {
    let bytes = wrap(binding()).encode().unwrap();
    let secret = Secret::copy(&[1; 32]);
    let half = Secret::copy(&[2; 32]);
    let record = Record::parse(&bytes).unwrap();
    assert!(
        record
            .open(&binding(), &secret, &half)
            .unwrap()
            .as_ref()
            .eq(&[3; 32])
    );
    assert!(record.open(&binding(), &secret, &secret).is_err());
    assert!(record.open(&binding(), &half, &half).is_err());
    for i in 0..bytes.len() {
        let mut altered = bytes.clone();
        altered[i] ^= 1;
        if let Ok(other) = Record::parse(&altered) {
            assert!(
                other.open(other.binding(), &secret, &half).is_err(),
                "byte {i}"
            );
        }
    }
    for change in 0..5 {
        let mut expected = binding();
        match change {
            0 => expected.account[15] ^= 1,
            1 => expected.device[15] ^= 1,
            2 => expected.epoch += 1,
            3 => expected.name.push('x'),
            _ => expected.origin.push('x'),
        }
        assert!(record.open(&expected, &secret, &half).is_err());
    }
}

#[cfg(feature = "dev-software")]
#[test]
fn restored_secret_signs_for_the_enrolled_key_before_opening_the_master() {
    use crate::{Outcome, Sealer, Software};
    let system = Software::default();
    let secret = Secret::generate().unwrap();
    let public = secret.public_key().unwrap();
    let half = Secret::generate().unwrap();
    let master = Secret::generate().unwrap();
    let blob = system.seal(secret.bytes()).unwrap();
    let record = Record::wrap(binding(), blob, &secret, &half, master.bytes()).unwrap();
    drop(secret);
    let restored = Record::parse(&record.encode().unwrap()).unwrap();
    let Some(Outcome::Unsealed(released)) = system.unseal(restored.blob(), None, "test").poll()
    else {
        panic!("no device reply");
    };
    let nonce = [19; 32];
    let signature = restored.binding().sign(&released, &nonce).unwrap();
    let key = ed25519_dalek::VerifyingKey::from_bytes(&public).unwrap();
    let signature = ed25519_dalek::Signature::from_bytes(&signature);
    key.verify_strict(&binding().message(&nonce).unwrap(), &signature)
        .unwrap();
    assert!(
        key.verify_strict(&binding().message(&[20; 32]).unwrap(), &signature)
            .is_err()
    );
    let opened = restored.open(&binding(), &released, &half).unwrap();
    assert!(opened.as_ref().eq(master.bytes()));
    system.forget(restored.blob()).unwrap();
    assert!(matches!(
        system.unseal(restored.blob(), None, "test").poll(),
        Some(Outcome::KeyDead)
    ));
}

#[test]
fn rejects_truncation_overflow_trailing_bytes_and_old_versions() {
    let mut bytes = wrap(binding()).encode().unwrap();
    for i in 0..bytes.len() {
        assert!(Record::parse(&bytes[..i]).is_err());
    }
    bytes.push(0);
    assert!(Record::parse(&bytes).is_err());
    bytes.pop();
    bytes[7] = b'0';
    assert!(Record::parse(&bytes).is_err());
    bytes[7] = b'1';
    bytes[8..10].fill(255);
    assert!(Record::parse(&bytes).is_err());
    assert!(Record::parse(&vec![0; MAX_RECORD + 1]).is_err());
    for origin in [
        "https://central.example/",
        "https://u@central.example",
        "http://central.example",
        "null",
        "https://x#y",
    ] {
        let mut foreign = binding();
        foreign.origin = origin.into();
        assert!(foreign.validate().is_err());
    }
}

#[test]
fn login_vectors() {
    use std::fmt::Write as _;
    fn hex(bytes: &[u8]) -> String {
        bytes.iter().fold(String::new(), |mut s, b| {
            write!(s, "{b:02x}").unwrap();
            s
        })
    }
    for (n, origin, expected_public, expected_signature) in [
        (
            0,
            "001768747470733a2f2f63656e7472616c2e6578616d706c65",
            "1cb743e83732a5151bbe31c210015fdbfd6bbabd88af9f696fd8ad41ec48a559",
            "de693276e2f79f5b8a147cc5c7daec67fcfc8cb006393c24b860c79e1e4b88a2de8e87670df8876703200b99958a9854716ba003badf1f5ac3fc3ca5e070900a",
        ),
        (
            1,
            "001c68747470733a2f2f63656e7472616c2e6578616d706c653a38343433",
            "4a2a759dcc46ff042afdbe54aae18601299894dec7f6cb53c9c96d7a8e34c3f1",
            "54026248001c805ed828ccb00ddea6389cd26d59984077c28f011069a502ee75b1ba96fcc190a31f60e309e263fcd9fecc9e9e81b696d4091543fd3acdfc5508",
        ),
    ] {
        let mut who = binding();
        if n == 1 {
            who.origin = "https://central.example:8443".into();
        }
        let secret = Secret::copy(&[n; 32]);
        let nonce = [0xa0 + n; 32];
        let public = secret.public_key().unwrap();
        let signature = who.sign(&secret, &nonce).unwrap();
        let message = who.message(&nonce).unwrap();
        let context = "6261796c65652f717569636b2f6c6f67696e2f763100";
        let ids = "019416012345712380000123456789ab01941601234674569abc123456789abc";
        let challenge = if n == 0 { "a0" } else { "a1" }.repeat(32);
        assert_eq!(hex(&message), format!("{context}{origin}{ids}{challenge}"));
        assert_eq!(hex(&public), expected_public);
        assert_eq!(hex(&signature), expected_signature);
        ed25519_dalek::VerifyingKey::from_bytes(&public)
            .unwrap()
            .verify_strict(&message, &ed25519_dalek::Signature::from_bytes(&signature))
            .unwrap();
    }
}

#[cfg(any(unix, windows))]
#[test]
fn another_process_cannot_replace_the_record_during_unlock() {
    const ROOT: &str = "BAYLEE_QUICK_TEST_STORE";
    if let Some(path) = std::env::var_os(ROOT) {
        assert!(matches!(crate::Store::at(path.as_ref()), Err(Error::Busy)));
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let store = crate::Store::at(root.path()).unwrap();
    let id = binding().account;
    store.mark_offered(id).unwrap();
    let test = std::process::Command::new(std::env::current_exe().unwrap())
        .arg("another_process_cannot_replace_the_record_during_unlock")
        .env(ROOT, root.path())
        .output()
        .unwrap();
    assert!(test.status.success());
    assert!(String::from_utf8_lossy(&test.stdout).contains("1 passed"));
    drop(store);
    assert!(crate::Store::at(root.path()).unwrap().offered(id).unwrap());
}

#[cfg(any(unix, windows))]
#[test]
fn four_accounts_replace_and_remove_only_the_selected_device() {
    let root = tempfile::tempdir().unwrap();
    let mut store = crate::Store::at(root.path()).unwrap();
    assert!(matches!(crate::Store::at(root.path()), Err(Error::Busy)));
    let mut who = binding();
    for id in 1..=4 {
        who.account[15] = id;
        assert!(store.put(&wrap(who.clone())).unwrap().is_none());
    }
    assert!(matches!(store.put(&wrap(binding())), Err(Error::Full)));
    who.device[15] ^= 1;
    let replacement = wrap(who);
    let old = store.put(&replacement).unwrap().unwrap();
    store.remove(&old).unwrap();
    drop(store);
    let mut store = crate::Store::at(root.path()).unwrap();
    assert_eq!(store.records().unwrap().len(), 4);
    store.remove(&replacement).unwrap();
    assert_eq!(store.records().unwrap().len(), 3);
    store.put(&wrap(binding())).unwrap();
    let dir = root.path().join("quick");
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 5);

    // A file this build cannot read shuts out nobody else, and it gives way
    // only where no other place is free.
    for unread in [
        vec![0; MAX_RECORD + 1],
        b"written by a newer build".to_vec(),
    ] {
        std::fs::write(dir.join("1.quick"), &unread).unwrap();
        assert_eq!(store.records().unwrap().len(), 3);
        let last = store.records().unwrap().pop().unwrap();
        store.remove(&last).unwrap();
        assert!(store.put(&last).unwrap().is_none());
        assert_eq!(std::fs::read(dir.join("1.quick")).unwrap(), unread);
        let mut first = binding();
        first.account[15] = 1;
        assert!(store.put(&wrap(first)).unwrap().is_none());
        assert_eq!(store.records().unwrap().len(), 4);
    }
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 5);
}

#[cfg(unix)]
#[test]
fn file_and_directory_are_private_and_links_are_refused() {
    use std::{
        fs,
        os::unix::fs::{MetadataExt, PermissionsExt, symlink},
    };
    let root = tempfile::tempdir().unwrap();
    let mut store = crate::Store::at(root.path()).unwrap();
    store.put(&wrap(binding())).unwrap();
    let dir = root.path().join("quick");
    let file = dir.join("1.quick");
    assert_eq!(fs::metadata(&dir).unwrap().mode() & 0o777, 0o700);
    assert_eq!(fs::metadata(&file).unwrap().mode() & 0o777, 0o600);
    let link = dir.join("2.quick");
    fs::hard_link(&file, &link).unwrap();
    assert!(store.records().is_err());
    fs::remove_file(&link).unwrap();
    symlink(&file, &link).unwrap();
    assert!(store.records().is_err());
    fs::remove_file(&link).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(store.records().is_err());
    drop(store);
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(crate::Store::at(root.path()).is_err());
}
