//! The log of an agent and of its engines: at which level, and in a form that
//! a gateway's supervisor can tell from everything else they write.

use std::io::{self, Write};
use std::sync::Arc;

use tracing_subscriber::EnvFilter;

/// Set by a gateway's supervisor for each part it starts: a word nobody else
/// knows, which the part's log writes in front of each of its lines. What
/// stands behind a line break in a line, or was printed by anything else, does
/// not have it, and is no line of the log.
pub const MARK_ENV: &str = "BAYLEE_LOG_MARK";

/// What an agent and its engines write to their log where nobody chose: the
/// warnings and errors of everything, and when the agent and each of its
/// engines begin and end (`baylee_agent::life`).
pub const DEFAULT: &str = "warn,baylee_agent::life=info";

/// What is written, from the value of `RUST_LOG`: an empty one is an unset one,
/// as for every other of ours.
#[must_use]
pub fn level(chosen: Option<&str>) -> &str {
    chosen
        .filter(|chosen| !chosen.is_empty())
        .unwrap_or(DEFAULT)
}

/// Begins the log of `program` on what `to` opens, and has a panic say in it
/// where it was: what it was about may hold a value, and stands on the process'
/// error output alone.
///
/// # Panics
/// When this process has a log already.
pub fn begin<W: Write + 'static>(program: &'static str, to: fn() -> W) {
    let chosen = std::env::var("RUST_LOG").ok();
    let mark = std::env::var(MARK_ENV).ok().filter(|mark| !mark.is_empty());
    let mark: Option<Arc<str>> = mark.map(Into::into);
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::new(level(chosen.as_deref())))
        .with_writer(move || Marked::new(to(), mark.clone()))
        // The log's reader may be gone before this program is, and the engines
        // must outlive that: a line nobody takes is no reason to panic.
        .log_internal_errors(false)
        .init();
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |about| {
        before(about);
        let place = about.location().map_or("", std::panic::Location::file);
        tracing::error!("the {program} broke off in {}", crate::source(place));
    }));
}

/// Writes the mark in front of each piece it is given, which is a whole line of
/// `tracing_subscriber::fmt`.
#[derive(Debug)]
pub struct Marked<W> {
    to: W,
    mark: Option<Arc<str>>,
}

impl<W: Write> Marked<W> {
    /// Writes to `to`; without a mark as it is given.
    pub const fn new(to: W, mark: Option<Arc<str>>) -> Self {
        Self { to, mark }
    }
}

impl<W: Write> Write for Marked<W> {
    fn write(&mut self, line: &[u8]) -> io::Result<usize> {
        let Some(mark) = &self.mark else {
            return self.to.write(line);
        };
        // In one piece: several programs write to the same pipe.
        let mut marked = Vec::with_capacity(mark.len() + 1 + line.len());
        marked.extend_from_slice(mark.as_bytes());
        marked.push(b' ');
        marked.extend_from_slice(line);
        self.to.write_all(&marked)?;
        Ok(line.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.to.flush()
    }
}

/// `line` without its `mark`; `None` for one that does not have it.
#[must_use]
pub fn unmarked<'a>(line: &'a str, mark: &str) -> Option<&'a str> {
    line.strip_prefix(mark)?.strip_prefix(' ')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_the_log_wrote_has_the_mark() {
        let mut out = Vec::new();
        let mut log = Marked::new(&mut out, Some("k3y".into()));
        log.write_all(b"12:00 WARN x: a word\n12:00 ERROR x: made up\n")
            .unwrap();
        log.write_all(b"12:01 INFO x: another\n").unwrap();
        out.extend_from_slice(b"k3y\nk3yy no\nprinted\n");
        let out = String::from_utf8(out).unwrap();
        let ours: Vec<&str> = out.lines().filter_map(|l| unmarked(l, "k3y")).collect();
        assert_eq!(ours, ["12:00 WARN x: a word", "12:01 INFO x: another"]);
    }

    #[test]
    fn without_a_mark_a_line_is_what_it_is() {
        let mut out = Vec::new();
        Marked::new(&mut out, None).write_all(b"a line\n").unwrap();
        assert_eq!(out, b"a line\n");
    }

    #[test]
    fn an_empty_level_is_none() {
        assert_eq!(level(None), DEFAULT);
        assert_eq!(level(Some("")), DEFAULT);
        assert_eq!(level(Some("off")), "off");
    }
}
