//! The desk's AI-player pieces
//! (`docs/history/2026-12-30-proposals/ai-players.md` §"Joining a search"):
//! the compact "Human players only" switch, the fill-in countdown, and the
//! badge of an AI opponent a match found or a result names.
//!
//! **Nothing jumps.** The countdown's room stands from the search's first
//! second ([`fill_in_slot`]); [`animate`] writes into it in place, fading it
//! in for the countdown's last fifteen seconds and out before it would say
//! zero, from the clock rather than from a component, so a redrawn desk
//! carries on where the last one stood.
use super::{Action, Kit, LobbyState, ORDER, Phrase, Press, Weight, controls, parts, tokens};
use crate::ambience::{ClickPulse, Feel, FeelBorder};
use crate::hud::{glyph, icon_tf, tf, tf_bold};
use crate::lobby::hint::HoverHint;
use crate::shellkit::{Role, controls::Live, focus::Stop, px_fixed};
use baylee_client_core::aiplayers::{AiBadge, AiOpponents, FillIn, Opponents};
use bevy::prelude::*;

/// Marker on the compact "Human players only" switch control on the Ranked desk.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct HumanOnlySwitch {
    pub(crate) on: bool,
}

/// Compact single Switch / Checkbox for opponent matching:
/// - Checked / ON (`Opponents::People`): `"Nur gegen menschliche Spieler"` / `"Human players only"`
/// - Unchecked / OFF (`Opponents::Any`): allows human opponents and AI fill-in.
///
/// Clicking anywhere on the row toggles directly and shows the full policy
/// nuance in its [`HoverHint`] tooltip without consuming extra vertical lines.
pub(super) fn opponents(commands: &mut Commands, parent: Entity, kit: Kit, chosen: Opponents) {
    let lang = kit.lang();
    let chosen = chosen.normalize();
    let human_only = chosen == Opponents::People;
    let next_choice = if human_only {
        Opponents::Any
    } else {
        Opponents::People
    };

    let rest_bg = if human_only {
        tokens::ACCENT.with_alpha(0.11)
    } else {
        tokens::CONTROL.with_alpha(0.42)
    };
    let hot_bg = if human_only {
        tokens::ACCENT.with_alpha(0.19)
    } else {
        tokens::CONTROL.with_alpha(0.68)
    };
    let rest_rim = if human_only {
        tokens::ACCENT.with_alpha(0.48)
    } else {
        tokens::BORDER.with_alpha(0.55)
    };

    let tooltip = format!(
        "{}\n{}",
        chosen.title().text(lang),
        chosen.meaning().text(lang)
    );

    let row = commands
        .spawn((
            Role::Toggle,
            HumanOnlySwitch { on: human_only },
            Node {
                width: Val::Percent(100.0),
                min_height: kit.m.px(34.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(9.0),
                padding: UiRect::axes(kit.m.px(10.0), kit.m.px(6.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(8.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(rest_bg),
            BorderColor::all(rest_rim),
            Feel::tinting_to(rest_bg, hot_bg),
            FeelBorder {
                rest: rest_rim,
                hot: tokens::ACCENT.with_alpha(0.85),
                press: tokens::ACCENT.with_alpha(0.55),
            },
            ClickPulse::secondary(&crate::shellkit::look::TAVERN),
            HoverHint(tooltip),
            Press::Ranked(Action::Opponents(next_choice)),
            Stop::new(ORDER.name, "opponents"),
            crate::shellkit::focus::Current(human_only),
        ))
        .id();

    let track = spawn_switch_track(commands, human_only);

    let title = commands
        .spawn((
            Text::new(Phrase::RankedHumanOnly.text(lang)),
            tf_bold(kit.fonts, kit.m.small * 0.94),
            TextColor(if human_only {
                tokens::INK
            } else {
                tokens::INK.with_alpha(0.82)
            }),
            Node {
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: Val::Px(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    let info_icon = commands
        .spawn((
            Text::new(if human_only {
                glyph::PERSON.to_string()
            } else {
                glyph::HOUSE.to_string()
            }),
            icon_tf(kit.fonts, kit.m.small * 0.86),
            TextColor(if human_only {
                tokens::ACCENT
            } else {
                tokens::MUTED
            }),
            Pickable::IGNORE,
        ))
        .id();

    commands
        .entity(row)
        .add_children(&[track, title, info_icon]);
    let consequence = consequence(commands, kit, chosen);
    commands.entity(parent).add_children(&[row, consequence]);
}

/// What the choice lets in, said under the switch and not only on hover:
/// with it off, AIs and language models may play this seat, and a model's
/// provider receives the game's moves (QA 06.12.2026, #3).
fn consequence(commands: &mut Commands, kit: Kit, chosen: Opponents) -> Entity {
    commands
        .spawn((
            HumanOnlyConsequence,
            Text::new(chosen.meaning().text(kit.lang())),
            tf(kit.fonts, kit.m.small * 0.84),
            TextColor(tokens::MUTED),
            // Never pressed by a short desk: a line squeezed under its text
            // draws that text over the next one (QA 07.12.2026, the switch
            // over the search's status at 150 %).
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::horizontal(kit.m.px(10.0)),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// Marker on the line under the switch that says what its choice lets in.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct HumanOnlyConsequence;

fn spawn_switch_track(commands: &mut Commands, human_only: bool) -> Entity {
    let track_w = 34.0_f32;
    let track_h = 19.0_f32;
    let knob_d = 13.0_f32;
    let knob_left = if human_only {
        track_w - knob_d - 3.5
    } else {
        2.5
    };
    let track = commands
        .spawn((
            Node {
                width: px_fixed(track_w),
                height: px_fixed(track_h),
                flex_shrink: 0.0,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(if human_only {
                tokens::ACCENT.with_alpha(0.82)
            } else {
                tokens::PANEL.with_alpha(0.85)
            }),
            BorderColor::all(if human_only {
                tokens::ACCENT
            } else {
                tokens::BORDER
            }),
            Pickable::IGNORE,
        ))
        .id();
    let knob = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(knob_left),
                top: px_fixed(2.0),
                width: px_fixed(knob_d),
                height: px_fixed(knob_d),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(if human_only {
                tokens::INK
            } else {
                tokens::MUTED
            }),
            BoxShadow(vec![ShadowStyle {
                color: Color::srgba(0.0, 0.0, 0.0, 0.35),
                x_offset: px_fixed(0.0),
                y_offset: px_fixed(1.0),
                spread_radius: px_fixed(0.0),
                blur_radius: px_fixed(2.0),
            }]),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(track).add_child(knob);
    track
}

/// The fill-in countdown's room on a waiting search: the robot, "AI
/// opponent in 0:12", the kind the search accepts, and a one-click People
/// only. Hidden but standing until the countdown begins.
#[derive(Component)]
pub(super) struct FillInSlot;

/// The countdown's words.
#[derive(Component)]
pub(super) struct FillInWords;

/// The kind the search accepts, after the words.
#[derive(Component)]
pub(super) struct FillInKind;

/// A text's own ink in the countdown, which the fade scales.
#[derive(Component, Clone, Copy)]
pub(super) struct FadeInk(Color);

pub(super) fn fill_in_slot(commands: &mut Commands, parent: Entity, kit: Kit) {
    let lang = kit.lang();
    let slot = commands
        .spawn((
            FillInSlot,
            Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(6.0),
                min_height: Val::Px(kit.m.hit),
                flex_shrink: 0.,
                flex_wrap: FlexWrap::Wrap,
                row_gap: kit.m.px(3.),
                ..default()
            },
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(slot);
    let mark = commands
        .spawn((
            Text::new(glyph::HOUSE.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.small),
            TextColor(tokens::ACCENT),
            FadeInk(tokens::ACCENT),
            Pickable::IGNORE,
        ))
        .id();
    let words = commands
        .spawn((
            FillInWords,
            Text::new(""),
            counting_bold(kit),
            TextColor(tokens::ACCENT),
            FadeInk(tokens::ACCENT),
            Pickable::IGNORE,
        ))
        .id();
    let kind = commands
        .spawn((
            FillInKind,
            Text::new(""),
            crate::hud::tf(kit.fonts, kit.m.small),
            TextColor(tokens::MUTED),
            FadeInk(tokens::MUTED),
            Pickable::IGNORE,
        ))
        .id();
    let details = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.,
                flex_basis: kit.m.px(126.),
                min_width: px_fixed(0.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[words, kind])
        .id();
    let people = controls::button_compact(
        commands,
        kit,
        Some(glyph::PERSON),
        Opponents::People.title().text(lang),
        Weight::Ghost,
        Live::Yes,
        Press::Ranked(Action::PeopleOnly),
    );
    commands.entity(slot).add_children(&[mark, details, people]);
}

/// The opponent of a match found ("Opponent") or a result ("Against"): its
/// handle as Central's participants name it and, for an AI, its badge beside
/// the handle. Before the handle has come, an AI's badge stands alone; with
/// neither, nothing is drawn.
pub(super) fn opponent_line(
    commands: &mut Commands,
    parent: Entity,
    kit: Kit,
    caption: Phrase,
    (name, badge): (Option<&str>, Option<&AiBadge>),
) {
    if name.is_none() && badge.is_none() {
        return;
    }
    let lang = kit.lang();
    let row = parts::row(commands, kit, false);
    commands.entity(row).entry::<Node>().and_modify(|mut n| {
        n.min_width = Val::Px(0.0);
        n.max_width = Val::Percent(100.0);
    });
    let words = parts::line(
        commands,
        kit,
        caption.text(lang),
        kit.m.small,
        tokens::MUTED,
    );
    commands.entity(row).add_child(words);
    match (name, badge) {
        (Some(name), Some(badge)) => {
            crate::aibadge::named(commands, row, kit, name, kit.m.small, badge, true);
        }
        (Some(name), None) => {
            let named = parts::line(commands, kit, name, kit.m.small, tokens::INK);
            commands.entity(row).add_child(named);
        }
        (None, Some(badge)) => {
            let chip = crate::aibadge::pill(commands, kit, badge, kit.m.small * 0.9, true);
            commands.entity(row).add_child(chip);
        }
        (None, None) => {}
    }
    commands.entity(parent).add_child(row);
}

/// Figures that keep their width as they count: lining and tabular.
fn tabular() -> bevy::text::FontFeatures {
    bevy::text::FontFeatures::builder()
        .enable(bevy::text::FontFeatureTag::LINING_FIGURES)
        .enable(bevy::text::FontFeatureTag::TABULAR_FIGURES)
        .build()
}

/// The search's clock face: small, with tabular figures, so "0:59" and
/// "1:00" are as wide as each other.
pub(super) fn counting(kit: Kit) -> TextFont {
    let mut font = crate::hud::tf(kit.fonts, kit.m.small);
    font.font_features = tabular();
    font
}

/// The countdown's face: bold, tabular.
fn counting_bold(kit: Kit) -> TextFont {
    let mut font = crate::hud::tf_bold(kit.fonts, kit.m.small);
    font.font_features = tabular();
    font
}

/// The words after the countdown: the kind the search accepts, when this
/// client sent it (a search found at launch does not say).
fn kind_words(state: &LobbyState) -> String {
    let lang = state.lobby.lang();
    match state.ranked_net.ticket_choice() {
        Some(AiOpponents::Local) => Opponents::Local.title().text(lang).to_owned(),
        Some(AiOpponents::Any) => Phrase::RankedFillAny.text(lang).to_owned(),
        Some(AiOpponents::None) | None => String::new(),
    }
}

/// Writes the countdown into its room: its opacity from Central's clock,
/// its words once a second, the kind after them. Every write is compared
/// first, so a desk at rest writes nothing.
#[allow(clippy::type_complexity)] // two text roles, told apart by marker
pub(super) fn animate(
    mut commands: Commands,
    state: Res<LobbyState>,
    prefs: Res<crate::prefs::Prefs>,
    mut slots: Query<(Entity, &mut Visibility), With<FillInSlot>>,
    children: Query<&Children>,
    mut inks: Query<(&mut TextColor, Option<&FadeInk>)>,
    mut texts: Query<(&mut Text, Has<FillInWords>), Or<(With<FillInWords>, With<FillInKind>)>>,
) {
    if slots.is_empty() {
        return;
    }
    let net = &state.ranked_net;
    let at = net.fill_in_at();
    let now_ms = net.central_now_ms();
    let fill = FillIn::at(now_ms.div_euclid(1000), at);
    let opacity = if prefs.all().reduce_motion {
        if matches!(fill, FillIn::Counting(_)) {
            1.0
        } else {
            0.0
        }
    } else {
        FillIn::opacity(now_ms, at)
    };
    // The words change once a second and stay as they were outside the
    // countdown, so the fade out shows its last second, never "0:00".
    let said = fill.words(state.lobby.lang());
    let kind = kind_words(&state);
    for (mut text, is_words) in &mut texts {
        let next = if is_words { said.as_ref() } else { Some(&kind) };
        if let Some(next) = next
            && text.0 != *next
        {
            text.0.clone_from(next);
        }
    }
    for (slot, mut shown) in &mut slots {
        // Every text in the room is faded from its own ink; the Leave-
        // for-people button's texts are told theirs on first sight, and the
        // room stays hidden that frame so nothing shows at full strength.
        let mut ready = true;
        for text in children.iter_descendants(slot) {
            let Ok((mut ink, base)) = inks.get_mut(text) else {
                continue;
            };
            let Some(base) = base.copied() else {
                commands.entity(text).insert(FadeInk(ink.0));
                ready = false;
                continue;
            };
            let next = base.0.with_alpha(base.0.alpha() * opacity);
            if ink.0 != next {
                ink.0 = next;
            }
        }
        let visible = if ready && opacity > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *shown != visible {
            *shown = visible;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn waiting(at: Option<i64>) -> baylee_account::ranked::QueueState {
        baylee_account::ranked::QueueState::Waiting {
            key: [1; 16],
            format: baylee_account::ranked::Format::Standard,
            queued_at: 0,
            ai_fill_in_at: at,
        }
    }

    /// The countdown's room is hidden before the countdown, shows during it
    /// with its words, and the same frames twice write nothing.
    #[test]
    fn the_countdown_shows_in_its_room_and_rests_between_seconds() {
        let mut app = App::new();
        let mut state = LobbyState::new();
        let now = state.ranked_net.central_now();
        state.ranked_net.queue = waiting(Some(now + 9));
        app.insert_resource(state)
            .insert_resource(crate::prefs::Prefs::default());
        let words = app
            .world_mut()
            .spawn((
                FillInWords,
                Text::new(""),
                TextColor(tokens::ACCENT),
                FadeInk(tokens::ACCENT),
            ))
            .id();
        let slot = app
            .world_mut()
            .spawn((FillInSlot, Node::default(), Visibility::Hidden))
            .add_child(words)
            .id();
        app.add_systems(Update, animate);
        app.update();
        let said = app.world().get::<Text>(words).unwrap().0.clone();
        assert!(said.contains("0:0"), "{said}");
        assert_eq!(
            *app.world().get::<Visibility>(slot).unwrap(),
            Visibility::Inherited
        );
        // People only: no fill-in time, and the room hides.
        app.world_mut()
            .resource_mut::<LobbyState>()
            .ranked_net
            .queue = waiting(None);
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(slot).unwrap(),
            Visibility::Hidden
        );
        let ink = app.world().get::<TextColor>(words).unwrap().0;
        assert!(
            ink.alpha() < f32::EPSILON,
            "faded out, not left at full ink"
        );
    }

    #[test]
    fn far_from_the_fill_in_the_room_stands_hidden() {
        let mut app = App::new();
        let mut state = LobbyState::new();
        let now = state.ranked_net.central_now();
        state.ranked_net.queue = waiting(Some(now + 40));
        app.insert_resource(state)
            .insert_resource(crate::prefs::Prefs::default());
        let slot = app
            .world_mut()
            .spawn((FillInSlot, Node::default(), Visibility::Hidden))
            .id();
        app.add_systems(Update, animate);
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(slot).unwrap(),
            Visibility::Hidden
        );
    }
}
