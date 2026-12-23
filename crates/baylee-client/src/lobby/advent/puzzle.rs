use super::{
    Action, Book, Screen, api, collection,
    draw::{
        action_row, advent_badge, back_to_calendar, inline_icon_size, kind_glyph, kind_phrase,
        label, row_line_height, tile_action,
    },
};
use crate::{
    advent_duel::{difficulty_phrase, pick_text, puzzle_meta},
    shellkit::{controls::Kit, px_fixed, surfaces, tokens::dusk as tokens},
};
use baylee_client_core::Phrase;
use bevy::{prelude::*, text::LineHeight};

pub(super) fn act(book: &mut Book, action: Action) {
    let Screen::Door(door) = book.screen else {
        return;
    };
    let year = book.year();
    let concerns_door = |r: &api::Request| match r {
        api::Request::Puzzle { door: d, .. }
        | api::Request::Claim { door: d, .. }
        | api::Request::Hint { door: d, .. }
        | api::Request::Submit { door: d, .. } => *d == door,
        _ => false,
    };
    if book
        .pending
        .as_ref()
        .is_some_and(|p| concerns_door(&p.request))
        || book.work.iter().any(concerns_door)
    {
        return;
    }
    if matches!(action, Action::Claim)
        && let Some(state) = book.door(door).map(|d| d.state)
        && matches!(state, api::DoorState::Solved | api::DoorState::Claimed)
    {
        if state == api::DoorState::Claimed {
            let source = api::collection::Source::Advent { year, door };
            if let Some(id) = book
                .inventory
                .iter()
                .find(|item| item.source == source)
                .map(|r| r.id)
            {
                book.screen = Screen::Item(id);
                book.load_owned(id);
                return;
            }
        }
        book.push(api::Request::Claim { year, door });
    }
}

fn door_badge(cmd: &mut Commands, kit: Kit, door: u8) -> Entity {
    let lang = kit.lang();
    advent_badge(
        cmd,
        kit,
        &Phrase::AdventDoor.fill(lang, &[&door.to_string()]),
        tokens::GOLD,
    )
}

pub(super) fn draw(cmd: &mut Commands, parent: Entity, kit: Kit, b: &Book, door: u8) {
    let Some(state) = b.door(door).map(|d| d.state) else {
        locked_card(cmd, parent, kit, b, door);
        return;
    };
    match state {
        api::DoorState::Open | api::DoorState::Solved | api::DoorState::Claimed => {
            door_intro_card(cmd, parent, kit, b, door, state);
        }
        api::DoorState::Locked | api::DoorState::Expired => {
            locked_card(cmd, parent, kit, b, door);
        }
    }
}

fn locked_card(cmd: &mut Commands, parent: Entity, kit: Kit, b: &Book, door: u8) {
    let lang = kit.lang();
    let head = cmd
        .spawn((
            Node {
                width: percent(100),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let badge = door_badge(cmd, kit, door);
    cmd.entity(head).add_child(badge);
    if b.released() {
        let back = back_to_calendar(cmd, kit);
        cmd.entity(head).add_child(back);
    }
    cmd.entity(parent).add_child(head);
    label(
        cmd,
        parent,
        kit,
        Phrase::AdventLocked.text(lang),
        tokens::MUTED,
    );
}

#[allow(clippy::too_many_lines)]
fn door_intro_card(
    cmd: &mut Commands,
    parent: Entity,
    kit: Kit,
    b: &Book,
    door: u8,
    state: api::DoorState,
) {
    let lang = kit.lang();
    let card = cmd
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: kit.m.px(12.),
                padding: UiRect::all(kit.m.px(16.)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(10.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgba(0.10, 0.060, 0.034, 0.90)),
            BorderColor::all(tokens::GOLD.with_alpha(0.52)),
            Pickable::IGNORE,
        ))
        .id();
    cmd.entity(parent).add_child(card);

    let head_row = cmd
        .spawn((
            Node {
                width: percent(100),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                flex_wrap: FlexWrap::Wrap,
                column_gap: kit.m.px(8.),
                row_gap: kit.m.px(6.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let badges = cmd
        .spawn((
            Node {
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(6.),
                row_gap: kit.m.px(4.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let door_tag = door_badge(cmd, kit, door);
    cmd.entity(badges).add_child(door_tag);

    let meta = puzzle_meta(door);
    if let Some(meta) = meta {
        let diff_tag = advent_badge(
            cmd,
            kit,
            difficulty_phrase(meta.difficulty).text(lang),
            tokens::ACCENT,
        );
        let turns_tag = advent_badge(
            cmd,
            kit,
            &Phrase::AdventTurnLimit.fill(lang, &[&meta.max_turns.to_string()]),
            tokens::MUTED,
        );
        cmd.entity(badges).add_children(&[diff_tag, turns_tag]);
    }
    let status_phrase = match state {
        api::DoorState::Open => Phrase::AdventAvailable,
        api::DoorState::Solved => Phrase::AdventSolved,
        api::DoorState::Claimed => Phrase::AdventClaimed,
        api::DoorState::Locked => Phrase::AdventLocked,
        api::DoorState::Expired => Phrase::AdventExpired,
    };
    let status_color = if state == api::DoorState::Open {
        tokens::GOLD
    } else {
        Color::srgb(0.46, 0.88, 0.64)
    };
    let status_tag = advent_badge(cmd, kit, status_phrase.text(lang), status_color);
    cmd.entity(badges).add_child(status_tag);
    cmd.entity(head_row).add_child(badges);
    if b.released() {
        let back = back_to_calendar(cmd, kit);
        cmd.entity(head_row).add_child(back);
    }
    cmd.entity(card).add_child(head_row);

    if let Some(meta) = meta {
        let title_nom = surfaces::whole_pixels(kit.m.h1 * 0.85);
        let title = cmd
            .spawn((
                Text::new(pick_text(meta.title, lang)),
                crate::hud::tf_bold(kit.fonts, title_nom),
                LineHeight::Px(row_line_height(title_nom)),
                TextColor(tokens::GOLD),
                Node {
                    max_width: percent(100),
                    ..default()
                },
                bevy::ui::LayoutConfig {
                    use_rounding: false,
                },
                Pickable::IGNORE,
            ))
            .id();
        cmd.entity(card).add_child(title);

        let text_nom = surfaces::whole_pixels(kit.m.text);
        let line_h = row_line_height(text_nom);
        let goal_row = cmd
            .spawn((
                Node {
                    width: percent(100),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(7.),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let goal_icon = cmd
            .spawn((
                Text::new(crate::hud::glyph::BULLSEYE.to_string()),
                crate::hud::icon_tf(kit.fonts, inline_icon_size(text_nom)),
                LineHeight::Px(line_h),
                TextColor(tokens::GOLD),
                TextLayout::no_wrap(),
                Node {
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let goal_text = cmd
            .spawn((
                Text::new(pick_text(meta.goal, lang)),
                crate::hud::tf(kit.fonts, text_nom),
                LineHeight::Px(line_h),
                TextColor(tokens::INK),
                Node {
                    flex_grow: 1.0,
                    flex_shrink: 1.0,
                    flex_basis: px_fixed(0.0),
                    min_width: px_fixed(0.0),
                    ..default()
                },
                bevy::ui::LayoutConfig {
                    use_rounding: false,
                },
                Pickable::IGNORE,
            ))
            .id();
        cmd.entity(goal_row).add_children(&[goal_icon, goal_text]);
        cmd.entity(card).add_child(goal_row);
    }

    if state == api::DoorState::Solved {
        label(cmd, card, kit, Phrase::AdventWon.text(lang), tokens::INK);
    } else if state == api::DoorState::Claimed
        && let Some(item) = b.door_reward(door)
    {
        reward_summary_strip(cmd, card, kit, item);
    }

    let actions = action_row(cmd, card, kit);
    match state {
        api::DoorState::Open => {
            tile_action(
                cmd,
                actions,
                kit,
                &Phrase::AdventStartDoor.fill(lang, &[&door.to_string()]),
                Action::PlayDoor {
                    door,
                    replay: false,
                },
                "play",
                door,
            );
        }
        api::DoorState::Solved | api::DoorState::Claimed => {
            tile_action(
                cmd,
                actions,
                kit,
                Phrase::AdventReveal.text(lang),
                Action::Claim,
                "claim",
                0,
            );
            tile_action(
                cmd,
                actions,
                kit,
                Phrase::AdventPlayAgain.text(lang),
                Action::PlayDoor { door, replay: true },
                "play",
                door,
            );
        }
        api::DoorState::Locked | api::DoorState::Expired => {}
    }
}

/// Compact inline reward highlight inside an opened/claimed door card so the
/// player sees what they earned right next to View reward / Play again.
fn reward_summary_strip(
    cmd: &mut Commands,
    parent: Entity,
    kit: Kit,
    item: &api::collection::Item,
) {
    let lang = kit.lang();
    let text_nom = surfaces::whole_pixels(kit.m.text);
    let line_h = row_line_height(text_nom);
    let strip = cmd
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                flex_wrap: FlexWrap::Wrap,
                column_gap: kit.m.px(8.),
                row_gap: kit.m.px(4.),
                padding: UiRect::axes(kit.m.px(10.), kit.m.px(7.)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgba(0.15, 0.090, 0.040, 0.76)),
            BorderColor::all(tokens::GOLD.with_alpha(0.48)),
            Pickable::IGNORE,
        ))
        .id();
    let icon = cmd
        .spawn((
            Text::new(kind_glyph(item.kind).to_string()),
            crate::hud::icon_tf(kit.fonts, inline_icon_size(text_nom)),
            LineHeight::Px(line_h),
            TextColor(tokens::GOLD),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    let title = cmd
        .spawn((
            Text::new(collection::title(item, lang)),
            crate::hud::tf_bold(kit.fonts, text_nom),
            LineHeight::Px(line_h),
            TextColor(tokens::INK),
            TextLayout::no_wrap(),
            bevy::ui::LayoutConfig {
                use_rounding: false,
            },
            Pickable::IGNORE,
        ))
        .id();
    let kind = advent_badge(cmd, kit, kind_phrase(item.kind).text(lang), tokens::GOLD);
    cmd.entity(strip).add_children(&[icon, title, kind]);
    cmd.entity(parent).add_child(strip);
}
