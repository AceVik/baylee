//! The lines in memory. Each level has a share of its own, so that no warning
//! pushes an error out, and within a level whoever has said the most gives way
//! first: a part that talks without end loses its own lines and nobody else's.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

use super::{ERROR, INFO, Line, WARN};

/// How many lines are kept, and how many bytes of them, of the errors, the
/// warnings and the rest: 20,000 and 8 MiB together.
pub(super) const SHARES: [(usize, usize); 3] =
    [(4_000, 2 << 20), (4_000, 2 << 20), (12_000, 4 << 20)];

/// The last lines.
#[derive(Default)]
pub(super) struct Ring {
    shares: [Share; 3],
    /// When the last line was taken.
    last: i64,
}

/// The lines of one level, by the part that said them, the newest at the end.
#[derive(Default)]
struct Share {
    of: BTreeMap<Arc<str>, Part>,
    lines: usize,
    bytes: usize,
    /// The newest line that was let go of.
    gone: Option<i64>,
}

#[derive(Default)]
struct Part {
    lines: VecDeque<Line>,
    bytes: usize,
}

impl Share {
    /// Lets go of the oldest line of the part with the most, by the measure
    /// that is over.
    fn shrink(&mut self, (lines, bytes): (usize, usize)) {
        while self.lines > lines || self.bytes > bytes {
            let by_lines = self.lines > lines;
            let size = |of: &Part| if by_lines { of.lines.len() } else { of.bytes };
            let most = self.of.values_mut().max_by_key(|of| size(of));
            let Some((most, gone)) = most.and_then(|of| {
                let gone = of.lines.pop_front()?;
                Some((of, gone))
            }) else {
                return;
            };
            most.bytes -= gone.said.len();
            let empty = most.lines.is_empty();
            self.lines -= 1;
            self.bytes -= gone.said.len();
            self.gone = self.gone.max(Some(gone.at));
            if empty {
                self.of.remove(&gone.part);
            }
        }
    }
}

/// Where the lines of `level` are.
fn place(level: u8) -> usize {
    usize::from(level.clamp(ERROR, INFO) - ERROR)
}

impl Ring {
    pub(super) fn take(&mut self, now: i64, level: u8, part: &str, said: &str) {
        self.last = now.max(self.last + 1);
        let at = place(level);
        let share = &mut self.shares[at];
        share.lines += 1;
        share.bytes += said.len();
        let part: Arc<str> = share
            .of
            .get_key_value(part)
            .map_or_else(|| part.into(), |(part, _)| Arc::clone(part));
        let of = share.of.entry(Arc::clone(&part)).or_default();
        of.bytes += said.len();
        of.lines.push_back(Line {
            at: self.last,
            level,
            part,
            said: said.into(),
        });
        share.shrink(SHARES[at]);
    }

    /// The lines of `level` after `written`, the oldest first, `most` of them.
    pub(super) fn after(&self, level: u8, written: i64, most: usize) -> Vec<Line> {
        let parts = self.shares[place(level)].of.values();
        let mut lines: Vec<Line> = parts
            .flat_map(|of| {
                let from = of.lines.partition_point(|line| line.at <= written);
                of.lines.range(from..).take(most)
            })
            .cloned()
            .collect();
        lines.sort_unstable_by_key(|line| line.at);
        lines.truncate(most);
        lines
    }

    /// Every line of `level` and what is graver, the oldest first, and since
    /// when none of them was let go of.
    pub(super) fn all(&self, level: u8) -> (Vec<Line>, Option<i64>) {
        let shares = &self.shares[..=place(level)];
        let mut lines: Vec<Line> = shares
            .iter()
            .flat_map(|share| share.of.values().flat_map(|of| &of.lines))
            .cloned()
            .collect();
        lines.sort_unstable_by_key(|line| line.at);
        let gone = shares.iter().filter_map(|share| share.gone).max();
        let first = lines.first().map(|line| line.at);
        (lines, gone.map_or(first, |gone| Some(gone + 1)))
    }
}

/// How many lines, and of how many bytes, there are of each level.
#[cfg(test)]
impl Ring {
    pub(super) fn held(&self) -> [(usize, usize); 3] {
        self.shares.each_ref().map(|share| {
            let lines = share.of.values().flat_map(|of| &of.lines);
            assert_eq!(share.lines, lines.clone().count());
            assert_eq!(
                share.bytes,
                lines.map(|line| line.said.len()).sum::<usize>()
            );
            (share.lines, share.bytes)
        })
    }
}

const _: () = assert!(ERROR == 1 && WARN == 2 && INFO == 3);
