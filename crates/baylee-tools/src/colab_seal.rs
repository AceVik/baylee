//! `tools colab-seal --recipient age1...`: hands the `colab` rclone remote to a Colab runtime without the Colab secret store.
//!
//! The runtime generates an X25519 identity and shows only its public recipient. This tool runs `rclone config dump` as a child
//! process, keeps its stdout in memory, takes the `colab` object alone, encrypts that JSON to the recipient and prints the armored
//! ciphertext, nothing else. The plaintext is never printed, logged, written to a file or put into an error: every failure ends in
//! one generic message.
// age 0.13 deprecates classic X25519 recipients; pyrage on the Colab runtime speaks only those, so this is deliberate.
#![allow(deprecated)]

use std::io::Write;
use std::process::{Command, Stdio};
use std::str::FromStr;

use age::x25519::Recipient;
use anyhow::{Result, bail};
use clap::Parser;
use serde_json::Value;

/// The only message a failure prints.
const FAILED: &str = "colab-seal failed";

#[derive(Parser)]
pub struct Args {
    /// Public recipient of the runtime's identity (`age1...`).
    #[arg(long)]
    recipient: String,
}

/// `config` (the JSON of `rclone config dump`): its `colab` object, encrypted to `recipient`, armored.
/// The error carries no detail on purpose.
fn seal(config: &[u8], recipient: &str) -> std::result::Result<String, ()> {
    let recipient = Recipient::from_str(recipient).map_err(|_| ())?;
    let all: Value = serde_json::from_slice(config).map_err(|_| ())?;
    let remote = all
        .get("colab")
        .filter(|remote| remote.is_object())
        .ok_or(())?;
    let plain = serde_json::to_vec(remote).map_err(|_| ())?;
    let encryptor =
        age::Encryptor::with_recipients(std::iter::once(&recipient as &dyn age::Recipient))
            .map_err(|_| ())?;
    let mut armored = Vec::new();
    let out = age::armor::ArmoredWriter::wrap_output(&mut armored, age::armor::Format::AsciiArmor)
        .map_err(|_| ())?;
    let mut writer = encryptor.wrap_output(out).map_err(|_| ())?;
    writer.write_all(&plain).map_err(|_| ())?;
    writer
        .finish()
        .and_then(age::armor::ArmoredWriter::finish)
        .map_err(|_| ())?;
    String::from_utf8(armored).map_err(|_| ())
}

/// `rclone config dump` with stdout captured in memory; stderr and stdin are not connected.
fn dump() -> std::result::Result<Vec<u8>, ()> {
    let out = Command::new("rclone")
        .args(["config", "dump"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .map_err(|_| ())?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(())
    }
}

/// The sealed `colab` remote for `recipient` (armored), for callers inside this crate (`h2b-launch`); no detail on failure.
pub(crate) fn sealed_for(recipient: &str) -> Result<String> {
    dump()
        .and_then(|config| seal(&config, recipient))
        .map_err(|()| anyhow::anyhow!(FAILED))
}

pub fn run(args: &Args) -> Result<()> {
    let Ok(sealed) = dump().and_then(|config| seal(&config, &args.recipient)) else {
        bail!(FAILED);
    };
    print!("{sealed}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use super::*;

    /// A made-up config: never the real one.
    const DUMMY: &str = r#"{"colab":{"type":"drive","scope":"drive.file","token":"DUMMY-TOKEN-1","root_folder_id":"dummy-root"},
        "gdrive":{"type":"drive","token":"DUMMY-OTHER-REMOTE"}}"#;

    fn open(sealed: &str, identity: &age::x25519::Identity) -> Vec<u8> {
        let reader = age::armor::ArmoredReader::new(sealed.as_bytes());
        let decryptor = age::Decryptor::new(reader).unwrap();
        let mut plain = Vec::new();
        decryptor
            .decrypt(std::iter::once(identity as &dyn age::Identity))
            .unwrap()
            .read_to_end(&mut plain)
            .unwrap();
        plain
    }

    #[test]
    fn roundtrip_carries_only_the_colab_remote() {
        let identity = age::x25519::Identity::generate();
        let sealed = seal(DUMMY.as_bytes(), &identity.to_public().to_string()).unwrap();
        assert!(sealed.starts_with("-----BEGIN AGE ENCRYPTED FILE-----"));
        assert!(
            !sealed.contains("DUMMY"),
            "the ciphertext shows no plaintext"
        );
        let plain: Value = serde_json::from_slice(&open(&sealed, &identity)).unwrap();
        assert_eq!(plain["token"], "DUMMY-TOKEN-1");
        assert_eq!(plain["scope"], "drive.file");
        assert!(
            !plain.to_string().contains("DUMMY-OTHER-REMOTE"),
            "the other remote stays behind"
        );
    }

    #[test]
    fn another_identity_cannot_open_it() {
        let sealed = seal(
            DUMMY.as_bytes(),
            &age::x25519::Identity::generate().to_public().to_string(),
        )
        .unwrap();
        let stranger = age::x25519::Identity::generate();
        let decryptor =
            age::Decryptor::new(age::armor::ArmoredReader::new(sealed.as_bytes())).unwrap();
        assert!(
            decryptor
                .decrypt(std::iter::once(&stranger as &dyn age::Identity))
                .is_err()
        );
    }

    #[test]
    fn failures_have_no_detail() {
        let recipient = age::x25519::Identity::generate().to_public().to_string();
        assert!(seal(DUMMY.as_bytes(), "not-a-recipient").is_err());
        assert!(seal(b"not json DUMMY-TOKEN-1", &recipient).is_err());
        assert!(seal(br#"{"gdrive":{"token":"DUMMY-OTHER-REMOTE"}}"#, &recipient).is_err());
        assert!(seal(br#"{"colab":"DUMMY-TOKEN-1"}"#, &recipient).is_err());
        assert_eq!(FAILED, "colab-seal failed");
    }
}
