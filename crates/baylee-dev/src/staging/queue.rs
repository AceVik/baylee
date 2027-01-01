//! One build at a time on the builder, and never a stale one after a newer.
//!
//! Two locks, both `flock`'s:
//!
//! - `queue.lock` is a push's turn, held from its checkout to its deploy by
//!   a `cat` that waits on this computer: `flock queue.lock cat` echoes the
//!   line it is given once the lock is its own, and ends, letting go, when
//!   the connection does.
//! - `work.lock` is held by each command that changes the checkout or the
//!   target folder, for as long as it runs. A push that was cut off may
//!   leave its cargo running; the next one's checkout waits for that.
//!
//! A push that has to wait first writes its ticket into `wanted`. Whoever's
//! turn comes reads it: another ticket is there only if a newer push came,
//! and then the older one leaves.
use super::remote::Host;
use anyhow::{Context, Result, bail};
use std::{
    io::{BufRead as _, BufReader, Write as _},
    process::{Child, ChildStdin, Stdio},
    sync::mpsc,
    time::Duration,
};

/// How long a turn may take to come before the wait is mentioned.
const QUIET: Duration = Duration::from_secs(3);

/// A turn on the builder, given back when dropped.
pub struct Turn {
    /// `None` once closed, which ends the `cat` and with it the lock.
    line: Option<ChildStdin>,
    holder: Child,
}

impl Turn {
    /// Waits for the lock in `dir`.
    pub fn take(builder: &Host, dir: &str) -> Result<Self> {
        let mut holder = builder
            .command(&["flock", &format!("{dir}/queue.lock"), "cat"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .context("running ssh")?;
        let mut line = holder.stdin.take().context("no way to the builder")?;
        let out = holder.stdout.take().context("no way from the builder")?;
        line.write_all(b"mine\n")?;
        let turn = Self {
            line: Some(line),
            holder,
        };
        let (say, hear) = mpsc::channel();
        std::thread::spawn(move || {
            let mut echo = String::new();
            let _ = BufReader::new(out).read_line(&mut echo);
            let _ = say.send(echo);
        });
        let echo = hear.recv_timeout(QUIET).unwrap_or_else(|_| {
            eprintln!("staging: another build is running on the builder; waiting for it");
            hear.recv().unwrap_or_default()
        });
        if echo != "mine\n" {
            bail!("the builder's lock could not be taken");
        }
        Ok(turn)
    }

    /// The turn of a push of `commit`, or `None` when a newer push came
    /// while it waited.
    pub fn of_push(builder: &Host, dir: &str, commit: &str) -> Result<Option<Self>> {
        let wanted = format!("{dir}/wanted");
        let mut ticket = [0_u8; 8];
        getrandom::fill(&mut ticket).map_err(|e| anyhow::anyhow!("no entropy: {e}"))?;
        let mine = format!("{:016x} {commit}", u64::from_le_bytes(ticket));
        builder.feed("queueing", &["tee", &wanted], &format!("{mine}\n"))?;
        let turn = Self::take(builder, dir)?;
        let now = builder.must("reading the queue", &["cat", &wanted])?;
        if let Some(newer) = replaced_by(&now, &mine) {
            eprintln!("staging: a newer push replaced this one: {newer}");
            return Ok(None);
        }
        Ok(Some(turn))
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        self.line.take();
        let _ = self.holder.wait();
    }
}

/// The commit of the push that came after the one with the ticket `mine`.
fn replaced_by<'a>(wanted: &'a str, mine: &str) -> Option<&'a str> {
    let wanted = wanted.trim();
    (wanted != mine).then(|| wanted.split_once(' ').map_or("?", |(_, commit)| commit))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_another_ticket_replaces_a_push() {
        assert_eq!(replaced_by("01 aaa\n", "01 aaa"), None);
        // The same commit pushed again is a newer push as well.
        assert_eq!(replaced_by("02 aaa\n", "01 aaa"), Some("aaa"));
        assert_eq!(replaced_by("02 bbb\n", "01 aaa"), Some("bbb"));
    }

    /// The first builds, the second waits, the third comes: the second
    /// leaves without a turn and the third gets it. (`flock` is Linux's.)
    #[cfg(target_os = "linux")]
    #[test]
    fn a_newer_push_replaces_a_waiting_one_and_waits_for_the_running_one() {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path().to_str().unwrap();
        let builder = Host::here("builder");
        let wanted = || std::fs::read_to_string(format!("{dir}/wanted")).unwrap_or_default();
        let until = |commit: &str| {
            while !wanted().contains(commit) {
                std::thread::sleep(Duration::from_millis(10));
            }
        };
        let first = Turn::of_push(&builder, dir, "first").unwrap().unwrap();
        std::thread::scope(|scope| {
            let second = scope.spawn(|| Turn::of_push(&builder, dir, "second").unwrap().is_some());
            until("second");
            let third = scope.spawn(|| Turn::of_push(&builder, dir, "third").unwrap().is_some());
            until("third");
            std::thread::sleep(Duration::from_millis(200));
            assert!(!second.is_finished() && !third.is_finished(), "both wait");
            drop(first);
            assert!(!second.join().unwrap());
            assert!(third.join().unwrap());
        });
        // Nobody holds it now.
        assert!(Turn::of_push(&builder, dir, "fourth").unwrap().is_some());
    }
}
