//! Local preflight of the fields Apple documents in TN3125. The original CMS
//! envelope, including its DER profile, goes to iOS for authoritative validation.

use super::{feed, run};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::process::Command;
use std::{env, fs};

pub(super) struct Signing {
    pub team: String,
    pub bundle: String,
    pub identity: String,
    pub profile: Vec<u8>,
    pub entitlements: Value,
}

impl Signing {
    pub(super) fn load(training: bool, device: Option<&str>) -> Result<Self> {
        let team = setting("BAYLEE_IOS_TEAM")?;
        ensure!(valid_team(&team), "expected a 10-character Apple team ID");
        let bundle = bundle_id(&setting("BAYLEE_IOS_BUNDLE")?, training)?;
        let (cert, provision) = if training {
            ("BAYLEE_IOS_TRAIN_IDENTITY", "BAYLEE_IOS_TRAIN_PROFILE")
        } else {
            ("BAYLEE_IOS_IDENTITY", "BAYLEE_IOS_PROFILE")
        };
        let identity = setting(cert)?.to_ascii_uppercase();
        ensure!(
            identity.len() == 40 && identity.bytes().all(|c| c.is_ascii_hexdigit()),
            "{cert} must be the 40-hex public certificate fingerprint"
        );
        let profile = fs::read(setting(provision)?).with_context(|| format!("read {provision}"))?;
        let decoded = feed(
            Command::new("/usr/bin/security").args(["cms", "-D"]),
            &profile,
            "decode signed Apple provisioning profile",
        )?;
        let plist = Profile(&decoded);
        let entitlements = plist.check(&team, &bundle, training, device)?;
        plist.require_certificate(&identity)?;
        let available = run(
            Command::new("/usr/bin/security").args(["find-identity", "-v", "-p", "codesigning"]),
            "check valid Apple signing identities",
        )?;
        ensure!(
            valid_identity(&String::from_utf8_lossy(&available), &identity, training),
            "no valid local signing identity of the required type matches {cert}"
        );
        Ok(Self {
            team,
            bundle,
            identity,
            profile,
            entitlements,
        })
    }
}

fn setting(name: &str) -> Result<String> {
    env::var(name).with_context(|| format!("set {name} to sign for iOS"))
}

fn valid_team(value: &str) -> bool {
    value.len() == 10
        && value
            .bytes()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
}

fn bundle_id(base: &str, training: bool) -> Result<String> {
    ensure!(
        base.contains('.')
            && base.len() <= 251
            && !base.to_ascii_lowercase().ends_with(".pgo")
            && base.split('.').all(|part| !part.is_empty()
                && !part.starts_with('-')
                && !part.ends_with('-')
                && part.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')),
        "BAYLEE_IOS_BUNDLE must be the base reverse-DNS bundle ID without .pgo"
    );
    Ok(if training {
        format!("{base}.pgo")
    } else {
        base.to_owned()
    })
}

fn valid_identity(list: &str, fingerprint: &str, training: bool) -> bool {
    let labels = if training {
        ["Apple Development:", "iPhone Developer:"]
    } else {
        ["Apple Distribution:", "iPhone Distribution:"]
    };
    list.lines().any(|line| {
        let Some((head, name)) = line.split_once('"') else {
            return false;
        };
        head.split_whitespace()
            .last()
            .is_some_and(|s| s.eq_ignore_ascii_case(fingerprint))
            && labels.iter().any(|label| name.starts_with(label))
    })
}

// Extract only known properties. Converting the whole profile to JSON would
// lose plist-specific dates and binary data. Keep decoded device lists in RAM.
struct Profile<'a>(&'a [u8]);

impl Profile<'_> {
    fn extract(&self, key: &str, format: &str, kind: &str) -> Result<Vec<u8>> {
        feed(
            Command::new("/usr/bin/plutil")
                .args(["-extract", key, format, "-expect", kind, "-o", "-", "-"]),
            self.0,
            &format!("read iOS profile field {key} as {kind}"),
        )
    }

    fn raw(&self, key: &str, kind: &str) -> Result<String> {
        let bytes = self.extract(key, "raw", kind)?;
        Ok(std::str::from_utf8(&bytes)?.trim().to_owned())
    }

    fn strings(&self, key: &str) -> Result<Vec<String>> {
        Ok(serde_json::from_slice(
            &self.extract(key, "json", "array")?,
        )?)
    }

    fn check(
        &self,
        team: &str,
        bundle: &str,
        training: bool,
        device: Option<&str>,
    ) -> Result<Value> {
        let now = run(
            Command::new("/bin/date").args(["-u", "+%Y-%m-%dT%H:%M:%SZ"]),
            "check current UTC time",
        )?;
        // plutil's raw date is UTC RFC 3339 to whole seconds.
        let now = std::str::from_utf8(&now)?.trim();
        ensure!(
            self.raw("CreationDate", "date")?.as_str() <= now
                && now < self.raw("ExpirationDate", "date")?.as_str(),
            "iOS provisioning profile has expired or is not valid yet"
        );
        ensure!(
            self.strings("Platform")?.iter().any(|s| s == "iOS")
                && self.strings("TeamIdentifier")? == [team],
            "provisioning profile is not for iOS and the selected team"
        );
        let devices = self.strings("ProvisionedDevices").context(
            "registered-device profile required (development for PGO, Ad Hoc for release)",
        )?;
        ensure!(
            self.raw("ProvisionsAllDevices", "bool").as_deref().ok() != Some("true"),
            "enterprise provisioning is not supported"
        );
        registered(&devices, training, device)?;
        let grants =
            serde_json::from_slice(&self.extract("Entitlements", "json", "dictionary")?)?;
        rights(
            &grants,
            &self.strings("ApplicationIdentifierPrefix")?,
            team,
            bundle,
            training,
        )
    }

    fn require_certificate(&self, fingerprint: &str) -> Result<()> {
        let count = self
            .raw("DeveloperCertificates", "array")?
            .parse::<usize>()?;
        for index in 0..count {
            let encoded = self.extract(&format!("DeveloperCertificates.{index}"), "raw", "data")?;
            let cert = feed(
                Command::new("/usr/bin/base64").arg("-D"),
                &encoded,
                "decode provisioned certificate",
            )?;
            // SHA-1 is the public selector used by security and codesign, not
            // the digest used to sign the executable.
            let digest = feed(
                Command::new("/usr/bin/openssl").args(["dgst", "-sha1"]),
                &cert,
                "identify provisioned certificate",
            )?;
            if std::str::from_utf8(&digest)?
                .split_whitespace()
                .last()
                .is_some_and(|s| s.eq_ignore_ascii_case(fingerprint))
            {
                return Ok(());
            }
        }
        bail!("selected signing certificate is not allowed by the provisioning profile")
    }
}

fn registered(devices: &[String], training: bool, device: Option<&str>) -> Result<()> {
    ensure!(!devices.is_empty(), "profile has no registered iOS devices");
    if training {
        let id = device.context("training requires the paired iPhone hardware UDID")?;
        let hex = |s: &str| s.bytes().all(|c| c.is_ascii_hexdigit());
        let valid = id.split_once('-').map_or_else(
            || id.len() == 40 && hex(id),
            |(a, b)| a.len() == 8 && b.len() == 16 && hex(a) && hex(b),
        );
        ensure!(
            valid && devices.iter().any(|d| d.eq_ignore_ascii_case(id)),
            "training requires a hardware UDID registered in BAYLEE_IOS_TRAIN_PROFILE"
        );
    }
    Ok(())
}

fn rights(
    grants: &Value,
    prefixes: &[String],
    team: &str,
    bundle: &str,
    training: bool,
) -> Result<Value> {
    let [prefix] = prefixes else {
        bail!("expected a single iOS app ID prefix")
    };
    let app_id = format!("{prefix}.{bundle}");
    ensure!(
        valid_team(prefix)
            && grants["application-identifier"] == app_id
            && grants["com.apple.developer.team-identifier"] == team,
        "profile must grant the exact iOS bundle ID and team"
    );
    ensure!(
        grants["get-task-allow"] == training,
        "expected a development profile for PGO and a non-debuggable Ad Hoc profile for release"
    );
    // No wildcard keychain groups or unrelated capabilities carried over.
    Ok(json!({
        "application-identifier": app_id,
        "com.apple.developer.team-identifier": team,
        "get-task-allow": training,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEAM: &str = "A1234ABCDE";
    const BUNDLE: &str = "org.example.baylee";
    const PHONE: &str = "00000000-ABCD1234567890EF";

    #[test]
    fn training_id_is_derived_and_cannot_alias_the_shipping_app() {
        assert_eq!(bundle_id(BUNDLE, false).unwrap(), BUNDLE);
        assert_eq!(bundle_id(BUNDLE, true).unwrap(), "org.example.baylee.pgo");
        for bad in [
            "baylee",
            "org..baylee",
            "org.*",
            "org.app.pgo",
            "org.app.PGO",
            "org.\"bad",
        ] {
            assert!(bundle_id(bad, false).is_err());
            assert!(bundle_id(bad, true).is_err());
        }
    }

    #[test]
    fn debug_rights_cannot_reach_the_shipping_app() {
        let mut grants = json!({
            "application-identifier": format!("{TEAM}.{BUNDLE}"),
            "com.apple.developer.team-identifier": TEAM,
            "get-task-allow": false,
            "keychain-access-groups": ["*"],
            "aps-environment": "production",
        });
        let prefixes = [TEAM.to_owned()];
        let allowed = rights(&grants, &prefixes, TEAM, BUNDLE, false).unwrap();
        assert_eq!(allowed["get-task-allow"], false);
        assert!(allowed.get("keychain-access-groups").is_none());
        assert!(allowed.get("aps-environment").is_none());
        assert!(rights(&grants, &prefixes, TEAM, BUNDLE, true).is_err());
        assert!(rights(&grants, &prefixes, "A1234ABCDF", BUNDLE, false).is_err());
        assert!(rights(&grants, &prefixes, TEAM, "org.example.other", false).is_err());
        grants["get-task-allow"] = json!(true);
        assert!(rights(&grants, &prefixes, TEAM, BUNDLE, false).is_err());
        grants["application-identifier"] = json!(format!("{TEAM}.*"));
        assert!(rights(&grants, &prefixes, TEAM, BUNDLE, true).is_err());
    }

    #[test]
    fn requires_a_registered_hardware_udid_for_training() {
        let devices = [PHONE.to_ascii_lowercase()];
        assert!(registered(&devices, true, Some(PHONE)).is_ok());
        assert!(registered(&devices, true, None).is_err());
        assert!(registered(&devices, true, Some("00000000-ABCD1234567890EA")).is_err());
        assert!(registered(&["iPhone".to_owned()], true, Some("iPhone")).is_err());
        assert!(registered(&[], false, None).is_err());
        assert!(registered(&devices, false, None).is_ok());
    }

    #[test]
    fn requires_the_exact_identity_and_certificate_type() {
        let identities = r#"   1) 123456 "Apple Development: Example"
   2) 123457 "Apple Distribution: Example"
      2 valid identities found"#;
        assert!(valid_identity(identities, "123456", true));
        assert!(valid_identity(identities, "123457", false));
        assert!(!valid_identity(identities, "123456", false));
        assert!(!valid_identity(identities, "123457", true));
        assert!(!valid_identity(identities, "12345", false));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn reads_dates_and_binary_values_using_native_plist_tools() {
        // Synthetic decoded fixture only. Does not read the user's keychain.
        let xml = format!(
            r#"<plist version="1.0"><dict>
            <key>CreationDate</key><date>2020-01-01T00:00:00Z</date>
            <key>ExpirationDate</key><date>2099-01-01T00:00:00Z</date>
            <key>Platform</key><array><string>iOS</string></array>
            <key>TeamIdentifier</key><array><string>{TEAM}</string></array>
            <key>ApplicationIdentifierPrefix</key><array><string>{TEAM}</string></array>
            <key>DeveloperCertificates</key><array><data>YWJj</data></array>
            <key>ProvisionedDevices</key><array><string>{PHONE}</string></array>
            <key>Entitlements</key><dict>
                <key>application-identifier</key><string>{TEAM}.{BUNDLE}.pgo</string>
                <key>com.apple.developer.team-identifier</key><string>{TEAM}</string>
                <key>get-task-allow</key><true/>
            </dict>
        </dict></plist>"#
        );
        let plist = Profile(xml.as_bytes());
        let id = bundle_id(BUNDLE, true).unwrap();
        plist.check(TEAM, &id, true, Some(PHONE)).unwrap();
        plist
            .require_certificate("A9993E364706816ABA3E25717850C26C9CD0D89D")
            .unwrap();
        assert!(plist.require_certificate("DEADBEEF").is_err());
        let expired = xml.replace("2099-", "2021-");
        assert!(
            Profile(expired.as_bytes())
                .check(TEAM, &id, true, Some(PHONE))
                .is_err()
        );
    }
}
