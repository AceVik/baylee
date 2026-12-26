//! The countdown to a maintenance the gateway announced: one small plate at
//! the top, in the lobby and at a table, for as long as the gateway lists it.
//! It says the time and asks nothing; what the maintenance is about stood in
//! the lane.

use super::card::WRENCH;
use super::{Notices, Place, TABLE_Z};
use crate::hud::UiFonts;
use crate::lobby::LobbyState;
use crate::shellkit::controls::Kit;
use crate::shellkit::{ShellMetrics, px_fixed, tokens};
use baylee_client_core::i18n::Lang;
use baylee_client_core::lobby::heard::Maintenance;
use baylee_client_kit::fonts::{icon_tf, tf_bold};
use baylee_client_kit::glass;
use bevy::prelude::*;
use bevy::text::{FontFeatureTag, FontFeatures};
use bevy::ui::percent;

/// The plate.
#[derive(Component)]
pub(super) struct Countdown;

/// Its words, which alone change with the seconds.
#[derive(Component)]
pub(super) struct Left;

/// How much is left, said for the player.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Drawn {
    now: bool,
    lang: Lang,
    m: ShellMetrics,
    at_table: bool,
}

#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn draw(
    mut commands: Commands,
    lobby: Option<Res<LobbyState>>,
    notices: Res<Notices>,
    fonts: Option<Res<UiFonts>>,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    input: Option<Res<crate::shellkit::InputClass>>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    plates: Query<Entity, With<Countdown>>,
    mut left: Query<&mut Text, With<Left>>,
    mut drawn: Local<Option<Drawn>>,
) {
    let next = lobby
        .as_deref()
        .and_then(|state| state.lobby.maintenance(crate::wallclock::unix()));
    let (Some(next), Some(fonts)) = (next, fonts) else {
        if drawn.take().is_some() {
            for plate in &plates {
                commands.entity(plate).try_despawn();
            }
        }
        return;
    };
    let lang = lobby
        .as_deref()
        .map_or(Lang::En, |state| state.lobby.lang());
    let now = Drawn {
        now: next == Maintenance::Now,
        lang,
        m: crate::update::overlay_metrics(
            windows.iter().next(),
            ui.as_deref(),
            settings.as_deref(),
            input.as_deref(),
        ),
        at_table: notices.place == Place::Table,
    };
    let said = next.said(lang);
    if drawn.as_ref() == Some(&now)
        && let Ok(mut text) = left.single_mut()
    {
        if text.0 != said {
            text.0 = said;
        }
        return;
    }
    for plate in &plates {
        commands.entity(plate).try_despawn();
    }
    let kit = Kit {
        fonts: &fonts,
        m: now.m,
        language: lang,
    };
    spawn(&mut commands, kit, &now, said);
    *drawn = Some(now);
}

fn spawn(commands: &mut Commands, kit: Kit, now: &Drawn, said: String) {
    let ink = if now.now {
        tokens::DANGER
    } else {
        tokens::GOLD
    };
    let row = commands
        .spawn((
            Countdown,
            Node {
                position_type: PositionType::Absolute,
                top: px_fixed(if now.at_table { 0.0 } else { kit.m.body * 0.5 }),
                left: px_fixed(0.0),
                width: percent(100),
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(if now.at_table {
                TABLE_Z
            } else {
                tokens::z::TOAST
            }),
            Pickable::IGNORE,
        ))
        .id();
    let plate = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(7.0),
                padding: UiRect::axes(kit.m.px(12.0), kit.m.px(4.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(kit.m.px(14.0)),
                ..default()
            },
            glass::pane_of(kit.look(), glass::Density::Solid),
            Pickable::IGNORE,
        ))
        .insert(BorderColor::all(ink.with_alpha(0.6)))
        .with_children(|plate| {
            plate.spawn((
                Text::new(WRENCH.to_string()),
                icon_tf(kit.fonts, kit.m.small),
                TextColor(ink),
                Pickable::IGNORE,
            ));
            plate.spawn((
                Left,
                Text::new(said),
                // Digits of one width, or the plate trembles with the seconds.
                TextFont {
                    font_features: FontFeatures::builder()
                        .enable(FontFeatureTag::LINING_FIGURES)
                        .enable(FontFeatureTag::TABULAR_FIGURES)
                        .build(),
                    ..tf_bold(kit.fonts, kit.m.small)
                },
                TextColor(kit.look().ink),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ));
        })
        .id();
    commands.entity(row).add_child(plate);
}
