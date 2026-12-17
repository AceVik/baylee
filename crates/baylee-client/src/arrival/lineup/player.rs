#[allow(clippy::wildcard_imports)]
use super::*;

/// Complete seat assembly:
/// 1. Upper **Player Plate** (exact 3-row height-aligned Avatar | Name, Rating/Elo, Season Record with icons | Borderless Shadow-Glow Rank Emblem)
/// 2. Flush **Hanging Deck Sub-Plate** inset slightly on left & right with a richly ornamented filigree separator + suspension clasps, left Deck Picture / ornamental private card-back crest, center Deck Name + current-season Rank/Elo/Record, and right borderless Shadow-Glow Deck Rank Emblem!
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub(super) fn spawn_seat_assembly(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat_idx: usize,
    seat: &Seat,
    place: SeatPlacement,
    s: PlateScale,
    team_band: Option<Entity>,
    deck_art: &HashMap<String, Handle<Image>>,
    images: Option<&Assets<Image>>,
    lang: Lang,
) -> Entity {
    let accent = seat_accent(seat);
    let rim = seat_rim(seat, accent);
    let deck_acc = deck_accent(seat);
    let deck_rim = deck_subplate_rim(seat, deck_acc);

    let assembly = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(place.left),
                top: Val::Px(place.top),
                width: Val::Px(place.width),
                height: Val::Px(place.height),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    // --- 1. Upper Player Plate ---
    let bottom_corner = (s.deck_inset - 1.0).clamp(5.0, 9.0);
    let player_plate = commands
        .spawn((
            SeatSlot {
                seat: seat_idx,
                field: SlotField::CardFrame,
            },
            Node {
                width: Val::Px(place.width),
                height: Val::Px(s.player_plate_height()),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                border: UiRect::all(Val::Px(s.border_w)),
                border_radius: BorderRadius {
                    top_left: Val::Px(12.0).into(),
                    top_right: Val::Px(12.0).into(),
                    bottom_left: Val::Px(bottom_corner).into(),
                    bottom_right: Val::Px(bottom_corner).into(),
                },
                ..default()
            },
            BackgroundColor(if seat.own { SURFACE_OWN } else { SURFACE_OTHER }),
            BorderColor::all(rim),
            crate::hud::soft_shadow(),
            ZIndex(2),
            Pickable::IGNORE,
        ))
        .id();

    #[cfg(not(target_arch = "wasm32"))]
    commands
        .entity(player_plate)
        .insert(crate::rank_art::table::SeatFrame::Player(seat.player_frame));

    // Inset top metallic accent crown bar (avoids needing Overflow::clip on the
    // outer plate so the right rank emblem's shadow-glow radiates cleanly).
    let top_bar = commands
        .spawn((
            SeatSlot {
                seat: seat_idx,
                field: SlotField::TopBar,
            },
            Node {
                width: Val::Px((place.width - 28.0).max(40.0)),
                height: Val::Px(s.top_bar_h),
                align_self: AlignSelf::Center,
                border_radius: BorderRadius {
                    top_left: Val::Px(0.0).into(),
                    top_right: Val::Px(0.0).into(),
                    bottom_left: Val::Px(2.0).into(),
                    bottom_right: Val::Px(2.0).into(),
                },
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(accent.with_alpha(if seat.own { 0.90 } else { 0.62 })),
            Pickable::IGNORE,
        ))
        .id();

    let player_body = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(s.pad_x), Val::Px(s.pad_y)),
                column_gap: Val::Px(s.col_gap),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    let avatar_disc = spawn_portrait(commands, fonts, seat_idx, seat, s.header_h);
    let middle_col = spawn_player_three_rows(commands, fonts, seat_idx, seat, accent, s, lang);
    let player_emblem = spawn_borderless_glow_emblem(
        commands,
        fonts,
        seat_idx,
        SlotField::PlayerBadgeGlow,
        SlotField::PlayerBadgeArt,
        SlotField::PlayerBadgeFallback,
        #[cfg(not(target_arch = "wasm32"))]
        seat.player_badge,
        glyph::SHIELD,
        accent,
        s.header_h,
    );

    commands
        .entity(player_body)
        .add_children(&[avatar_disc, middle_col, player_emblem]);
    commands
        .entity(player_plate)
        .add_children(&[top_bar, player_body]);

    // --- 2. Hanging Deck Sub-Plate (slightly narrower, suspended underneath) ---
    let deck_w = (place.width - 2.0 * s.deck_inset).max(200.0);
    let deck_plate = commands
        .spawn((
            SeatSlot {
                seat: seat_idx,
                field: SlotField::DeckSubPlate,
            },
            Node {
                width: Val::Px(deck_w),
                height: Val::Px(s.deck_plate_height()),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                border: UiRect {
                    left: Val::Px(s.border_w),
                    right: Val::Px(s.border_w),
                    bottom: Val::Px(s.border_w),
                    top: Val::Px(0.0),
                },
                border_radius: BorderRadius {
                    top_left: Val::Px(0.0).into(),
                    top_right: Val::Px(0.0).into(),
                    bottom_left: Val::Px(11.0).into(),
                    bottom_right: Val::Px(11.0).into(),
                },
                ..default()
            },
            BackgroundColor(if seat.own {
                DECK_SURFACE_OWN
            } else {
                DECK_SURFACE_OTHER
            }),
            BorderColor::all(deck_rim),
            crate::hud::soft_shadow(),
            ZIndex(1),
            Pickable::IGNORE,
        ))
        .id();

    #[cfg(not(target_arch = "wasm32"))]
    commands
        .entity(deck_plate)
        .insert(crate::rank_art::table::SeatFrame::deck(seat.deck_badge));

    let separator = team_band
        .unwrap_or_else(|| spawn_ornate_separator(commands, seat_idx, accent, seat_gem(seat), s));
    let deck_body = spawn_deck_content_row(
        commands, fonts, seat_idx, seat, deck_acc, s, deck_art, images, lang,
    );

    commands
        .entity(deck_plate)
        .add_children(&[separator, deck_body]);
    commands
        .entity(assembly)
        .add_children(&[player_plate, deck_plate]);
    assembly
}

/// Center 3-row player text stack whose exact height equals `s.header_h`,
/// matching both the left Avatar and the right Borderless Shadow-Glow Emblem.
#[allow(clippy::too_many_lines)]
fn spawn_player_three_rows(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat_idx: usize,
    seat: &Seat,
    accent: Color,
    s: PlateScale,
    lang: Lang,
) -> Entity {
    let id_tint = identity_tint(seat);
    let id_icon = seat
        .ai
        .map_or(glyph::PERSON, crate::aibadge::glyph)
        .to_string();
    let has_elo = !seat.player_elo.is_empty();
    let has_season = seat.season_stats.is_some_and(|st| st.games > 0);
    let stats = seat.season_stats.unwrap_or_default();
    let note = slots::season_note(seat, lang);

    commands
        .spawn((
            Node {
                flex_grow: 1.0,
                min_width: Val::Px(0.0),
                height: Val::Px(s.header_h),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|col| {
            // Row 1: Player / AI icon BEFORE the name.
            col.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(s.row1_h),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(6.0),
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row1| {
                row1.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::IdentityIcon,
                    },
                    Text::new(id_icon),
                    icon_tf(fonts, s.name_icon_sz),
                    TextColor(id_tint),
                    Node {
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
                let name = display_handle(seat);
                row1.spawn((
                    Node {
                        flex_grow: 1.,
                        flex_basis: px(0),
                        min_width: px(0),
                        overflow: Overflow::clip_x(),
                        ..default()
                    },
                    Pickable::IGNORE,
                    children![(
                        SeatSlot {
                            seat: seat_idx,
                            field: SlotField::Name,
                        },
                        Text::new(name),
                        ElideText::new(name),
                        tf_bold(fonts, s.name_sz),
                        TextColor(if seat.own { GOLD_ACCENT } else { palette::INK }),
                        TextLayout::no_wrap(),
                        Pickable::IGNORE,
                    )],
                ));
            });

            // Row 2: Season Rating + subtle Elo (`Diamant II  ·  1942 Elo`).
            col.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(s.row2_h),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(7.0),
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row2| {
                row2.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::PlayerRank,
                    },
                    Text::new(player_rank_display(seat, lang)),
                    tf_bold(fonts, s.rank_sz),
                    TextColor(accent),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
                row2.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::PlayerEloSep,
                    },
                    Node {
                        display: if has_elo {
                            Display::Flex
                        } else {
                            Display::None
                        },
                        ..default()
                    },
                    Text::new("·"),
                    tf(fonts, s.elo_sz),
                    TextColor(palette::MUTED.with_alpha(0.50)),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
                row2.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::PlayerElo,
                    },
                    Node {
                        display: if has_elo {
                            Display::Flex
                        } else {
                            Display::None
                        },
                        ..default()
                    },
                    Text::new(seat.player_elo.clone()),
                    tf(fonts, s.elo_sz),
                    TextColor(palette::INK.with_alpha(0.64)),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            });

            // Row 3: Current-season Wins / Losses / Draws / Winrate with crisp icons.
            col.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(s.row3_h),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row3| {
                spawn_icon_record_row(
                    row3,
                    fonts,
                    seat_idx,
                    has_season,
                    stats,
                    SlotField::SeasonStatsRow,
                    SlotField::SeasonWins,
                    SlotField::SeasonLosses,
                    SlotField::SeasonDraws,
                    SlotField::SeasonRate,
                    s.stat_sz,
                    s.stat_icon_sz,
                    s.stat_gap,
                    lang,
                );
                row3.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::SeasonEmpty,
                    },
                    Node {
                        display: if has_season || note.is_empty() {
                            Display::None
                        } else {
                            Display::Flex
                        },
                        ..default()
                    },
                    Text::new(note),
                    tf(fonts, s.stat_sz),
                    TextColor(palette::MUTED.with_alpha(0.75)),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            });
        })
        .id()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_icon_record_row(
    parent: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    seat_idx: usize,
    visible: bool,
    stats: SeasonStats,
    row_field: SlotField,
    wins_field: SlotField,
    losses_field: SlotField,
    draws_field: SlotField,
    rate_field: SlotField,
    font_sz: f32,
    icon_sz: f32,
    gap: f32,
    lang: Lang,
) {
    let (w_txt, l_txt, d_txt, r_txt) = format_stat_values(stats, lang);
    let items = [
        (glyph::TROPHY, WIN_INK, wins_field, w_txt),
        (glyph::SKULL, LOSS_INK, losses_field, l_txt),
        (glyph::SHIELD, DRAW_INK, draws_field, d_txt),
        (glyph::BULLSEYE, RATE_INK, rate_field, r_txt),
    ];

    parent
        .spawn((
            SeatSlot {
                seat: seat_idx,
                field: row_field,
            },
            Node {
                display: if visible {
                    Display::Flex
                } else {
                    Display::None
                },
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(gap),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|strip| {
            for (icon, tint, field, value) in items {
                strip
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(3.5),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|cell| {
                        cell.spawn((
                            Text::new(icon.to_string()),
                            icon_tf(fonts, icon_sz),
                            TextColor(tint),
                            Pickable::IGNORE,
                        ));
                        cell.spawn((
                            SeatSlot {
                                seat: seat_idx,
                                field,
                            },
                            Text::new(value),
                            tf(fonts, font_sz),
                            TextColor(palette::INK.with_alpha(0.86)),
                            TextLayout::no_wrap(),
                            Pickable::IGNORE,
                        ));
                    });
            }
        });
}
