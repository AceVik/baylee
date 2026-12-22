//! The disposable training build uses the SDK's public debug identity.
//! A shipping build always needs an explicitly provisioned release key.
use super::{Sdk, checked};
use anyhow::{Context, Result, ensure};
use std::{
    env,
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const STORE_PASS: &str = "BAYLEE_ANDROID_STORE_PASSWORD";
const KEY_PASS: &str = "BAYLEE_ANDROID_KEY_PASSWORD";

fn apksigner(sdk: &Sdk) -> Command {
    let mut java = sdk.command(&sdk.java);
    java.arg("-jar").arg(&sdk.apksigner);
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

/// The release keystore and the key in it: where `docs/mobile.md` has them
/// made, unless the environment says otherwise.
fn release_store() -> Result<(PathBuf, OsString)> {
    let named = |name| env::var_os(name).filter(|v: &OsString| !v.is_empty());
    let path = match named("BAYLEE_ANDROID_KEYSTORE") {
        Some(path) => PathBuf::from(path),
        None => env::home_dir()
            .context("no home directory")?
            .join(".config/baylee/signing/baylee-release.p12"),
    };
    let alias = named("BAYLEE_ANDROID_ALIAS").unwrap_or_else(|| "baylee-release".into());
    ensure!(
        !alias.eq_ignore_ascii_case(OsStr::new("androiddebugkey"))
            && !path
                .file_name()
                .is_some_and(|name| name.eq_ignore_ascii_case(OsStr::new("debug.keystore"))),
        "a debug keystore cannot sign the release"
    );
    ensure!(
        path.is_file(),
        "there is no Android release keystore at {}",
        path.display()
    );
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

    /// Checks that the store opens and holds one key of this kind, and answers
    /// the SHA-256 of its certificate.
    fn check(&self, sdk: &Sdk) -> Result<String> {
        let mut cmd = sdk.command(&sdk.keytool);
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
        check_identity(dn, training)?;
        fingerprint(&report).context("missing Android key fingerprint")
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
    SigningKey::load(true)?.check(sdk).map(drop)
}

/// Whether apksigner asks for the password itself: always, unless the
/// environment holds it.
fn asks() -> bool {
    env::var_os(STORE_PASS).is_none_or(|v| v.is_empty())
}

/// The keystore and, where the password is asked for and `now`, a terminal
/// to ask in.
pub(super) fn preflight_release(sdk: &Sdk, now: bool) -> Result<()> {
    use std::io::{self, IsTerminal};
    checked(apksigner(sdk).arg("version"))?;
    if asks() {
        ensure!(
            !now || io::stdin().is_terminal() && io::stdout().is_terminal(),
            "the password is asked for in a terminal; run this in one"
        );
        release_store().map(drop)
    } else {
        SigningKey::load(false)?.check(sdk).map(drop)
    }
}

/// The release key with the password from the login Keychain, once its
/// certificate is known to be the pinned one.
#[cfg(all(target_os = "macos", feature = "android-agent"))]
fn keychain_key(sdk: &Sdk, pin: &str) -> Result<SigningKey> {
    let (store, alias) = release_store()?;
    let pass = super::agent::password()?;
    let key = SigningKey {
        store,
        alias: Some(alias),
        store_pass: pass.clone(),
        key_pass: pass,
    };
    let certificate = key.check(sdk)?;
    if certificate != pin {
        return super::agent::stop(format!("the release key has certificate {certificate}"));
    }
    Ok(key)
}

#[cfg(not(all(target_os = "macos", feature = "android-agent")))]
fn keychain_key(_: &Sdk, _: &str) -> Result<SigningKey> {
    anyhow::bail!("this build cannot read the Keychain")
}

#[cfg(all(target_os = "macos", feature = "android-agent"))]
pub(super) fn release_store_path() -> Result<String> {
    Ok(release_store()?.0.display().to_string())
}

#[cfg(all(target_os = "macos", feature = "android-agent"))]
pub(super) fn preflight_keychain(sdk: &Sdk, pin: &str) -> Result<()> {
    keychain_key(sdk, pin).map(drop)
}

/// Signs `unsigned`, verifies the result and answers the SHA-256 of the
/// certificate that signed it.
pub(super) fn sign(
    sdk: &Sdk,
    unsigned: &Path,
    signed: &Path,
    training: bool,
    pin: Option<&str>,
) -> Result<String> {
    let mut signer = apksigner(sdk);
    signer.args(["sign", "--v4-signing-enabled", "false"]);
    signer.arg("--out").arg(signed);
    let result = if let Some(pin) = pin {
        ensure!(!training, "a training build cannot use the Keychain");
        keychain_key(sdk, pin)?.configure(&mut signer);
        signer.arg(unsigned).output()?
    } else if asks() && !training {
        // Java's console owns the hidden password prompt and speaks to the
        // terminal itself; nothing here receives the password.
        let (store, alias) = release_store()?;
        eprintln!("Keystore {}", store.display());
        signer
            .arg("--ks")
            .arg(store)
            .arg("--ks-key-alias")
            .arg(alias)
            .arg(unsigned)
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::piped())
            .output()?
    } else {
        SigningKey::load(training)?.configure(&mut signer);
        signer
            .arg(unsigned)
            .output()
            .context("running Android SDK apksigner")?
    };
    if !result.status.success() {
        anyhow::bail!(refused(&String::from_utf8_lossy(&result.stderr)));
    }
    verify(sdk, signed, training)
}

/// Verifies a signed package and answers the SHA-256 of its certificate.
pub(super) fn verify(sdk: &Sdk, apk: &Path, training: bool) -> Result<String> {
    let report = checked(
        apksigner(sdk)
            .args(["verify", "--verbose", "--print-certs"])
            .arg(apk),
    )?;
    verify_identity(&report, training)
}

/// What a failed signing means, from what apksigner wrote: a wrong password
/// is the one thing that goes wrong here, and Java says it in a page of
/// stack trace.
fn refused(report: &str) -> String {
    let lower = report.to_lowercase();
    if lower.contains("password was incorrect") || lower.contains("password verification failed") {
        "that password does not open the keystore. Nothing was signed or sent; run the same \
         command again. Is the password lost? docs/mobile.md, \"A lost password\", says what to do."
            .into()
    } else {
        let first = report.lines().find(|line| !line.trim().is_empty());
        format!(
            "apksigner could not sign the package; nothing was sent. It said: {}",
            first.unwrap_or("nothing").trim()
        )
    }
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

/// The certificate's SHA-256 in a `keytool -list -v`, written as apksigner
/// writes it.
fn fingerprint(report: &str) -> Option<String> {
    let hex = report
        .lines()
        .find_map(|line| line.trim().strip_prefix("SHA256: "))?;
    let digest = hex.replace(':', "").to_ascii_lowercase();
    (digest.len() == 64).then_some(digest)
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
    fn keytools_fingerprint_reads_as_apksigners_digest() {
        let hex = ["AB"; 32].join(":");
        let report = format!("Certificate fingerprints:\n\t SHA1: AB:CD\n\t SHA256: {hex}\n");
        assert_eq!(fingerprint(&report).unwrap(), "ab".repeat(32));
        assert_eq!(fingerprint("\t SHA256: AB:CD\n"), None);
    }

    #[test]
    fn a_wrong_password_is_said_in_one_sentence() {
        let java = "Failed to load signer \"signer #1\"\njava.io.IOException: keystore password was incorrect\n\tat java.base/sun.security.pkcs12";
        let said = refused(java);
        assert!(said.starts_with("that password does not open the keystore"));
        assert!(!said.contains("java"));
        assert!(refused("\nNo such file\nmore").ends_with("It said: No such file"));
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
