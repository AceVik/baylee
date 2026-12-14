#[allow(clippy::wildcard_imports)]
use super::*;

/// Content row inside the Hanging Deck Sub-Plate:
/// Left: Framed Deck Picture / ornamental private card-back crest (`deck_art_w × deck_h`)
/// Center: Deck Name + Current-Season Deck Rank/Elo + Current-Season Record (`deck_h`)
/// Right: Borderless Shadow-Glow Deck Rank Badge (`deck_h × deck_h`)
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub(super) fn spawn_deck_content_row(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat_idx: usize,
    seat: &Seat,
    deck_acc: Color,
    s: PlateScale,
    deck_art: &HashMap<String, Handle<Image>>,
    images: Option<&Assets<Image>>,
    lang: Lang,
) -> Entity {
    let row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                padding: UiRect {
                    left: Val::Px(s.deck_pad_x),
                    right: Val::Px(s.deck_pad_x),
                    top: Val::Px(s.deck_pad_top),
                    bottom: Val::Px(s.deck_pad_bot),
                },
                column_gap: Val::Px(s.deck_col_gap),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    let art_box = spawn_deck_picture_slot(
        commands, fonts, seat_idx, seat, deck_acc, s, deck_art, images,
    );

    let has_deck_elo = !seat.deck_elo.is_empty();
    let has_deck_stats = seat.deck_stats.is_some_and(|st| st.games > 0);
    let d_stats = seat.deck_stats.unwrap_or_default();

    let center_col = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                min_width: Val::Px(0.0),
                height: Val::Px(s.deck_h),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|col| {
            // Row 1: Deck Name (explicit height matching deck_h invariant)
            col.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(s.deck_row1_h),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|name_row| {
                name_row.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::DeckName,
                    },
                    Text::new(seat.deck_name.clone()),
                    ElideText::new(&seat.deck_name),
                    if seat.deck_private {
                        tf_italic(fonts, s.deck_name_sz)
                    } else {
                        tf_bold(fonts, s.deck_name_sz)
                    },
                    TextColor(if seat.deck_private {
                        palette::INK.with_alpha(0.72)
                    } else {
                        palette::INK
                    }),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            });

            // Row 2: Deck Current-Season Rank + subtle Elo
            col.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(s.deck_row2_h),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(5.0),
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|rank_row| {
                rank_row.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::DeckRank,
                    },
                    Text::new(deck_rank_display(seat)),
                    tf_bold(fonts, s.deck_rank_sz),
                    TextColor(deck_acc),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
                rank_row.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::DeckEloSep,
                    },
                    Node {
                        display: if has_deck_elo {
                            Display::Flex
                        } else {
                            Display::None
                        },
                        ..default()
                    },
                    Text::new("·"),
                    tf(fonts, s.deck_elo_sz),
                    TextColor(palette::MUTED.with_alpha(0.55)),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
                rank_row.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::DeckElo,
                    },
                    Node {
                        display: if has_deck_elo {
                            Display::Flex
                        } else {
                            Display::None
                        },
                        ..default()
                    },
                    Text::new(seat.deck_elo.clone()),
                    tf(fonts, s.deck_elo_sz),
                    TextColor(palette::INK.with_alpha(0.66)),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            });

            // Optional Row 3: Deck Current-Season Record with icons (shown on WideFull, Full & Medium)
            if s.show_deck_row3 {
                col.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(s.deck_row3_h),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        overflow: Overflow::clip_x(),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|rec_row| {
                    spawn_icon_record_row(
                        rec_row,
                        fonts,
                        seat_idx,
                        has_deck_stats,
                        d_stats,
                        SlotField::DeckStatsRow,
                        SlotField::DeckWins,
                        SlotField::DeckLosses,
                        SlotField::DeckDraws,
                        SlotField::DeckRate,
                        s.deck_stat_sz,
                        s.deck_stat_icon_sz,
                        (s.stat_gap - 1.5).max(6.0),
                        lang,
                    );
                    rec_row.spawn((
                        SeatSlot {
                            seat: seat_idx,
                            field: SlotField::DeckSubtitle,
                        },
                        Node {
                            display: if has_deck_stats {
                                Display::None
                            } else {
                                Display::Flex
                            },
                            ..default()
                        },
                        Text::new(if seat.deck_subtitle.is_empty() {
                            seat.format_label.as_str()
                        } else {
                            seat.deck_subtitle.as_str()
                        }),
                        tf(fonts, s.deck_stat_sz),
                        TextColor(palette::MUTED.with_alpha(0.75)),
                        TextLayout::no_wrap(),
                        Pickable::IGNORE,
                    ));
                });
            }
        })
        .id();

    let deck_emblem = spawn_borderless_glow_emblem(
        commands,
        fonts,
        seat_idx,
        SlotField::DeckBadgeGlow,
        SlotField::DeckBadgeArt,
        SlotField::DeckBadgeFallback,
        #[cfg(not(target_arch = "wasm32"))]
        seat.deck_badge,
        glyph::LIBRARY,
        deck_acc,
        s.deck_h,
    );

    commands
        .entity(row)
        .add_children(&[art_box, center_col, deck_emblem]);
    row
}

/// Framed Deck Picture/Artwork slot on the left of the Hanging Deck Sub-Plate.
/// Shows featured/commander card artwork when available and loaded; always
/// layers a tasteful ornamental card-back / deck crest underneath for private
/// opponent decks or while artwork is decoding (zero blank frames).
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn spawn_deck_picture_slot(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat_idx: usize,
    seat: &Seat,
    deck_acc: Color,
    s: PlateScale,
    deck_art: &HashMap<String, Handle<Image>>,
    images: Option<&Assets<Image>>,
) -> Entity {
    let resolved = resolved_deck_art(seat, deck_art, images);
    let crest_glyph = if seat.deck_private {
        glyph::LOCK
    } else {
        glyph::LIBRARY
    };
    let diamond_rot = UiTransform::from_rotation(Rot2::radians(std::f32::consts::FRAC_PI_4));

    let frame = commands
        .spawn((
            SeatSlot {
                seat: seat_idx,
                field: SlotField::DeckArtFrame,
            },
            Node {
                width: Val::Px(s.deck_art_w),
                height: Val::Px(s.deck_h),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(1.2)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(CARD_BACK_BG),
            BorderColor::all(deck_acc.with_alpha(0.55)),
            Pickable::IGNORE,
        ))
        .id();

    // Ornamental card-back / deck crest underlay (always visible for private decks!).
    let crest = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(3.0),
                right: Val::Px(3.0),
                top: Val::Px(3.0),
                bottom: Val::Px(3.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(3.5)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.065, 0.075, 0.135, 0.85)),
            BorderColor::all(GOLD_ACCENT.with_alpha(0.36)),
            Pickable::IGNORE,
        ))
        .with_children(|inner| {
            // Subtle inner diamond halo behind the lock/deck crest.
            let medallion_sz = (s.deck_h * 0.44).clamp(14.0, 24.0);
            inner.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(medallion_sz),
                    height: Val::Px(medallion_sz),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(deck_acc.with_alpha(0.10)),
                BorderColor::all(GOLD_ACCENT.with_alpha(0.34)),
                diamond_rot,
                Pickable::IGNORE,
            ));
            inner.spawn((
                SeatSlot {
                    seat: seat_idx,
                    field: SlotField::DeckCrestIcon,
                },
                Text::new(crest_glyph.to_string()),
                icon_tf(fonts, (s.deck_h * 0.30).clamp(10.0, 16.0)),
                TextColor(GOLD_ACCENT.with_alpha(0.84)),
                Pickable::IGNORE,
            ));
        })
        .id();

    // Artwork overlay (shown seamlessly when featured deck art is available & decoded).
    let mut img_ent = commands.spawn((
        SeatSlot {
            seat: seat_idx,
            field: SlotField::DeckArtImage,
        },
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        if resolved.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        },
        ZIndex(1),
        Pickable::IGNORE,
    ));
    if let Some(handle) = resolved {
        img_ent.insert(ImageNode::new(handle));
    }
    let img_id = img_ent.id();

    commands.entity(frame).add_children(&[crest, img_id]);
    frame
}
