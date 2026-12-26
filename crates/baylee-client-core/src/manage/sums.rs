//! What the pages of sums share: a number beside the one before it, a share with
//! the games it is of, and a table as text to paste elsewhere.

use serde::Deserialize;

/// A number and the same number of the period before, which is as long and ends
/// where this one begins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Compared {
    /// In the period.
    pub now: u64,
    /// In the one before it.
    pub before: u64,
}

impl Compared {
    /// By how much of the number before it changed: `0.5` for half as many
    /// again; none where there was nothing before.
    #[must_use]
    pub fn change(self) -> Option<f64> {
        change(self.now, self.before)
    }
}

/// By how much of `before` a number changed to `now`; none where there was
/// nothing before.
#[must_use]
#[expect(clippy::cast_precision_loss, reason = "a share of a count, to be read")]
pub fn change(now: u64, before: u64) -> Option<f64> {
    (before > 0).then_some((now as f64 - before as f64) / before as f64)
}

/// How often something won, and of how many games. The servers name no share of
/// fewer games than their answer's `share_from`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Share {
    /// Games with a winner.
    pub games: u64,
    /// Those it won.
    pub won: u64,
}

impl Share {
    /// The share of them it won.
    #[must_use]
    #[expect(clippy::cast_precision_loss, reason = "a share of a count, to be read")]
    pub fn share(self) -> Option<f64> {
        (self.games > 0).then_some(self.won as f64 / self.games as f64)
    }
}

/// How a side did against another: wins, draws and the games they are of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Tally {
    /// Finished games.
    pub games: u64,
    /// Won.
    pub won: u64,
    /// Without a winner.
    pub drawn: u64,
}

impl Tally {
    /// Lost.
    #[must_use]
    pub fn lost(self) -> u64 {
        self.games.saturating_sub(self.won + self.drawn)
    }

    /// Its wins among the games that had a winner.
    #[must_use]
    pub fn decided(self) -> Share {
        Share {
            games: self.games.saturating_sub(self.drawn),
            won: self.won,
        }
    }
}

/// `rows` as text that a spreadsheet or a message takes: the cells of a row with
/// a tab between them, each row on a line of its own.
///
/// A cell is one cell whatever is in it: a tab or a line break in it becomes a
/// space. One that a spreadsheet would run as a formula (a name somebody chose
/// may begin with `=`) gets an apostrophe in front; a number stays a number.
#[must_use]
pub fn tab_separated<R, C>(rows: impl IntoIterator<Item = R>) -> String
where
    R: IntoIterator<Item = C>,
    C: AsRef<str>,
{
    let mut text = String::new();
    for row in rows {
        for (at, cell) in row.into_iter().enumerate() {
            if at > 0 {
                text.push('\t');
            }
            let cell = cell.as_ref();
            if formula(cell) {
                text.push('\'');
            }
            text.extend(cell.chars().map(|c| if c.is_control() { ' ' } else { c }));
        }
        text.push('\n');
    }
    text
}

/// Whether a spreadsheet may run `cell`.
fn formula(cell: &str) -> bool {
    match cell.trim_start().chars().next() {
        Some('=' | '@') => true,
        Some('+' | '-') => !cell
            .trim()
            .trim_start_matches(['+', '-'])
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '%' | ' ')),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_is_a_share_of_what_was() {
        let half_more = Compared {
            now: 30,
            before: 20,
        };
        assert_eq!(half_more.change(), Some(0.5));
        assert_eq!(change(0, 4), Some(-1.0));
        assert_eq!(change(4, 0), None);
        assert_eq!(Share::default().share(), None);
        assert_eq!(Share { games: 20, won: 5 }.share(), Some(0.25));
        let tally = Tally {
            games: 10,
            won: 6,
            drawn: 1,
        };
        assert_eq!((tally.lost(), tally.decided().games), (3, 9));
    }

    #[test]
    fn a_table_is_pasted_as_the_table_it_was() {
        let rows = [
            vec!["name", "games", "change"],
            vec!["a\tb\nc", "12", "-4.5 %"],
            vec!["=HYPERLINK(\"x\")", "+3", "-2+cmd"],
        ];
        assert_eq!(
            tab_separated(rows),
            "name\tgames\tchange\na b c\t12\t-4.5 %\n'=HYPERLINK(\"x\")\t+3\t'-2+cmd\n"
        );
        assert_eq!(tab_separated(Vec::<Vec<String>>::new()), "");
    }
}
