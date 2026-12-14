//! A common centre line for the portrait, name, honours and deck. The side
//! controls occupy two mirrored slots regardless of which actions are offered.
#[allow(clippy::wildcard_imports)]
use super::*;

pub(super) fn card(commands: &mut Commands, parent: Entity, chair: Chair, accent: Color) -> Entity {
    let Chair {
        kit,
        state,
        seat,
        at,
        compact,
        ..
    } = chair;
    let (gap, padding) = if chair.two_rows {
        (2., 2.)
    } else if compact {
        (4., 6.)
    } else {
        (8., 10.)
    };
    let highlighted = state.room_setup_seat == Some(at) || state.room_deck_seat == Some(seat.seat);
    let edge = if highlighted { tokens::GOLD } else { accent };
    let card = commands
        .spawn((
            Role::Panel,
            Node {
                min_width: px_fixed(0.),
                flex_grow: 1.,
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(gap),
                padding: UiRect::axes(kit.m.px(if compact { 6. } else { 12. }), kit.m.px(padding)),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(kit.m.px(18.)),
                ..default()
            },
            BackgroundColor(tokens::PANEL.with_alpha(if seat.open() { 0.76 } else { 0.91 })),
            BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::new(
                    accent.with_alpha(if seat.you {
                        0.22
                    } else if seat.team.is_some() {
                        0.14
                    } else {
                        0.06
                    }),
                    percent(0),
                ),
                ColorStop::new(Color::NONE, percent(62)),
                ColorStop::new(tokens::PANEL.with_alpha(0.3), percent(100)),
            ])),
            BorderColor::all(edge.with_alpha(if highlighted || seat.you { 0.92 } else { 0.42 })),
            surfaces::elevation_card(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(card);
    card
}

fn height(chair: Chair) -> Val {
    let m = chair.kit.m;
    px_fixed((2. * m.hit).max(m.scaled(if chair.compact { 84. } else { 112. })))
}

fn rail_width(kit: Kit) -> Val {
    px_fixed(kit.m.hit.max(kit.m.scaled(56.)))
}

/// Keep long titles and rank ribbons free to use the full line below the
/// portrait. The inspect and drag area only owns the column between the
/// action rails, including the grip and the centre of those two lines.
pub(super) fn inspect_area(kit: Kit) -> Node {
    Node {
        position_type: PositionType::Absolute,
        top: px_fixed(0.),
        bottom: px_fixed(0.),
        left: rail_width(kit),
        right: rail_width(kit),
        ..default()
    }
}

pub(super) fn side(commands: &mut Commands, chair: Chair, left: bool) -> Entity {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px_fixed(0.),
                left: if left { px_fixed(0.) } else { Val::Auto },
                right: if left { Val::Auto } else { px_fixed(0.) },
                width: rail_width(chair.kit),
                height: height(chair),
                display: Display::Grid,
                grid_template_rows: vec![RepeatedGridTrack::fr(2, 1.)],
                align_items: AlignItems::Center,
                justify_items: JustifyItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

pub(super) fn portrait(commands: &mut Commands, chair: Chair) -> Entity {
    commands
        .spawn((
            Node {
                height: height(chair),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Column,
                row_gap: chair.kit.m.px(2.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

pub(super) fn affordance(commands: &mut Commands, holder: Entity, kit: Kit, host: bool) {
    let mark = |commands: &mut Commands, parent: Entity, symbol: &str| {
        let icon = commands
            .spawn((
                Text::new(symbol),
                crate::hud::icon_tf(kit.fonts, kit.m.small),
                TextColor(tokens::INK.with_alpha(0.90)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(parent).add_child(icon);
    };
    // Both marks belong to the same portrait. Only hosts can also drag.
    let mut parent = holder;
    if kit.m.touch() {
        parent = commands
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(7.),
                    border_radius: BorderRadius::MAX,
                    padding: UiRect::axes(kit.m.px(8.), kit.m.px(2.)),
                    flex_shrink: 0.,
                    ..default()
                },
                BackgroundColor(tokens::ACCENT.with_alpha(0.16)),
                Pickable::IGNORE,
                ChildOf(holder),
            ))
            .id();
        mark(commands, parent, "\u{f05a}");
    }
    if host {
        mark(commands, parent, "\u{f58d}");
    }
}

pub(super) fn deck_row(commands: &mut Commands, chair: Chair, accent: Color) -> Entity {
    let kit = chair.kit;
    let line = parts::row(commands, kit, true);
    let height = kit.m.hit;
    let gap = kit.m.px(if chair.two_rows { 1. } else { 4. });
    commands
        .entity(line)
        .insert(BorderColor::all(accent.with_alpha(0.22)))
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.justify_content = JustifyContent::Center;
            n.border = UiRect::top(px_fixed(1.));
            n.padding = UiRect::top(gap);
            n.min_height = px_fixed(height);
            n.column_gap = gap;
            n.row_gap = gap;
        });
    line
}
