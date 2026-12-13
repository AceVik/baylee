#[allow(clippy::wildcard_imports)]
use super::*;

pub(super) fn resolved_deck_art(
    seat: &Seat,
    deck_art: &HashMap<String, Handle<Image>>,
    images: Option<&Assets<Image>>,
) -> Option<Handle<Image>> {
    if seat.deck_private {
        return None;
    }
    let path = seat.deck_art_path.as_deref()?;
    let handle = deck_art.get(path)?;
    images
        .is_some_and(|store| store.contains(handle))
        .then(|| handle.clone())
}

pub(super) fn sync_ready_deck_art(
    commands: &mut Commands,
    slot_nodes: &mut Query<SlotRow<'_>, SlotFilter>,
    seats: &[Seat],
    deck_art: &HashMap<String, Handle<Image>>,
    images: Option<&Assets<Image>>,
) {
    #[cfg(not(target_arch = "wasm32"))]
    for (entity, slot, _, _, _, _, _, mut svis, _, _, simg) in slot_nodes.iter_mut() {
        if slot.field != SlotField::DeckArtImage {
            continue;
        }
        let Some(seat) = seats.get(slot.seat) else {
            continue;
        };
        if let Some(handle) = resolved_deck_art(seat, deck_art, images) {
            if let Some(mut img) = simg {
                if img.image != handle {
                    img.image = handle;
                }
            } else {
                commands.entity(entity).try_insert(ImageNode::new(handle));
            }
            if let Some(v) = svis.as_mut() {
                v.set_if_neq(Visibility::Inherited);
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    for (entity, slot, _, _, _, _, _, mut svis, simg) in slot_nodes.iter_mut() {
        if slot.field != SlotField::DeckArtImage {
            continue;
        }
        let Some(seat) = seats.get(slot.seat) else {
            continue;
        };
        if let Some(handle) = resolved_deck_art(seat, deck_art, images) {
            if let Some(mut img) = simg {
                if img.image != handle {
                    img.image = handle;
                }
            } else {
                commands.entity(entity).try_insert(ImageNode::new(handle));
            }
            if let Some(v) = svis.as_mut() {
                v.set_if_neq(Visibility::Inherited);
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn apply_slot_updates(
    commands: &mut Commands,
    slot_nodes: &mut Query<SlotRow<'_>, SlotFilter>,
    seats: &[Seat],
    deck_art: &HashMap<String, Handle<Image>>,
    images: Option<&Assets<Image>>,
    lang: Lang,
) {
    for (entity, slot, mut snode, stext, scolor, sborder, sbg, svis, sart, sglow, simg) in
        slot_nodes.iter_mut()
    {
        let Some(seat) = seats.get(slot.seat) else {
            continue;
        };
        update_slot_in_place(
            commands,
            entity,
            slot.field,
            seat,
            deck_art,
            images,
            lang,
            &mut snode,
            stext,
            scolor,
            sborder,
            sbg,
            svis,
            simg,
            sart.copied(),
            sglow.copied(),
        );
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) fn apply_slot_updates(
    commands: &mut Commands,
    slot_nodes: &mut Query<SlotRow<'_>, SlotFilter>,
    seats: &[Seat],
    deck_art: &HashMap<String, Handle<Image>>,
    images: Option<&Assets<Image>>,
    lang: Lang,
) {
    for (entity, slot, mut snode, stext, scolor, sborder, sbg, svis, simg) in slot_nodes.iter_mut()
    {
        let Some(seat) = seats.get(slot.seat) else {
            continue;
        };
        update_slot_in_place(
            commands, entity, slot.field, seat, deck_art, images, lang, &mut snode, stext, scolor,
            sborder, sbg, svis, simg,
        );
    }
}

pub(super) fn format_stat_values(
    stats: SeasonStats,
    lang: Lang,
) -> (String, String, String, String) {
    let [w, l, d] = [
        Phrase::ArrivalWinsShort,
        Phrase::ArrivalLossesShort,
        Phrase::ArrivalDrawsShort,
    ]
    .map(|p| p.text(lang));
    (
        format!("{} {w}", stats.wins),
        format!("{} {l}", stats.losses),
        format!("{} {d}", stats.draws),
        format!("{}%", stats.win_rate_pct()),
    )
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn update_slot_in_place(
    commands: &mut Commands,
    entity: Entity,
    field: SlotField,
    seat: &Seat,
    deck_art: &HashMap<String, Handle<Image>>,
    images: Option<&Assets<Image>>,
    lang: Lang,
    node: &mut Node,
    mut text: Option<Mut<'_, Text>>,
    mut color: Option<Mut<'_, TextColor>>,
    mut border: Option<Mut<'_, BorderColor>>,
    mut bg: Option<Mut<'_, BackgroundColor>>,
    mut vis: Option<Mut<'_, Visibility>>,
    mut img: Option<Mut<'_, ImageNode>>,
    #[cfg(not(target_arch = "wasm32"))] current_art: Option<RankArt>,
    #[cfg(not(target_arch = "wasm32"))] current_glow: Option<RankGlow>,
) {
    let accent = seat_accent(seat);
    let rim = seat_rim(seat, accent);
    let deck_acc = deck_accent(seat);
    let deck_rim = deck_subplate_rim(seat, deck_acc);

    let set_text = |text: Option<&mut Mut<'_, Text>>, value: &str| {
        if let Some(t) = text
            && t.0 != value
        {
            value.clone_into(&mut t.0);
        }
    };
    #[cfg(not(target_arch = "wasm32"))]
    let sync_art = |commands: &mut Commands,
                    entity: Entity,
                    wanted: Option<RankArt>,
                    current: Option<RankArt>,
                    vis: Option<&mut Mut<'_, Visibility>>| {
        if let Some(art) = wanted {
            if current != Some(art) {
                commands.entity(entity).try_insert(art);
            }
            if let Some(v) = vis {
                v.set_if_neq(Visibility::Inherited);
            }
        } else if let Some(v) = vis {
            v.set_if_neq(Visibility::Hidden);
        }
    };
    #[cfg(not(target_arch = "wasm32"))]
    let sync_glow = |commands: &mut Commands,
                     entity: Entity,
                     wanted: Option<RankArt>,
                     current: Option<RankGlow>,
                     vis: Option<&mut Mut<'_, Visibility>>| {
        let target = wanted.or_else(|| RankArt::badge("unranked", None, false, None));
        if let Some(art) = target {
            let next = RankGlow(art);
            if current != Some(next) {
                commands.entity(entity).try_insert(next);
            }
            if let Some(v) = vis {
                v.set_if_neq(Visibility::Inherited);
            }
        } else if let Some(v) = vis {
            v.set_if_neq(Visibility::Hidden);
        }
    };

    let has_season = seat.season_stats.is_some_and(|s| s.games > 0);
    let p_stats = seat.season_stats.unwrap_or_default();
    let (pw, pl, pd, pr) = format_stat_values(p_stats, lang);
    let has_deck_stats = seat.deck_stats.is_some_and(|s| s.games > 0);
    let d_stats = seat.deck_stats.unwrap_or_default();
    let (dw, dl, dd, dr) = format_stat_values(d_stats, lang);

    match field {
        SlotField::CardFrame => {
            if let Some(b) = border.as_mut() {
                b.set_if_neq(BorderColor::all(rim));
            }
        }
        SlotField::TopBar => {
            if let Some(b) = bg.as_mut() {
                b.set_if_neq(BackgroundColor(accent.with_alpha(if seat.own {
                    0.90
                } else {
                    0.62
                })));
            }
        }
        SlotField::IdentityIcon => {
            let icon = seat
                .ai
                .map_or(glyph::PERSON, crate::aibadge::glyph)
                .to_string();
            set_text(text.as_mut(), &icon);
            if let Some(c) = color.as_mut() {
                c.set_if_neq(TextColor(identity_tint(seat)));
            }
        }
        SlotField::Name => {
            let name = display_handle(seat);
            if text.as_ref().is_some_and(|t| t.0 != name) {
                set_text(text.as_mut(), name);
                commands.entity(entity).insert(ElideText::new(name));
            }
        }
        SlotField::PlayerRank => {
            set_text(text.as_mut(), player_rank_display(seat, lang));
            if let Some(c) = color.as_mut() {
                c.set_if_neq(TextColor(accent));
            }
        }
        SlotField::PlayerEloSep => {
            let show = !seat.player_elo.is_empty();
            node.display = if show { Display::Flex } else { Display::None };
        }
        SlotField::PlayerElo => {
            let show = !seat.player_elo.is_empty();
            node.display = if show { Display::Flex } else { Display::None };
            set_text(text.as_mut(), &seat.player_elo);
        }
        SlotField::SeasonStatsRow => {
            node.display = if has_season {
                Display::Flex
            } else {
                Display::None
            };
        }
        SlotField::SeasonWins => set_text(text.as_mut(), &pw),
        SlotField::SeasonLosses => set_text(text.as_mut(), &pl),
        SlotField::SeasonDraws => set_text(text.as_mut(), &pd),
        SlotField::SeasonRate => set_text(text.as_mut(), &pr),
        SlotField::SeasonEmpty => {
            node.display = if has_season {
                Display::None
            } else {
                Display::Flex
            };
            let fallback = if seat.format_label.is_empty() {
                "—"
            } else {
                seat.format_label.as_str()
            };
            set_text(text.as_mut(), fallback);
        }
        SlotField::PlayerBadgeGlow => {
            #[cfg(not(target_arch = "wasm32"))]
            sync_glow(
                commands,
                entity,
                seat.player_badge,
                current_glow,
                vis.as_mut(),
            );
        }
        SlotField::PlayerBadgeArt => {
            #[cfg(not(target_arch = "wasm32"))]
            sync_art(
                commands,
                entity,
                seat.player_badge,
                current_art,
                vis.as_mut(),
            );
        }
        SlotField::PlayerBadgeFallback => {
            #[cfg(not(target_arch = "wasm32"))]
            let show = seat.player_badge.is_none();
            #[cfg(target_arch = "wasm32")]
            let show = true;
            if let Some(v) = vis.as_mut() {
                v.set_if_neq(if show {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        }
        SlotField::PortraitFrameArt => {
            #[cfg(not(target_arch = "wasm32"))]
            sync_art(
                commands,
                entity,
                seat.player_frame,
                current_art,
                vis.as_mut(),
            );
        }
        SlotField::SeparatorRule => {
            if let Some(b) = bg.as_mut() {
                b.set_if_neq(BackgroundColor(accent.with_alpha(0.52)));
            }
        }
        SlotField::SeparatorGem => {
            if let Some(b) = bg.as_mut() {
                b.set_if_neq(BackgroundColor(seat_gem(seat)));
            }
        }
        SlotField::DeckSubPlate => {
            if let Some(b) = border.as_mut() {
                b.set_if_neq(BorderColor::all(deck_rim));
            }
        }
        SlotField::DeckArtFrame => {
            if let Some(b) = border.as_mut() {
                b.set_if_neq(BorderColor::all(deck_acc.with_alpha(0.55)));
            }
        }
        SlotField::DeckArtImage => {
            if let Some(handle) = resolved_deck_art(seat, deck_art, images) {
                if let Some(image_node) = img.as_mut() {
                    if image_node.image != handle {
                        image_node.image = handle;
                    }
                } else {
                    commands.entity(entity).try_insert(ImageNode::new(handle));
                }
                if let Some(v) = vis.as_mut() {
                    v.set_if_neq(Visibility::Inherited);
                }
            } else if let Some(v) = vis.as_mut() {
                v.set_if_neq(Visibility::Hidden);
            }
        }
        SlotField::DeckCrestIcon => {
            let icon = if seat.deck_private {
                glyph::LOCK
            } else {
                glyph::LIBRARY
            }
            .to_string();
            set_text(text.as_mut(), &icon);
        }
        SlotField::DeckName => {
            if text.as_ref().is_some_and(|t| t.0 != seat.deck_name) {
                set_text(text.as_mut(), &seat.deck_name);
                commands
                    .entity(entity)
                    .insert(ElideText::new(&seat.deck_name));
            }
            if let Some(c) = color.as_mut() {
                c.set_if_neq(TextColor(if seat.deck_private {
                    palette::INK.with_alpha(0.72)
                } else {
                    palette::INK
                }));
            }
        }
        SlotField::DeckRank => {
            set_text(text.as_mut(), deck_rank_display(seat));
            if let Some(c) = color.as_mut() {
                c.set_if_neq(TextColor(deck_acc));
            }
        }
        SlotField::DeckEloSep => {
            let show = !seat.deck_elo.is_empty();
            node.display = if show { Display::Flex } else { Display::None };
        }
        SlotField::DeckElo => {
            let show = !seat.deck_elo.is_empty();
            node.display = if show { Display::Flex } else { Display::None };
            set_text(text.as_mut(), &seat.deck_elo);
        }
        SlotField::DeckStatsRow => {
            node.display = if has_deck_stats {
                Display::Flex
            } else {
                Display::None
            };
        }
        SlotField::DeckWins => set_text(text.as_mut(), &dw),
        SlotField::DeckLosses => set_text(text.as_mut(), &dl),
        SlotField::DeckDraws => set_text(text.as_mut(), &dd),
        SlotField::DeckRate => set_text(text.as_mut(), &dr),
        SlotField::DeckSubtitle => {
            node.display = if has_deck_stats {
                Display::None
            } else {
                Display::Flex
            };
            let sub = if seat.deck_subtitle.is_empty() {
                seat.format_label.as_str()
            } else {
                seat.deck_subtitle.as_str()
            };
            set_text(text.as_mut(), sub);
        }
        SlotField::DeckBadgeGlow => {
            #[cfg(not(target_arch = "wasm32"))]
            sync_glow(
                commands,
                entity,
                seat.deck_badge,
                current_glow,
                vis.as_mut(),
            );
        }
        SlotField::DeckBadgeArt => {
            #[cfg(not(target_arch = "wasm32"))]
            sync_art(commands, entity, seat.deck_badge, current_art, vis.as_mut());
        }
        SlotField::DeckBadgeFallback => {
            #[cfg(not(target_arch = "wasm32"))]
            let show = seat.deck_badge.is_none();
            #[cfg(target_arch = "wasm32")]
            let show = true;
            if let Some(v) = vis.as_mut() {
                v.set_if_neq(if show {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (commands, entity);
}
