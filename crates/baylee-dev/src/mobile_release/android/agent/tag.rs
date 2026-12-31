//! Whether a tag is a release somebody allowed to make one has signed. All of
//! it reads git objects only: nothing of the tag is checked out before.
use super::{
    children::{capture, child},
    stop,
};
use anyhow::{Context, Result, ensure};
use baylee_update::Version;
use std::{
    fs,
    os::unix::fs::PermissionsExt as _,
    path::{Path, PathBuf},
    process::Command,
};

/// Git in `tree` without any settings of the user's, so none of theirs
/// decides which key or which program verifies a tag.
pub(super) fn git(tree: &Path) -> Command {
    let mut git = child("git");
    git.env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .arg("-C")
        .arg(tree);
    git
}

/// The absolute path of an SSH allowed-signers file only its owner can write.
pub(super) fn signers(file: &Path) -> Result<PathBuf> {
    let file = std::path::absolute(file)?;
    let meta = file
        .symlink_metadata()
        .with_context(|| format!("no signers file at {}", file.display()))?;
    ensure!(
        meta.is_file(),
        "{} is a link or no regular file",
        file.display()
    );
    ensure!(
        meta.permissions().mode() & 0o022 == 0,
        "others can write {}",
        file.display()
    );
    ensure!(
        !fs::read_to_string(&file)?.trim().is_empty(),
        "{} allows nobody",
        file.display()
    );
    Ok(file)
}

/// Checks `version`'s tag in `tree`, a clone with `refs/remotes/origin/main`,
/// and answers its commit. `github` is the tag object GitHub names.
pub(super) fn verify(
    tree: &Path,
    signers: &Path,
    version: &Version,
    github: &str,
) -> Result<String> {
    let tag = format!("v{version}");
    let read = |args: &[&str]| capture(git(tree).args(args));
    // From here on the object, so a ref that moves changes nothing.
    let object = read(&["rev-parse", "--verify", &format!("refs/tags/{tag}")])?;
    ensure!(object == github, "{tag} is another tag on GitHub");
    if read(&["cat-file", "-t", &object])? != "tag" {
        return stop(format!("{tag} is not an annotated tag"));
    }
    let text = read(&["cat-file", "tag", &object])?;
    let header = |key: &str| {
        text.lines()
            .take_while(|line| !line.is_empty())
            .find_map(|line| line.strip_prefix(key)?.strip_prefix(' '))
    };
    // A signed tag stays signed under another name.
    if header("tag") != Some(&*tag) || header("type") != Some("commit") {
        return stop(format!("{tag} holds a tag of another release"));
    }
    signed(tree, signers, &object).with_context(|| format!("verifying {tag}"))?;
    let commit = header("object").context("a tag of nothing")?.to_owned();
    let ancestor = git(tree)
        .args(["merge-base", "--is-ancestor", &commit])
        .arg("refs/remotes/origin/main")
        .status()?;
    match ancestor.code() {
        Some(0) => {}
        Some(1) => return stop(format!("{tag} is not on main")),
        _ => anyhow::bail!("cannot tell whether {tag} is on main"),
    }
    let subject = read(&["show", "-s", "--format=%s", &commit])?;
    // What may follow the version, the commits of 0.4.1 and 0.4.3 show.
    let rest = subject.strip_prefix(&format!("chore(release): {version}"));
    if !rest.is_some_and(|rest| rest.is_empty() || rest.starts_with([' ', ','])) {
        return stop(format!(
            "{tag} is on a commit that is no release: {subject}"
        ));
    }
    Ok(commit)
}

/// The same terms as the server's (`docs/release/deploy-hooks.md` §"Signed
/// release tags"): these keys alone, and an empty `GnuPG` home.
fn signed(tree: &Path, signers: &Path, object: &str) -> Result<()> {
    let home = tempfile::tempdir()?;
    let mut allowed = std::ffi::OsString::from("gpg.ssh.allowedSignersFile=");
    allowed.push(signers);
    let result = git(tree)
        .env("GNUPGHOME", home.path())
        .args(["-c", "gpg.program=gpg", "-c", "gpg.ssh.program=ssh-keygen"])
        .arg("-c")
        .arg(allowed)
        .args(["verify-tag", object])
        .output()?;
    if !result.status.success() {
        return stop(format!(
            "no signature by a key in {}: {}",
            signers.display(),
            String::from_utf8_lossy(&result.stderr).trim()
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobile_release::android::agent::Stop;
    use std::os::unix::fs::symlink;

    /// A repository with a release on main, and two SSH keys: `owner`, whom
    /// the signers file allows, and `other`.
    struct Repo {
        dir: tempfile::TempDir,
        version: Version,
    }

    impl Repo {
        fn new() -> Self {
            let repo = Self {
                dir: tempfile::tempdir().unwrap(),
                version: Version::parse("0.4.5-beta.o1").unwrap(),
            };
            for key in ["owner", "other"] {
                let made = child("ssh-keygen")
                    .args(["-q", "-t", "ed25519", "-N", "", "-C", key, "-f"])
                    .arg(repo.dir.path().join(key))
                    .status();
                assert!(made.unwrap().success());
            }
            let owner = fs::read_to_string(repo.dir.path().join("owner.pub")).unwrap();
            fs::write(repo.signers(), format!("owner@example.org {owner}")).unwrap();
            repo.git(&["init", "--quiet", "--initial-branch=main"]);
            repo.commit("chore(release): 0.4.5-beta.o1, the season");
            repo.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
            repo
        }

        fn signers(&self) -> PathBuf {
            self.dir.path().join("signers")
        }

        fn git(&self, args: &[&str]) -> String {
            let mut git = git(self.dir.path());
            for setting in [
                "user.name=Test",
                "user.email=t@example.org",
                "gpg.format=ssh",
            ] {
                git.args(["-c", setting]);
            }
            capture(git.args(args)).unwrap()
        }

        fn commit(&self, subject: &str) {
            self.git(&["commit", "--quiet", "--allow-empty", "-m", subject]);
        }

        fn sign(&self, tag: &str, key: &str) {
            let key = self.dir.path().join(key);
            self.git(&["tag", "-f", "-m", "x", "-u", key.to_str().unwrap(), tag]);
        }

        fn verify(&self) -> Result<String> {
            let tag = self.git(&["rev-parse", "refs/tags/v0.4.5-beta.o1"]);
            verify(self.dir.path(), &self.signers(), &self.version, &tag)
        }

        fn stops(&self, why: &str) {
            let error = self.verify().unwrap_err();
            assert!(error.is::<Stop>(), "{error:#} would be tried again");
            assert!(format!("{error:#}").contains(why), "{error:#}");
        }
    }

    const TAG: &str = "v0.4.5-beta.o1";

    #[test]
    fn a_release_on_main_signed_by_an_allowed_key_passes() {
        let repo = Repo::new();
        repo.sign(TAG, "owner");
        assert_eq!(repo.verify().unwrap(), repo.git(&["rev-parse", "HEAD"]));
    }

    #[test]
    fn a_tag_without_an_allowed_signature_stops() {
        let repo = Repo::new();
        repo.git(&["tag", TAG]);
        repo.stops("not an annotated tag");
        repo.git(&["tag", "-f", "-a", "-m", "x", TAG]);
        repo.stops("no signature by a key in");
        repo.sign(TAG, "other");
        repo.stops("no signature by a key in");
    }

    #[test]
    fn a_changed_tag_loses_its_signature() {
        let repo = Repo::new();
        repo.sign(TAG, "owner");
        let text = repo.git(&["cat-file", "tag", TAG]);
        let file = repo.dir.path().join("changed");
        fs::write(&file, text.replacen("\n\nx\n", "\n\ny\n", 1) + "\n").unwrap();
        let object = repo.git(&["hash-object", "-t", "tag", "-w", file.to_str().unwrap()]);
        repo.git(&["update-ref", "refs/tags/v0.4.5-beta.o1", &object]);
        repo.stops("no signature by a key in");
    }

    #[test]
    fn a_signed_tag_under_another_name_stops() {
        let repo = Repo::new();
        repo.sign("v0.4.4-beta.o1", "owner");
        repo.git(&[
            "update-ref",
            "refs/tags/v0.4.5-beta.o1",
            "refs/tags/v0.4.4-beta.o1",
        ]);
        repo.stops("another release");
        // Nor does it pass on what it signs to a tag inside it.
        repo.sign("inner", "owner");
        let key = repo.dir.path().join("owner");
        repo.git(&[
            "tag",
            "-f",
            "-m",
            "x",
            "-u",
            key.to_str().unwrap(),
            TAG,
            "inner",
        ]);
        repo.stops("another release");
    }

    #[test]
    fn only_a_release_commit_on_main_is_built() {
        let repo = Repo::new();
        repo.commit("chore(release): 0.4.5-beta.o1");
        repo.sign(TAG, "owner");
        repo.stops("not on main");
        for (subject, release) in [
            ("fix: something", false),
            ("chore(release): 0.4.5-beta.o10", false),
            ("chore(release): 0.4.5-beta.o1.1 with more", false),
            ("chore(release): 0.4.5-beta.o1 ships without profiles", true),
            ("chore(release): 0.4.5-beta.o1, the season", true),
        ] {
            repo.commit(subject);
            repo.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
            repo.sign(TAG, "owner");
            if release {
                repo.verify().unwrap();
            } else {
                repo.stops("no release");
            }
        }
    }

    #[test]
    fn a_tag_github_names_differently_is_tried_again() {
        let repo = Repo::new();
        repo.sign(TAG, "owner");
        let error = verify(repo.dir.path(), &repo.signers(), &repo.version, "00").unwrap_err();
        assert!(!error.is::<Stop>());
    }

    #[test]
    fn a_signers_file_others_could_change_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("signers");
        assert!(signers(&file).is_err(), "missing");
        fs::write(&file, "\n").unwrap();
        assert!(signers(&file).is_err(), "empty");
        fs::write(&file, "owner@example.org ssh-ed25519 AAAA").unwrap();
        let mode = |mode| fs::set_permissions(&file, fs::Permissions::from_mode(mode)).unwrap();
        mode(0o644);
        assert_eq!(signers(&file).unwrap(), file);
        for open in [0o664, 0o646] {
            mode(open);
            assert!(signers(&file).is_err(), "{open:o}");
        }
        mode(0o600);
        let link = dir.path().join("link");
        symlink(&file, &link).unwrap();
        assert!(signers(&link).is_err(), "a link");
    }
}
