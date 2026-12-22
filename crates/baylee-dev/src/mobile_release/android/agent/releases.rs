//! Which published release still needs an APK.
use super::capture;
use anyhow::Result;
use baylee_update::Version;
use serde_json::Value;
use std::process::Command;

fn candidate(releases: &[Value], after: &Version) -> Option<Version> {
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
    let apk = format!("Baylee-{version}-android-arm64-test.apk");
    let assets = row["assets"].as_array()?;
    (!assets.iter().any(|a| a["name"] == apk)).then_some(version)
}

pub(super) fn latest(after: &Version) -> Result<Option<Version>> {
    let json =
        capture(Command::new("gh").args(["api", "repos/AceVik/baylee/releases?per_page=30"]))?;
    Ok(candidate(
        &serde_json::from_str::<Vec<Value>>(&json)?,
        after,
    ))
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
    }
}
