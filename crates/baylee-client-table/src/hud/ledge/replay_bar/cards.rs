//! A paged review of this seat's plays through the paused playhead.

use super::{
    BRASS, BarAsk, BarLook, Chip, Command, Duel, Feel, Lang, ReplayAsk, ReplayPhrase, ReplayStatus,
    UiButton, UiFonts, asks_on_click, chip, icon_tf, palette, picker, round, tf,
};
use crate::cardtext::CardTexts;
use baylee_client_core::card_face::shown_name;
use baylee_client_core::replay::cards::{CardPlay, CardPlays};
use baylee_client_kit::elide::ElideText;
use bevy::prelude::*;

const PAGE: usize = 6;

/// Only an open sheet depends on the playhead or translated card names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Review {
    Hidden,
    Closed,
    Open {
        page: usize,
        step: usize,
        names: u64,
    },
}

impl Review {
    pub(super) fn of(
        status: &ReplayStatus,
        page: Option<usize>,
        texts: Option<&CardTexts>,
    ) -> Self {
        if !status.can_review_cards() {
            Self::Hidden
        } else if let Some(page) = page {
            Self::Open {
                page,
                step: status.step,
                names: texts.map_or(0, CardTexts::generation),
            }
        } else {
            Self::Closed
        }
    }

    pub(super) fn button(
        self,
        commands: &mut Commands,
        fonts: &UiFonts,
        lang: Lang,
    ) -> Option<Entity> {
        (self != Self::Hidden).then(|| {
            chip(
                commands,
                fonts,
                Chip {
                    icon: '\u{f201}',
                    words: "",
                    chevron: None,
                    on: matches!(self, Self::Open { .. }),
                    hint: ReplayPhrase::CardPlaysHint.text(lang),
                },
                BarAsk::ToggleCards,
            )
        })
    }
}

pub(super) fn draw(
    commands: &mut Commands,
    fonts: &UiFonts,
    look: &BarLook,
    duel: &Duel,
    texts: Option<&CardTexts>,
    requested: usize,
) {
    let Some(status) = &duel.replay else { return };
    let Some(timeline) = &status.timeline else {
        return;
    };
    let sample = CardPlays::through(&timeline.0, status.step, look.viewer, duel.log.entries());
    let lang = look.lang;
    let panel = picker::panel(commands, look, 334.0);
    let total = ReplayPhrase::CardPlaysTotal.fill(
        lang,
        &[&sample.casts.to_string(), &sample.lands.to_string()],
    );
    commands.entity(panel).with_children(|column| {
        column
            .spawn((
                Node {
                    width: px(322.0),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(8.0), px(5.0)),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|head| {
                head.spawn((
                    Text::new(ReplayPhrase::CardPlays.text(lang)),
                    tf(fonts, 14.0),
                    TextColor(palette::DIALOG_INK),
                    Pickable::IGNORE,
                ));
                head.spawn((
                    Text::new(total),
                    tf(fonts, 13.0),
                    TextColor(BRASS),
                    Pickable::IGNORE,
                ));
            });
        let note = if sample.rows.is_empty() {
            ReplayPhrase::CardPlaysEmpty
        } else {
            ReplayPhrase::CardPlaysHint
        };
        column.spawn((
            Text::new(note.text(lang)),
            tf(fonts, 12.0),
            TextColor(palette::LEDGE_SOFT),
            Node {
                max_width: px(306.0),
                margin: UiRect::new(px(8.0), px(8.0), px(0.0), px(6.0)),
                ..default()
            },
            Pickable::IGNORE,
        ));
    });
    let pages = sample.rows.len().div_ceil(PAGE);
    let page = requested.min(pages.saturating_sub(1));
    for play in sample.rows.iter().skip(page * PAGE).take(PAGE) {
        let text = texts.and_then(|texts| texts.face(play.index, play.face));
        let name = shown_name(play.name, text.as_ref());
        let button = row(commands, fonts, lang, name, play);
        commands.entity(panel).add_child(button);
    }
    if pages > 1 {
        let controls = pager(commands, fonts, lang, page, pages);
        commands.entity(panel).add_child(controls);
    }
}

fn row(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    name: &str,
    play: &CardPlay<'_>,
) -> Entity {
    let turn = ReplayPhrase::TurnShort.fill(lang, &[&play.turn.to_string()]);
    let (kind, ink) = if play.land {
        ("\u{f6fc}", BRASS)
    } else {
        ("\u{f0e7}", Color::srgb(0.45, 0.78, 0.96))
    };
    commands
        .spawn((
            UiButton,
            Node {
                width: px(322.0),
                height: px(34.0),
                padding: UiRect::horizontal(px(8.0)),
                column_gap: px(8.0),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(6.0)),
                ..default()
            },
            BackgroundColor(palette::DIALOG_LIT),
            Feel::tinting_to(palette::DIALOG_LIT, palette::PANEL_HOT),
            crate::hud::Hint(ReplayPhrase::CardPlaysJump.fill(lang, &[name])),
        ))
        .observe(asks_on_click(BarAsk::Host(ReplayAsk::Transport(
            Command::Seek(play.step),
        ))))
        .with_children(|row| {
            row.spawn((
                Text::new(kind),
                icon_tf(fonts, 12.0),
                TextColor(ink),
                Node {
                    width: px(15.0),
                    ..default()
                },
                Pickable::IGNORE,
            ));
            row.spawn((
                Text::new(format!("{}×", play.count)),
                tf(fonts, 13.0),
                TextColor(ink),
                Node {
                    min_width: px(24.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ));
            row.spawn((
                Text::new(name),
                ElideText::new(name),
                tf(fonts, 13.0),
                TextColor(palette::DIALOG_INK),
                TextLayout::no_wrap(),
                Node {
                    min_width: px(0.0),
                    flex_grow: 1.0,
                    overflow: Overflow::clip(),
                    ..default()
                },
                Pickable::IGNORE,
            ));
            row.spawn((
                Text::new(turn),
                tf(fonts, 12.0),
                TextColor(palette::LEDGE_SOFT),
                TextLayout::no_wrap(),
                Node {
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ));
            row.spawn((
                Text::new("\u{f2ea}"),
                icon_tf(fonts, 11.0),
                TextColor(palette::LEDGE_SOFT),
                Pickable::IGNORE,
            ));
        })
        .id()
}

fn pager(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    page: usize,
    pages: usize,
) -> Entity {
    let back = round(
        commands,
        fonts,
        '\u{f053}',
        false,
        ReplayPhrase::CardPlaysPrev.text(lang),
        BarAsk::CardPage((page + pages - 1) % pages),
    );
    let next = round(
        commands,
        fonts,
        '\u{f054}',
        false,
        ReplayPhrase::CardPlaysNext.text(lang),
        BarAsk::CardPage((page + 1) % pages),
    );
    let count = commands
        .spawn((
            Text::new(format!("{} / {pages}", page + 1)),
            tf(fonts, 12.0),
            TextColor(palette::DIALOG_INK),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .spawn((
            Node {
                width: percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(12.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[back, count, next])
        .id()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud::replay_bar::ReplayAsks;
    use crate::ui_button::testing;
    use baylee_core::ids::CardIndex;

    #[test]
    fn card_plays_route_paging_and_seeking_through_replay_controls() {
        let mut app = testing::app();
        app.init_resource::<ReplayAsks>();
        let fonts = UiFonts::default();
        let play = CardPlay {
            index: CardIndex::new(1),
            face: 0,
            name: "Test card",
            land: false,
            count: 4,
            step: 17,
            turn: 8,
        };
        let button = row(
            &mut app.world_mut().commands(),
            &fonts,
            Lang::En,
            play.name,
            &play,
        );
        let pages = pager(&mut app.world_mut().commands(), &fonts, Lang::En, 0, 3);
        app.world_mut().flush();
        let back = app.world().get::<Children>(pages).unwrap()[0];
        let next = app.world().get::<Children>(pages).unwrap()[2];
        testing::click(&mut app, back);
        testing::click(&mut app, next);
        testing::click(&mut app, button);
        assert_eq!(
            app.world().resource::<ReplayAsks>().0,
            [
                BarAsk::CardPage(2),
                BarAsk::CardPage(1),
                BarAsk::Host(ReplayAsk::Transport(Command::Seek(17))),
            ]
        );
    }
}
