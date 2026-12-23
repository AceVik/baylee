//! Settings › Gameplay › Remembered answers: what the account keeps of a
//! player's answers to their cards (`baylee_client_core::recall`), for one
//! deck and for always. At a table the same entries stand in the game menu's
//! list, with this game's beside them, and are changed there; here each can
//! be forgotten.

use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::prefs::Preferences;
use baylee_client_core::recall::words::{self, Names};
use baylee_client_core::recall::{self, Span, Subject};
use baylee_client_core::settings_map::Row;
use baylee_core::ids::{CardIndex, ObjectId, PlayerId};

use crate::lobby::{Press, SettingsPress};
use crate::shellkit::controls::Weight;

use super::rows::Out;

/// The names outside a table: a kept answer names no seat and no object.
struct Printed;

impl Names for Printed {
    fn seat(&self, _: PlayerId) -> String {
        String::new()
    }

    fn object(&self, _: ObjectId) -> Option<String> {
        None
    }

    fn card(&self, card: CardIndex) -> String {
        baylee_cards::by_index(card).map_or_else(String::new, |card| card.name().to_owned())
    }
}

/// The card of an ability, and which of its abilities it is.
fn subject(subject: Subject, lang: Lang) -> String {
    match subject {
        Subject::Card(ability) => Phrase::StackRuleName.fill(
            lang,
            &[
                &Printed.card(ability.card),
                &(u64::from(ability.index) + 1).to_string(),
            ],
        ),
        Subject::Token { .. } => subject.to_string(),
    }
}

/// The block: a line for each answer, the newest first.
pub(super) fn answers(out: &mut Out, prefs: &Preferences) {
    let lang = out.lang;
    let mut lines = Vec::new();
    if prefs.recall.is_empty() {
        lines.push(out.words(Phrase::RecallEmpty.text(lang), true));
    } else {
        lines.push(out.button(
            "ability-reset-all",
            Phrase::RecallForgetAll.text(lang),
            Weight::Secondary,
            Press::Settings(SettingsPress::ForgetAnswers),
        ));
        let entries: Vec<_> = prefs.recall.entries().enumerate().collect();
        for (at, entry) in entries.into_iter().rev() {
            let span = if entry.span == Span::Deck {
                Phrase::RecallOneDeck
            } else {
                words::span(entry.span)
            };
            let says = words::entry(
                entry,
                recall::asks_for_target(entry.subject),
                lang,
                &Printed,
            );
            let forget = out.button_item(
                "ability",
                at,
                Phrase::SeatKeyForget.text(lang),
                Weight::Ghost,
                Press::Settings(SettingsPress::ForgetAnswer(at)),
            );
            lines.push(out.line(
                &subject(entry.subject, lang),
                Some(&format!("{says} · {}", span.text(lang))),
                &[forget],
            ));
        }
    }
    out.block(Row::AbilityAnswers, &lines);
}
