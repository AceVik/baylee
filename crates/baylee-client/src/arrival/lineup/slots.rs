#[allow(clippy::wildcard_imports)]
use super::*;

/// A casual standing may already include its format, e.g. "Commander · Gold II".
fn player_shows_format(seat: &Seat, lang: Lang) -> bool {
    let title = player_rank_display(seat, lang);
    !seat.format_label.is_empty()
        && (title == seat.format_label
            || title
                .strip_prefix(&seat.format_label)
                .is_some_and(|suffix| suffix.starts_with(" · ")))
}

pub(super) fn role(seat: &Seat, lang: Lang) -> Option<&str> {
    let word = seat
        .ai
        .map(baylee_client_core::aiplayers::kind_name)
        .or(seat.own.then_some(Phrase::You))?
        .text(lang);
    (word != display_handle(seat)).then_some(word)
}

pub(super) fn season_note(seat: &Seat, lang: Lang) -> &str {
    if seat.player_rank.is_empty() {
        ""
    } else {
        role(seat, lang).unwrap_or_default()
    }
}

pub(super) fn deck_rating(seat: &Seat, lang: Lang) -> &str {
    let rating = deck_rank_display(seat);
    if rating == seat.format_label && player_shows_format(seat, lang) {
        if seat.own
            && !seat.deck_private
            && seat.deck_name != Phrase::ArrivalDeckUndisclosed.text(lang)
        {
            return Phrase::RankedChosenDeck.text(lang);
        }
        return "";
    }
    rating
}

pub(super) fn deck_note(seat: &Seat, lang: Lang) -> &str {
    if !seat.deck_subtitle.is_empty() && seat.deck_subtitle != seat.format_label {
        return &seat.deck_subtitle;
    }
    if deck_rank_display(seat) == seat.format_label || player_shows_format(seat, lang) {
        return "";
    }
    &seat.format_label
}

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
    for row in slot_nodes.iter_mut() {
        #[cfg(not(target_arch = "wasm32"))]
        let (entity, slot, _, _, _, _, _, mut svis, _, _, simg) = row;
        #[cfg(target_arch = "wasm32")]
        let (entity, slot, _, _, _, _, _, mut svis, simg) = row;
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

type StatText = (String, String, String, String);

struct ChangedSeat<'a> {
    before: &'a Seat,
    seat: &'a Seat,
    player: StatText,
    deck: StatText,
}

pub(super) fn apply_slot_updates(
    commands: &mut Commands,
    slot_nodes: &mut Query<SlotRow<'_>, SlotFilter>,
    before: &[Seat],
    seats: &[Seat],
    deck_art: &HashMap<String, Handle<Image>>,
    images: Option<&Assets<Image>>,
    lang: Lang,
) {
    // Many slots share a seat. Format its two records once, and never write
    // unshortened names back over a measured ellipsis on a stats-only update.
    let changes: Vec<_> = before
        .iter()
        .zip(seats)
        .map(|(before, seat)| {
            (before != seat).then(|| ChangedSeat {
                before,
                seat,
                player: format_stat_values(seat.season_stats.unwrap_or_default(), lang),
                deck: format_stat_values(seat.deck_stats.unwrap_or_default(), lang),
            })
        })
        .collect();
    for row in slot_nodes.iter_mut() {
        #[cfg(not(target_arch = "wasm32"))]
        let (entity, slot, snode, stext, scolor, sborder, sbg, svis, sart, sglow, simg) = row;
        #[cfg(target_arch = "wasm32")]
        let (entity, slot, snode, stext, scolor, sborder, sbg, svis, simg) = row;
        let Some(Some(change)) = changes.get(slot.seat) else {
            continue;
        };
        update_slot_in_place(
            commands,
            entity,
            slot.field,
            change,
            deck_art,
            images,
            lang,
            snode,
            stext,
            scolor,
            sborder,
            sbg,
            svis,
            simg,
            #[cfg(not(target_arch = "wasm32"))]
            sart.copied(),
            #[cfg(not(target_arch = "wasm32"))]
            sglow.copied(),
        );
    }
}

pub(super) fn format_stat_values(stats: SeasonStats, lang: Lang) -> StatText {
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
    change: &ChangedSeat<'_>,
    deck_art: &HashMap<String, Handle<Image>>,
    images: Option<&Assets<Image>>,
    lang: Lang,
    mut node: Mut<'_, Node>,
    mut text: Option<Mut<'_, Text>>,
    mut color: Option<Mut<'_, TextColor>>,
    mut border: Option<Mut<'_, BorderColor>>,
    mut bg: Option<Mut<'_, BackgroundColor>>,
    mut vis: Option<Mut<'_, Visibility>>,
    mut img: Option<Mut<'_, ImageNode>>,
    #[cfg(not(target_arch = "wasm32"))] current_art: Option<RankArt>,
    #[cfg(not(target_arch = "wasm32"))] current_glow: Option<RankGlow>,
) {
    let seat = change.seat;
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
        if let Some(art) = portrait::glow_art(wanted) {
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
    let (pw, pl, pd, pr) = &change.player;
    let has_deck_stats = seat.deck_stats.is_some_and(|s| s.games > 0);
    let (dw, dl, dd, dr) = &change.deck;
    let mut show = |visible| {
        let next = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != next {
            node.display = next;
        }
    };

    match field {
        SlotField::CardFrame => {
            #[cfg(not(target_arch = "wasm32"))]
            if change.before.player_frame != seat.player_frame {
                commands
                    .entity(entity)
                    .insert(crate::rank_art::table::SeatFrame::Player(seat.player_frame));
            }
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
            if display_handle(change.before) != name {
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
        SlotField::PlayerEloSep => show(!seat.player_elo.is_empty()),
        SlotField::PlayerElo => {
            show(!seat.player_elo.is_empty());
            set_text(text.as_mut(), &seat.player_elo);
        }
        SlotField::SeasonStatsRow => show(has_season),
        SlotField::SeasonWins => set_text(text.as_mut(), pw),
        SlotField::SeasonLosses => set_text(text.as_mut(), pl),
        SlotField::SeasonDraws => set_text(text.as_mut(), pd),
        SlotField::SeasonRate => set_text(text.as_mut(), pr),
        SlotField::SeasonEmpty => {
            let note = season_note(seat, lang);
            show(!has_season && !note.is_empty());
            set_text(text.as_mut(), note);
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
            #[cfg(not(target_arch = "wasm32"))]
            if change.before.deck_badge != seat.deck_badge {
                commands
                    .entity(entity)
                    .insert(crate::rank_art::table::SeatFrame::deck(seat.deck_badge));
            }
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
            if change.before.deck_name != seat.deck_name {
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
            set_text(text.as_mut(), deck_rating(seat, lang));
            if let Some(c) = color.as_mut() {
                c.set_if_neq(TextColor(deck_acc));
            }
        }
        SlotField::DeckEloSep => show(!seat.deck_elo.is_empty()),
        SlotField::DeckElo => {
            show(!seat.deck_elo.is_empty());
            set_text(text.as_mut(), &seat.deck_elo);
        }
        SlotField::DeckStatsRow => show(has_deck_stats),
        SlotField::DeckWins => set_text(text.as_mut(), dw),
        SlotField::DeckLosses => set_text(text.as_mut(), dl),
        SlotField::DeckDraws => set_text(text.as_mut(), dd),
        SlotField::DeckRate => set_text(text.as_mut(), dr),
        SlotField::DeckSubtitle => {
            let note = deck_note(seat, lang);
            show(!has_deck_stats && !note.is_empty());
            set_text(text.as_mut(), note);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_casual_plate_mentions_the_format_once_and_keeps_real_ratings() {
        for lang in [Lang::De, Lang::En] {
            for ai in [false, true] {
                let name = if ai { "Iris" } else { Phrase::You.text(lang) };
                let mut s = seat(name, !ai, ai, None, None, lang);
                s.deck_name = "Allytifact".into();
                s.format_label = "Commander".into();
                s.deck_rank.clone_from(&s.format_label);
                let lines = [
                    player_rank_display(&s, lang),
                    season_note(&s, lang),
                    deck_rating(&s, lang),
                    deck_note(&s, lang),
                ];
                assert_eq!(lines.iter().filter(|&&line| line == "Commander").count(), 1);
                assert!(!lines.contains(&Phrase::RankedUnranked.text(lang)));
                s.player_rank = "Commander · Gold II".into();
                s.deck_rank = "Silver I".into();
                s.deck_subtitle.clone_from(&s.format_label);
                assert_eq!(player_rank_display(&s, lang), "Commander · Gold II");
                assert_eq!(deck_rating(&s, lang), "Silver I");
                assert!(deck_note(&s, lang).is_empty());
                s.deck_subtitle = Phrase::ArrivalDeckRating.text(lang).into();
                assert_eq!(deck_note(&s, lang), Phrase::ArrivalDeckRating.text(lang));
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn glowing_requires_painted_seasonal_art() {
        assert!(portrait::glow_art(None).is_none());
        for deck in [false, true] {
            assert!(portrait::glow_art(RankArt::badge("unranked", None, deck, None)).is_none());
            assert!(portrait::glow_art(RankArt::badge("gold", Some(2), deck, None)).is_some());
        }
    }
}
