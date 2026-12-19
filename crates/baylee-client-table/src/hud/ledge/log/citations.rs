//! Read-only references to the local seat's book. An index counts log events,
//! never phase captions, filtered positions, virtual rows or repeat counts.
use super::{Duel, LogFolds, UiFonts, glyph, icon_tf, search::LogSearch};
use bevy::prelude::*;

/// Styles are chosen locally, including glyphs for readers who cannot
/// distinguish the four colours.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LogMarkKind {
    /// Contributing event.
    Cause,
    /// Observed result.
    Effect,
    /// Possible discrepancy.
    Error,
    /// Extra context.
    Note,
}

impl LogMarkKind {
    /// Accent for the link and its corresponding rows.
    #[must_use]
    pub fn color(self) -> Color {
        match self {
            Self::Cause => Color::srgb(1.0, 0.77, 0.34),
            Self::Effect => Color::srgb(0.39, 0.96, 0.79),
            Self::Error => Color::srgb(1.0, 0.49, 0.43),
            Self::Note => Color::srgb(0.53, 0.80, 1.0),
        }
    }

    /// Symbol from the client's icon font.
    #[must_use]
    pub const fn glyph(self) -> char {
        match self {
            Self::Cause => glyph::LINK,
            Self::Effect => glyph::ARROW_RIGHT,
            Self::Error => glyph::CLOSE,
            Self::Note => glyph::INFO,
        }
    }
}

pub(super) type Mark = (usize, usize, LogMarkKind);

/// The current explanation, scoped to this table. No model text or URLs.
#[derive(Resource, Default)]
pub struct LogCitations {
    pub(super) marks: Vec<Mark>,
    requested: Option<usize>,
    pub(super) target: Option<usize>,
}

impl LogCitations {
    /// Inclusive ranges of zero-based indices in the current seat's book.
    pub fn replace(&mut self, marks: impl IntoIterator<Item = (usize, usize, LogMarkKind)>) {
        self.clear();
        self.marks
            .extend(marks.into_iter().filter(|(first, last, _)| first <= last));
    }

    /// Request navigation only when the player activates a checked reference.
    pub fn jump(&mut self, index: usize) {
        self.requested = self
            .marks
            .iter()
            .any(|&(first, last, _)| (first..=last).contains(&index))
            .then_some(index);
    }

    /// Forget the current answer and any outstanding navigation.
    pub fn clear(&mut self) {
        self.marks.clear();
        self.requested = None;
        self.target = None;
    }
}

pub(crate) fn clear(mut citations: ResMut<LogCitations>) {
    citations.clear();
}

/// Navigation is separate from applying highlights. Receiving an answer
/// alone never opens the panel or moves the player's reading position.
pub(crate) fn prepare(
    mut citations: ResMut<LogCitations>,
    mut search: ResMut<LogSearch>,
    mut folds: ResMut<LogFolds>,
    mut duel: ResMut<Duel>,
) {
    if citations.target.is_some() {
        citations.target = None;
    }
    if citations.requested.is_none() {
        return;
    }
    let Some(index) = citations.requested.take() else {
        return;
    };
    let entries = duel.log.entries();
    if index >= entries.len() {
        return;
    }
    for &(first, last, _) in &citations.marks {
        if let Some(lines) = entries.get(first..=last) {
            for entry in lines {
                if !folds.open(entry.turn, false) {
                    folds.set(entry.turn, true);
                }
            }
        }
    }
    if search.focused() || search.active() {
        search.reveal_citation();
    }
    if duel.ending().is_none() && !duel.log_open {
        duel.log_open = true;
    }
    citations.target = Some(index);
}

/// The accent is attached only to mounted lines. A range never expands
/// into a separate UI tree, and overlapping references share a single row.
pub(super) fn decorate(row: &mut EntityCommands, fonts: &UiFonts, index: usize, marks: &[Mark]) {
    let mut tinted = false;
    for kind in [
        LogMarkKind::Cause,
        LogMarkKind::Effect,
        LogMarkKind::Error,
        LogMarkKind::Note,
    ] {
        if marks
            .iter()
            .any(|&(start, end, k)| kind == k && (start..=end).contains(&index))
        {
            if !tinted {
                row.insert(BackgroundColor(kind.color().with_alpha(0.16)));
                tinted = true;
            }
            row.with_child((
                Node {
                    align_self: AlignSelf::Center,
                    flex_shrink: 0.0,
                    margin: UiRect::right(px(3)),
                    ..default()
                },
                Text::new(kind.glyph().to_string()),
                icon_tf(fonts, 12.0),
                TextColor(kind.color()),
                Pickable::IGNORE,
            ));
        }
    }
}
