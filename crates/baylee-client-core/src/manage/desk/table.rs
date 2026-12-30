//! A table searched, sorted and turned to a page, and copied as text.

use std::cmp::Ordering;

use super::sheet::{Cell, Column, Key, Table};
use crate::manage::sums::tab_separated;

/// How the reader has a table: kept while the page stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct View {
    /// The column it is sorted by, and whether the least comes first. None: in
    /// the order the answer had.
    pub sort: Option<(usize, bool)>,
    /// The page, from 0.
    pub page: usize,
    /// How many further pages of the server's were asked for.
    pub further: usize,
}

impl View {
    /// Sorts by `column`; pressed again, the other way round, and a third time
    /// in the order it came in. A number begins with the most.
    pub fn sort_by(&mut self, column: usize, number: bool) {
        self.sort = match self.sort {
            Some((by, least)) if by == column => {
                if least == number {
                    None
                } else {
                    Some((column, !least))
                }
            }
            _ => Some((column, !number)),
        };
        self.page = 0;
    }
}

fn compare(a: Option<&Cell>, b: Option<&Cell>, least_first: bool) -> Ordering {
    let known = |cell: Option<&Cell>| cell.is_some_and(|cell| cell.key != Key::Nothing);
    match (known(a), known(b)) {
        (false, false) => return Ordering::Equal,
        // What is not known is behind all else either way.
        (false, true) => return Ordering::Greater,
        (true, false) => return Ordering::Less,
        (true, true) => {}
    }
    let (Some(a), Some(b)) = (a, b) else {
        return Ordering::Equal;
    };
    let order = match (&a.key, &b.key) {
        (Key::Number(a), Key::Number(b)) => a.total_cmp(b),
        (Key::Number(_), _) => Ordering::Less,
        (_, Key::Number(_)) => Ordering::Greater,
        _ => a.text.to_lowercase().cmp(&b.text.to_lowercase()),
    };
    if least_first { order } else { order.reverse() }
}

impl Table {
    /// The rows with every word of `asked` in one of their cells, sorted as the
    /// reader has it.
    fn sorted(mut self, view: View, asked: &str) -> Self {
        if !self.searched {
            let words: Vec<String> = asked.split_whitespace().map(str::to_lowercase).collect();
            let some = !self.rows.is_empty();
            self.rows.retain(|row| {
                words.iter().all(|word| {
                    row.cells.iter().any(|cell| {
                        cell.text.to_lowercase().contains(word)
                            || cell
                                .caption
                                .as_ref()
                                .is_some_and(|s| s.to_lowercase().contains(word))
                    })
                })
            });
            self.hidden = some && self.rows.is_empty();
        }
        self.sorted = view.sort.filter(|(column, _)| *column < self.columns.len());
        if let Some((column, least)) = self.sorted {
            self.rows
                .sort_by(|a, b| compare(a.cells.get(column), b.cells.get(column), least));
        }
        self.found = self.rows.len();
        self
    }

    /// The page of it the reader has turned to.
    #[must_use]
    pub fn arranged(self, view: View, asked: &str) -> Self {
        let mut table = self.sorted(view, asked);
        let each = table.per_page.max(1);
        table.pages = table.found.div_ceil(each).max(1);
        table.page = view.page.min(table.pages - 1);
        table.rows = table
            .rows
            .into_iter()
            .skip(table.page * each)
            .take(each)
            .collect();
        table
    }

    /// Every row that was found, as text for a spreadsheet, and how many they
    /// are.
    #[must_use]
    pub fn copied(self, view: View, asked: &str) -> (String, usize) {
        let table = self.sorted(view, asked);
        let head = table.columns.iter().map(|column| column.name.clone());
        let rows = table.rows.iter().map(|row| {
            row.cells
                .iter()
                .map(|cell| match (&cell.copied, &cell.caption) {
                    (Some(copy), _) => copy.clone(),
                    (_, Some(label)) => format!("{} · {label}", cell.text),
                    _ => cell.text.clone(),
                })
                .collect::<Vec<_>>()
        });
        let text = tab_separated(std::iter::once(head.collect::<Vec<_>>()).chain(rows));
        (text, table.found)
    }
}

/// Which columns there is room for in `room`, where `letter` is the width of
/// one, `gap` stands between two and `kept` is taken by the buttons behind a
/// row. The spare ones go first, and the last of two alike.
#[must_use]
pub fn columns_shown(columns: &[Column], room: f32, letter: f32, gap: f32, kept: f32) -> Vec<bool> {
    let mut shown = vec![true; columns.len()];
    loop {
        let taken: f32 = columns
            .iter()
            .zip(&shown)
            .filter(|(_, shown)| **shown)
            .map(|(column, _)| column.least * letter + gap)
            .sum();
        if taken + kept <= room {
            return shown;
        }
        let goes = columns
            .iter()
            .enumerate()
            .filter(|(at, column)| shown[*at] && column.spare > 0)
            .max_by_key(|(at, column)| (column.spare, *at))
            .map(|(at, _)| at);
        match goes {
            Some(at) => shown[at] = false,
            None => return shown,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::sheet::Row;
    use super::*;
    use crate::i18n::Lang;

    fn table() -> Table {
        let row = |name: &str, games: Option<u64>| {
            Row::new(
                name,
                vec![
                    Cell::text(name),
                    games.map_or_else(
                        || Cell::unknown(Lang::De),
                        |games| Cell::count(Lang::De, games),
                    ),
                ],
            )
        };
        Table {
            columns: vec![Column::text("name", 8.0), Column::number("games", 5.0)],
            rows: vec![
                row("Mica", Some(1204)),
                row("alba", None),
                row("Edda", Some(7)),
                row("=Finn", Some(80)),
            ],
            per_page: 3,
            ..Table::default()
        }
    }

    fn names(table: &Table) -> Vec<&str> {
        table.rows.iter().map(|row| row.key.as_str()).collect()
    }

    #[test]
    fn a_number_begins_with_the_most_and_words_with_a() {
        let mut view = View::default();
        assert_eq!(
            names(&table().arranged(view, "")),
            ["Mica", "alba", "Edda"],
            "as it came"
        );
        view.sort_by(1, true);
        assert_eq!(
            names(&table().arranged(view, "")),
            ["Mica", "=Finn", "Edda"]
        );
        view.sort_by(1, true);
        assert_eq!(
            names(&table().arranged(view, "")),
            ["Edda", "=Finn", "Mica"]
        );
        view.sort_by(1, true);
        assert_eq!(view.sort, None);
        view.sort_by(0, false);
        assert_eq!(
            names(&table().arranged(view, "")),
            ["=Finn", "alba", "Edda"]
        );
    }

    #[test]
    fn what_is_not_known_is_last_either_way() {
        for least in [false, true] {
            let view = View {
                sort: Some((1, least)),
                page: 1,
                ..View::default()
            };
            assert_eq!(names(&table().arranged(view, "")), ["alba"]);
        }
    }

    #[test]
    fn a_page_that_is_gone_shows_the_last_one() {
        let view = View {
            page: 9,
            ..View::default()
        };
        let shown = table().arranged(view, "");
        assert_eq!((shown.page, shown.pages, shown.found), (1, 2, 4));
        let shown = table().arranged(view, "ed");
        assert_eq!(names(&shown), ["Edda"]);
        assert_eq!((shown.page, shown.pages, shown.found), (0, 1, 1));
        let shown = table().arranged(view, "nobody");
        assert_eq!((shown.pages, shown.found), (1, 0));
    }

    #[test]
    fn a_copy_has_every_row_and_plain_numbers() {
        let view = View {
            sort: Some((1, false)),
            page: 1,
            ..View::default()
        };
        let (text, rows) = table().copied(view, "");
        assert_eq!(rows, 4);
        assert_eq!(
            text,
            "name\tgames\nMica\t1204\n'=Finn\t80\nEdda\t7\nalba\t\n"
        );
    }

    #[test]
    fn a_narrow_table_leaves_its_spare_columns_out() {
        let columns = [
            Column::text("name", 10.0),
            Column::number("a", 5.0).spare(1),
            Column::number("b", 5.0).spare(3),
            Column::number("c", 5.0),
        ];
        let shown = |room| columns_shown(&columns, room, 1.0, 0.0, 0.0);
        assert_eq!(shown(25.0), [true, true, true, true]);
        assert_eq!(shown(20.0), [true, true, false, true]);
        assert_eq!(shown(15.0), [true, false, false, true]);
        assert_eq!(shown(1.0), [true, false, false, true]);
    }
}
