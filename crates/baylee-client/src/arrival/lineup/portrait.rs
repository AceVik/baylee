#[allow(clippy::wildcard_imports)]
use super::*;

/// Only painted badges have a silhouette to illuminate. The procedural
/// unranked glow is a white hotspot behind the small fallback glyphs.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn glow_art(art: Option<RankArt>) -> Option<RankArt> {
    art.filter(|&badge| {
        ![false, true]
            .into_iter()
            .any(|deck| RankArt::badge("unranked", None, deck, None) == Some(badge))
    })
}

/// Borderless seasonal Rank Emblem with zero background box/circle and a custom
/// animated WGSL/WESL silhouette-aware Shadow-Glow underlay (`shaders/rank_glow.wesl`),
/// sized to match the exact combined height of the adjacent text rows.
#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_borderless_glow_emblem(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat_idx: usize,
    glow_field: SlotField,
    art_field: SlotField,
    fallback_field: SlotField,
    #[cfg(not(target_arch = "wasm32"))] art: Option<RankArt>,
    fallback_glyph: char,
    accent: Color,
    size: f32,
) -> Entity {
    #[cfg(not(target_arch = "wasm32"))]
    let has_art = art.is_some();
    #[cfg(target_arch = "wasm32")]
    let has_art = false;

    // Completely transparent, borderless container reserving exact `size × size`.
    let holder = commands
        .spawn((
            Node {
                width: Val::Px(size),
                height: Val::Px(size),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    // Animated silhouette-aware Shadow-Glow shader quad radiating softly past the emblem edges.
    #[cfg(not(target_arch = "wasm32"))]
    {
        let pad = (size * GLOW_PAD_RATIO).round();
        let glow_target = glow_art(art);
        let mut glow_ent = commands.spawn((
            SeatSlot {
                seat: seat_idx,
                field: glow_field,
            },
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(-pad),
                right: Val::Px(-pad),
                top: Val::Px(-pad),
                bottom: Val::Px(-pad),
                ..default()
            },
            if glow_target.is_some() {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
            ZIndex(0),
            Pickable::IGNORE,
        ));
        if let Some(target) = glow_target {
            glow_ent.insert(RankGlow(target));
        }
        let glow_id = glow_ent.id();
        commands.entity(holder).add_child(glow_id);
    }
    #[cfg(target_arch = "wasm32")]
    let _ = glow_field;

    // Borderless fallback crest (only shown when no seasonal RankArt exists).
    let fallback = commands
        .spawn((
            SeatSlot {
                seat: seat_idx,
                field: fallback_field,
            },
            Text::new(fallback_glyph.to_string()),
            icon_tf(fonts, size * 0.44),
            TextColor(accent.with_alpha(0.50)),
            if has_art {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            },
            ZIndex(1),
            Pickable::IGNORE,
        ))
        .id();

    // Borderless seasonal RankArt painting (5% optical bleed compensates for the
    // ~5% transparent canvas margin around the painted crown & division clasp so
    // visible top/bottom ink aligns flush with the left Avatar/Deck Art & text rows).
    let art_pad = -(size * 0.05);
    let art_node = commands.spawn((
        SeatSlot {
            seat: seat_idx,
            field: art_field,
        },
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(art_pad),
            right: Val::Px(art_pad),
            top: Val::Px(art_pad),
            bottom: Val::Px(art_pad),
            ..default()
        },
        if has_art {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        },
        ZIndex(1),
        Pickable::IGNORE,
    ));
    let art_entity = art_node.id();
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(art) = art {
        commands.entity(art_entity).insert(art);
    }

    commands
        .entity(holder)
        .add_children(&[fallback, art_entity]);
    holder
}

pub(super) fn spawn_portrait(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat_idx: usize,
    seat: &Seat,
    size: f32,
) -> Entity {
    let disc = if let Some(kind) = seat.ai {
        let tint = crate::aibadge::ink(kind);
        commands
            .spawn((
                Node {
                    width: Val::Px(size),
                    height: Val::Px(size),
                    flex_shrink: 0.0,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(size * 0.5)),
                    ..default()
                },
                BackgroundColor(tint.with_alpha(0.14)),
                BorderColor::all(tint.with_alpha(0.65)),
                Pickable::IGNORE,
            ))
            .with_children(|disc| {
                disc.spawn((
                    Text::new(crate::aibadge::glyph(kind).to_string()),
                    icon_tf(fonts, size * 0.40),
                    TextColor(tint),
                    Pickable::IGNORE,
                ));
            })
            .id()
    } else {
        avatar::disc(commands, fonts, &seat.handle, size)
    };
    commands.entity(disc).insert(Portrait {
        seat: seat_idx,
        size,
    });

    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut frame_node = commands.spawn((
            SeatSlot {
                seat: seat_idx,
                field: SlotField::PortraitFrameArt,
            },
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            if seat.player_frame.is_some() {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
            ZIndex(1),
            Pickable::IGNORE,
        ));
        if let Some(frame) = seat.player_frame {
            frame_node.insert(frame);
        }
        let frame_entity = frame_node.id();
        commands.entity(disc).add_child(frame_entity);
        if let Some(frame) = seat.player_frame {
            commands.queue(move |world: &mut World| {
                if let Some(avatar) = world.get::<avatar::Avatar>(disc) {
                    world
                        .entity_mut(avatar.plate)
                        .insert(UiTransform::from_scale(Vec2::splat(frame.portrait_scale())));
                }
            });
        }
    }
    disc
}

/// Handles may arrive after the table handover. Only replace the face whose
/// identity changed, preserving its card, neighbours and entrance animation.
pub(super) fn refresh(
    commands: &mut Commands,
    fonts: &UiFonts,
    portraits: &Query<(Entity, &Portrait, &ChildOf, Option<&avatar::Avatar>)>,
    before: &[Seat],
    seats: &[Seat],
) {
    for (disc, mark, parent, face) in portraits {
        let Some((old, seat)) = before.get(mark.seat).zip(seats.get(mark.seat)) else {
            continue;
        };
        if old.ai != seat.ai || (seat.ai.is_none() && old.handle != seat.handle) {
            let next = spawn_portrait(commands, fonts, mark.seat, seat, mark.size);
            commands.entity(disc).try_despawn();
            commands.entity(parent.parent()).insert_children(0, &[next]);
            continue;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if old.player_frame != seat.player_frame
            && let Some(face) = face
        {
            let scale = seat.player_frame.map_or(1., RankArt::portrait_scale);
            commands
                .entity(face.plate)
                .try_insert(UiTransform::from_scale(Vec2::splat(scale)));
        }
        #[cfg(target_arch = "wasm32")]
        let _ = face;
    }
}
