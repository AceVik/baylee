//! The commits a machine lacks, as a git bundle straight into its checkout.
//!
//! Branches come and go between two pushes, so what the machine has is not
//! always behind what it gets: the bundle starts where the two histories
//! part, which both sides have. A machine without any history fetches the
//! public one itself first; only what is not public travels from here.
use super::remote::{Host, pipe};
use anyhow::{Context, Result, bail};
use std::{path::PathBuf, process::Command};

/// The public repository: a machine's first fetch, and what a push is held
/// against (`review.rs`).
pub const REPO: &str = "https://github.com/AceVik/baylee.git";
/// Its name on GitHub.
pub const SLUG: &str = "AceVik/baylee";
/// Whose review a commit of anybody else needs.
pub const OWNER: &str = "AceVik";
/// What the owner's commits carry as author and committer.
pub const ADDRESSES: [&str; 2] = ["15342335+AceVik@users.noreply.github.com", "mail@acevik.de"];
/// First part of the branches that others may push to. GitHub's rules name the
/// same ones and leave every other branch to the owner.
pub const OTHERS: [&str; 2] = ["micronx", "dependabot"];

/// This checkout.
pub struct Local {
    pub root: PathBuf,
}

impl Local {
    fn command(&self, args: &[&str]) -> Command {
        let mut git = Command::new("git");
        git.env("GIT_TERMINAL_PROMPT", "0")
            .args(["--no-replace-objects", "-C"])
            .arg(&self.root)
            .args(args);
        git
    }

    /// What git prints, trimmed, or `None` when it fails.
    fn ask(&self, args: &[&str]) -> Option<String> {
        let out = self.command(args).output().ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
    }

    pub fn git(&self, args: &[&str]) -> Result<String> {
        self.ask(args)
            .with_context(|| format!("git {} failed", args.join(" ")))
    }

    /// Where `HEAD` and `other` part, if this checkout knows it.
    fn base(&self, other: &str) -> Option<String> {
        self.ask(&["merge-base", "HEAD", other])
            .filter(|base| !base.is_empty())
    }
}

/// A checkout on another machine.
pub struct There<'a> {
    pub host: &'a Host,
    pub src: &'a str,
}

impl There<'_> {
    fn git<'w>(&'w self, words: &[&'w str]) -> Vec<&'w str> {
        [&["git", "-C", self.src], words].concat()
    }

    fn has(&self, commit: &str) -> Result<bool> {
        let named = format!("{commit}^{{commit}}");
        let asked = self.host.ask(&self.git(&["cat-file", "-e", &named]))?;
        Ok(asked.is_some())
    }

    /// The first of `bases` it has.
    fn first_had(&self, bases: impl IntoIterator<Item = String>) -> Result<Option<String>> {
        for base in bases {
            if self.has(&base)? {
                return Ok(Some(base));
            }
        }
        Ok(None)
    }

    /// Makes sure it has `head`, this checkout's `HEAD`.
    pub fn bring(&self, local: &Local, head: &str) -> Result<()> {
        if self.has(head)? {
            return Ok(());
        }
        let git_dir = format!("{}/.git", self.src);
        let known = ["git", "rev-parse", "--resolve-git-dir", &git_dir];
        if self.host.ask(&known)?.is_none() {
            self.host
                .must("git init", &["git", "init", "-q", self.src])?;
        }
        let at = self
            .host
            .ask(&self.git(&["rev-parse", "-q", "--verify", "HEAD"]))?;
        let public = || local.base("origin/main");
        let bases = at
            .and_then(|at| local.base(&at))
            .into_iter()
            .chain(public());
        let mut base = self.first_had(bases)?;
        if base.is_none() {
            eprintln!(
                "staging: a first time there: it fetches the public history, which takes a while"
            );
            self.host.must(
                "fetching the public history",
                &self.git(&[
                    "fetch",
                    "-q",
                    REPO,
                    "+refs/heads/main:refs/remotes/origin/main",
                ]),
            )?;
            if self.has(head)? {
                return Ok(());
            }
            base = self.first_had(public())?;
        }
        let range = base.map_or_else(|| "HEAD".to_owned(), |base| format!("{base}..HEAD"));
        pipe(
            "sending the commits",
            local.command(&["bundle", "create", "-q", "-", &range]),
            self.host
                .command(&self.git(&["bundle", "unbundle", "/dev/stdin"])),
        )?;
        if !self.has(head)? {
            bail!("the commit did not arrive: did HEAD move meanwhile?");
        }
        Ok(())
    }
}

#[test]
fn the_owner_and_the_repository_belong_together() {
    assert_eq!(REPO, format!("https://github.com/{SLUG}.git"));
    assert_eq!(SLUG.split_once('/').unwrap().0, OWNER);
    let account = format!("+{OWNER}@users.noreply.github.com");
    assert!(ADDRESSES.iter().any(|address| address.ends_with(&account)));
    assert!(ADDRESSES.iter().all(|address| address.contains('@')));
    let first = |name: &str| !name.contains('/') && name == name.to_lowercase();
    assert!(OTHERS.iter().all(|name| first(name)));
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::path::Path;

    fn git(root: &Path, args: &[&str]) -> String {
        let mut all = vec![
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ];
        all.extend(args);
        Local { root: root.into() }.git(&all).unwrap()
    }

    fn commit(root: &Path, text: &str) -> String {
        std::fs::write(root.join("file"), text).unwrap();
        git(root, &["add", "file"]);
        git(root, &["commit", "-q", "-m", text]);
        git(root, &["rev-parse", "HEAD"])
    }

    /// What a machine has is a branch this HEAD left behind: only what came
    /// after the fork is sent, and a push of what is there sends nothing.
    #[test]
    fn a_machine_gets_what_it_lacks_from_where_the_branches_part() {
        let dir = tempfile::tempdir().unwrap();
        let (here, there) = (dir.path().join("here"), dir.path().join("there"));
        std::fs::create_dir(&here).unwrap();
        git(&here, &["init", "-q", "-b", "main"]);
        let fork = commit(&here, "fork");
        git(dir.path(), &["clone", "-q", "here", "there"]);
        let old = commit(&here, "an older push");
        let host = Host::here("machine");
        let src = there.to_str().unwrap();
        let there = There { host: &host, src };
        let local = Local { root: here.clone() };
        there.bring(&local, &old).unwrap();
        git(Path::new(src), &["checkout", "-q", "--detach", &old]);

        git(&here, &["checkout", "-q", "-b", "other", &fork]);
        let new = commit(&here, "another branch");
        there.bring(&local, &new).unwrap();
        assert!(there.has(&new).unwrap());
        assert_eq!(
            git(Path::new(src), &["rev-parse", &format!("{new}^")]),
            fork
        );
        // It is there: nothing is asked of this checkout any more.
        let nowhere = Local {
            root: dir.path().join("none"),
        };
        there.bring(&nowhere, &new).unwrap();
    }
}
