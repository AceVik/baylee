//! The query belongs to the draft until the player taps the field or changes kind.
//! A separate search then leaves the draft and its insertion point alone.

use super::{Composer, ComposerKey, ComposerOutcome, Dir, Step, TextBuffer, refs};
use std::ops::Range;

const QUERY_LIMIT: usize = 96;

/// The panel reserves a place for device media without offering it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Source {
    /// A link the player can choose.
    Link(Kind),
    /// Local media have no sender yet.
    Media,
}

/// Sources the composer can offer. Media from a device has no entry yet.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Kind {
    /// Link a card.
    Card,
    /// Send a deck snapshot.
    Deck,
    /// Refer to a finished game.
    Replay,
    /// Mention someone.
    Player,
    /// Invite a friend.
    Invitation,
    /// Unicode emoji.
    Face,
    /// Signed sticker packs.
    Sticker,
}

impl Kind {
    /// The order on the panel and for Tab.
    pub fn available(invite: bool) -> &'static [Self] {
        let kinds = &[
            Self::Card,
            Self::Deck,
            Self::Replay,
            Self::Player,
            Self::Invitation,
        ];
        &kinds[..4 + usize::from(invite)]
    }

    /// The adjacent tab, including wraparound.
    #[must_use]
    pub fn next(self, forward: bool, invite: bool) -> Self {
        if self == Self::Face {
            return Self::Sticker;
        }
        if self == Self::Sticker {
            return Self::Face;
        }
        let kinds = Self::available(invite);
        let at = kinds.iter().position(|k| *k == self).unwrap_or(kinds.len());
        let delta = if forward { 1 } else { kinds.len() - 1 };
        kinds[(at + delta) % kinds.len()]
    }
}

/// One result, by its place in a local list.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SuggestItem {
    /// Card candidates.
    Card(usize),
    /// Known players.
    Player(usize),
    /// A snapshot or invitation, checked again before sending.
    Choice(usize),
}

/// A snapshot, game or sign. The words a player reads stay apart from the
/// words the search accepts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Choice {
    /// What the row says.
    pub label: String,
    /// What a search finds it by.
    pub find: String,
    /// The heading it stands under while nothing is searched.
    pub section: String,
}

impl From<String> for Choice {
    fn from(label: String) -> Self {
        Self {
            find: label.clone(),
            label,
            section: String::new(),
        }
    }
}

/// A single panel whether opened with the plus or from a draft.
#[derive(Clone, Debug)]
pub struct Suggest {
    /// The selected tab.
    pub kind: Kind,
    /// Text shown above the results.
    pub query: TextBuffer,
    /// Whether typing edits the draft itself.
    pub inline: bool,
    /// The field adds a line to the chosen item instead of filtering.
    pub caption: bool,
    /// A reaction has its own destination and cannot alter the draft.
    pub reacting: Option<crate::social::LineKey>,
    /// The results, best first.
    pub items: Vec<SuggestItem>,
    /// The headings over the results, each with how many follow it.
    pub sections: Vec<(String, usize)>,
    /// The highlighted row, zero in an empty list.
    pub highlight: usize,
    pub(super) at: Range<usize>,
    pub(super) choices: Vec<Choice>,
}

impl Suggest {
    /// How many results stand side by side. A search typed in the draft
    /// keeps rows, because its arrows left and right move the caret there.
    #[must_use]
    pub fn columns(&self) -> usize {
        match self.kind {
            Kind::Face if !self.inline => 8,
            Kind::Sticker => 4,
            _ => 1,
        }
    }

    fn group(&mut self) {
        let named = self.query.is_empty();
        self.sections.clear();
        for item in &self.items {
            let section = match item {
                SuggestItem::Choice(i) if named => {
                    self.choices.get(*i).map_or("", |c| c.section.as_str())
                }
                _ => "",
            };
            match self.sections.last_mut() {
                Some((name, n)) if name == section => *n += 1,
                _ => self.sections.push((section.to_owned(), 1)),
            }
        }
    }

    // A section may end in a short line. Moving up or down keeps the column
    // as far as the next line reaches.
    fn step(&self, key: &ComposerKey) -> Option<usize> {
        use ComposerKey as K;
        let (cols, n, at) = (self.columns(), self.items.len(), self.highlight);
        if cols == 1 || n == 0 {
            return None;
        }
        let mut lines = Vec::new();
        let mut start = 0;
        for (_, len) in &self.sections {
            let end = start + len;
            lines.extend((start..end).step_by(cols).map(|i| i..(i + cols).min(end)));
            start = end;
        }
        let line = lines.iter().position(|l| l.contains(&at))?;
        let column = at - lines[line].start;
        let to = |line: usize| (lines[line].start + column).min(lines[line].end - 1);
        Some(match key {
            K::Up => to((line + lines.len() - 1) % lines.len()),
            K::Down => to((line + 1) % lines.len()),
            K::PageUp => to(line.saturating_sub(3)),
            K::PageDown => to((line + 3).min(lines.len() - 1)),
            K::Left => (at + n - 1) % n,
            K::Right => (at + 1) % n,
            _ => return None,
        })
    }
}

fn inline(buffer: &TextBuffer) -> Option<(Kind, Range<usize>, &str)> {
    let end = buffer.cursor();
    let before = buffer.text().get(..end)?;
    for (start, c) in before.char_indices().rev().take(QUERY_LIMIT + 1) {
        if matches!(c, '[' | ']' | '\n') {
            break;
        }
        if !matches!(c, '#' | '@' | ':')
            || before[..start]
                .chars()
                .next_back()
                .is_some_and(|p| p.is_alphanumeric() || matches!(p, '#' | '@' | '['))
        {
            continue;
        }
        let query = &before[start + 1..];
        if c == ':' {
            if query.chars().take_while(|c| c.is_alphabetic()).count() >= 2
                && !query.contains(char::is_whitespace)
            {
                return Some((Kind::Face, start..end, query));
            }
            continue;
        }
        if query.starts_with(char::is_whitespace) || query.starts_with(['#', '@']) {
            return None;
        }
        return Some((
            if c == '#' { Kind::Card } else { Kind::Player },
            start..end,
            query,
        ));
    }
    None
}

fn clean(text: &str, room: usize) -> String {
    text.chars()
        .filter(|c| !c.is_control() && !crate::social::text::is_hidden(*c))
        .take(room)
        .collect()
}

// Keep the machine's order within each band. A tag is an exact identity,
// never a fuzzy match against a similarly spelt handle.
fn people(players: &[refs::PlayerRef], query: &str) -> Vec<SuggestItem> {
    let key = crate::prose::sort_key(query.trim().trim_start_matches('@'));
    let mut ranked: Vec<_> = players
        .iter()
        .enumerate()
        .filter_map(|(slot, player)| {
            let name = crate::prose::sort_key(&player.name);
            let short = name.split_once('#').map_or(name.as_str(), |(s, _)| s);
            let rank = if key.is_empty() || name == key || short == key {
                0
            } else if name.starts_with(&key) {
                1
            } else if !key.contains('#') && short.contains(&key) {
                2
            } else {
                return None;
            };
            Some((rank, slot))
        })
        .collect();
    ranked.sort_unstable();
    ranked
        .into_iter()
        .take(64)
        .map(|(_, i)| SuggestItem::Player(i))
        .collect()
}

impl Composer {
    /// Open with an independent search field. Preserve the bytes of a trigger
    /// when switching from one kind of link to the other.
    pub fn browse(&mut self, kind: Kind, choices: Vec<String>) {
        let at = self.suggest.as_ref().map_or_else(
            || {
                self.buffer
                    .selection()
                    .unwrap_or_else(|| self.buffer.cursor()..self.buffer.cursor())
            },
            |s| s.at.clone(),
        );
        self.suggest = Some(Suggest {
            kind,
            query: TextBuffer::default(),
            inline: false,
            reacting: None,
            caption: false,
            items: Vec::new(),
            sections: Vec::new(),
            highlight: 0,
            at,
            choices: choices.into_iter().map(Choice::from).collect(),
        });
        self.refresh();
    }

    /// Move the caret into the search field without losing what was typed.
    pub fn focus_search(&mut self) {
        if let Some(s) = &mut self.suggest {
            s.inline = false;
        }
    }

    /// A new answer to the same search preserves both cursors.
    pub fn replace_choices(&mut self, choices: Vec<String>) {
        self.shelve(choices.into_iter().map(Choice::from).collect());
    }

    /// The same for choices with search words and headings of their own.
    pub fn shelve(&mut self, choices: Vec<Choice>) {
        if let Some(s) = &mut self.suggest {
            s.choices = choices;
            self.refresh();
        }
    }

    /// Change to a preview while preserving the original insertion range.
    pub fn preview(&mut self, kind: Kind, choices: Vec<String>) {
        self.browse(kind, choices);
        if let Some(s) = self.suggest.as_mut() {
            s.caption = true;
        }
    }

    /// Select the preview's primary action when the caption field opens.
    pub fn focus_action(&mut self, row: usize) {
        if let Some(s) = self
            .suggest
            .as_mut()
            .filter(|s| s.caption && row < s.items.len())
        {
            s.highlight = row;
        }
    }

    /// Close without writing anything into the draft.
    pub fn dismiss(&mut self) {
        self.suggest = None;
    }

    /// Text for the system keyboard.
    pub fn input(&self) -> &TextBuffer {
        self.suggest
            .as_ref()
            .filter(|s| !s.inline)
            .map_or(&self.buffer, |s| &s.query)
    }

    pub(super) fn write_search(
        &mut self,
        text: &str,
        cursor: usize,
        anchor: Option<usize>,
    ) -> bool {
        let Some(s) = self.suggest.as_mut().filter(|s| !s.inline) else {
            return false;
        };
        s.query.set(&clean(text, QUERY_LIMIT), cursor, anchor);
        self.refresh();
        true
    }

    pub(super) fn search_text(&mut self, text: &str) -> bool {
        let Some(s) = self.suggest.as_mut().filter(|s| !s.inline) else {
            return false;
        };
        let field = &mut s.query;
        let selected = field
            .selection()
            .map_or(0, |r| field.text()[r].chars().count());
        let room = QUERY_LIMIT.saturating_sub(field.text().chars().count() - selected);
        field.replace_selection(&clean(text, room));
        self.refresh();
        true
    }

    pub(super) fn refresh(&mut self) {
        if self.suggest.as_ref().is_none_or(|s| s.inline) {
            let Some((kind, at, query)) = inline(&self.buffer) else {
                self.suggest = None;
                return;
            };
            let highlight = self
                .suggest
                .as_ref()
                .filter(|s| s.kind == kind && s.at.start == at.start)
                .map_or(0, |s| s.highlight);
            self.suggest = Some(Suggest {
                kind,
                at,
                inline: true,
                reacting: None,
                caption: false,
                query: TextBuffer::new(query),
                items: Vec::new(),
                sections: Vec::new(),
                highlight,
                choices: Vec::new(),
            });
        }
        let Some(s) = self.suggest.as_mut() else {
            return;
        };
        let query = s.query.text();
        s.items = match s.kind {
            Kind::Face => self.faces.choices(s),
            Kind::Card => self
                .catalog
                .find(query, &self.nearby)
                .into_iter()
                .map(SuggestItem::Card)
                .collect(),
            Kind::Player => people(&self.candidates.players, query),
            Kind::Deck | Kind::Replay | Kind::Invitation | Kind::Sticker => {
                let lower = crate::prose::sort_key(query);
                s.choices
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| {
                        s.caption || {
                            let label = crate::prose::sort_key(&c.find);
                            lower.split_whitespace().all(|word| label.contains(word))
                        }
                    })
                    .map(|(i, _)| SuggestItem::Choice(i))
                    .collect()
            }
        };
        s.highlight = s.highlight.min(s.items.len().saturating_sub(1));
        s.group();
    }

    pub(super) fn picker_key(&mut self, key: &ComposerKey) -> Option<ComposerOutcome> {
        use ComposerKey as K;
        let s = self.suggest.as_mut()?;
        if let Some(to) = s.step(key) {
            s.highlight = to;
            return Some(ComposerOutcome::Changed);
        }
        let n = s.items.len().max(1);
        let h = &mut s.highlight;
        let field = &mut s.query;
        match key {
            K::Esc if field.is_empty() => self.dismiss(),
            K::Esc => {
                if s.inline {
                    self.buffer.place(s.at.start + 1, Some(s.at.end));
                    self.buffer.replace_selection("");
                } else {
                    field.clear();
                }
                if s.inline && s.kind == Kind::Face {
                    s.inline = false;
                    s.at.end = s.at.start + 1;
                    s.query.clear();
                }
                self.refresh();
            }
            K::Up => *h = (*h + n - 1) % n,
            K::Down => *h = (*h + 1) % n,
            K::PageUp => *h = h.saturating_sub(4),
            K::PageDown => *h = (*h + 4).min(n - 1),
            K::Home => *h = 0,
            K::End => *h = n - 1,
            K::Enter | K::ShiftEnter => {
                self.take_suggestion();
            }
            K::Tab | K::ShiftTab => {
                let kind = s.kind.next(*key == K::Tab, false);
                self.browse(kind, Vec::new());
            }
            _ if s.inline => return None,
            K::Paste(text) => {
                self.search_text(text);
            }
            K::SelectAll => field.select_all(),
            K::Left => field.move_caret(Step::Char, Dir::Left, false),
            K::Right => field.move_caret(Step::Char, Dir::Right, false),
            K::WordLeft => field.move_caret(Step::Word, Dir::Left, false),
            K::WordRight => field.move_caret(Step::Word, Dir::Right, false),
            K::AltDigit(_) => return None,
            _ => {
                let mut out = ComposerOutcome::Changed;
                match key {
                    K::Copy | K::Cut => {
                        let Some(selected) = field.selection() else {
                            return Some(ComposerOutcome::Nothing);
                        };
                        out = ComposerOutcome::Copy(field.text()[selected].to_owned());
                        if *key == K::Cut {
                            field.delete_back();
                        }
                    }
                    K::WordBackspace => {
                        if field.selection().is_none() {
                            field.move_caret(Step::Word, Dir::Left, true);
                        }
                        field.delete_back();
                    }
                    K::Backspace => field.delete_back(),
                    K::Delete => field.delete_forward(),
                    _ => return None,
                }
                self.refresh();
                return Some(out);
            }
        }
        Some(ComposerOutcome::Changed)
    }
}
