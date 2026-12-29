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
    let (gap, padding) = if chair.low {
        (3., 4.)
    } else if chair.two_rows {
        (2., 2.)
    } else if dense(chair) {
        (3., 5.)
    } else if compact {
        (5., 8.)
    } else {
        (9., 12.)
    };
    let highlighted = state.room_setup_seat == Some(at) || state.room_deck_seat == Some(seat.seat);
    let edge = if highlighted { tokens::GOLD } else { accent };
    let rim = edge.with_alpha(if highlighted {
        0.86
    } else if seat.you {
        0.62
    } else {
        0.34
    });
    let card = commands
        .spawn((
            Role::Panel,
            Node {
                min_width: px_fixed(0.),
                width: percent(100),
                flex_grow: 1.,
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(gap),
                padding: UiRect::axes(kit.m.px(if compact { 7. } else { 12. }), kit.m.px(padding)),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(kit.m.px(if compact { 15. } else { 18. })),
                ..default()
            },
            BackgroundColor(tokens::PANEL.with_alpha(if seat.open() { 0.78 } else { 0.90 })),
            BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::new(
                    accent.with_alpha(if seat.you {
                        0.12
                    } else if seat.team.is_some() {
                        0.085
                    } else {
                        0.05
                    }),
                    percent(0),
                ),
                ColorStop::new(Color::NONE, percent(45)),
                ColorStop::new(tokens::OPAQUE.with_alpha(0.42), percent(100)),
            ])),
            BorderColor::all(rim),
            motion::Plate {
                at,
                edge: rim,
                status: motion::Status {
                    open: seat.open(),
                    ready: seat.ready,
                    team: seat.team,
                    deck: !seat.deck.is_empty(),
                },
            },
            surfaces::elevation_card(),
            crate::social::window::RoomSeat,
            Pickable::IGNORE,
        ))
        .id();
    // The thin team colour stays in place while the host drags a portrait.
    commands.entity(card).with_child((
        Node {
            position_type: PositionType::Absolute,
            top: px_fixed(0.),
            left: percent(14),
            width: percent(72),
            height: px_fixed(2.),
            ..default()
        },
        BackgroundGradient::from(LinearGradient::to_right(vec![
            ColorStop::new(edge.with_alpha(0.), percent(0)),
            ColorStop::new(edge.with_alpha(0.82), percent(50)),
            ColorStop::new(edge.with_alpha(0.), percent(100)),
        ])),
        Pickable::IGNORE,
    ));
    commands.entity(parent).add_child(card);
    card
}

fn dense(chair: Chair) -> bool {
    chair.state.lobby.games()[chair.index].seats.len() > 4
}

/// A low card's picture and the two lines beside it.
const LOW: f32 = 56.;

fn height(chair: Chair) -> Val {
    let m = chair.kit.m;
    if chair.low {
        return chair.kit.m.px(LOW);
    }
    px_fixed((2. * m.hit).max(m.scaled(if chair.compact { 88. } else { 112. })))
}

fn rail_width(kit: Kit) -> Val {
    px_fixed(kit.m.hit.max(kit.m.scaled(56.)))
}

/// Keep long titles and rank ribbons free to use the full line below the
/// portrait. The inspect and drag area only owns the column between the
/// action rails, including the grip and the centre of those two lines.
pub(super) fn inspect_area(chair: Chair) -> (Node, ZIndex) {
    let kit = chair.kit;
    if chair.low {
        // The whole of it, under the few controls that stand there.
        let node = Node {
            position_type: PositionType::Absolute,
            top: px_fixed(0.),
            bottom: px_fixed(0.),
            left: px_fixed(0.),
            right: px_fixed(0.),
            ..default()
        };
        return (node, ZIndex(-1));
    }
    let node = Node {
        position_type: PositionType::Absolute,
        top: px_fixed(0.),
        bottom: px_fixed(0.),
        left: rail_width(kit),
        right: rail_width(kit),
        ..default()
    };
    (node, ZIndex::default())
}

/// Where a chair's small things stand around its picture and name: in two
/// rails beside the picture, or on a low card in the two lines beside it (in
/// one row after them under a finger), the number over the picture's corner.
#[derive(Clone, Copy)]
pub(super) struct Sides {
    pub(super) number: Entity,
    pub(super) map: Entity,
    pub(super) life: Entity,
    pub(super) tools: Entity,
}

impl Sides {
    pub(super) fn of(commands: &mut Commands, chair: Chair) -> Self {
        if !chair.low {
            let left = side(commands, chair, true);
            let right = side(commands, chair, false);
            return Self {
                number: left,
                map: left,
                life: right,
                tools: right,
            };
        }
        let mut held = |corner: bool| {
            commands
                .spawn((
                    Node {
                        position_type: if corner {
                            PositionType::Absolute
                        } else {
                            PositionType::Relative
                        },
                        // Under a finger the marks at the picture's foot are
                        // gone, and the number has their place.
                        top: if corner && chair.kit.m.touch() {
                            Val::Auto
                        } else {
                            px_fixed(0.)
                        },
                        bottom: if corner && chair.kit.m.touch() {
                            px_fixed(0.)
                        } else {
                            Val::Auto
                        },
                        left: px_fixed(0.),
                        align_items: AlignItems::Center,
                        column_gap: chair.kit.m.px(4.),
                        flex_shrink: 0.,
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(if corner && chair.kit.m.touch() {
                        tokens::OPAQUE.with_alpha(0.92)
                    } else {
                        Color::NONE
                    }),
                    Pickable::IGNORE,
                ))
                .id()
        };
        let tools = held(false);
        Self {
            number: held(true),
            map: tools,
            life: held(false),
            tools,
        }
    }
}

fn side(commands: &mut Commands, chair: Chair, left: bool) -> Entity {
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
                width: if chair.low {
                    chair.kit.m.px(LOW)
                } else {
                    percent(100)
                },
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
    if !host && !kit.m.touch() {
        return;
    }
    let parent = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: px_fixed(0.),
                align_self: AlignSelf::Center,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(7.),
                border_radius: BorderRadius::MAX,
                padding: UiRect::axes(kit.m.px(7.), kit.m.px(1.)),
                border: UiRect::all(px_fixed(1.)),
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(tokens::OPAQUE.with_alpha(0.98)),
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
            ChildOf(holder),
        ))
        .id();
    if kit.m.touch() {
        mark(commands, parent, "\u{f05a}");
    }
    if host {
        mark(commands, parent, "\u{f58d}");
    }
}

pub(super) fn deck_row(commands: &mut Commands, chair: Chair, accent: Color) -> Entity {
    let kit = chair.kit;
    let line = parts::row(commands, kit, false);
    let height = kit.m.hit;
    let gap = kit.m.px(if chair.two_rows {
        1.
    } else if dense(chair) {
        3.
    } else {
        7.
    });
    commands
        .entity(line)
        .insert(BorderColor::all(accent.with_alpha(0.22)))
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.justify_content = JustifyContent::Center;
            n.width = percent(100);
            n.flex_shrink = 0.;
            n.border = UiRect::top(px_fixed(1.));
            n.padding = UiRect::top(gap);
            n.min_height = px_fixed(height);
            n.column_gap = gap;
            n.row_gap = gap;
        });
    line
}
