//! Which published release needs an APK, and how far its package has come.
use super::stop;
use anyhow::Result;
use baylee_update::{Version, release};
use serde_json::Value;

/// The newest version after `after`, unless its APK is out: in the release of
/// its own, or in the version's.
pub(super) fn candidate(releases: &[Value], after: &Version) -> Option<Version> {
    let (version, row) = releases
        .iter()
        .filter(|r| r["draft"] == false)
        .filter_map(|r| {
            let name = r["tag_name"].as_str()?.strip_prefix('v')?;
            let v = Version::parse(name).ok()?;
            (v.build.is_empty()
                && baylee_update::version::build_number(&v)?
                    > baylee_update::version::build_number(after)?)
            .then_some((v, r))
        })
        .max_by_key(|(v, _)| baylee_update::version::build_number(v))?;
    let apk = release::apk_name(&version.to_string());
    let own = release::android_tag(&version);
    let has_it = |row: &Value| {
        let assets = row["assets"].as_array();
        assets.is_some_and(|assets| assets.iter().any(|a| a["name"] == apk.as_str()))
    };
    let out = has_it(row)
        || releases
            .iter()
            .any(|row| row["draft"] == false && row["tag_name"] == own.as_str() && has_it(row));
    (!out).then_some(version)
}

/// The two files of a commit's package, on this Mac and in the draft.
pub(super) fn files(sha: &str) -> [String; 2] {
    ["apk", "json"].map(|kind| format!("mobile-android-{sha}.{kind}"))
}

/// The digests the draft names for `files`. An upload that broke off has
/// none, so it equals nothing.
pub(super) fn held<'a>(assets: &'a [Value], files: &[String; 2]) -> [Option<&'a str>; 2] {
    files.each_ref().map(|name| {
        let asset = assets.iter().find(|asset| asset["name"] == name.as_str())?;
        Some(asset["digest"].as_str().unwrap_or("incomplete"))
    })
}

/// Whether the draft's `record` is this release's, signed with the pinned
/// key, and describes the APK beside it.
pub(super) fn handed_over(
    apk: &str,
    record: &Value,
    sha: &str,
    version: &Version,
    pin: &str,
) -> bool {
    record["commit"] == sha
        && record["version"] == version.to_string()
        && record["certificate_sha256"] == pin
        && apk
            .strip_prefix("sha256:")
            .is_some_and(|digest| record["sha256"] == digest)
}

/// The draft takes no second package for a commit. One this Mac did not sign
/// stops the run before a build of half an hour, not after it.
pub(super) fn room(held: [Option<&str>; 2], local: &[Option<String>; 2]) -> Result<()> {
    for (held, local) in held.iter().zip(local) {
        let digest = held.map(|held| held.strip_prefix("sha256:"));
        if digest.is_some_and(|digest| digest.is_none() || digest != local.as_deref()) {
            return stop("the draft holds another or a broken package of this commit");
        }
    }
    Ok(())
}

/// GitHub answers every branch that begins with the tag's name.
pub(super) fn is_branch(refs: &[Value], tag: &str) -> bool {
    let name = format!("refs/heads/{tag}");
    refs.iter().any(|row| row["ref"] == name.as_str())
}

pub(super) fn is_digest(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_a_new_published_release_needing_an_apk() {
        let after = Version::parse("0.4.4-beta.o1").unwrap();
        let mut rows = vec![
            json!({"tag_name":"v0.4.4-beta.o1","draft":false,"assets":[]}),
            json!({"tag_name":"v0.4.9-beta.o1","draft":true,"assets":[]}),
            json!({"tag_name":"client-profiles","draft":false,"assets":[]}),
        ];
        assert_eq!(candidate(&rows, &after), None);
        rows.push(json!({"tag_name":"v0.4.5-beta.o1","draft":false,"assets":[]}));
        assert_eq!(
            candidate(&rows, &after).unwrap().to_string(),
            "0.4.5-beta.o1"
        );
        rows.push(json!({"tag_name":"v0.4.6-beta.o1","draft":false,"assets":[{"name":"Baylee-0.4.6-beta.o1-android-arm64-test.apk"}]}));
        assert_eq!(candidate(&rows, &after), None);

        // A release of its own has the package once it is published with it.
        rows.push(json!({"tag_name":"v0.6.1-beta.o1","draft":false,"assets":[]}));
        let apk = json!([{"name":"Baylee-0.6.1-beta.o1-android-arm64-test.apk"}]);
        for (tag, draft, assets, done) in [
            ("android/v0.6.0-beta.o1", false, &apk, false),
            ("android/v0.6.1-beta.o1", true, &apk, false),
            ("android/v0.6.1-beta.o1", false, &json!([]), false),
            ("android/v0.6.1-beta.o1", false, &apk, true),
        ] {
            rows.push(json!({"tag_name":tag,"draft":draft,"assets":assets}));
            assert_eq!(
                candidate(&rows, &after).is_none(),
                done,
                "{tag}, draft {draft}"
            );
        }
    }

    const PIN: &str = "ab";

    fn package() -> (Vec<Value>, Value, Version) {
        let assets = vec![
            json!({"name":"mobile-android-c1.apk","digest":"sha256:11"}),
            json!({"name":"mobile-android-c1.json","digest":"sha256:22"}),
            json!({"name":"mobile-android-c2.apk","digest":null}),
        ];
        let record =
            json!({"commit":"c1","version":"0.4.5-beta.o1","sha256":"11","certificate_sha256":PIN});
        (assets, record, Version::parse("0.4.5-beta.o1").unwrap())
    }

    #[test]
    fn a_package_in_the_draft_is_only_dispatched() {
        let (assets, record, version) = package();
        assert_eq!(
            held(&assets, &files("c1")),
            [Some("sha256:11"), Some("sha256:22")]
        );
        assert!(handed_over("sha256:11", &record, "c1", &version, PIN));
        assert!(!handed_over("sha256:12", &record, "c1", &version, PIN));
        assert!(!handed_over("sha256:11", &record, "c2", &version, PIN));
        assert!(!handed_over("sha256:11", &record, "c1", &version, "cd"));
        let next = Version::parse("0.4.6-beta.o1").unwrap();
        assert!(!handed_over("sha256:11", &record, "c1", &next, PIN));
        let mut unknown = record.clone();
        unknown.as_object_mut().unwrap().remove("sha256");
        assert!(!handed_over("incomplete", &unknown, "c1", &version, PIN));
        assert!(!handed_over("", &json!({}), "c1", &version, PIN));
    }

    #[test]
    fn a_draft_with_another_package_stops_before_the_build() {
        let (assets, ..) = package();
        let none = [None, None];
        let mine = ["11", "22"].map(|digest| Some(digest.to_owned()));
        assert!(room(held(&assets, &files("c3")), &none).is_ok());
        assert!(room(held(&assets, &files("c1")), &mine).is_ok());
        assert!(room([Some("sha256:11"), None], &mine).is_ok(), "half sent");
        let not_mine = room(held(&assets, &files("c1")), &none);
        assert!(
            not_mine
                .unwrap_err()
                .is::<crate::mobile_release::android::agent::Stop>()
        );
        assert!(
            room(held(&assets, &files("c2")), &none).is_err(),
            "broken off"
        );
        assert!(room([Some("sha256:12"), None], &mine).is_err());
    }

    #[test]
    fn only_a_branch_with_exactly_the_tags_name_is_in_the_way() {
        let refs = [json!({"ref":"refs/heads/v0.4.5-beta.o10"})];
        assert!(!is_branch(&refs, "v0.4.5-beta.o1"));
        assert!(is_branch(&refs, "v0.4.5-beta.o10"));
        assert!(!is_branch(&[], "v0.4.5-beta.o1"));
    }

    #[test]
    fn a_pin_is_a_lowercase_sha256() {
        assert!(is_digest(&"0f".repeat(32)));
        assert!(!is_digest(&"0F".repeat(32)));
        assert!(!is_digest(&"0f".repeat(31)));
    }
}
