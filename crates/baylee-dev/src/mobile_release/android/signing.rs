//! The disposable training build uses the SDK's public debug identity.
//! A shipping build always needs an explicitly provisioned release key.
use super::{Sdk, checked};
use anyhow::{Context, Result, ensure};
use std::{
    env,
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
    process::Command,
};

const STORE_PASS: &str = "BAYLEE_ANDROID_STORE_PASSWORD";
const KEY_PASS: &str = "BAYLEE_ANDROID_KEY_PASSWORD";

fn apksigner(sdk: &Sdk) -> Command {
    let mut java = sdk.command("java");
    java.arg("-jar").arg(sdk.tools.join("lib/apksigner.jar"));
    java
}

fn required(name: &str) -> Result<OsString> {
    env::var_os(name)
        .filter(|v| !v.is_empty())
        .with_context(|| format!("set {name} for Android release signing"))
}

struct SigningKey {
    store: PathBuf,
    alias: Option<OsString>,
    store_pass: OsString,
    key_pass: OsString,
}

fn release_store() -> Result<(PathBuf, OsString)> {
    let path = PathBuf::from(required("BAYLEE_ANDROID_KEYSTORE")?);
    let alias = required("BAYLEE_ANDROID_ALIAS")?;
    ensure!(
        !alias.eq_ignore_ascii_case(OsStr::new("androiddebugkey"))
            && !path
                .file_name()
                .is_some_and(|name| name.eq_ignore_ascii_case(OsStr::new("debug.keystore"))),
        "a debug keystore cannot sign the release"
    );
    ensure!(path.is_file(), "missing Android release keystore");
    Ok((path, alias))
}

impl SigningKey {
    fn load(training: bool) -> Result<Self> {
        let key = if training {
            let home = env::var_os("ANDROID_USER_HOME")
                .map(PathBuf::from)
                .or_else(|| env::home_dir().map(|dir| dir.join(".android")))
                .context("cannot locate the Android user directory")?;
            // Android's standard, non-secret debug key for local tooling.
            Self {
                store: home.join("debug.keystore"),
                alias: None,
                store_pass: "android".into(),
                key_pass: "android".into(),
            }
        } else {
            let (path, alias) = release_store()?;
            let store_pass = required(STORE_PASS)?;
            let key_pass = env::var_os(KEY_PASS)
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| store_pass.clone());
            Self {
                store: path,
                alias: Some(alias),
                store_pass,
                key_pass,
            }
        };
        ensure!(
            key.store.is_file(),
            "Android keystore does not exist: {}",
            key.store.display()
        );
        Ok(key)
    }

    fn check(&self, sdk: &Sdk) -> Result<()> {
        let mut cmd = sdk.command("keytool");
        cmd.args([
            "-J-Duser.language=en",
            "-J-Duser.country=US",
            "-list",
            "-v",
            "-keystore",
        ])
        .arg(&self.store)
        .arg("-storepass:env")
        .arg(STORE_PASS)
        .env(STORE_PASS, &self.store_pass);
        if let Some(alias) = &self.alias {
            cmd.arg("-alias").arg(alias);
        }
        let result = cmd
            .output()
            .context("checking Android keystore with JDK keytool")?;
        let training = self.alias.is_none();
        let name = if training { "training" } else { "release" };
        ensure!(
            result.status.success(),
            "keytool could not verify the {name} keystore, store password and alias"
        );
        let report = String::from_utf8_lossy(&result.stdout);
        ensure!(
            report.matches("Entry type: PrivateKeyEntry").count() == 1,
            "expected one {name} signing key"
        );
        let dn = report
            .lines()
            .find_map(|line| line.strip_prefix("Owner: "))
            .context("missing Android key certificate")?;
        check_identity(dn, training)
    }

    fn configure(&self, command: &mut Command) {
        if let Some(alias) = &self.alias {
            command.arg("--ks-key-alias").arg(alias);
        }
        command
            .env(STORE_PASS, &self.store_pass)
            .env(KEY_PASS, &self.key_pass)
            .arg("--ks")
            .arg(&self.store)
            .arg("--ks-pass")
            .arg(format!("env:{STORE_PASS}"))
            .arg("--key-pass")
            .arg(format!("env:{KEY_PASS}"));
    }
}

/// The SDK's debug key, for what never leaves this machine.
pub(super) fn preflight_debug(sdk: &Sdk) -> Result<()> {
    checked(apksigner(sdk).arg("version"))?;
    SigningKey::load(true)?.check(sdk)
}

pub(super) fn preflight_release(sdk: &Sdk, interactive: bool) -> Result<()> {
    use std::io::{self, IsTerminal};
    checked(apksigner(sdk).arg("version"))?;
    if interactive {
        ensure!(
            io::stdin().is_terminal()
                && io::stdout().is_terminal()
                && io::stderr().is_terminal()
                && env::var_os("CI").is_none(),
            "interactive signing requires a local terminal"
        );
        release_store().map(drop)
    } else {
        SigningKey::load(false)?.check(sdk)
    }
}

/// Signs `unsigned`, verifies the result and answers the SHA-256 of the
/// certificate that signed it.
pub(super) fn sign(
    sdk: &Sdk,
    unsigned: &Path,
    signed: &Path,
    training: bool,
    interactive: bool,
) -> Result<String> {
    let mut signer = apksigner(sdk);
    signer.args(["sign", "--v4-signing-enabled", "false"]);
    signer.arg("--out").arg(signed);
    let status = if interactive && !training {
        // Java Console owns the hidden password prompt. Neither Cargo nor
        // baylee-dev receives the password in this mode.
        let (store, alias) = release_store()?;
        signer
            .arg("--ks")
            .arg(store)
            .arg("--ks-key-alias")
            .arg(alias)
            .arg(unsigned)
            .status()?
    } else {
        SigningKey::load(training)?.configure(&mut signer);
        signer
            .arg(unsigned)
            .output()
            .context("running Android SDK apksigner")?
            .status
    };
    ensure!(
        status.success(),
        "APK signing failed ({status}), check the keystore, alias and signing credentials"
    );
    let report = checked(
        apksigner(sdk)
            .args(["verify", "--verbose", "--print-certs"])
            .arg(signed),
    )?;
    verify_identity(&report, training)
}

fn verify_identity(report: &str, training: bool) -> Result<String> {
    let has_v2 = report
        .lines()
        .any(|line| line.starts_with("Verified using v2 scheme ") && line.ends_with(": true"));
    ensure!(
        has_v2 && report.lines().any(|l| l == "Number of signers: 1"),
        "expected one Android signer and a verified APK v2 signature"
    );
    let dn = report
        .lines()
        .find_map(|l| l.strip_prefix("Signer #1 certificate DN: "))
        .context("no signing certificate reported by apksigner")?;
    check_identity(dn, training)?;
    report
        .lines()
        .find_map(|l| l.strip_prefix("Signer #1 certificate SHA-256 digest: "))
        .map(|digest| digest.trim().to_owned())
        .filter(|digest| digest.len() == 64)
        .context("no certificate digest reported by apksigner")
}

fn check_identity(dn: &str, training: bool) -> Result<()> {
    let debug = dn.to_ascii_lowercase().contains("cn=android debug");
    ensure!(
        debug == training,
        "Android signing identity does not match the requested build type"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signing_passwords_are_not_command_arguments() {
        let key = SigningKey {
            store: "example.jks".into(),
            alias: Some("example".into()),
            store_pass: "store-marker".into(),
            key_pass: "key-marker".into(),
        };
        let mut signer = Command::new("apksigner");
        key.configure(&mut signer);
        for (name, value) in [(STORE_PASS, &key.store_pass), (KEY_PASS, &key.key_pass)] {
            assert!(
                signer
                    .get_envs()
                    .any(|(k, v)| k == name && v == Some(value.as_os_str()))
            );
            assert!(
                signer
                    .get_args()
                    .any(|arg| arg == OsStr::new(&format!("env:{name}")))
            );
            assert!(!signer.get_args().any(|arg| arg == value));
        }
    }

    #[test]
    fn release_and_training_certificates_are_not_interchangeable() {
        let digest = "ab".repeat(32);
        let debug = format!(
            "Verified using v2 scheme (APK Signature Scheme v2): true\nNumber of signers: 1\nSigner #1 certificate DN: C=US, O=Android, CN=Android Debug\nSigner #1 certificate SHA-256 digest: {digest}"
        );
        let release = debug.replace("Android Debug", "Baylee");
        assert_eq!(verify_identity(&debug, true).unwrap(), digest);
        assert!(verify_identity(&debug, false).is_err());
        assert!(verify_identity(&release, true).is_err());
        assert!(verify_identity(&release, false).is_ok());
        assert!(verify_identity(&release.replace("true", "false"), false).is_err());
        assert!(verify_identity(&release.replace("signers: 1", "signers: 2"), false).is_err());
        assert!(verify_identity(&release.replace("SHA-256", "MD5"), false).is_err());
        assert!(verify_identity("", false).is_err());
    }
}
