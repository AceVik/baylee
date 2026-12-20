//! Which release is newer than this build.
//!
//! Semantic versioning's precedence (semver.org §11), pre-releases included:
//! `0.1.0-beta.10` is newer than `0.1.0-beta.9` because a numeric identifier
//! compares as a number, and `0.1.0` is newer than every `0.1.0-…`. Build
//! metadata (`+build.42`) takes no part in it. The ordering itself is the
//! `semver` crate's; what this module adds is the policy: which releases a
//! build is offered at all.

use semver::Version;
use std::cmp::Ordering;

/// A release tag as a version: `v0.1.0-beta.3` → `0.1.0-beta.3`.
///
/// `None` for a tag that is not a version, which is then never offered: a
/// tag nobody can order is not "newer".
#[must_use]
pub fn of_tag(tag: &str) -> Option<Version> {
    Version::parse(tag.strip_prefix('v').unwrap_or(tag)).ok()
}

/// Whether a build at `current` is offered `candidate`.
///
/// Only a strictly newer version by precedence. A pre-release only to a
/// build that is itself a pre-release: a player on a stable build asked for
/// stable builds, and a beta is not one. A build on a pre-release is offered
/// the next pre-release and the stable release alike.
#[must_use]
pub fn is_offered(candidate: &Version, current: &Version) -> bool {
    if !candidate.pre.is_empty() && current.pre.is_empty() {
        return false;
    }
    candidate.cmp_precedence(current) == Ordering::Greater
}

/// The Android `versionCode` of a release: the one number Android compares
/// when it decides whether a package installs over another, so it only ever
/// grows with the version and comes from nothing else (no run number, no
/// hand-picked one). `major·10⁷ + minor·10⁵ + patch·10³ + stage`, where the
/// stage is a pre-release's last number (`0.4.4-beta.o1` → 404001) and 999
/// for the release itself. `None` for a version this cannot order: parts too
/// large, or a pre-release that ends in no number from 1 to 998.
#[must_use]
pub fn build_number(version: &Version) -> Option<u32> {
    let stage = if version.pre.is_empty() {
        999
    } else {
        let digits = version
            .pre
            .trim_start_matches(|c: char| !c.is_ascii_digit());
        digits
            .parse::<u64>()
            .ok()
            .filter(|n| (1..=998).contains(n))?
    };
    if version.major > 200 || version.minor > 99 || version.patch > 99 {
        return None;
    }
    let code = version.major * 10_000_000 + version.minor * 100_000 + version.patch * 1_000 + stage;
    u32::try_from(code).ok()
}

#[cfg(test)]
mod tests {

    use super::*;

    fn v(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    #[test]
    fn a_tag_loses_its_v() {
        assert_eq!(of_tag("v0.1.0-beta.3"), Some(v("0.1.0-beta.3")));
        assert_eq!(of_tag("0.2.0"), Some(v("0.2.0")));
        assert_eq!(of_tag("nightly"), None);
        assert_eq!(of_tag("v0.1"), None);
    }

    /// The case the owner named: ten after nine, not before it, which a
    /// string comparison gets wrong.
    #[test]
    fn beta_ten_is_newer_than_beta_nine() {
        assert!(is_offered(&v("0.1.0-beta.10"), &v("0.1.0-beta.9")));
        assert!(!is_offered(&v("0.1.0-beta.9"), &v("0.1.0-beta.10")));
    }

    /// The open betas: `0.2.0-beta.o1` reaches the last lettered beta, and the
    /// next ones stay in order up to `o9`. An alphanumeric identifier compares
    /// as text, so `o10` sorts below `o9`, and a plain `beta.1` below all of them
    /// (`docs/releasing.md` §"Version numbers").
    #[test]
    fn the_open_betas_reach_the_lettered_ones_and_stop_at_nine() {
        assert!(is_offered(&v("0.2.0-beta.o1"), &v("0.1.1-beta.9b")));
        assert!(is_offered(&v("0.2.0-beta.o2"), &v("0.2.0-beta.o1")));
        assert!(!is_offered(&v("0.2.0-beta.o10"), &v("0.2.0-beta.o9")));
        assert!(!is_offered(&v("0.2.0-beta.1"), &v("0.2.0-beta.o1")));
        assert!(is_offered(&v("0.2.1-beta.o1"), &v("0.2.0-beta.o9")));
        // The open beta's minor releases raise the patch and keep `o1`
        // (27.11.2026): every installed `0.2.0-beta.o1` is offered them.
        assert!(is_offered(&v("0.2.1-beta.o1"), &v("0.2.0-beta.o1")));
    }

    /// The lettered betas (8a, 8b) sort above every numbered one, so the
    /// release after them raises the patch (`docs/releasing.md` §"Version
    /// numbers"): a `beta.9` would never reach their installs.
    #[test]
    fn the_release_after_a_lettered_beta_raises_the_patch() {
        assert!(is_offered(&v("0.1.0-beta.8b"), &v("0.1.0-beta.8a")));
        assert!(!is_offered(&v("0.1.0-beta.9"), &v("0.1.0-beta.8b")));
        assert!(!is_offered(&v("0.1.0-beta.10a"), &v("0.1.0-beta.9a")));
        assert!(is_offered(&v("0.1.1-beta.1"), &v("0.1.0-beta.8b")));
        assert!(is_offered(&v("0.1.1-beta.2"), &v("0.1.1-beta.1")));
    }

    #[test]
    fn precedence_follows_semver_eleven() {
        // The chain semver.org §11 gives, each newer than the one before.
        let chain = [
            "1.0.0-alpha",
            "1.0.0-alpha.1",
            "1.0.0-alpha.beta",
            "1.0.0-beta",
            "1.0.0-beta.2",
            "1.0.0-beta.11",
            "1.0.0-rc.1",
            "1.0.0",
        ];
        for pair in chain.windows(2) {
            let (older, newer) = (v(pair[0]), v(pair[1]));
            assert!(is_offered(&newer, &older), "{newer} after {older}");
            assert!(!is_offered(&older, &newer), "{older} not after {newer}");
        }
    }

    #[test]
    fn the_same_version_is_not_an_update() {
        assert!(!is_offered(&v("0.1.0-beta.2"), &v("0.1.0-beta.2")));
        assert!(!is_offered(&v("0.2.0"), &v("0.2.0")));
    }

    #[test]
    fn requested_beta_9c_keeps_semver_downgrade_protection() {
        let requested = v("0.1.0-beta.9c");
        assert_eq!(of_tag("v0.1.0-beta.9c"), Some(requested.clone()));
        assert!(is_offered(&requested, &v("0.1.0-beta.9b")));
        // The owner explicitly selected this base version after being told
        // that existing 0.1.1 builds will not accept it as an update.
        assert!(!is_offered(&requested, &v("0.1.1-beta.9b")));
        assert!(!is_offered(&requested, &requested));
    }

    /// Build metadata is not part of precedence: a rebuild of the same
    /// version is not offered as newer.
    #[test]
    fn build_metadata_does_not_make_a_release_newer() {
        assert!(!is_offered(&v("0.2.0+build.9"), &v("0.2.0+build.1")));
    }

    #[test]
    fn a_stable_build_is_never_offered_a_pre_release() {
        assert!(!is_offered(&v("0.3.0-beta.1"), &v("0.2.0")));
        assert!(is_offered(&v("0.3.0"), &v("0.2.0")));
    }

    #[test]
    fn a_pre_release_build_is_offered_both_kinds() {
        assert!(is_offered(&v("0.1.0-beta.3"), &v("0.1.0-beta.2")));
        assert!(is_offered(&v("0.1.0"), &v("0.1.0-beta.2")));
        assert!(is_offered(&v("0.2.0-alpha.1"), &v("0.1.0-beta.2")));
    }

    #[test]
    fn an_older_stable_is_not_offered_to_a_newer_pre_release() {
        assert!(!is_offered(&v("0.1.0"), &v("0.2.0-beta.1")));
    }
    /// Android installs a package over another only when its code is at least
    /// as high, so every release the version rules allow (docs/releasing.md
    /// §"Version numbers") must raise it, `o10` after `o9` included, which
    /// semver itself orders the other way.
    #[test]
    fn every_later_release_has_a_higher_build_number() {
        assert_eq!(build_number(&v("0.4.4-beta.o1")), Some(404_001));
        let chain = [
            "0.4.4-beta.o1",
            "0.4.4-beta.o2",
            "0.4.4-beta.o9",
            "0.4.4-beta.o10",
            "0.4.4",
            "0.4.5-beta.o1",
            "0.4.99",
            "0.5.0-beta.o1",
            "0.99.99",
            "1.0.0-rc.1",
            "1.0.0",
            "200.99.99",
        ];
        for pair in chain.windows(2) {
            let codes = [0, 1].map(|at| build_number(&v(pair[at])).unwrap());
            assert!(codes[0] < codes[1], "{pair:?}: {codes:?}");
        }
        // Android's own ceiling for a versionCode.
        assert!(build_number(&v("200.99.99")).unwrap() <= 2_100_000_000);
        for none in [
            "0.4.100",
            "0.100.0",
            "201.0.0",
            "0.4.4-beta",
            "0.4.4-beta.o0",
            "0.4.4-beta.o999",
            "0.4.4-beta.9b",
        ] {
            assert_eq!(build_number(&v(none)), None, "{none}");
        }
    }
}
