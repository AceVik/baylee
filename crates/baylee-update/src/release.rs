//! What GitHub's releases API answers, and which of it is ours to install.
//!
//! `GET /repos/AceVik/baylee/releases` lists releases newest first, each
//! with its assets. The release workflow (`.github/workflows/release.yml`)
//! uploads, per desktop target, `baylee-client-<version>-<triple>.<ext>`
//! with a `.sha256` and a `.sig` beside it; this module finds the three for
//! one target. Android's package has a release of its own ([`android_tag`]).
//! Only the fields read here are declared, so a field GitHub adds or drops
//! elsewhere in the answer changes nothing.

use crate::version;
use semver::Version;
use serde::Deserialize;

/// One release, as the API lists it.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Release {
    /// `v0.1.0-beta.2`.
    pub tag_name: String,
    /// A draft is not published, and never offered.
    #[serde(default)]
    pub draft: bool,
    /// GitHub's own pre-release flag. Offered only to a pre-release build,
    /// like a pre-release version ([`version::is_offered`]).
    #[serde(default)]
    pub prerelease: bool,
    /// The release's page, with its notes: where a notice links to.
    pub html_url: String,
    /// The release notes, as written on GitHub (Markdown). What the
    /// client's "What's new" shows; absent in older answers.
    #[serde(default)]
    pub body: Option<String>,
    /// When it was published (RFC 3339), if it has been.
    #[serde(default)]
    pub published_at: Option<String>,
    /// Every file uploaded to it.
    #[serde(default)]
    pub assets: Vec<Asset>,
    /// Who published it.
    #[serde(default)]
    pub author: Option<Author>,
}

/// An account on GitHub.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Author {
    /// Its name there.
    pub login: String,
}

/// One uploaded file.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Asset {
    /// The file name, which is how an archive is found for a target.
    pub name: String,
    /// Its size in bytes, as uploaded.
    pub size: u64,
    /// Where to download it. Redirects to GitHub's object storage.
    pub browser_download_url: String,
}

/// Reads the API's answer.
///
/// # Errors
///
/// The JSON error when the body is not a list of releases.
pub fn parse(body: &str) -> Result<Vec<Release>, serde_json::Error> {
    serde_json::from_str(body)
}

/// The archive the release workflow packs for `target`, by name.
///
/// `.zip` for Windows and macOS, `.tar.gz` for everything else, as
/// `cargo tools package client` writes them; for Android its APK.
#[must_use]
pub fn archive_name(version: &str, target: &str) -> String {
    if target == ANDROID {
        return apk_name(version);
    }
    let ext = if target.contains("-windows-") || target.contains("-apple-") {
        "zip"
    } else {
        "tar.gz"
    };
    format!("baylee-client-{version}-{target}.{ext}")
}

/// The target an Android build names (`baylee_build::TARGET`).
pub const ANDROID: &str = "aarch64-linux-android";

/// The Android package of a release: a test build, and named as one.
#[must_use]
pub fn apk_name(version: &str) -> String {
    format!("Baylee-{version}-android-arm64-test.apk")
}

/// What stands before a version's tag in the tag of its Android package's
/// release.
const ANDROID_RELEASES: &str = "android/";

/// The release that holds a version's Android package: one of its own, made
/// whole by `android.yml` once the package is signed, because nothing is added
/// to the version's release once it is out. Versions up to 0.6.0 have the
/// package in their own release.
#[must_use]
pub fn android_tag(version: &Version) -> String {
    format!("{ANDROID_RELEASES}v{version}")
}

/// Who publishes the Android packages: the workflow, and the owner.
const PUBLISHERS: [&str; 2] = ["github-actions[bot]", "AceVik"];

/// The version a release is of, for a build for `target`, or nothing when the
/// release is not for it: an Android package's own release is for Android
/// alone, and only from who publishes them.
fn version_for(release: &Release, target: &str) -> Option<Version> {
    let Some(tag) = release.tag_name.strip_prefix(ANDROID_RELEASES) else {
        return version::of_tag(&release.tag_name);
    };
    let by = release.author.as_ref()?;
    (target == ANDROID && PUBLISHERS.contains(&by.login.as_str()))
        .then(|| version::of_tag(tag))
        .flatten()
}

/// An update this build is offered, and what it would install.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    /// The release's version.
    pub version: Version,
    /// Its tag, `v` included.
    pub tag: String,
    /// The release page, with the notes.
    pub page: String,
    /// The release notes, trimmed to [`NOTES_LIMIT`] bytes.
    pub notes: Option<String>,
    /// When it was published (RFC 3339).
    pub published: Option<String>,
    /// The three files for this build's target, as far as the release has
    /// them.
    pub files: Option<Files>,
}

/// The most of a release's notes an offer carries: a long changelog is
/// cut at a line, and the release page has the rest.
pub const NOTES_LIMIT: usize = 8 * 1024;

impl Offer {
    /// What a client shows about the offer before anything is downloaded.
    #[must_use]
    pub fn details(&self, target: &str) -> Details {
        Details {
            version: self.version.to_string(),
            tag: self.tag.clone(),
            page: self.page.clone(),
            notes: self.notes.clone(),
            published: self.published.clone(),
            size: self.files.as_ref().map(|files| files.archive.size),
            asset: self.files.as_ref().map(|files| files.archive.name.clone()),
            target: target.to_owned(),
        }
    }
}

/// What a client shows about a newer release: its version, notes and the
/// archive this build would download.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Details {
    /// Its version.
    pub version: String,
    /// Its tag.
    pub tag: String,
    /// Its release page.
    pub page: String,
    /// Its release notes (Markdown), trimmed.
    pub notes: Option<String>,
    /// When it was published (RFC 3339).
    pub published: Option<String>,
    /// The archive's size, when the release has one for this target.
    pub size: Option<u64>,
    /// The archive's name.
    pub asset: Option<String>,
    /// This build's target triple.
    pub target: String,
}

/// The archive for one target and the two files that vouch for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Files {
    /// The archive itself.
    pub archive: Asset,
    /// Its Ed25519 signature ([`crate::sign`]). Without one the archive is
    /// never installed.
    pub signature: Option<Asset>,
    /// Its SHA-256, `sha256sum`'s format.
    pub checksum: Option<Asset>,
}

/// `notes` cut to at most [`NOTES_LIMIT`] bytes, at the last line break
/// before it (or a character boundary), with an ellipsis when cut. Blank
/// notes are none.
#[must_use]
pub fn trim_notes(notes: Option<&str>) -> Option<String> {
    let notes = notes?.trim();
    if notes.is_empty() {
        return None;
    }
    if notes.len() <= NOTES_LIMIT {
        return Some(notes.replace("\r\n", "\n"));
    }
    let mut cut = NOTES_LIMIT;
    while !notes.is_char_boundary(cut) {
        cut -= 1;
    }
    let head = &notes[..cut];
    let head = head.rfind('\n').map_or(head, |at| &head[..at]);
    Some(format!("{}\n…", head.trim_end().replace("\r\n", "\n")))
}

/// The newest release a build at `current` for `target` is offered, if any.
///
/// Drafts are skipped, and so is a release whose tag is not a version. A
/// release counts as a pre-release when either its version has a
/// pre-release part or GitHub flags it as one. The newest is picked by
/// version, not by list order: the API sorts by creation date, and a patch
/// release for an older line can be created after a newer one. A release that
/// has this target's package goes before every one that has not: a package can
/// come later than the rest (Android's is built on another machine), and what
/// is offered without one is not there yet ([`Offer::files`] is `None`).
///
/// A package in a release of its own ([`android_tag`]) is an offer of the
/// version: flag, page and notes are those of the version's release. Its own
/// are always a pre-release, so that GitHub never calls it the latest, and say
/// only how to install it.
#[must_use]
pub fn newest(releases: &[Release], current: &Version, target: &str) -> Option<Offer> {
    let of_version = |version: &Version| {
        let tag = format!("v{version}");
        releases
            .iter()
            .find(|release| !release.draft && release.tag_name == tag)
    };
    releases
        .iter()
        .filter(|release| !release.draft)
        .filter_map(|release| {
            let version = version_for(release, target)?;
            let files = files_for(release, &version, target);
            let said = of_version(&version).unwrap_or(release);
            Some((version, said, files))
        })
        .filter(|(_, said, _)| !(said.prerelease && current.pre.is_empty()))
        .filter(|(candidate, _, _)| version::is_offered(candidate, current))
        .max_by(|(a, _, has_a), (b, _, has_b)| {
            (has_a.is_some().cmp(&has_b.is_some())).then_with(|| a.cmp_precedence(b))
        })
        .map(|(version, said, files)| Offer {
            version,
            tag: (said.tag_name.strip_prefix(ANDROID_RELEASES))
                .unwrap_or(&said.tag_name)
                .to_owned(),
            page: said.html_url.clone(),
            notes: trim_notes(said.body.as_deref()),
            published: said.published_at.clone(),
            files,
        })
}

/// When a release was published, in seconds since 1970, from what the API says
/// of it: `2026-12-24T09:04:11Z`. Nothing for any other form.
#[must_use]
pub fn published_secs(published: &str) -> Option<u64> {
    let (date, time) = published.trim().strip_suffix('Z')?.split_once('T')?;
    let three = |text: &str, by: char| {
        let mut parts = text.split(by).map(|part| part.parse::<u64>().ok());
        let read = (parts.next()??, parts.next()??, parts.next()??);
        parts.next().is_none().then_some(read)
    };
    let (year, month, day) = three(date, '-')?;
    let (hour, minute, second) = three(time.split('.').next()?, ':')?;
    if !(1970..=9999).contains(&year)
        || !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 60
    {
        return None;
    }
    // Days since 1970, with the year begun in March so that a leap day is its
    // last (H. Hinnant, "chrono-Compatible Low-Level Date Algorithms").
    let year = if month <= 2 { year - 1 } else { year };
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let days = year * 365 + year / 4 - year / 100 + year / 400 + of_year - 719_468;
    Some(((days * 24 + hour) * 60 + minute) * 60 + second)
}

fn files_for(release: &Release, version: &Version, target: &str) -> Option<Files> {
    let name = archive_name(&version.to_string(), target);
    let find = |wanted: &str| release.assets.iter().find(|a| a.name == wanted).cloned();
    Some(Files {
        archive: find(&name)?,
        signature: find(&format!("{name}.sig")),
        checksum: find(&format!("{name}.sha256")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The API's real answer for this repository on 27.09.2026 (two
    /// pre-releases, ten assets each, no `.sig` yet), trimmed to the fields
    /// a release and an asset carry besides their authors and notes.
    const RECORDED: &str = include_str!("../tests/fixtures/releases.json");

    fn v(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    fn release(tag: &str, prerelease: bool, draft: bool, assets: &[&str]) -> Release {
        Release {
            tag_name: tag.into(),
            draft,
            prerelease,
            html_url: format!("https://example.test/{tag}"),
            body: None,
            published_at: None,
            assets: assets
                .iter()
                .map(|name| Asset {
                    name: (*name).into(),
                    size: 1,
                    browser_download_url: format!("https://example.test/{name}"),
                })
                .collect(),
            author: Some(Author {
                login: PUBLISHERS[0].into(),
            }),
        }
    }

    #[test]
    fn the_recorded_answer_parses() {
        let releases = parse(RECORDED).unwrap();
        assert_eq!(releases.len(), 2);
        assert_eq!(releases[0].tag_name, "v0.1.0-beta.2");
        assert!(releases[0].prerelease);
        assert!(!releases[0].draft);
        assert_eq!(releases[0].assets.len(), 10);
        assert_eq!(
            releases[0].html_url,
            "https://github.com/AceVik/baylee/releases/tag/v0.1.0-beta.2"
        );
    }

    /// A beta.1 build is offered beta.2, with the archive for its own
    /// target and the checksum — and no signature, because none was
    /// published before #326. That release is therefore link-only.
    #[test]
    fn a_beta_one_build_is_offered_beta_two_from_the_recorded_answer() {
        let releases = parse(RECORDED).unwrap();
        let offer = newest(&releases, &v("0.1.0-beta.1"), "x86_64-unknown-linux-gnu").unwrap();
        assert_eq!(offer.version, v("0.1.0-beta.2"));
        assert_eq!(offer.tag, "v0.1.0-beta.2");
        let files = offer.files.unwrap();
        assert_eq!(
            files.archive.name,
            "baylee-client-0.1.0-beta.2-x86_64-unknown-linux-gnu.tar.gz"
        );
        assert_eq!(files.archive.size, 119_590_682);
        assert!(
            files
                .archive
                .browser_download_url
                .starts_with("https://github.com/AceVik/baylee/releases/download/v0.1.0-beta.2/")
        );
        assert_eq!(
            files.checksum.unwrap().name,
            "baylee-client-0.1.0-beta.2-x86_64-unknown-linux-gnu.tar.gz.sha256"
        );
        assert_eq!(files.signature, None);
    }

    #[test]
    fn the_newest_build_is_offered_nothing_from_the_recorded_answer() {
        let releases = parse(RECORDED).unwrap();
        assert_eq!(
            newest(&releases, &v("0.1.0-beta.2"), "aarch64-apple-darwin"),
            None
        );
    }

    #[test]
    fn every_published_target_finds_its_own_archive() {
        let releases = parse(RECORDED).unwrap();
        for (target, ext) in [
            ("x86_64-unknown-linux-gnu", "tar.gz"),
            ("aarch64-unknown-linux-gnu", "tar.gz"),
            ("x86_64-pc-windows-msvc", "zip"),
            ("aarch64-pc-windows-msvc", "zip"),
            ("aarch64-apple-darwin", "zip"),
        ] {
            let files = newest(&releases, &v("0.1.0-beta.1"), target)
                .unwrap()
                .files
                .unwrap_or_else(|| panic!("no archive for {target}"));
            assert_eq!(
                files.archive.name,
                format!("baylee-client-0.1.0-beta.2-{target}.{ext}")
            );
        }
    }

    /// A target no release was built for is still told about the release,
    /// with no files: a notice with a link, nothing to install. (The
    /// recorded beta.2 predates the Intel macOS package.)
    #[test]
    fn a_target_without_an_archive_gets_the_page_only() {
        let releases = parse(RECORDED).unwrap();
        let offer = newest(&releases, &v("0.1.0-beta.1"), "x86_64-apple-darwin").unwrap();
        assert_eq!(offer.files, None);
        assert!(offer.page.ends_with("/v0.1.0-beta.2"));
    }

    /// The APK comes hours after its version, and a version may never get
    /// one: an Android client hears of the newest version that has it, here in
    /// the version's own release as up to 0.6.0.
    #[test]
    fn an_android_client_is_offered_only_a_release_with_its_package() {
        let apk = "Baylee-0.4.5-beta.o1-android-arm64-test.apk";
        assert_eq!(archive_name("0.4.5-beta.o1", ANDROID), apk);
        let desktop = archive_name("0.4.6-beta.o1", "x86_64-pc-windows-msvc");
        let newer = release("v0.4.6-beta.o1", true, false, &[&desktop]);
        let releases = [
            newer.clone(),
            release("v0.4.5-beta.o1", true, false, &[apk]),
        ];
        let current = v("0.4.4-beta.o1");
        let offer = newest(&releases, &current, ANDROID).unwrap();
        assert_eq!(offer.version, v("0.4.5-beta.o1"));
        assert_eq!(offer.files.unwrap().archive.name, apk);
        let alone = newest(&[newer], &current, ANDROID).unwrap();
        assert_eq!(alone.files, None, "there, and its package is not yet");
        let desktop = newest(&releases, &current, "x86_64-pc-windows-msvc").unwrap();
        assert_eq!(desktop.version, v("0.4.6-beta.o1"));
    }

    /// `android.yml` publishes the package in a release of its own. An Android
    /// client finds it there and says what the version's release says; until
    /// then the version is out without a package. No other build sees it.
    #[test]
    fn an_android_client_finds_its_package_in_the_release_of_its_own() {
        let apk = apk_name("0.6.1-beta.o1");
        let desktop = archive_name("0.6.1-beta.o1", "x86_64-pc-windows-msvc");
        let mut main = release("v0.6.1-beta.o1", true, false, &[&desktop]);
        main.body = Some("What is new".into());
        let tag = android_tag(&v("0.6.1-beta.o1"));
        assert_eq!(tag, "android/v0.6.1-beta.o1");
        let sum = format!("{apk}.sha256");
        let mut own = release(&tag, true, false, &[&apk, &sum]);
        own.body = Some("How to install it".into());
        let before = release(
            "v0.6.0-beta.o1",
            true,
            false,
            &["Baylee-0.6.0-beta.o1-android-arm64-test.apk"],
        );
        let (current, installed) = (v("0.6.0-beta.o1"), v("0.5.4-beta.o1"));

        let waits = [main.clone(), before.clone()];
        assert_eq!(newest(&waits, &current, ANDROID).unwrap().files, None);
        let older = newest(&waits, &installed, ANDROID).unwrap();
        assert_eq!(older.version, current, "the one before is there");

        for listed in [
            [own.clone(), main.clone(), before.clone()],
            [main.clone(), own.clone(), before.clone()],
        ] {
            let offer = newest(&listed, &installed, ANDROID).unwrap();
            assert_eq!(offer.version, v("0.6.1-beta.o1"));
            assert_eq!(offer.tag, "v0.6.1-beta.o1");
            assert_eq!(offer.page, main.html_url);
            assert_eq!(offer.notes.as_deref(), Some("What is new"));
            let files = offer.files.unwrap();
            assert_eq!(files.archive.name, apk);
            assert_eq!(
                (files.checksum.unwrap().name, files.signature),
                (sum.clone(), None)
            );
            let pc = newest(&listed, &current, "x86_64-pc-windows-msvc").unwrap();
            assert_eq!(
                (pc.page, pc.files.unwrap().archive.name),
                (main.html_url.clone(), desktop.clone())
            );
        }

        let alone = [own.clone(), before];
        let offer = newest(&alone, &current, ANDROID).unwrap();
        assert_eq!(offer.tag, "v0.6.1-beta.o1");
        assert_eq!(offer.notes.as_deref(), Some("How to install it"));
        assert_eq!(newest(&alone, &current, "x86_64-pc-windows-msvc"), None);
    }

    /// Its flag as a pre-release only keeps it from being GitHub's latest: a
    /// finished version is offered to a finished build, and one that GitHub
    /// flags is not.
    #[test]
    fn the_versions_release_says_whether_an_android_package_is_finished() {
        let own = release("android/v1.1.0", true, false, &[&apk_name("1.1.0")]);
        for (flagged, offered) in [(false, true), (true, false)] {
            let listed = [release("v1.1.0", flagged, false, &[]), own.clone()];
            let offer = newest(&listed, &v("1.0.0"), ANDROID);
            assert_eq!(offer.is_some_and(|offer| offer.files.is_some()), offered);
        }
    }

    /// Only the workflow and the owner publish one.
    #[test]
    fn an_android_release_of_anybody_else_is_no_offer() {
        let mut own = release(
            "android/v9.0.0-beta.1",
            true,
            false,
            &[&apk_name("9.0.0-beta.1")],
        );
        let offered = |own: &Release| {
            newest(std::slice::from_ref(own), &v("0.6.0-beta.o1"), ANDROID).is_some()
        };
        for publisher in PUBLISHERS {
            own.author = Some(Author {
                login: publisher.into(),
            });
            assert!(offered(&own), "{publisher}");
        }
        own.author = Some(Author {
            login: "somebody".into(),
        });
        assert!(!offered(&own));
        own.author = None;
        assert!(!offered(&own));
        own.author = Some(Author {
            login: PUBLISHERS[1].into(),
        });
        own.draft = true;
        assert!(!offered(&own), "a draft is not out");
    }

    #[test]
    fn the_archive_name_follows_package_client_sh() {
        assert_eq!(
            archive_name("0.1.0-beta.3", "aarch64-apple-darwin"),
            "baylee-client-0.1.0-beta.3-aarch64-apple-darwin.zip"
        );
        assert_eq!(
            archive_name("0.1.0-beta.3", "x86_64-apple-darwin"),
            "baylee-client-0.1.0-beta.3-x86_64-apple-darwin.zip"
        );
        assert_eq!(
            archive_name("0.1.0-beta.3", "x86_64-pc-windows-msvc"),
            "baylee-client-0.1.0-beta.3-x86_64-pc-windows-msvc.zip"
        );
        assert_eq!(
            archive_name("0.1.0-beta.3", "aarch64-unknown-linux-gnu"),
            "baylee-client-0.1.0-beta.3-aarch64-unknown-linux-gnu.tar.gz"
        );
    }

    #[test]
    fn the_signature_and_checksum_are_found_beside_the_archive() {
        let t = "x86_64-pc-windows-msvc";
        let name = archive_name("0.1.0-beta.3", t);
        let releases = [release(
            "v0.1.0-beta.3",
            true,
            false,
            &[
                &name,
                &format!("{name}.sig"),
                &format!("{name}.sha256"),
                // Another target's files are not mistaken for this one's.
                "baylee-client-0.1.0-beta.3-aarch64-pc-windows-msvc.zip.sig",
            ],
        )];
        let files = newest(&releases, &v("0.1.0-beta.2"), t)
            .unwrap()
            .files
            .unwrap();
        assert_eq!(files.signature.unwrap().name, format!("{name}.sig"));
        assert_eq!(files.checksum.unwrap().name, format!("{name}.sha256"));
    }

    /// The production server's package is published as a pre-release of its
    /// own, `server/v<version>`, before the client release of the same tag
    /// exists (`docs/releasing.md` §"The server package"). Its tag is no
    /// version, so no client is ever offered it, however it is named or
    /// flagged; the newest client release still is.
    #[test]
    fn a_server_package_release_is_never_offered() {
        let t = "x86_64-unknown-linux-gnu";
        let releases = [
            release(
                "server/v0.1.0-beta.4",
                true,
                false,
                &[
                    "baylee-server-0.1.0-beta.4-x86_64-unknown-linux-gnu.tar.gz",
                    // Even an archive with a client's name in it is not taken.
                    &archive_name("0.1.0-beta.4", t),
                ],
            ),
            release(
                "v0.1.0-beta.3",
                true,
                false,
                &[&archive_name("0.1.0-beta.3", t)],
            ),
        ];
        let offer = newest(&releases, &v("0.1.0-beta.2"), t).unwrap();
        assert_eq!(offer.tag, "v0.1.0-beta.3");
        assert!(newest(&releases[..1], &v("0.1.0-beta.2"), t).is_none());
        assert!(newest(&releases[..1], &v("0.1.0"), t).is_none());
    }

    /// A release holds the main line and the fallback side by side, and a build
    /// gets its own by its name. The fallback runs on a CPU the main line crashes on,
    /// so it must never be handed that archive.
    #[test]
    fn a_fallback_build_and_the_main_line_each_find_only_their_own() {
        let main = "x86_64-pc-windows-msvc";
        let fallback = "x86_64-pc-windows-msvc-v2";
        let main_archive = archive_name("0.1.0-beta.3", main);
        let fallback_archive = archive_name("0.1.0-beta.3", fallback);
        assert_eq!(
            fallback_archive,
            "baylee-client-0.1.0-beta.3-x86_64-pc-windows-msvc-v2.zip"
        );
        let releases = [release(
            "v0.1.0-beta.3",
            true,
            false,
            &[&main_archive, &fallback_archive],
        )];
        let found = |target| {
            newest(&releases, &v("0.1.0-beta.2"), target)
                .unwrap()
                .files
                .unwrap()
                .archive
                .name
        };
        assert_eq!(found(main), main_archive);
        assert_eq!(found(fallback), fallback_archive);
    }

    /// A release without the fallback's archive offers it the page and no file:
    /// it does not fall back on the main line's.
    #[test]
    fn a_fallback_build_is_not_offered_the_main_lines_archive() {
        let main_archive = archive_name("0.1.0-beta.3", "x86_64-pc-windows-msvc");
        let releases = [release("v0.1.0-beta.3", true, false, &[&main_archive])];
        let offer = newest(&releases, &v("0.1.0-beta.2"), "x86_64-pc-windows-msvc-v2").unwrap();
        assert_eq!(offer.files, None);
    }

    /// From 0.4.4 a release has no Intel Mac package (owner, 19.12.2026). An
    /// Intel client installed before it is still told about the release and
    /// its page, with nothing to download, and never gets the Apple silicon
    /// archive, which would not start there.
    #[test]
    fn an_intel_mac_is_shown_the_release_and_never_the_apple_silicon_archive() {
        let arm = archive_name("0.4.4-beta.o1", "aarch64-apple-darwin");
        let releases = [release(
            "v0.4.4-beta.o1",
            true,
            false,
            &[&arm, &format!("{arm}.sig"), &format!("{arm}.sha256")],
        )];
        let current = v("0.4.3-beta.o1");
        let intel = newest(&releases, &current, "x86_64-apple-darwin").unwrap();
        assert_eq!(intel.files, None);
        assert!(intel.page.ends_with("/v0.4.4-beta.o1"));
        let files = newest(&releases, &current, "aarch64-apple-darwin")
            .unwrap()
            .files
            .unwrap();
        assert_eq!(files.archive.name, arm);
    }

    #[test]
    fn drafts_are_never_offered() {
        let releases = [
            release("v0.1.0-beta.4", true, true, &[]),
            release("v0.1.0-beta.3", true, false, &[]),
        ];
        let offer = newest(&releases, &v("0.1.0-beta.2"), "t").unwrap();
        assert_eq!(offer.version, v("0.1.0-beta.3"));
    }

    /// The newest by version, whatever order the list is in: beta.10 after
    /// beta.9 even when the API lists beta.9 first.
    #[test]
    fn the_newest_is_picked_by_version_not_by_list_order() {
        let releases = [
            release("v0.1.0-beta.9", true, false, &[]),
            release("v0.1.0-beta.10", true, false, &[]),
            release("v0.1.0-beta.3", true, false, &[]),
        ];
        let offer = newest(&releases, &v("0.1.0-beta.2"), "t").unwrap();
        assert_eq!(offer.version, v("0.1.0-beta.10"));
    }

    /// A stable build skips a release GitHub flags as a pre-release even
    /// when its version has no pre-release part, and one whose version has
    /// one even when GitHub does not flag it.
    #[test]
    fn a_stable_build_skips_both_kinds_of_pre_release() {
        let releases = [
            release("v0.4.0", true, false, &[]),
            release("v0.3.0-rc.1", false, false, &[]),
            release("v0.2.1", false, false, &[]),
        ];
        let offer = newest(&releases, &v("0.2.0"), "t").unwrap();
        assert_eq!(offer.version, v("0.2.1"));
    }

    #[test]
    fn a_tag_that_is_no_version_is_skipped() {
        let releases = [
            release("nightly", true, false, &[]),
            release("v0.1.0-beta.3", true, false, &[]),
        ];
        let offer = newest(&releases, &v("0.1.0-beta.2"), "t").unwrap();
        assert_eq!(offer.tag, "v0.1.0-beta.3");
    }

    #[test]
    fn a_body_that_is_not_a_list_is_an_error() {
        assert!(parse(r#"{"message":"API rate limit exceeded"}"#).is_err());
        assert!(parse("").is_err());
    }

    /// The notes travel with the offer, trimmed: blank is none, a long
    /// changelog is cut at a line with an ellipsis, and Windows line ends
    /// become plain ones.
    #[test]
    fn the_notes_travel_with_the_offer_trimmed() {
        let mut beta = release("v0.1.0-beta.3", true, false, &[]);
        beta.body = Some("## Fixed\r\n- the updater resumes\r\n".into());
        beta.published_at = Some("2026-11-29T12:00:00Z".into());
        let offer = newest(&[beta.clone()], &v("0.1.0-beta.2"), "t").unwrap();
        assert_eq!(
            offer.notes.as_deref(),
            Some("## Fixed\n- the updater resumes")
        );
        let details = offer.details("t");
        assert_eq!(details.version, "0.1.0-beta.3");
        assert_eq!(details.published.as_deref(), Some("2026-11-29T12:00:00Z"));
        assert_eq!((details.size, details.asset), (None, None));
        assert_eq!(trim_notes(Some("  \n ")), None);
        let long = "- a line of the changelog\n".repeat(1_000);
        let cut = trim_notes(Some(&long)).unwrap();
        assert!(cut.len() <= NOTES_LIMIT + 4, "{}", cut.len());
        assert!(cut.ends_with("changelog\n…"), "{}", &cut[cut.len() - 20..]);
    }

    #[test]
    fn the_time_of_a_release_is_read_as_the_api_writes_it() {
        for (text, secs) in [
            ("1970-01-01T00:00:00Z", Some(0)),
            ("2000-02-29T12:00:00Z", Some(951_825_600)),
            ("2000-03-01T00:00:00Z", Some(951_868_800)),
            ("2026-12-24T08:04:11Z", Some(1_798_099_451)),
            ("2026-12-31T23:59:59.25Z", Some(1_798_761_599)),
            ("2026-13-01T00:00:00Z", None),
            ("2026-12-24T08:04Z", None),
            ("2026-12-24T08:04:11+01:00", None),
            ("99999999999999-12-24T08:04:11Z", None),
            ("soon", None),
        ] {
            assert_eq!(published_secs(text), secs, "{text}");
        }
    }
}
