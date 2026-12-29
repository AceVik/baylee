//! Whose board a phone shows. A table that shows one board at a time
//! ([`crate::boards`]) says the name of another's as it goes there, and
//! while it is away the reader's own plate tells what is ready at home: the
//! lands and the creatures that stand untapped.

use super::{UiFonts, glyph, palette, tf, tf_bold};
use crate::shellkit::phone;
use crate::{Duel, boards};
use baylee_client_core::i18n::Lang;
use baylee_core::ids::PlayerId;
use baylee_core::types::TypeSet;
use baylee_view::PlayerView;
use bevy::prelude::*;

/// How long the name stands, and its last part, in which it fades.
const STANDS: f32 = 1.8;
const FADES: f32 = 0.4;
/// Over the felt, under every panel.
const OVER_THE_FELT: i32 = 5;

/// The name of the board just shown.
#[derive(Component)]
pub struct Whose {
    age: f32,
}

/// Beside the reader's own plate, while another board is shown: what stands
/// ready on their own.
#[derive(Component)]
pub struct Ready;

/// One of its two numbers: the lands, else the creatures.
#[derive(Component)]
pub struct ReadyCount {
    lands: bool,
}

/// The untapped lands and creatures of the reader.
#[must_use]
pub fn ready(view: &PlayerView) -> (usize, usize) {
    let mut ready = (0, 0);
    for object in &view.battlefield {
        if object.controller != view.seat || object.status.is_tapped() {
            continue;
        }
        if object.types.contains(TypeSet::CREATURE) {
            ready.1 += 1;
        } else if object.types.contains(TypeSet::LAND) {
            ready.0 += 1;
        }
    }
    ready
}

/// Spawns [`Ready`] beside the plate it becomes a child of.
pub(super) fn beside_the_plate(commands: &mut Commands, fonts: &UiFonts, step: f32) -> Entity {
    let size = 11.0 * step;
    let tag = commands
        .spawn((
            Ready,
            Node {
                position_type: PositionType::Absolute,
                left: percent(100),
                top: px(3),
                height: px(phone::PLATE_H * step - 8.0),
                margin: UiRect::left(px(phone::GAP)),
                padding: UiRect::horizontal(px(5)),
                column_gap: px(3),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(6)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(palette::DIALOG),
            Pickable::IGNORE,
        ))
        .id();
    for lands in [true, false] {
        let mark = if lands {
            // A generic mana's disc.
            commands
                .spawn((
                    Node {
                        width: px(9.0 * step),
                        height: px(9.0 * step),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(palette::DIALOG_SOFT),
                    Pickable::IGNORE,
                ))
                .id()
        } else {
            commands
                .spawn((
                    Text::new(glyph::SHIELD.to_string()),
                    super::icon_tf(fonts, 9.0 * step),
                    TextColor(palette::DIALOG_SOFT),
                    Pickable::IGNORE,
                ))
                .id()
        };
        let count = commands
            .spawn((
                ReadyCount { lands },
                Text::default(),
                tf_bold(fonts, size),
                TextColor(palette::DIALOG_INK),
                TextLayout::linebreak(bevy::text::LineBreak::NoWrap),
                Node {
                    margin: UiRect::right(px(if lands { 4.0 } else { 0.0 })),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(tag).add_children(&[mark, count]);
    }
    tag
}

/// Keeps [`Ready`] true, and hidden at home.
pub fn count_what_is_ready(
    duel: Res<Duel>,
    fresh: Query<(), Added<Ready>>,
    mut tags: Query<&mut Node, With<Ready>>,
    mut counts: Query<(&ReadyCount, &mut Text)>,
) {
    let stirred = duel.is_changed() || !fresh.is_empty();
    if tags.is_empty() || !stirred {
        return;
    }
    // Beside the other's board in a fight stands my own.
    let away = boards::one_at_a_time(&duel) && duel.camera_visit().is_some();
    let ready = duel.view.as_ref().filter(|_| away).map(ready);
    let display = if ready.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut tags {
        if node.display != display {
            node.display = display;
        }
    }
    let Some((lands, creatures)) = ready else {
        return;
    };
    for (count, mut text) in &mut counts {
        let says = if count.lands { lands } else { creatures }.to_string();
        if text.0 != says {
            text.0 = says;
        }
    }
}

/// Says whose board it is as the table goes to another one, and lets the
/// name fade.
#[allow(clippy::too_many_arguments)] // one sign: what it reads and what it writes
pub fn say_whose_board(
    mut commands: Commands,
    time: Res<Time>,
    duel: Res<Duel>,
    fonts: Option<Res<UiFonts>>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    banner: Query<(), With<super::spectators::SpectatorBanner>>,
    mut was: Local<Option<PlayerId>>,
    mut signs: Query<(Entity, &mut Whose, &mut BackgroundColor, &Children)>,
    mut inks: Query<&mut TextColor>,
) {
    let shown = boards::shown(&duel);
    if shown != *was {
        *was = shown;
        for (sign, ..) in &signs {
            commands.entity(sign).try_despawn();
        }
        if let (Some(player), Some(fonts)) = (shown, fonts) {
            let lang = settings.map_or(Lang::En, |s| Lang::of(&s.lang));
            let role = super::seatbar::role_of(&duel, player);
            let statics = duel.statics.as_ref();
            let name = super::seatbar::called(lang, duel.reader(), statics, player, role);
            // A watcher has a line of its own up there.
            let under = if banner.is_empty() {
                0.0
            } else {
                phone::PLATE_H + phone::GAP
            };
            sign(&mut commands, &fonts, &name, phone::TOP + under);
        }
        return;
    }
    for (entity, mut whose, mut ground, words) in &mut signs {
        whose.age += time.delta_secs();
        if whose.age >= STANDS {
            commands.entity(entity).try_despawn();
            continue;
        }
        let left = ((STANDS - whose.age) / FADES).min(1.0);
        if left < 1.0 {
            ground.0 = palette::DIALOG.with_alpha(palette::DIALOG.alpha() * left);
            for &word in words {
                if let Ok(mut ink) = inks.get_mut(word) {
                    ink.0 = palette::DIALOG_INK.with_alpha(left);
                }
            }
        }
    }
}

fn sign(commands: &mut Commands, fonts: &UiFonts, name: &str, top: f32) {
    commands.spawn((
        Whose { age: 0.0 },
        Node {
            position_type: PositionType::Absolute,
            top: px(top),
            left: percent(50),
            height: px(phone::PLATE_H),
            padding: UiRect::horizontal(px(14)),
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        // By its middle, however long the name is.
        UiTransform {
            translation: Val2::new(percent(-50), px(0)),
            ..default()
        },
        BackgroundColor(palette::DIALOG),
        GlobalZIndex(OVER_THE_FELT),
        Pickable::IGNORE,
        children![(
            Text::new(name.to_string()),
            tf(fonts, 14.0),
            TextColor(palette::DIALOG_INK),
            TextLayout::linebreak(bevy::text::LineBreak::NoWrap),
            Pickable::IGNORE,
        )],
    ));
}
