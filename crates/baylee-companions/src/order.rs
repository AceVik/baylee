//! What an administrator orders of whoever starts this gateway's programs, and
//! what is answered.
//!
//! The gateway faces the internet and starts no program. It writes an order as
//! a file and reads the answer from another; there is no socket to talk to and
//! no text in an order: one word of a closed list ([`What`]) with at most one
//! typed value. Two take orders:
//!
//! - the **supervisor**, in the run directory only this user may enter;
//! - the **helper** of a server under systemd (`baylee-orders`), which runs as
//!   root and takes only a restart and a backup. It has a reader of its own,
//!   which a test holds against this one.
//!
//! Both look at everything themselves and count by the hour, because the
//! gateway that writes the file may be what was taken over. Whoever takes an
//! order removes the file, answers, and only then does what was ordered: the
//! gateway has to have told its administrator before it ends.

use semver::Version;
use serde::{Deserialize, Serialize};
use std::io::{self, Read as _};
use std::path::Path;

/// The order's name in the directory it is put into.
pub const ORDER: &str = "order.json";
/// The answer's.
pub const ANSWER: &str = "answer.json";
/// The most an order may weigh.
pub const MOST_BYTES: u64 = 1024;

/// One order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Order {
    /// Which, so that an answer is not taken for one to another.
    pub id: String,
    /// What is ordered.
    pub what: What,
}

/// Everything that can be ordered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum What {
    /// Look for a newer release now.
    Look,
    /// Install this one, whatever happens to a newer release by itself.
    Install {
        /// The one that is out.
        #[serde(with = "version")]
        version: Version,
    },
    /// Do not install this one, or do not go back to it: the one that waits.
    Hold {
        /// Which.
        #[serde(with = "version")]
        version: Version,
    },
    /// Go back to the release before the one that runs.
    Back {
        /// That release.
        #[serde(with = "version")]
        version: Version,
    },
    /// Start a part anew.
    Restart {
        /// Which.
        part: Restarts,
    },
    /// Make a backup.
    Backup,
}

/// A version as its text, which is one or the order is none.
mod version {
    use semver::Version;
    use serde::{Deserialize as _, Deserializer, Serializer, de::Error as _};

    pub(super) fn serialize<S: Serializer>(version: &Version, to: S) -> Result<S::Ok, S::Error> {
        to.collect_str(version)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Version, D::Error> {
        Version::parse(&String::deserialize(from)?).map_err(D::Error::custom)
    }
}

/// What can be started anew.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Restarts {
    /// The agent with its engines, and the gateway around it: the gateway
    /// stores its games before their engines go.
    Agent,
    /// The gateway alone.
    Gateway,
}

/// What became of an order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    /// Which order.
    pub id: String,
    /// Why nothing is done; `None` where it is done, or waits for games.
    pub refused: Option<Refused>,
}

/// Why an order is not carried out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Refused {
    /// Nobody here does that, or knows such a version.
    Unknown,
    /// Something else that stops the gateway is under way or waits.
    Busy,
    /// The operator's own setting says otherwise.
    Operator,
    /// Nobody here looks for releases.
    Off,
    /// This gateway is not a release's own program.
    Built,
    /// The database has changed so that the older release cannot read it.
    Barred,
    /// That release did not run here, and no order makes it.
    Failed,
    /// That release is not published any more.
    Withdrawn,
    /// Its package is not here any more, or is not what was signed.
    Gone,
    /// GitHub could not be asked whether it is still published.
    Unreachable,
    /// A restart would end somebody's game.
    Games,
    /// Enough of these for this hour.
    Often,
    /// It could not be written down.
    Disk,
}

/// What lay where orders are put.
#[derive(Debug, PartialEq, Eq)]
pub enum Taken {
    /// Nothing.
    None,
    /// An order.
    Order(Order),
    /// Something that is none. It is gone, and nobody guesses what it meant.
    Broken,
}

impl Order {
    /// Puts it into `dir`, in the place of one nobody took.
    ///
    /// # Errors
    /// The write's.
    pub fn put(&self, dir: &Path) -> io::Result<()> {
        crate::wire::write_whole(&dir.join(ORDER), self)
    }

    /// Takes what lies in `dir`.
    #[must_use]
    pub fn take(dir: &Path) -> Taken {
        let path = dir.join(ORDER);
        let read = read_order(&path);
        if matches!(&read, Err(e) if e.kind() == io::ErrorKind::NotFound) {
            return Taken::None;
        }
        // A directory of that name, say, is in the way for good.
        let _ = std::fs::remove_file(&path).or_else(|_| std::fs::remove_dir_all(&path));
        read.ok().flatten().map_or(Taken::Broken, Taken::Order)
    }
}

fn read_order(path: &Path) -> io::Result<Option<Order>> {
    // Not followed, not waited for: a link or a pipe is no order.
    if !std::fs::symlink_metadata(path)?.is_file() {
        return Ok(None);
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(MOST_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MOST_BYTES {
        return Ok(None);
    }
    Ok(serde_json::from_slice(&bytes).ok())
}

impl Answer {
    /// Puts it into `dir`.
    ///
    /// # Errors
    /// The write's.
    pub fn put(&self, dir: &Path) -> io::Result<()> {
        crate::wire::write_whole(&dir.join(ANSWER), self)
    }

    /// The answer to the order `id` in `dir`, once there is one.
    #[must_use]
    pub fn to(id: &str, dir: &Path) -> Option<Self> {
        crate::wire::read_whole::<Self>(&dir.join(ANSWER)).filter(|answer| answer.id == id)
    }
}

/// So many times within an hour, and no more often.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hourly(pub(crate) usize);

impl Hourly {
    /// Counts one at `now` among those in `times`, in Unix seconds, or says
    /// that it is one too many.
    pub(crate) fn takes(self, times: &mut Vec<u64>, now: u64) -> bool {
        const HOUR: u64 = 60 * 60;
        // One from the future is a clock that was set back since, and counts:
        // or setting it back would forget them all.
        times.retain(|at| now.saturating_sub(*at) < HOUR);
        if times.len() >= self.0 {
            return false;
        }
        times.push(now);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Taken {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(ORDER), text).unwrap();
        let taken = Order::take(dir.path());
        assert_eq!(Order::take(dir.path()), Taken::None, "{text}: it is gone");
        taken
    }

    #[test]
    fn every_order_is_read_as_it_was_written() {
        let version = || Version::new(0, 5, 6);
        for what in [
            What::Look,
            What::Install { version: version() },
            What::Hold { version: version() },
            What::Back { version: version() },
            What::Restart {
                part: Restarts::Agent,
            },
            What::Restart {
                part: Restarts::Gateway,
            },
            What::Backup,
        ] {
            let dir = tempfile::tempdir().unwrap();
            let order = Order {
                id: "7".into(),
                what,
            };
            order.put(dir.path()).unwrap();
            assert_eq!(Order::take(dir.path()), Taken::Order(order));
            assert_eq!(Order::take(dir.path()), Taken::None);
        }
    }

    #[test]
    fn what_is_no_order_is_dropped_and_not_guessed() {
        assert!(matches!(
            read(r#"{"id":"1","what":{"back":{"version":"0.6.0"}}}"#),
            Taken::Order(_)
        ));
        for text in [
            "",
            "{",
            r#"{"id":"1"}"#,
            r#"{"what":"look"}"#,
            r#"{"id":"1","what":"reboot"}"#,
            r#"{"id":"1","what":"look","sudo":true}"#,
            r#"{"id":"1","what":{"restart":{"part":"sshd"}}}"#,
            r#"{"id":"1","what":{"restart":{"part":"agent","with":"x"}}}"#,
            r#"{"id":"1","what":{"back":{"version":"../../etc"}}}"#,
            r#"{"id":"1","what":{"install":{"version":"newest"}}}"#,
            r#"[{"id":"1","what":"look"}]"#,
        ] {
            assert_eq!(read(text), Taken::Broken, "{text}");
        }
        let long = format!(
            r#"{{"id":"{}","what":"look"}}"#,
            "x".repeat(usize::try_from(MOST_BYTES).unwrap())
        );
        assert_eq!(read(&long), Taken::Broken);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_and_a_directory_are_no_orders() {
        let dir = tempfile::tempdir().unwrap();
        let elsewhere = dir.path().join("elsewhere");
        std::fs::write(&elsewhere, r#"{"id":"1","what":"look"}"#).unwrap();
        let path = dir.path().join(ORDER);
        std::os::unix::fs::symlink(&elsewhere, &path).unwrap();
        assert_eq!(Order::take(dir.path()), Taken::Broken);
        assert!(elsewhere.exists(), "only the link is gone");
        std::fs::create_dir(&path).unwrap();
        assert_eq!(Order::take(dir.path()), Taken::Broken);
        assert_eq!(Order::take(dir.path()), Taken::None);
    }

    #[test]
    fn an_answer_is_one_to_its_order_alone() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(Answer::to("1", dir.path()), None);
        let answer = Answer {
            id: "1".into(),
            refused: Some(Refused::Busy),
        };
        answer.put(dir.path()).unwrap();
        assert_eq!(Answer::to("1", dir.path()), Some(answer));
        assert_eq!(Answer::to("2", dir.path()), None);
    }

    #[test]
    fn the_seventh_in_an_hour_is_one_too_many() {
        let hourly = Hourly(6);
        let mut times = Vec::new();
        for minute in 0..6 {
            assert!(hourly.takes(&mut times, 1_000_000 + minute * 60));
        }
        assert!(!hourly.takes(&mut times, 1_000_000 + 3599));
        assert!(hourly.takes(&mut times, 1_000_000 + 3600));
        // The clock goes back a day.
        assert!(!hourly.takes(&mut times, 913_600));
    }
}
