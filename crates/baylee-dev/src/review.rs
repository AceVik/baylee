//! Whose commits go to `main` and to the staging machines: the owner's, and
//! those of others that the owner approved on GitHub, in the state approved.
//! `cargo dev review` only says so; `cargo dev land` and `cargo dev staging`
//! stop at the same answer.
//!
//! What is on the public `main` is not looked at again, because GitHub's
//! rules let nothing onto it without the same review. Of the rest, a name
//! can make a commit somebody else's and never by itself the owner's: whoever
//! writes a commit types its author. So a commit is foreign when it
//!
//! - names another author or committer,
//! - lies in a branch others may push to, or makes the same change as one
//!   there, so that a rebase or a cherry-pick does not hide it, or
//! - came by a pull request somebody else opened.
//!
//! All but the last is read from git, and a push of the owner's own commits
//! asks GitHub's API nothing. No answer is never an approval.
use crate::{
    run,
    staging::commits::{ADDRESSES, Local, OTHERS, OWNER, REPO, SLUG},
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashSet},
    fmt::Write as _,
    process::{Command, Stdio},
};

#[cfg(all(test, unix))]
mod tests;

/// What `gh api <path>` prints.
type Ask<'a> = &'a dyn Fn(&str) -> Result<String>;

/// The committer of what somebody made on GitHub's website.
const WEBSITE: &str = "noreply@github.com";
/// How many refused commits are looked up and listed.
const LISTED: usize = 20;

/// `cargo dev review`, for this checkout's `HEAD`.
pub fn here() -> Result<i32> {
    let local = Local {
        root: run::enter_root()?,
    };
    let head = local.git(&["rev-parse", "HEAD"])?;
    check(&local, &head)?;
    println!(
        "review: {} holds nothing of anybody else that {OWNER} has not approved",
        &head[..10.min(head.len())]
    );
    Ok(0)
}

/// Ends with an error, before anything is sent, unless the owner wrote or
/// approved every commit of `head` that is not on the public `main`.
pub fn check(local: &Local, head: &str) -> Result<()> {
    held_against(REPO, local, head, &gh)
}

fn gh(path: &str) -> Result<String> {
    let out = Command::new("gh")
        .args(["api", "--hostname", "github.com", "--paginate", path])
        .stdin(Stdio::null())
        .output()
        .context("running gh")?;
    let said = String::from_utf8_lossy(&out.stderr);
    ensure!(
        out.status.success(),
        "GitHub gives no answer: {}",
        plain(&said)
    );
    Ok(String::from_utf8(out.stdout)?)
}

fn held_against(repo: &str, local: &Local, head: &str, ask: Ask<'_>) -> Result<()> {
    let public = Public::read(repo, local)?;
    let commits = Commit::between(local, &public.main, head)?;
    if commits.is_empty() {
        return Ok(());
    }
    // Where a shallow checkout ends, git knows of nothing before.
    let ends = [
        "rev-parse",
        "--path-format=absolute",
        "--git-path",
        "shallow",
    ];
    let ends = std::fs::read_to_string(local.git(&ends)?).unwrap_or_default();
    ensure!(
        !commits.iter().any(|commit| ends.contains(&commit.id)),
        "this checkout's history ends among these commits: run git fetch --unshallow"
    );
    let foreign = foreign(&public, local, head, &commits, ask)?;
    let mut pulls = Pulls {
        ask,
        heads: &public.pulls,
        seen: BTreeMap::new(),
    };
    let mut refused = String::new();
    let mut count = 0;
    for commit in &foreign {
        let Some(why) = pulls.objection(&commit.id, count > 0) else {
            continue;
        };
        count += 1;
        if count > LISTED {
            let _ = writeln!(
                refused,
                "  and maybe more: {} are not {OWNER}'s",
                foreign.len()
            );
            break;
        }
        let _ = writeln!(refused, "  {}\n             {why}", commit.line());
    }
    if count > 0 {
        bail!(
            "commits of others that {OWNER} has not approved as they are here. Nothing was built or sent.\n{refused}\
             Approve the newest commit of the pull request at https://github.com/{SLUG}/pulls, then try again. \
             A commit without one needs a pull request first. A rebased or cherry-picked commit is another one than \
             the approved: merge the approved branch as it is, or wait until it is on main."
        );
    }
    if !foreign.is_empty() {
        eprintln!(
            "review: {} commits of others, approved by {OWNER}",
            foreign.len()
        );
    }
    Ok(())
}

/// What GitHub has now, over git alone.
struct Public {
    main: String,
    /// Where the branches others may push to are, or were when this checkout
    /// last saw one that is gone.
    others: Vec<String>,
    /// Where the owner's branches are.
    own: HashSet<String>,
    /// Every pull request's head.
    pulls: BTreeMap<u64, String>,
}

impl Public {
    fn read(repo: &str, local: &Local) -> Result<Self> {
        let refs = local
            .git(&["ls-remote", repo, "refs/heads/*", "refs/pull/*/head"])
            .context(
                "GitHub does not say what is on main, so no commit can be told from another",
            )?;
        let mut main = None;
        let (mut others, mut own, mut pulls) = (Vec::new(), HashSet::new(), BTreeMap::new());
        for (id, name) in refs.lines().filter_map(|line| line.split_once('\t')) {
            let id = id.to_owned();
            if name == "refs/heads/main" {
                main = Some(id);
            } else if let Some(branch) = name.strip_prefix("refs/heads/") {
                let first = branch.split('/').next().unwrap_or_default();
                if OTHERS.iter().any(|other| first.eq_ignore_ascii_case(other)) {
                    others.push(id);
                } else {
                    own.insert(id);
                }
            } else if let Some(number) = name
                .strip_prefix("refs/pull/")
                .and_then(|name| name.strip_suffix("/head")?.parse().ok())
            {
                pulls.insert(number, id);
            }
        }
        let main = main.context("GitHub names no main")?;
        let lacks = |id: &&str| {
            let commit = format!("{id}^{{commit}}");
            local
                .git(&["--no-lazy-fetch", "cat-file", "-e", &commit])
                .is_err()
        };
        let ids = others.iter().chain([&main]).map(String::as_str);
        let missing: Vec<&str> = ids.filter(lacks).collect();
        if !missing.is_empty() {
            let fetch = ["fetch", "-q", "--no-tags", "--no-write-fetch-head", repo];
            local.git(&[&fetch, &missing[..]].concat())?;
        }
        for other in OTHERS {
            let kept = format!("refs/remotes/origin/{other}");
            let kept = local.git(&["for-each-ref", "--format=%(objectname)", &kept])?;
            others.extend(kept.lines().map(str::to_owned));
        }
        others.sort_unstable();
        others.dedup();
        Ok(Self {
            main,
            others,
            own,
            pulls,
        })
    }
}

struct Commit {
    id: String,
    author: String,
    committer: String,
    name: String,
    title: String,
}

impl Commit {
    /// Every commit of `head` that `main` has not, newest first.
    fn between(local: &Local, main: &str, head: &str) -> Result<Vec<Self>> {
        // None of the fields can hold a zero byte.
        let format = "--format=tformat:%H%x00%ae%x00%ce%x00%an%x00%s";
        let range = format!("{main}..{head}");
        let log = ["log", "-z", "--no-show-signature", format, &range, "--"];
        let said = local.git(&log)?;
        let fields: Vec<&str> = said.split_terminator('\0').collect();
        let (commits, rest) = fields.as_chunks::<5>();
        ensure!(rest.is_empty(), "git's list of commits is cut off");
        Ok(commits
            .iter()
            .map(|fields| {
                let [id, author, committer, name, title] = fields.map(str::to_owned);
                Self {
                    id,
                    author,
                    committer,
                    name,
                    title,
                }
            })
            .collect())
    }

    fn line(&self) -> String {
        let (name, mail, title) = (plain(&self.name), plain(&self.author), plain(&self.title));
        format!("{} {name} <{mail}>: {title}", &self.id[..10])
    }
}

fn owners(address: &str) -> bool {
    ADDRESSES
        .iter()
        .any(|own| own.eq_ignore_ascii_case(address))
}

/// One line of text from elsewhere, without what would steer a terminal.
fn plain(text: &str) -> String {
    let shown = |c: char| c.is_alphanumeric() || c.is_ascii_graphic() || c == ' ';
    let line = text.lines().next().unwrap_or_default();
    line.chars().filter(|c| shown(*c)).take(100).collect()
}

/// The commits that are not the owner's, in the order of `commits`.
fn foreign<'c>(
    public: &Public,
    local: &Local,
    head: &str,
    commits: &'c [Commit],
    ask: Ask<'_>,
) -> Result<Vec<&'c Commit>> {
    let mut theirs = HashSet::new();
    if !public.others.is_empty() {
        let main = [&public.main];
        let without = public.others.iter().chain(main).map(|id| format!("^{id}"));
        let without: Vec<String> = without.collect();
        let mut words = vec!["rev-list", head];
        words.extend(without.iter().map(String::as_str));
        let rest = local.git(&words)?;
        let rest: HashSet<&str> = rest.lines().collect();
        let ids = commits.iter().map(|commit| &commit.id);
        theirs.extend(ids.filter(|id| !rest.contains(id.as_str())).cloned());
    }
    for tip in &public.others {
        let said = local.git(&["cherry", tip, head, &public.main])?;
        let same = said.lines().filter_map(|line| line.strip_prefix("- "));
        theirs.extend(same.map(str::to_owned));
    }
    for commit in commits {
        if !owners(&commit.author)
            || !(owners(&commit.committer)
                || commit.committer == WEBSITE && made_by_github(&commit.id, ask)?)
        {
            theirs.insert(commit.id.clone());
        }
    }
    // A head that is also a branch of the owner's is the owner's own pull
    // request. Of any other, GitHub knows who opened it.
    for (number, tip) in &public.pulls {
        if theirs.contains(tip)
            || public.own.contains(tip)
            || !commits.iter().any(|commit| commit.id == *tip)
        {
            continue;
        }
        let pull = rows(&ask(&format!("repos/{SLUG}/pulls/{number}"))?)?;
        if pull.iter().all(|pull| pull["user"]["login"] != OWNER) {
            theirs.extend(commits_of(*number, ask)?);
        }
    }
    Ok(commits
        .iter()
        .filter(|commit| theirs.contains(&commit.id))
        .collect())
}

/// GitHub signs what it commits itself and names whoever pressed the button
/// as the author. The address alone is anybody's to type.
fn made_by_github(id: &str, ask: Ask<'_>) -> Result<bool> {
    let commit = rows(&ask(&format!("repos/{SLUG}/git/commits/{id}"))?)?;
    Ok(commit
        .iter()
        .any(|commit| commit["verification"]["verified"] == true))
}

/// One answer, or the lists of several pages behind each other.
fn rows(answer: &str) -> Result<Vec<Value>> {
    let mut rows = Vec::new();
    for page in serde_json::Deserializer::from_str(answer).into_iter() {
        match page.context("GitHub's answer is cut off")? {
            Value::Array(page) => rows.extend(page),
            one => rows.push(one),
        }
    }
    Ok(rows)
}

fn commits_of(number: u64, ask: Ask<'_>) -> Result<HashSet<String>> {
    let commits = ask(&format!("repos/{SLUG}/pulls/{number}/commits?per_page=100"))?;
    let id = |commit: &Value| Some(commit["sha"].as_str()?.to_owned());
    Ok(rows(&commits)?.iter().filter_map(id).collect())
}

/// A pull request, as far as a push has to know it.
struct Pull {
    by: String,
    /// Why it is not approved, if it is not.
    lacks: Option<&'static str>,
    commits: HashSet<String>,
}

struct Pulls<'a> {
    ask: Ask<'a>,
    heads: &'a BTreeMap<u64, String>,
    seen: BTreeMap<u64, Pull>,
}

impl Pulls<'_> {
    /// Why the commit `id` may not go, or nothing. Once one was refused, a
    /// pull request already read says enough about its other commits.
    fn objection(&mut self, id: &str, refused: bool) -> Option<String> {
        let enough = |pull: &Pull| pull.commits.contains(id) && (refused || pull.lacks.is_none());
        if !self.seen.values().any(enough)
            && let Err(error) = self.read(id)
        {
            return Some(format!("{error:#}"));
        }
        let mut why = Vec::new();
        for (number, pull) in &self.seen {
            if pull.commits.contains(id) {
                let lacks = pull.lacks?;
                why.push(format!("pull request #{number} by {}: {lacks}", pull.by));
            }
        }
        if why.is_empty() {
            return Some("in no pull request".into());
        }
        Some(why.join("; "))
    }

    /// Reads every pull request GitHub knows the commit `id` from.
    fn read(&mut self, id: &str) -> Result<()> {
        let of = (self.ask)(&format!("repos/{SLUG}/commits/{id}/pulls?per_page=100"))?;
        for row in rows(&of)? {
            let number = row["number"]
                .as_u64()
                .context("a pull request without a number")?;
            if self.seen.contains_key(&number) {
                continue;
            }
            let mut commits = commits_of(number, self.ask)?;
            // What GitHub made of it on a branch: a squash or a merge.
            if row["merged_at"].is_string()
                && let Some(merged) = row["merge_commit_sha"].as_str()
            {
                commits.insert(merged.to_owned());
            }
            let pull = Pull {
                by: plain(row["user"]["login"].as_str().unwrap_or("nobody")),
                lacks: self.lacks(number)?,
                commits,
            };
            self.seen.insert(number, pull);
        }
        Ok(())
    }

    /// The owner's last verdict, which has to be an approval of the head. A
    /// comment is no verdict, and GitHub files an answer in a thread as one.
    fn lacks(&self, number: u64) -> Result<Option<&'static str>> {
        let reviews = rows(&(self.ask)(&format!(
            "repos/{SLUG}/pulls/{number}/reviews?per_page=100"
        ))?)?;
        let verdict = reviews.iter().rfind(|review| {
            review["user"]["login"] == OWNER
                && ["APPROVED", "CHANGES_REQUESTED", "DISMISSED"]
                    .iter()
                    .any(|state| review["state"] == *state)
        });
        let Some(verdict) = verdict else {
            return Ok(Some("not approved"));
        };
        let head = self.heads.get(&number).map(String::as_str);
        Ok(match verdict["state"].as_str() {
            Some("CHANGES_REQUESTED") => Some("changes were asked for"),
            Some("APPROVED") if head.is_some() && verdict["commit_id"].as_str() == head => None,
            _ => Some("changed since it was approved, or the approval was withdrawn"),
        })
    }
}
