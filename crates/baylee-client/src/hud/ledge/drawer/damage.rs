//! The current combat-damage share and the destination of trample damage.
use super::{
    Duel, Feel, Lang, Phrase, PromptAction, PromptButton, UiFonts, palette, stepper,
    target_seat_name, tf, tf_bold,
};
use baylee_client_core::interaction::DecisionId;
use baylee_core::ids::Defender;
use baylee_engine::choice::{NumberPrompt, Pending};
use bevy::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Share {
    name: String,
    stats: Option<String>,
    position: u8,
    count: u8,
    available: u32,
    chosen: u32,
    min: u32,
    max: u32,
    lethal: Option<u32>,
    trample: Option<String>,
    trample_lethal: Option<u32>,
}

impl Share {
    pub(super) fn read(
        duel: &Duel,
        lang: Lang,
        texts: &crate::cardtext::CardTexts,
    ) -> Option<Self> {
        let view = duel.view.as_ref()?;
        let interaction = duel.interaction.as_ref()?;
        let Pending::ChooseNumber {
            min,
            max,
            reason:
                NumberPrompt::CombatDamage {
                    source,
                    recipient,
                    index,
                    of,
                    left,
                    lethal,
                },
            ..
        } = *interaction.pending()
        else {
            return None;
        };
        let creature = view.object(recipient);
        let name = creature.map_or_else(
            || Phrase::CombatShareRecipient.text(lang).into(),
            |creature| crate::face::name_of(creature, view, texts),
        );
        let stats = creature
            .and_then(|creature| Some(format!("{}/{}", creature.power?, creature.toughness?)));
        let threshold = lethal.or_else(|| view.combat_lethal(source, recipient));
        let trample = lethal.and_then(|_| {
            let aim = view
                .combat
                .attackers
                .iter()
                .find(|attacker| attacker.creature == source)?
                .defending;
            match aim {
                Defender::Player(player) => Some(target_seat_name(duel, lang, player)),
                Defender::Planeswalker(card) | Defender::Battle(card) => view
                    .object(card)
                    .map(|card| crate::face::name_of(card, view, texts)),
            }
        });
        Some(Self {
            name,
            stats,
            position: index.saturating_add(1),
            count: of,
            available: left,
            chosen: interaction.number(),
            min,
            max,
            lethal: threshold,
            trample,
            trample_lethal: lethal,
        })
    }

    fn remainder(&self, lang: Lang) -> String {
        let left = self.available.saturating_sub(self.chosen);
        match self.trample_lethal {
            Some(lethal) if self.chosen < lethal => {
                Phrase::CombatShareTrampleBlocked.text(lang).into()
            }
            Some(_) if self.position == self.count => {
                Phrase::CombatShareTrampleExact.fill(lang, &[&left.to_string()])
            }
            Some(_) => Phrase::CombatShareTramplePending.text(lang).into(),
            None => Phrase::CombatShareRemaining.fill(lang, &[&left.to_string()]),
        }
    }
}

#[allow(clippy::too_many_lines)] // the visual order of one decision sheet
pub(super) fn body(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    share: &Share,
    decision_id: Option<DecisionId>,
) -> Entity {
    let panel = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(7),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(panel).with_children(|panel| {
        panel
            .spawn((
                Node {
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: px(8),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                label(
                    row,
                    fonts,
                    &Phrase::CombatShareProgress.fill(
                        lang,
                        &[&share.position.to_string(), &share.count.to_string()],
                    ),
                    12.,
                    palette::MUTED,
                );
                label(
                    row,
                    fonts,
                    &Phrase::CombatSharePool.fill(lang, &[&share.available.to_string()]),
                    12.,
                    palette::CANDLE,
                );
            });
        panel
            .spawn((
                Node {
                    height: px(3),
                    border_radius: BorderRadius::all(px(2)),
                    ..default()
                },
                BackgroundColor(palette::DIALOG_LINE),
                Pickable::IGNORE,
            ))
            .with_children(|bar| {
                let progress = f32::from(share.position) / f32::from(share.count.max(1));
                bar.spawn((
                    Node {
                        width: percent((progress * 100.).min(100.)),
                        height: percent(100),
                        border_radius: BorderRadius::all(px(2)),
                        ..default()
                    },
                    BackgroundColor(palette::CANDLE),
                    Pickable::IGNORE,
                ));
            });
        panel.spawn(plate(palette::CANDLE)).with_children(|row| {
            row.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    min_width: px(0),
                    row_gap: px(2),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|words| {
                label(words, fonts, &share.name, 17., palette::DOCK_INK);
                if let Some(lethal) = share.lethal {
                    label(
                        words,
                        fonts,
                        &Phrase::CombatShareLethal.fill(lang, &[&lethal.to_string()]),
                        12.,
                        palette::MUTED,
                    );
                }
            });
            if let Some(stats) = &share.stats {
                label(row, fonts, stats, 14., palette::CANDLE);
            }
        });
    });
    let number = stepper(commands, fonts, share.chosen, decision_id);
    let controls = commands
        .spawn((
            Node {
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(6),
                row_gap: px(5),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(number)
        .id();
    commands.entity(controls).with_children(|controls| {
        controls
            .spawn((
                Node {
                    column_gap: px(5),
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: px(4),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|buttons| presets(buttons, fonts, share, lang, decision_id));
    });
    commands
        .entity(panel)
        .add_child(controls)
        .with_children(|panel| {
            panel
                .spawn(plate(if share.trample.is_some() {
                    palette::CANDLE
                } else {
                    palette::DIALOG_LINE
                }))
                .with_children(|row| {
                    if let Some(destination) = &share.trample {
                        label(
                            row,
                            fonts,
                            &Phrase::CombatShareTrampleTarget.fill(lang, &[destination]),
                            13.,
                            palette::CANDLE,
                        );
                    }
                    label(row, fonts, &share.remainder(lang), 12., palette::DOCK_INK);
                });
        });
    panel
}

fn plate(accent: Color) -> impl Bundle {
    (
        Node {
            width: percent(100),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(8),
            row_gap: px(3),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            padding: UiRect::axes(px(10), px(6)),
            ..default()
        },
        BackgroundColor(palette::DOCK_GROUND),
        BorderColor::all(accent.with_alpha(0.55)),
        Pickable::IGNORE,
    )
}

fn label(row: &mut ChildSpawnerCommands, fonts: &UiFonts, words: &str, size: f32, ink: Color) {
    row.spawn((
        Text::new(words),
        if size >= 13. {
            tf_bold(fonts, size)
        } else {
            tf(fonts, size)
        },
        TextColor(ink),
        Pickable::IGNORE,
    ));
}

fn presets(
    row: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    share: &Share,
    lang: Lang,
    decision_id: Option<DecisionId>,
) {
    let lethal = share.lethal.filter(|n| (share.min..=share.max).contains(n));
    let values = [
        (
            Some(share.min).filter(|n| Some(*n) != lethal),
            Phrase::CombatShareMinimum,
        ),
        (lethal, Phrase::CombatShareLethal),
        (
            Some(share.max).filter(|n| *n != share.min && Some(*n) != lethal),
            Phrase::CombatShareAll,
        ),
    ];
    for (value, word) in values {
        let Some(value) = value else { continue };
        let edge = if value == share.chosen {
            palette::CANDLE
        } else {
            palette::DIALOG_LINE
        };
        row.spawn((
            PromptButton {
                decision_id,
                action: PromptAction::DamageAmount(value),
            },
            Node {
                min_height: px(30),
                align_items: AlignItems::Center,
                padding: UiRect::axes(px(9), px(3)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(6)),
                ..default()
            },
            BackgroundColor(palette::DOCK_GROUND),
            BorderColor::all(edge),
            Feel::new(palette::DOCK_GROUND),
        ))
        .with_children(|button| {
            label(
                button,
                fonts,
                &word.fill(lang, &[&value.to_string()]),
                12.,
                palette::DOCK_INK,
            );
        });
    }
}
