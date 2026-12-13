#[allow(clippy::wildcard_imports)]
use super::*;

/// Richly ornamented double-stepped filigree separator + riveted gilded
/// suspension clasps at the top of the Hanging Deck Sub-Plate.
#[allow(clippy::too_many_lines)]
pub(super) fn spawn_ornate_separator(
    commands: &mut Commands,
    seat_idx: usize,
    accent: Color,
    gem: Color,
    s: PlateScale,
) -> Entity {
    let diamond_rot = UiTransform::from_rotation(Rot2::radians(std::f32::consts::FRAC_PI_4));
    let pip_sz = (s.gem_sz * 0.46).max(3.0);

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(s.sep_h),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(Val::Px(18.0)),
                column_gap: Val::Px(7.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|bar| {
            // Left & right sculpted brass suspension clasps hooking onto the Player Plate rim.
            for is_left in [true, false] {
                let clasp_h = (s.sep_h * 0.78).clamp(5.0, 10.0);
                let mut clasp_node = Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(0.0),
                    width: Val::Px(4.5),
                    height: Val::Px(clasp_h),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::FlexEnd,
                    padding: UiRect::bottom(Val::Px(1.5)),
                    border: UiRect {
                        left: Val::Px(0.8),
                        right: Val::Px(0.8),
                        bottom: Val::Px(0.8),
                        top: Val::Px(0.0),
                    },
                    border_radius: BorderRadius {
                        top_left: Val::Px(0.0).into(),
                        top_right: Val::Px(0.0).into(),
                        bottom_left: Val::Px(2.5).into(),
                        bottom_right: Val::Px(2.5).into(),
                    },
                    ..default()
                };
                if is_left {
                    clasp_node.left = Val::Px(9.0);
                } else {
                    clasp_node.right = Val::Px(9.0);
                }
                bar.spawn((
                    clasp_node,
                    BackgroundColor(Color::srgba(0.16, 0.14, 0.12, 0.96)),
                    BorderColor::all(GOLD_ACCENT.with_alpha(0.85)),
                    Pickable::IGNORE,
                ))
                .with_children(|pin| {
                    pin.spawn((
                        Node {
                            width: Val::Px(2.0),
                            height: Val::Px(2.0),
                            border_radius: BorderRadius::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(GOLD_ACCENT),
                        Pickable::IGNORE,
                    ));
                });
            }

            spawn_filigree_wing(bar, seat_idx, accent, pip_sz, diamond_rot, true);

            // Central sculpted diamond jewel flourish with double filigree halo.
            bar.spawn((
                Node {
                    width: Val::Px(s.gem_sz + 3.0),
                    height: Val::Px(s.gem_sz + 3.0),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|center| {
                // Soft outer jewel halo diamond
                center.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Px(s.gem_sz + 4.0),
                        height: Val::Px(s.gem_sz + 4.0),
                        border: UiRect::all(Val::Px(0.8)),
                        ..default()
                    },
                    BackgroundColor(gem.with_alpha(0.14)),
                    BorderColor::all(accent.with_alpha(0.45)),
                    diamond_rot,
                    Pickable::IGNORE,
                ));
                // Sculpted golden bezel + luminous tier gem core
                center
                    .spawn((
                        Node {
                            width: Val::Px(s.gem_sz),
                            height: Val::Px(s.gem_sz),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            border: UiRect::all(Val::Px(1.2)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.05, 0.06, 0.12, 0.98)),
                        BorderColor::all(GOLD_ACCENT.with_alpha(0.94)),
                        diamond_rot,
                        Pickable::IGNORE,
                    ))
                    .with_children(|bezel| {
                        bezel.spawn((
                            SeatSlot {
                                seat: seat_idx,
                                field: SlotField::SeparatorGem,
                            },
                            Node {
                                width: Val::Px((s.gem_sz * 0.50).max(2.5)),
                                height: Val::Px((s.gem_sz * 0.50).max(2.5)),
                                ..default()
                            },
                            BackgroundColor(gem),
                            Pickable::IGNORE,
                        ));
                    });
            });

            spawn_filigree_wing(bar, seat_idx, accent, pip_sz, diamond_rot, false);
        })
        .id()
}

fn spawn_filigree_wing(
    bar: &mut ChildSpawnerCommands,
    seat_idx: usize,
    accent: Color,
    pip_sz: f32,
    diamond_rot: UiTransform,
    left_side: bool,
) {
    bar.spawn((
        Node {
            flex_grow: 1.0,
            height: Val::Px(5.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(5.0),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|wing| {
        let outer = (
            SeatSlot {
                seat: seat_idx,
                field: SlotField::SeparatorRule,
            },
            Node {
                flex_grow: 1.0,
                height: Val::Px(1.0),
                ..default()
            },
            BackgroundColor(accent.with_alpha(0.46)),
            Pickable::IGNORE,
        );
        let pip = (
            Node {
                width: Val::Px(pip_sz),
                height: Val::Px(pip_sz),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(GOLD_ACCENT.with_alpha(0.84)),
            diamond_rot,
            Pickable::IGNORE,
        );
        let mid_bar = (
            Node {
                width: Val::Px(18.0),
                height: Val::Px(1.6),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(GOLD_ACCENT.with_alpha(0.72)),
            Pickable::IGNORE,
        );
        let inner_dot = (
            Node {
                width: Val::Px((pip_sz * 0.65).max(2.0)),
                height: Val::Px((pip_sz * 0.65).max(2.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(accent.with_alpha(0.92)),
            diamond_rot,
            Pickable::IGNORE,
        );
        if left_side {
            wing.spawn(outer);
            wing.spawn(pip);
            wing.spawn(mid_bar);
            wing.spawn(inner_dot);
        } else {
            wing.spawn(inner_dot);
            wing.spawn(mid_bar);
            wing.spawn(pip);
            wing.spawn(outer);
        }
    });
}
