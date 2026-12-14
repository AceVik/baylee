//! Browse and revise one account preference without answering the pending
//! trigger question. A page is constant-size even with 128 learned pairs.
use super::{Action, Lang, Phrase, UiFonts, caption, chip, palette, row, tf};
use crate::cardtext::{self, CardTexts};
use baylee_client_core::triggerorder::{TriggerKey, memory::TriggerMemory};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Pair {
    at: usize,
    total: usize,
    first: TriggerKey,
    then: TriggerKey,
    catalog: u64,
}

impl Pair {
    pub(super) fn read(memory: &TriggerMemory, at: usize, catalog: u64) -> Option<Self> {
        let at = at.min(memory.len().saturating_sub(1));
        let (first, then) = memory.pairs_newest_first().nth(at)?;
        Some(Self {
            at,
            total: memory.len(),
            first,
            then,
            catalog,
        })
    }

    pub(super) fn apply(self, prefs: &mut crate::prefs::Prefs, reverse: bool) -> bool {
        if prefs.all().trigger_order.knows(self.first, self.then) != Some(true) {
            return false;
        }
        let mut settings = prefs.edit();
        if reverse {
            settings.trigger_order.reverse_pair(self.first, self.then)
        } else {
            settings.trigger_order.forget_pair(self.first, self.then)
        }
    }

    pub(super) fn show(
        self,
        commands: &mut Commands,
        panel: Entity,
        fonts: &UiFonts,
        lang: Lang,
        texts: Option<&CardTexts>,
    ) {
        let top = row(commands, panel);
        chip(
            commands,
            top,
            fonts,
            Phrase::Back.text(lang),
            false,
            Action::Browse(None),
        );
        let heading = format!(
            "{} · {} / {}",
            Phrase::RowTriggerOrder.text(lang),
            self.at + 1,
            self.total
        );
        caption(commands, panel, fonts, &heading);
        if self.total > 1 {
            let pages = row(commands, panel);
            for (name, at) in [
                (
                    Phrase::HistoryPrevious,
                    (self.at + self.total - 1) % self.total,
                ),
                (Phrase::RevealNext, (self.at + 1) % self.total),
            ] {
                chip(
                    commands,
                    pages,
                    fonts,
                    name.text(lang),
                    false,
                    Action::Browse(Some(at)),
                );
            }
        }
        self.details(commands, panel, fonts, lang, texts);
        let actions = row(commands, panel);
        chip(
            commands,
            actions,
            fonts,
            Phrase::GuideReverse.text(lang),
            false,
            Action::Reverse(self),
        );
        chip(
            commands,
            actions,
            fonts,
            Phrase::SeatKeyForget.text(lang),
            false,
            Action::Forget(self),
        );
    }

    fn details(
        self,
        commands: &mut Commands,
        panel: Entity,
        fonts: &UiFonts,
        lang: Lang,
        texts: Option<&CardTexts>,
    ) {
        let body = super::scroll(commands, panel);
        for (key, order) in [
            (self.first, Phrase::TriggerOrderResolvesFirst),
            (self.then, Phrase::TriggerOrderResolvesLast),
        ] {
            let (name, text) = describe(key, lang, texts);
            caption(commands, body, fonts, order.text(lang));
            let title = commands
                .spawn((
                    Text::new(name),
                    tf(fonts, 13.0),
                    TextColor(palette::CANDLE),
                    Node {
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(body).add_child(title);
            if !text.is_empty() {
                let font = tf(fonts, 11.5);
                let label = commands
                    .spawn((
                        Text::default(),
                        font.clone(),
                        TextColor(palette::DIALOG_INK),
                        Node {
                            flex_shrink: 0.0,
                            ..default()
                        },
                        Pickable::IGNORE,
                        ChildOf(body),
                    ))
                    .id();
                crate::manaui::spawn_inline_spans(
                    commands,
                    fonts,
                    label,
                    &text,
                    &font,
                    palette::DIALOG_INK,
                );
            }
        }
    }
}

fn describe(key: TriggerKey, lang: Lang, texts: Option<&CardTexts>) -> (String, String) {
    let (name, index, words) = match key {
        TriggerKey::Card(ability) => {
            let card = ability.card;
            let def = baylee_cards::by_index(card);
            // A saved key has no face. A sentence is safe only when the
            // printing maps that trigger to exactly one possible face.
            let mut lines = def
                .into_iter()
                .flat_map(|def| 0..def.faces.len())
                .filter_map(|face| {
                    let line = baylee_cards::lines::ability_line(card, face, ability.index)?;
                    Some(baylee_view::StackText {
                        face: u8::try_from(face).ok()?,
                        line: line.line,
                        of: line.of,
                    })
                });
            let line = lines.next().filter(|_| lines.next().is_none());
            let face = line.as_ref().map_or(0, |row| row.face);
            let name = texts
                .and_then(|catalog| catalog.face(card, face))
                .map(|entry| entry.name)
                .or_else(|| Some(def?.faces.get(usize::from(face))?.name.to_owned()));
            let text = line.and_then(|row| cardtext::sentence(texts, card, row));
            (name, ability.index, text)
        }
        TriggerKey::Token { token, index } => {
            let name = crate::itemart::identity::run_token(token)
                .map(|goods| crate::towerui::words::name(goods, lang))
                .or_else(|| crate::tokenart::name(token).map(str::to_owned));
            (name, index, cardtext::token_sentence_in(token, index, lang))
        }
    };
    let title = name.map_or_else(
        || key.to_string(),
        |name| format!("{name} · #{}", u64::from(index) + 1),
    );
    let words = words.map_or_else(String::new, |blocks| cardtext::join_rules(&blocks));
    (title, words)
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::ids::AbilityRef;

    #[test]
    fn pair_page_is_newest_first_and_handles_deleted_entries_and_unknown_tokens() {
        let key = |name| {
            TriggerKey::Card(AbilityRef::new(
                baylee_cards::decks::by_name(name).unwrap(),
                0,
            ))
        };
        let a = key("Elvish Visionary");
        let b = key("Soul Warden");
        let mut memory = TriggerMemory::default();
        assert!(Pair::read(&memory, 0, 0).is_none());
        memory.learn(&[Some(a), Some(b)], &[Some(b), Some(a)]);
        let pair = Pair::read(&memory, 127, 0).unwrap();
        assert_eq!((pair.first, pair.then, pair.at), (b, a, 0));
        assert!(
            describe(a, Lang::En, None)
                .0
                .starts_with("Elvish Visionary")
        );
        let unknown = TriggerKey::Token {
            token: u16::MAX,
            index: u32::MAX,
        };
        assert_eq!(describe(unknown, Lang::En, None).1, "");
    }
}
