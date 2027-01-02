//! A public repository and a checkout of it in a temporary folder, and made
//! answers where `gh` would ask.
use super::*;
use serde_json::json;
use std::{cell::RefCell, path::PathBuf};

const THEIRS: &str = "1+MicronX@users.noreply.github.com";

struct Both {
    dir: tempfile::TempDir,
    answers: BTreeMap<String, Value>,
    asked: RefCell<Vec<String>>,
}

impl Both {
    /// A public `main` with one commit, and a checkout that stands on it.
    fn new() -> Self {
        let both = Self {
            dir: tempfile::tempdir().unwrap(),
            answers: BTreeMap::new(),
            asked: RefCell::default(),
        };
        std::fs::create_dir(both.at("public")).unwrap();
        both.public(&["init", "-q", "-b", "main"]);
        both.commit("public", "first", ADDRESSES[0], ADDRESSES[0]);
        let (public, here) = (both.at("public"), both.at("here"));
        both.public(&["clone", "-q", text(&public), text(&here)]);
        both
    }

    fn at(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn git(&self, place: &str, args: &[&str]) -> String {
        let root = self.at(place);
        Local { root }.git(args).unwrap()
    }

    fn public(&self, args: &[&str]) -> String {
        self.git("public", args)
    }

    fn here(&self, args: &[&str]) -> String {
        self.git("here", args)
    }

    /// A commit that adds the file `title`, always under the owner's name.
    fn commit(&self, place: &str, title: &str, author: &str, committer: &str) -> String {
        std::fs::write(self.at(place).join(title), title).unwrap();
        self.git(place, &["add", title]);
        let mut git = Command::new("git");
        git.arg("-C").arg(self.at(place));
        for (role, mail) in [("AUTHOR", author), ("COMMITTER", committer)] {
            git.env(format!("GIT_{role}_NAME"), OWNER);
            git.env(format!("GIT_{role}_EMAIL"), mail);
        }
        let made = git.args(["-c", "commit.gpgsign=false", "commit", "-qm", title]);
        assert!(made.status().unwrap().success());
        self.git(place, &["rev-parse", "HEAD"])
    }

    fn mine(&self, title: &str) -> String {
        self.commit("here", title, ADDRESSES[1], ADDRESSES[0])
    }

    /// A commit on the public repository's new branch `branch`.
    fn pushed(&self, branch: &str, title: &str, mail: &str) -> String {
        self.public(&["checkout", "-q", "-b", branch]);
        let id = self.commit("public", title, mail, mail);
        self.public(&["checkout", "-q", "main"]);
        id
    }

    /// Takes the public `branch` into this checkout.
    fn take(&self, branch: &str) {
        let from = self.at("public");
        self.here(&["pull", "-q", "--ff", "--no-rebase", text(&from), branch]);
    }

    /// GitHub knows pull request 7, whose head is `head`, with `commits`.
    fn pull(&mut self, head: &str, commits: &[&str], reviews: Value) {
        self.public(&["update-ref", "refs/pull/7/head", head]);
        let pull = json!({"number": 7, "user": {"login": "MicronX"}, "merged_at": null,
            "merge_commit_sha": null});
        for commit in commits {
            self.says(
                &format!("commits/{commit}/pulls?per_page=100"),
                json!([pull]),
            );
        }
        let list: Vec<_> = commits.iter().map(|id| json!({"sha": id})).collect();
        self.says("pulls/7", pull);
        self.says("pulls/7/commits?per_page=100", json!(list));
        self.says("pulls/7/reviews?per_page=100", reviews);
    }

    fn says(&mut self, path: &str, answer: Value) {
        self.answers.insert(format!("repos/{SLUG}/{path}"), answer);
    }

    /// Whether a push of this checkout's `HEAD` goes, or why not.
    fn push(&self) -> Result<(), String> {
        let ask = |path: &str| {
            self.asked.borrow_mut().push(path.to_owned());
            let answer = self.answers.get(path).map(Value::to_string);
            answer.context("GitHub gives no answer: 503")
        };
        let root = self.at("here");
        let head = self.here(&["rev-parse", "HEAD"]);
        let repo = self.at("public");
        held_against(text(&repo), &Local { root }, &head, &ask).map_err(|e| format!("{e:#}"))
    }

    fn refused(&self, why: &str) -> String {
        let said = self.push().unwrap_err();
        assert!(said.contains(why), "{said}");
        said
    }
}

fn text(path: &std::path::Path) -> &str {
    path.to_str().unwrap()
}

fn review(by: &str, state: &str, commit: &str) -> Value {
    json!({"user": {"login": by}, "state": state, "commit_id": commit})
}

#[test]
fn the_owner_s_commits_go_and_github_is_asked_nothing() {
    let both = Both::new();
    both.push().unwrap();
    both.mine("one");
    let tip = both.mine("two");
    // A pull request of their own, and a branch nothing was taken from.
    both.here(&["push", "-q", "origin", "HEAD:refs/heads/claude/work"]);
    both.public(&["update-ref", "refs/pull/3/head", &tip]);
    both.pushed("micronx/else", "else", THEIRS);
    both.push().unwrap();
    assert!(both.asked.borrow().is_empty());
}

#[test]
fn another_name_needs_a_review_even_without_a_branch() {
    for (author, committer) in [(THEIRS, ADDRESSES[0]), (ADDRESSES[0], THEIRS)] {
        let both = Both::new();
        both.commit("here", "taken", author, committer);
        both.mine("on top");
        let said = both.refused("503");
        assert!(said.contains("taken") && !said.contains("on top"), "{said}");
    }
}

#[test]
fn the_owner_s_name_does_not_hide_a_commit_of_somebody_else_s_branch() {
    for branch in ["micronx/thing", "MicronX/thing", "dependabot/thing"] {
        let mut both = Both::new();
        let id = both.pushed(branch, "forged", ADDRESSES[0]);
        both.take(branch);
        // They went on, so the branch's tip is a commit this checkout lacks.
        both.public(&["checkout", "-q", branch]);
        both.commit("public", "later", ADDRESSES[0], ADDRESSES[0]);
        both.public(&["checkout", "-q", "main"]);
        both.says(&format!("commits/{id}/pulls?per_page=100"), json!([]));
        both.refused("in no pull request");
    }
}

#[test]
fn nor_does_a_cherry_pick_or_a_branch_that_is_gone() {
    let both = Both::new();
    both.pushed("micronx/thing", "forged", ADDRESSES[0]);
    both.mine("before");
    let from = both.at("public");
    both.here(&["fetch", "-q", text(&from), "micronx/thing"]);
    let mail = format!("user.email={}", ADDRESSES[0]);
    let name = format!("user.name={OWNER}");
    let pick = ["-c", &mail, "-c", &name, "-c", "commit.gpgsign=false"];
    both.here(&[&pick[..], &["cherry-pick", "FETCH_HEAD"]].concat());
    let said = both.refused("forged");
    assert!(!said.contains("before"), "{said}");

    let both = Both::new();
    both.pushed("micronx/thing", "forged", ADDRESSES[0]);
    both.here(&["fetch", "-q"]);
    both.here(&["merge", "-q", "--ff", "origin/micronx/thing"]);
    both.public(&["branch", "-q", "-D", "micronx/thing"]);
    both.refused("forged");
}

/// A fork's branch is none of this repository's: only its pull request tells.
#[test]
fn a_pull_request_of_somebody_else_is_theirs_whatever_the_names() {
    let mut both = Both::new();
    both.public(&["checkout", "-q", "-b", "fork"]);
    let [one, two] =
        ["one", "two"].map(|title| both.commit("public", title, ADDRESSES[0], ADDRESSES[0]));
    both.public(&["checkout", "-q", "main"]);
    both.take("fork");
    both.pull(&two, &[&one, &two], json!([]));
    both.public(&["branch", "-q", "-D", "fork"]);
    let said = both.refused("#7 by MicronX: not approved");
    assert_eq!(said.matches("not approved\n").count(), 2, "{said}");
    both.says("pulls/7", json!({"number": 7, "user": {"login": OWNER}}));
    both.push().unwrap();
}

#[test]
fn an_approval_counts_for_the_head_it_was_given_for() {
    let mut both = Both::new();
    let old = both.pushed("micronx/thing", "theirs", THEIRS);
    both.take("micronx/thing");
    both.mine("on top");
    both.pull(&old, &[&old], json!([review(OWNER, "APPROVED", &old)]));
    both.push().unwrap();
    // A comment is no verdict, a later one is.
    let list = json!([
        review(OWNER, "CHANGES_REQUESTED", &old),
        review(OWNER, "APPROVED", &old),
        review(OWNER, "COMMENTED", &old),
        review("MicronX", "CHANGES_REQUESTED", &old),
    ]);
    both.pull(&old, &[&old], list);
    both.push().unwrap();
    for (state, why) in [
        ("DISMISSED", "withdrawn"),
        ("CHANGES_REQUESTED", "changes were asked for"),
    ] {
        let list = json!([review(OWNER, "APPROVED", &old), review(OWNER, state, &old)]);
        both.pull(&old, &[&old], list);
        both.refused(why);
    }
    let by_others = json!([
        review("MicronX", "APPROVED", &old),
        review("x", "APPROVED", &old)
    ]);
    both.pull(&old, &[&old], by_others);
    both.refused("not approved");
    // Pushed again after the approval: what was approved no longer goes.
    let approved = json!([review(OWNER, "APPROVED", &old)]);
    both.public(&["checkout", "-q", "micronx/thing"]);
    let new = both.commit("public", "more", THEIRS, THEIRS);
    both.pull(&new, &[&old, &new], approved);
    both.refused("changed since it was approved");
}

/// An approval is one for the commits of its pull request and no others.
#[test]
fn a_commit_beside_the_approved_ones_is_refused() {
    let mut both = Both::new();
    let good = both.pushed("micronx/thing", "good", THEIRS);
    both.take("micronx/thing");
    let other = both.commit("here", "other", THEIRS, THEIRS);
    both.pull(&good, &[&good], json!([review(OWNER, "APPROVED", &good)]));
    both.says(&format!("commits/{other}/pulls?per_page=100"), json!([]));
    let said = both.refused("in no pull request");
    assert!(said.contains("other") && !said.contains("good"), "{said}");
}

#[test]
fn no_answer_is_no_approval() {
    let both = Both::new();
    let id = both.pushed("micronx/thing", "theirs", THEIRS);
    both.take("micronx/thing");
    both.refused("503");
    let mut both = both;
    both.pull(&id, &[&id], json!([review(OWNER, "APPROVED", &id)]));
    both.push().unwrap();
    both.answers
        .remove(&format!("repos/{SLUG}/pulls/7/reviews?per_page=100"));
    both.refused("503");
    std::fs::remove_dir_all(both.at("public")).unwrap();
    both.refused("does not say what is on main");
}

/// Once the owner has squashed their pull request onto main, it is main's.
#[test]
fn what_is_on_main_needs_nothing_more() {
    let both = Both::new();
    both.pushed("micronx/thing", "theirs", THEIRS);
    both.public(&["merge", "-q", "--squash", "micronx/thing"]);
    both.commit("public", "squashed", THEIRS, WEBSITE);
    // This checkout's own idea of main is an older one.
    let from = both.at("public");
    both.here(&["fetch", "-q", text(&from), "main"]);
    both.here(&["checkout", "-q", "--detach", "FETCH_HEAD"]);
    both.mine("on top");
    both.push().unwrap();
    assert!(both.asked.borrow().is_empty());
}

/// GitHub's own commits: a button the owner pressed, the address typed by
/// somebody else, and the squash of an approved pull request onto a branch.
#[test]
fn a_commit_of_the_website_is_known_by_its_signature() {
    let mut both = Both::new();
    let id = both.commit("here", "merged", ADDRESSES[1], WEBSITE);
    both.refused("503");
    let path = format!("git/commits/{id}");
    both.says(&path, json!({"verification": {"verified": true}}));
    both.push().unwrap();
    both.says(&path, json!({"verification": {"verified": false}}));
    both.refused("503");

    let mut both = Both::new();
    let id = both.commit("here", "squash", THEIRS, WEBSITE);
    both.pull("main", &["c1"], json!([]));
    let head = both.public(&["rev-parse", "main"]);
    both.says(
        "pulls/7/reviews?per_page=100",
        json!([review(OWNER, "APPROVED", &head)]),
    );
    let mut pull = json!({"number": 7, "user": {"login": "MicronX"}, "merged_at": null,
        "merge_commit_sha": id});
    let of = format!("commits/{id}/pulls?per_page=100");
    both.says(&of, json!([pull]));
    both.refused("in no pull request");
    pull["merged_at"] = "2027-01-02T12:00:00Z".into();
    both.says(&of, json!([pull]));
    both.push().unwrap();
}

#[test]
fn pages_are_read_as_one_list_and_half_an_answer_as_none() {
    assert_eq!(rows("[1,2][3]").unwrap(), [1, 2, 3].map(Value::from));
    assert_eq!(rows(r#"{"a":1}"#).unwrap(), [json!({"a": 1})]);
    assert!(rows("[1,2][3").is_err());
    assert_eq!(plain("a\u{1b}[31mb\u{202e}ü\nc"), "a[31mbü");
}

/// What lies before the end of a shallow checkout might be anybody's.
#[test]
fn a_history_that_ends_among_the_commits_is_refused() {
    let both = Both::new();
    both.mine("one");
    let cut = both.mine("two");
    both.mine("three");
    std::fs::write(both.at("here/.git/shallow"), format!("{cut}\n")).unwrap();
    both.refused("history ends among these commits");
    // One that ends on main hides nothing that is looked at.
    let main = both.public(&["rev-parse", "main"]);
    std::fs::write(both.at("here/.git/shallow"), format!("{main}\n")).unwrap();
    both.push().unwrap();
}

#[test]
fn a_long_list_is_cut() {
    let both = Both::new();
    for at in 0..=LISTED {
        both.commit("here", &format!("c{at}"), THEIRS, THEIRS);
    }
    let said = both.refused("and maybe more: 21 are not AceVik's");
    assert_eq!(said.matches("503").count(), LISTED, "{said}");
}
