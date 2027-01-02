//! `cargo dev review` and `cargo dev land` on a commit of somebody else, with
//! a folder in the place of GitHub's repository and a `gh` that knows of no
//! pull request. The lock `land` takes for its gates is a script that only
//! notes the call, so nothing is gated here.
#![cfg(unix)]
use std::{
    fs,
    os::unix::fs::PermissionsExt as _,
    path::{Path, PathBuf},
    process::Command,
};

const OWNER: &str = "15342335+AceVik@users.noreply.github.com";
const PUBLIC: &str = "https://github.com/AceVik/baylee.git";

struct Place(tempfile::TempDir);

impl Place {
    /// GitHub's `main`, and a checkout of it with one more commit by `author`.
    fn with_a_commit_by(author: &str) -> Self {
        let place = Self(tempfile::tempdir().unwrap());
        let git = Command::new("which").arg("git").output().unwrap();
        let git = String::from_utf8(git.stdout).unwrap();
        let public = place.at("public").display().to_string();
        for (name, text) in [
            (
                "git",
                format!(
                    "for a do shift; [ \"$a\" = {PUBLIC} ] && a='{public}'; set -- \"$@\" \"$a\"; \
                     done\nexec {} \"$@\"",
                    git.trim()
                ),
            ),
            ("gh", "echo '[]'".to_owned()),
            (
                "lock",
                format!("echo \"$*\" >> '{}'", place.at("calls").display()),
            ),
        ] {
            let file = place.at("bin").join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, format!("#!/bin/sh\n{text}\n")).unwrap();
            fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
        }
        fs::create_dir(place.at("public")).unwrap();
        place.git("public", OWNER, &["init", "-q", "-b", "main"]);
        place.commit("public", "first", OWNER);
        place.git(".", OWNER, &["clone", "-q", "public", "here"]);
        place.commit("here", "a new card", author);
        place
    }

    fn at(&self, name: &str) -> PathBuf {
        self.0.path().join(name)
    }

    fn command(&self, program: &Path, folder: &str) -> Command {
        let mut command = Command::new(program);
        let path = std::env::var("PATH").unwrap();
        command
            .current_dir(self.at(folder))
            .env("PATH", format!("{}:{path}", self.at("bin").display()))
            .env("HOME", self.0.path())
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("BAYLEE_CARGO_LOCK", self.at("bin/lock"))
            .env("DATABASE_URL", "postgres://nowhere.invalid/none");
        command
    }

    fn git(&self, folder: &str, author: &str, args: &[&str]) -> String {
        let mut git = self.command(&self.at("bin/git"), folder);
        for role in ["AUTHOR", "COMMITTER"] {
            git.env(format!("GIT_{role}_NAME"), "AceVik");
            git.env(format!("GIT_{role}_EMAIL"), author);
        }
        let out = git.args(args).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    }

    fn commit(&self, folder: &str, title: &str, author: &str) {
        self.git(
            folder,
            author,
            &["commit", "-q", "--allow-empty", "-m", title],
        );
    }

    /// Whether `cargo dev <args>` ended well, and what it said without its own
    /// name before an error.
    fn dev(&self, args: &[&str]) -> (bool, String) {
        let tool = Path::new(env!("CARGO_BIN_EXE_baylee-dev"));
        let out = self.command(tool, "here").args(args).output().unwrap();
        let said = String::from_utf8([out.stdout, out.stderr].concat()).unwrap();
        let name = format!("{}: ", args[0]);
        let said = said.strip_prefix(&name).unwrap_or(&said).to_owned();
        (out.status.success(), said)
    }

    /// What `land` started under its lock.
    fn gated(&self) -> String {
        fs::read_to_string(self.at("calls")).unwrap_or_default()
    }
}

#[test]
fn land_stops_at_somebody_elses_commit_with_the_words_of_review() {
    let place = Place::with_a_commit_by("1+somebody@users.noreply.github.com");
    let (fine, review) = place.dev(&["review"]);
    assert!(!fine, "{review}");
    assert!(review.contains("AceVik has not approved"), "{review}");
    assert!(review.contains("a new card"), "{review}");

    let main = place.git("public", OWNER, &["rev-parse", "main"]);
    let (fine, land) = place.dev(&["land"]);
    assert!(!fine);
    assert_eq!(land, review);
    assert_eq!(place.gated(), "", "nothing was gated");
    assert_eq!(place.git("public", OWNER, &["rev-parse", "main"]), main);

    // Their author gates them without landing.
    let (fine, said) = place.dev(&["land", "--check"]);
    assert!(fine, "{said}");
    assert!(place.gated().ends_with("land --locked --check\n"));
}

#[test]
fn the_owners_commit_passes_review_and_goes_on_to_the_gates() {
    let place = Place::with_a_commit_by(OWNER);
    let (fine, review) = place.dev(&["review"]);
    assert!(fine, "{review}");
    assert!(review.contains("nothing of anybody else"), "{review}");
    let (fine, land) = place.dev(&["land"]);
    assert!(fine, "{land}");
    assert!(place.gated().ends_with("land --locked\n"));
}
