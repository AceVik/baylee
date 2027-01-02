//! What a card says, before it is drawn: its mark, title, lines and
//! actions for each state of the notice, the step it is at, and what folds
//! out under it.

use super::super::{
    Asked, Fault, Fetch, Folds, Offered, Progress, Retrying, Shown, Speeds, Step, UpdateButton,
    UpdateFold, UpdatePlace, Why, words,
};
use crate::shellkit::controls::Weight;
use crate::shellkit::tokens;
use baylee_client_core::i18n::{Lang, Phrase};
use bevy::prelude::*;

pub(super) const DOWNLOAD: char = '\u{f019}';
pub(super) const SHIELD: char = '\u{f3ed}';
pub(super) const BOX: char = '\u{f49e}';
pub(super) const DONE: char = '\u{f058}';
pub(super) const WARNING: char = '\u{f071}';
pub(super) const INFO: char = '\u{f05a}';
pub(super) const FOLDER: char = '\u{f07c}';
pub(super) const CLOSE: char = '\u{f00d}';
pub(super) const PAUSE: char = '\u{f04c}';
pub(super) const CHECK: char = '\u{f00c}';
pub(super) const CHEVRON_DOWN: char = '\u{f078}';
pub(super) const CHEVRON_UP: char = '\u{f077}';

/// The line under the headline: the exact folder and error where the
/// installation's folder is read-only, the notice's own reason otherwise.
pub(super) fn reason_of(shown: &Shown, place: &UpdatePlace, lang: Lang) -> Option<String> {
    match (shown, &place.read_only) {
        (
            Shown::Available {
                why: Why::Folder, ..
            },
            Some((folder, error)),
        ) => Some(Phrase::UpdateWhyReadOnly.fill(lang, &[folder, error])),
        _ => shown.reason(lang).map(str::to_owned),
    }
}

/// Whether the notice offers the move: it is only a link because of where
/// the app lies, and a move is possible.
pub(super) fn offers_move(shown: &Shown, place: &UpdatePlace) -> bool {
    !place.moves.is_empty()
        && matches!(
            shown,
            Shown::Available {
                why: Why::Folder | Why::MoveApp,
                ..
            }
        )
}

/// What a card is drawn from.
pub(super) struct Card<'a> {
    pub(super) shown: Option<&'a Shown>,
    pub(super) old_staging_index: bool,
    pub(super) place: &'a UpdatePlace,
    pub(super) retrying: Option<Asked>,
    pub(super) progress: Option<&'a Progress>,
    pub(super) speeds: &'a Speeds,
    pub(super) retry: Option<&'a Retrying>,
    pub(super) offered: Option<&'a Offered>,
    pub(super) folds: Folds,
    pub(super) copied: bool,
    /// The version running now.
    pub(super) current: &'a str,
    /// Over a table: the offer alone, nothing folded out.
    pub(super) at_table: bool,
}

/// One action of a card.
pub(super) struct Action {
    pub(super) label: String,
    pub(super) weight: Weight,
    pub(super) does: UpdateButton,
}

impl Action {
    fn new(label: impl Into<String>, weight: Weight, does: UpdateButton) -> Self {
        Self {
            label: label.into(),
            weight,
            does,
        }
    }

    /// The release notes, as the least of a card's actions.
    fn notes(lang: Lang, page: &str, weight: Weight) -> Self {
        Self::new(
            Phrase::ReleaseNotes.text(lang),
            weight,
            UpdateButton::Open(page.to_owned()),
        )
    }
}

/// A fold's header. Only an open panel asks for its contents.
pub(super) struct Fold {
    pub(super) which: UpdateFold,
    pub(super) label: String,
    pub(super) open: bool,
}

/// What a card says, before it is drawn.
pub(super) struct Look {
    pub(super) mark: char,
    pub(super) accent: Color,
    pub(super) title: String,
    /// The step indicator, at this step; `None`, no indicator.
    pub(super) step: Option<Step>,
    /// While fetching: which part. The bar and its lines stand under the
    /// title.
    pub(super) fetch: Option<Fetch>,
    /// The speed's graph and the statistics under the bar.
    pub(super) graph: bool,
    pub(super) lines: Vec<String>,
    pub(super) folds: Vec<Fold>,
    pub(super) actions: Vec<Action>,
    /// A close mark, which hides the card for the session.
    pub(super) close: bool,
}

impl Look {
    fn bare(mark: char, title: String) -> Self {
        Self {
            mark,
            accent: tokens::ACCENT,
            title,
            step: None,
            fetch: None,
            graph: false,
            lines: Vec::new(),
            folds: Vec::new(),
            actions: Vec::new(),
            close: true,
        }
    }

    /// What's new and the details, folded as the player left them; the
    /// notes only when the release has some.
    fn with_folds(&mut self, card: &Card, lang: Lang, notes: bool) {
        if card.at_table {
            return;
        }
        if notes
            && let Some(text) = card.offered.and_then(|o| o.notes.as_deref())
            && !text.trim().is_empty()
        {
            self.folds.push(Fold {
                which: UpdateFold::Notes,
                label: Phrase::UpdateWhatsNew.text(lang).to_owned(),
                open: card.folds.notes,
            });
        }
        self.folds.push(Fold {
            which: UpdateFold::Details,
            label: Phrase::UpdateDetails.text(lang).to_owned(),
            open: card.folds.details,
        });
    }

    #[allow(clippy::too_many_lines)] // one arm per state, each short
    pub(super) fn of(card: &Card, lang: Lang) -> Self {
        // After a move, the old copy's question comes first: it is asked once.
        if let Some((now, old)) = &card.place.moved {
            let mut look = Self::bare(FOLDER, Phrase::UpdateMoved.fill(lang, &[now]));
            look.lines.push(Phrase::UpdateOldCopy.fill(lang, &[old]));
            look.lines.extend(card.place.failed.clone());
            look.actions = vec![
                Action::new(
                    Phrase::UpdateTrashOld.text(lang),
                    Weight::Secondary,
                    UpdateButton::TrashOld,
                ),
                Action::new(
                    Phrase::UpdateKeepOld.text(lang),
                    Weight::Ghost,
                    UpdateButton::KeepOld,
                ),
            ];
            return look;
        }
        let Some(shown) = card.shown else {
            let mut look = Self::bare(WARNING, Phrase::SectionUpdates.text(lang).to_owned());
            look.accent = tokens::GOLD;
            look.lines
                .push(Phrase::StagingIndexOld.text(lang).to_owned());
            return look;
        };
        let mut look = match shown {
            Shown::Fetching { version, stage, .. } => {
                let mark = match stage {
                    Fetch::Downloading => DOWNLOAD,
                    Fetch::Paused => PAUSE,
                    Fetch::Verifying => SHIELD,
                    Fetch::Unpacking => BOX,
                };
                let mut look = Self::bare(mark, Phrase::UpdateCardTitle.fill(lang, &[version]));
                look.step = Some(stage.step());
                look.fetch = Some(*stage);
                match stage {
                    Fetch::Downloading => {
                        look.graph = true;
                        look.actions = vec![
                            Action::new(
                                Phrase::UpdatePause.text(lang),
                                Weight::Secondary,
                                UpdateButton::Pause,
                            ),
                            Action::new(
                                Phrase::UpdateCancel.text(lang),
                                Weight::Ghost,
                                UpdateButton::Cancel,
                            ),
                        ];
                    }
                    Fetch::Paused => {
                        look.accent = tokens::GOLD;
                        // Freeze the history as well as the meter. Hiding
                        // it would move the entire card on every pause.
                        look.graph = true;
                        look.actions = vec![
                            Action::new(
                                Phrase::UpdateResume.text(lang),
                                Weight::Primary,
                                UpdateButton::Resume,
                            ),
                            Action::new(
                                Phrase::UpdateCancel.text(lang),
                                Weight::Ghost,
                                UpdateButton::Cancel,
                            ),
                        ];
                    }
                    Fetch::Verifying | Fetch::Unpacking => {}
                }
                look.with_folds(card, lang, true);
                look
            }
            Shown::Ready { version, .. } => {
                let mut look = Self::bare(DONE, Phrase::UpdateCardReady.fill(lang, &[version]));
                look.lines
                    .push(Phrase::UpdateRestartOffer.text(lang).to_owned());
                look.lines.extend(card.place.failed.clone());
                // The restart first, then installing on quit; over a table
                // nothing more, so the offer stays one short card.
                look.actions = vec![
                    Action::new(
                        Phrase::UpdateRestartNow.text(lang),
                        Weight::Primary,
                        UpdateButton::RestartNow,
                    ),
                    Action::new(
                        Phrase::UpdateLater.text(lang),
                        Weight::Secondary,
                        UpdateButton::Later,
                    ),
                ];
                if !card.at_table {
                    look.step = Some(Step::Ready);
                    look.actions.push(Action::new(
                        Phrase::UpdateRemindLater.text(lang),
                        Weight::Ghost,
                        UpdateButton::Defer,
                    ));
                    look.with_folds(card, lang, true);
                }
                // "Install on quit" and "Remind me later" are its ways out.
                look.close = false;
                look
            }
            Shown::Failed {
                version,
                page,
                reason,
                fault,
            } => {
                let mut look = Self::bare(WARNING, Phrase::UpdateCardTitle.fill(lang, &[version]));
                look.accent = tokens::DANGER;
                look.lines.push(match card.retrying {
                    Some(Asked::Checking) => Phrase::UpdateChecking.text(lang).to_owned(),
                    Some(Asked::Failed) => Phrase::UpdateCheckFailed.text(lang).to_owned(),
                    _ => match fault {
                        Fault::Disk { need, free } => Phrase::UpdateNoSpace.fill(
                            lang,
                            &[&words::size(lang, *need), &words::size(lang, *free)],
                        ),
                        _ => Phrase::UpdateFailedWhy.fill(lang, &[reason]),
                    },
                });
                match fault {
                    Fault::Network => look
                        .lines
                        .push(Phrase::UpdateHintNetwork.text(lang).to_owned()),
                    Fault::Server => look
                        .lines
                        .push(Phrase::UpdateHintServer.text(lang).to_owned()),
                    Fault::Disk { .. } | Fault::Other => {}
                }
                look.actions = vec![
                    Action::new(
                        Phrase::UpdateTryAgain.text(lang),
                        Weight::Secondary,
                        UpdateButton::TryAgain,
                    ),
                    Action::new(
                        if card.copied {
                            Phrase::UpdateCopied
                        } else {
                            Phrase::UpdateCopyDetails
                        }
                        .text(lang),
                        Weight::Ghost,
                        UpdateButton::CopyDetails,
                    ),
                    Action::notes(lang, page, Weight::Ghost),
                ];
                look.with_folds(card, lang, false);
                look
            }
            Shown::Available { version, page, why } => {
                let mut look = Self::bare(INFO, Phrase::UpdateCardAvailable.fill(lang, &[version]));
                look.lines.extend(reason_of(shown, card.place, lang));
                let moves = offers_move(shown, card.place);
                if moves {
                    look.actions = card
                        .place
                        .moves
                        .iter()
                        .map(|to| {
                            Action::new(
                                to.phrase().text(lang),
                                Weight::Secondary,
                                UpdateButton::Move(*to),
                            )
                        })
                        .collect();
                    look.lines
                        .push(Phrase::UpdateMoveWhat.text(lang).to_owned());
                    look.lines.extend(card.place.failed.clone());
                }
                if *why == Why::Cancelled {
                    look.actions.push(Action::new(
                        Phrase::UpdateDownloadAgain.text(lang),
                        Weight::Secondary,
                        UpdateButton::Resume,
                    ));
                }
                let weight = if moves || *why == Why::Cancelled {
                    Weight::Ghost
                } else {
                    Weight::Secondary
                };
                let mut link = Action::notes(lang, page, weight);
                if *why == Why::Phone {
                    Phrase::UpdateDownloadPage
                        .text(lang)
                        .clone_into(&mut link.label);
                }
                look.actions.push(link);
                look.with_folds(card, lang, true);
                look
            }
            Shown::Updated { version, page } => {
                let mut look = Self::bare(DONE, Phrase::UpdatedTo.fill(lang, &[version]));
                if let Some(page) = page {
                    look.actions.push(Action::notes(lang, page, Weight::Ghost));
                }
                look
            }
        };
        if card.old_staging_index {
            look.lines
                .insert(0, Phrase::StagingIndexOld.text(lang).to_owned());
        }
        look
    }
}

/// The technical details: the versions, the build, the archive, whether it
/// was verified, how the download went.
pub(super) fn details(card: &Card, lang: Lang) -> Vec<(char, String)> {
    use crate::hud::glyph;
    let mut lines = Vec::new();
    let to = card
        .shown
        .map(Shown::version)
        .or(card.offered.map(|o| o.version.as_str()))
        .unwrap_or_default();
    lines.push((
        glyph::TAG,
        Phrase::UpdateDetailVersion.fill(lang, &[card.current, to]),
    ));
    if let Some(offered) = card.offered {
        if !offered.target.is_empty() {
            lines.push((
                '\u{f390}',
                Phrase::UpdateDetailTarget.fill(lang, &[&offered.target]),
            ));
        }
        if let Some(size) = offered.size {
            lines.push((
                BOX,
                Phrase::UpdateDetailSize.fill(lang, &[&words::size(lang, size)]),
            ));
        }
        if let Some(date) = offered.published.as_deref().and_then(|at| at.get(..10)) {
            lines.push((
                glyph::CALENDAR,
                Phrase::UpdateDetailPublished.fill(lang, &[date]),
            ));
        }
    }
    let verified = matches!(
        card.shown,
        Some(
            Shown::Ready { .. }
                | Shown::Fetching {
                    stage: Fetch::Unpacking,
                    ..
                }
        )
    );
    if verified {
        lines.push((SHIELD, Phrase::UpdateDetailVerified.text(lang).to_owned()));
    }
    lines
}

pub(super) fn transfer_details(reading: Option<&Progress>, lang: Lang) -> String {
    let mut lines = Vec::new();
    if let Some(reading) = reading
        && reading.elapsed_ms > 0
    {
        let unknown = "–".to_owned();
        lines.push(
            Phrase::UpdateDetailTook.fill(
                lang,
                &[
                    &words::took(lang, reading.elapsed_ms),
                    &reading
                        .average
                        .map_or_else(|| unknown.clone(), |r| words::rate(lang, r)),
                    &reading.peak.map_or(unknown, |r| words::rate(lang, r)),
                ],
            ),
        );
        let mut more = Vec::new();
        if reading.streams > 1 {
            let count = usize::from(reading.streams);
            more.push(Phrase::UpdateStatStreams.fill_count(lang, count, &[&count.to_string()]));
        }
        if reading.reused > 0 {
            more.push(Phrase::UpdateStatResumed.fill(lang, &[&words::size(lang, reading.reused)]));
        }
        if reading.retries > 0 {
            let count = usize::try_from(reading.retries).unwrap_or(usize::MAX);
            more.push(Phrase::UpdateDetailRetries.fill_count(lang, count, &[&count.to_string()]));
        }
        if !more.is_empty() {
            lines.push(more.join(" · "));
        }
    }
    lines.join("\n")
}

/// The step indicator's label for `step`.
pub(super) fn step_label(step: Step, lang: Lang) -> &'static str {
    step.phrase().text(lang)
}

/// The fold header's chevron.
pub(super) fn chevron(open: bool) -> char {
    if open { CHEVRON_UP } else { CHEVRON_DOWN }
}

/// The step indicator's mark for `step` when the card is at `at`: a check
/// once done.
pub(super) fn step_mark(step: Step, at: Step) -> Option<char> {
    (step < at || at == Step::Ready).then_some(CHECK)
}
