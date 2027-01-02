//! A house deck's cards, in a sheet (**View cards**), and the rows of cards
//! other deck previews borrow from it.

#[allow(clippy::wildcard_imports)] // the deck library's own vocabulary
use super::*;

/// Looks up a card by its English name, playable or not.
fn lookup_pool_card(name: &str) -> Option<&'static baylee_cards::pool::PoolCard> {
    let trimmed = name.trim();
    if let Some(index) = baylee_cards::decks::known_by_name(trimmed) {
        return baylee_cards::pool::row_of(index);
    }
    let front = trimmed.split(" // ").next().unwrap_or(trimmed).trim();
    baylee_cards::pool::every_row().iter().find(|c| {
        c.english_name.eq_ignore_ascii_case(trimmed)
            || c.name.eq_ignore_ascii_case(trimmed)
            || c.english_name.eq_ignore_ascii_case(front)
            || c.name.eq_ignore_ascii_case(front)
    })
}

/// Colour of the rarity dot for a `Rarity` value.
pub(crate) fn rarity_dot_color(rarity: baylee_client_core::deckbuilder::Rarity) -> Color {
    match rarity {
        baylee_client_core::deckbuilder::Rarity::Common => Color::srgb(0.60, 0.64, 0.70),
        baylee_client_core::deckbuilder::Rarity::Uncommon => Color::srgb(0.58, 0.76, 0.90),
        baylee_client_core::deckbuilder::Rarity::Rare => Color::srgb(0.95, 0.78, 0.30),
        baylee_client_core::deckbuilder::Rarity::Mythic => Color::srgb(0.96, 0.42, 0.22),
        baylee_client_core::deckbuilder::Rarity::Special
        | baylee_client_core::deckbuilder::Rarity::Bonus => Color::srgb(0.76, 0.52, 0.96),
    }
}

/// Returns a card's verified reference rarity for display when `baylee_cards::pool::PoolCard` is on hand.
fn preview_card_rarity(
    card: &baylee_cards::pool::PoolCard,
) -> baylee_client_core::deckbuilder::Rarity {
    baylee_cards::sides::rarity(baylee_core::ids::CardIndex::new(card.index))
        .unwrap_or(baylee_client_core::deckbuilder::Rarity::Common)
}

/// Categorizes a card's `kinds` into a display section key (`0..=6`).
fn preview_type_section(kinds: &[&str], lang: Lang) -> (u8, &'static str) {
    if kinds.contains(&"Creature") {
        (1, Phrase::DecksSectionCreatures.text(lang))
    } else if kinds.contains(&"Planeswalker") {
        (2, "Planeswalker")
    } else if kinds.contains(&"Instant") || kinds.contains(&"Sorcery") {
        (3, Phrase::DecksSectionSpells.text(lang))
    } else if kinds.contains(&"Artifact") {
        (4, Phrase::DecksSectionArtifacts.text(lang))
    } else if kinds.contains(&"Enchantment") || kinds.contains(&"Battle") {
        (5, Phrase::DecksSectionEnchantments.text(lang))
    } else if kinds.contains(&"Land") {
        (6, Phrase::DecksSectionLands.text(lang))
    } else {
        (5, Phrase::DecksSectionOther.text(lang))
    }
}

/// Builds a `HoverCard` for a compiled `baylee_cards::pool::PoolCard`, honouring
/// any explicit printing (`scryfall_id`, `lang`) and `finish` (`Foil`, `Etched`, etc.)
/// specified by the deck row.
fn hover_for_pool_card(
    card: &baylee_cards::pool::PoolCard,
    print: Option<&baylee_core::deckrow::PrintChoice>,
) -> super::preview::HoverCard {
    let scryfall_id = print
        .and_then(|p| p.scryfall_id.clone())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| card.scryfall_id.to_owned());
    let lang = print
        .and_then(|p| p.lang.clone())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "en".to_owned());
    let core_finish = print
        .and_then(|p| p.finish)
        .unwrap_or(baylee_core::preset::Finish::Normal);
    let view_finish = match core_finish {
        baylee_core::preset::Finish::Normal => baylee_view::Finish::Normal,
        baylee_core::preset::Finish::Foil => baylee_view::Finish::Foil,
        baylee_core::preset::Finish::Etched => baylee_view::Finish::Etched,
        baylee_core::preset::Finish::Holographic => baylee_view::Finish::Holographic,
        baylee_core::preset::Finish::Glitter => baylee_view::Finish::Glitter,
        baylee_core::preset::Finish::Galaxy => baylee_view::Finish::Galaxy,
    };
    let entry = baylee_view::PrintEntry {
        scryfall_id: scryfall_id.clone(),
        lang,
        finish: view_finish,
    };
    let url = (!scryfall_id.is_empty())
        .then(|| {
            baylee_client_core::images::image_url(
                &entry,
                baylee_client_core::images::Face::Front,
                baylee_client_core::images::ArtSize::Normal,
            )
        })
        .flatten();
    let back_url = (card.has_back_image && !scryfall_id.is_empty())
        .then(|| {
            baylee_client_core::images::image_url(
                &entry,
                baylee_client_core::images::Face::Back,
                baylee_client_core::images::ArtSize::Normal,
            )
        })
        .flatten();
    super::preview::HoverCard {
        url,
        back_url,
        finish: baylee_client_core::images::FinishTreatment::from(view_finish),
        index: Some(card.index),
        waiting: baylee_client_core::PoolCard::from_registry(card).waiting(),
    }
}

/// Renders one card entry inside the `Vorlagen -> Ansehen` preview sheet.
#[allow(clippy::too_many_lines)] // Gallery card, Compact card, and List row modes for a preview card
fn spawn_preview_card_entry(
    commands: &mut Commands,
    kit: Kit,
    row_line: &str,
    view: DecksView,
) -> Entity {
    let parsed = baylee_core::deckrow::parse(row_line).ok();
    let count = parsed.as_ref().map_or(1, |r| r.count);
    let card_name = parsed
        .as_ref()
        .map_or_else(|| row_line.trim().to_string(), |r| r.name.clone());
    let print = parsed.as_ref().map(|r| &r.print);
    let pool_card = lookup_pool_card(&card_name);
    let hover = pool_card.map(|pc| hover_for_pool_card(pc, print));

    match view {
        DecksView::Gallery => {
            let tile = commands
                .spawn((
                    Node {
                        width: kit.m.px(136.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: kit.m.px(4.0),
                        padding: UiRect::all(kit.m.px(6.0)),
                        border: UiRect::all(px_fixed(1.0)),
                        border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(tokens::CONTROL.with_alpha(0.45)),
                    BorderColor::all(tokens::BORDER),
                    Pickable::default(),
                ))
                .id();
            if let Some(h) = &hover {
                let pic = super::thumbnails::spawn_sized(
                    commands,
                    h,
                    kit.m.px(124.0),
                    kit.m.px(173.0),
                    px_fixed(6.0),
                );
                commands.entity(tile).insert(h.clone()).add_child(pic);
            }
            let foot = commands
                .spawn((
                    Node {
                        width: percent(100),
                        align_items: AlignItems::Center,
                        column_gap: kit.m.px(5.0),
                        min_width: px_fixed(0.0),
                        overflow: Overflow::clip_x(),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            if let Some(pc) = pool_card {
                let dot = commands
                    .spawn((
                        Node {
                            width: kit.m.px(7.0),
                            height: kit.m.px(7.0),
                            border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        BackgroundColor(rarity_dot_color(preview_card_rarity(pc))),
                        Pickable::IGNORE,
                    ))
                    .id();
                commands.entity(foot).add_child(dot);
            }
            let full_label = format!("{count}× {card_name}");
            let lbl_clip = commands
                .spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_shrink: 1.0,
                        flex_basis: px_fixed(0.0),
                        min_width: px_fixed(0.0),
                        overflow: Overflow::clip_x(),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            let lbl = commands
                .spawn((
                    Text::new(full_label.clone()),
                    crate::hud::tf_bold(kit.fonts, kit.m.small * 0.90),
                    TextColor(tokens::INK),
                    TextLayout::no_wrap(),
                    Node {
                        min_width: px_fixed(0.0),
                        flex_shrink: 1.0,
                        ..default()
                    },
                    crate::buildui::ElideText::new(full_label),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(lbl_clip).add_child(lbl);
            commands.entity(foot).add_child(lbl_clip);
            commands.entity(tile).add_child(foot);
            tile
        }
        DecksView::List | DecksView::Compact => {
            let compact = view == DecksView::Compact;
            let item = commands
                .spawn((
                    Node {
                        width: percent(100),
                        min_height: kit.m.px(if compact { 28.0 } else { 38.0 }),
                        padding: UiRect::axes(
                            kit.m.px(10.0),
                            kit.m.px(if compact { 3.0 } else { 5.0 }),
                        ),
                        column_gap: kit.m.px(8.0),
                        align_items: AlignItems::Center,
                        border: UiRect::all(px_fixed(1.0)),
                        border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                        ..default()
                    },
                    BackgroundColor(tokens::CONTROL.with_alpha(0.38)),
                    BorderColor::all(tokens::BORDER.with_alpha(0.65)),
                    Pickable::default(),
                ))
                .id();
            if let Some(h) = &hover {
                commands.entity(item).insert(h.clone());
                if !compact {
                    let thumb = super::thumbnails::spawn_sized(
                        commands,
                        h,
                        kit.m.px(26.0),
                        kit.m.px(36.0),
                        px_fixed(4.0),
                    );
                    commands.entity(item).add_child(thumb);
                }
            }
            let qty = commands
                .spawn((
                    Text::new(format!("{count}×")),
                    crate::hud::tf_bold(kit.fonts, kit.m.small),
                    TextColor(tokens::ACCENT),
                    Node {
                        min_width: kit.m.px(24.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(item).add_child(qty);
            if let Some(pc) = pool_card {
                let dot = commands
                    .spawn((
                        Node {
                            width: kit.m.px(8.0),
                            height: kit.m.px(8.0),
                            border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        BackgroundColor(rarity_dot_color(preview_card_rarity(pc))),
                        Pickable::IGNORE,
                    ))
                    .id();
                commands.entity(item).add_child(dot);
            }
            let name_node = commands
                .spawn((
                    Text::new(card_name),
                    crate::hud::tf_bold(kit.fonts, kit.m.small * 0.98),
                    TextColor(tokens::INK),
                    Node {
                        flex_grow: 1.0,
                        flex_shrink: 1.0,
                        min_width: px(0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(item).add_child(name_node);
            if let Some(why) = hover.as_ref().and_then(|h| h.waiting) {
                let size = kit.m.small * 0.85;
                let sign = if compact {
                    crate::shellkit::waiting::sign(commands, kit, why, size)
                } else {
                    crate::shellkit::waiting::tag(commands, kit, why, size)
                };
                commands.entity(item).add_child(sign);
            }
            if let Some(pc) = pool_card {
                if !compact && !pc.type_line.is_empty() {
                    let t_lbl = commands
                        .spawn((
                            Text::new(shortened(&pc.type_line, 26)),
                            crate::hud::tf(kit.fonts, kit.m.small * 0.88),
                            TextColor(tokens::MUTED),
                            TextLayout::no_wrap(),
                            Pickable::IGNORE,
                        ))
                        .id();
                    commands.entity(item).add_child(t_lbl);
                }
                if !pc.mana_cost.is_empty()
                    && let Some(cost) = crate::manaui::spawn_cost(
                        commands,
                        kit.fonts,
                        &pc.mana_cost,
                        kit.m.scaled(14.0).max(13.0),
                    )
                {
                    commands.entity(item).add_child(cost);
                }
            }
            item
        }
    }
}

/// Spawns a group of preview card entries (either in a vertical list, a 2-column
/// compact grid, or a wrapping gallery grid).
pub(in crate::lobby) fn spawn_preview_section_container(
    commands: &mut Commands,
    kit: Kit,
    rows: &[String],
    view: DecksView,
) -> Entity {
    let container = match view {
        DecksView::Gallery => commands
            .spawn((
                Node {
                    width: percent(100),
                    flex_shrink: 0.0,
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: kit.m.px(8.0),
                    row_gap: kit.m.px(8.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id(),
        DecksView::Compact => commands
            .spawn((
                Node {
                    display: Display::Grid,
                    width: percent(100),
                    flex_shrink: 0.0,
                    grid_template_columns: vec![RepeatedGridTrack::flex(2, 1.0)],
                    column_gap: kit.m.px(8.0),
                    row_gap: kit.m.px(5.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id(),
        DecksView::List => commands
            .spawn((
                Node {
                    width: percent(100),
                    flex_shrink: 0.0,
                    flex_direction: FlexDirection::Column,
                    row_gap: kit.m.px(5.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id(),
    };
    for line in rows {
        let entry = spawn_preview_card_entry(commands, kit, line, view);
        commands.entity(container).add_child(entry);
    }
    container
}

/// The Vorlagen (`Haus-Decks`) preview sheet (`Ansehen`): header summary card,
/// type-grouping & view-mode toolbar, rich card entries with mana pips, rarity dots,
/// thumbnails & hover previews, and a proper scrollbar (`sheet_box_listed`).
#[allow(clippy::too_many_lines)]
pub(super) fn preview_sheet(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    kit: Kit,
    scrolled: &Scrolled,
) {
    let lobby = &state.lobby;
    let lang = lobby.lang();
    let lib = lobby.library();
    let Some(index) = state.decks.preview else {
        return;
    };
    let Some(deck) = lib.house.get(index) else {
        return;
    };
    let mut body = Vec::new();

    // 1. Summary header card inside the sheet
    let hero = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::FlexStart,
                column_gap: kit.m.px(14.0),
                padding: UiRect::all(kit.m.px(12.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                ..default()
            },
            BorderColor::all(tokens::BORDER),
            parts::identity_gradient(&deck.identity),
            Pickable::IGNORE,
        ))
        .id();
    if let Some(art) = deck.art() {
        let pic = parts::art_with_credit(commands, kit, lang, &art, 96.0);
        if let Some(cmd_name) = deck
            .commanders
            .first()
            .map(String::as_str)
            .or_else(|| deck.signature.as_ref().map(|s| s.name.as_str()))
            && let Some(pc) = lookup_pool_card(cmd_name)
        {
            commands
                .entity(pic)
                .insert((Pickable::default(), hover_for_pool_card(pc, None)));
        }
        commands.entity(hero).add_child(pic);
    }
    let hero_info = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: px(0),
                row_gap: kit.m.px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if !deck.commanders.is_empty() {
        let cmd_lbl = parts::marked_line(
            commands,
            kit,
            '\u{f521}',
            &deck.commanders.join(" & "),
            kit.m.text,
            tokens::GOLD,
        );
        commands.entity(hero_info).add_child(cmd_lbl);
    } else if let Some(sig) = &deck.signature {
        let sig_lbl = parts::line(
            commands,
            kit,
            &sig.name,
            kit.m.small,
            tokens::INK.with_alpha(0.85),
        );
        commands.entity(hero_info).add_child(sig_lbl);
    }
    let meta_badges = parts::row(commands, kit, true);
    if !deck.identity.is_empty() {
        let discs = parts::identity_discs(commands, kit, &deck.identity);
        commands.entity(meta_badges).add_child(discs);
    }
    let fmt_badge = parts::badge(
        commands,
        kit,
        &shelf::format_label(lang, &deck.format),
        tokens::ACCENT,
    );
    commands.entity(meta_badges).add_child(fmt_badge);
    let side = u32::try_from(deck.sideboard).unwrap_or(u32::MAX);
    let count_badge = parts::badge(
        commands,
        kit,
        &deck.led().with_side(lang, side),
        tokens::INK,
    );
    commands.entity(meta_badges).add_child(count_badge);
    commands.entity(hero_info).add_child(meta_badges);

    if !deck.description.is_empty() {
        let desc = parts::line(commands, kit, &deck.description, kit.m.small, tokens::MUTED);
        commands.entity(hero_info).add_child(desc);
    }
    commands.entity(hero).add_child(hero_info);
    body.push(hero);

    // 2. Preview sheet toolbar: Type grouping toggle + 3-option view switcher
    let bar = parts::row(commands, kit, true);
    commands.entity(bar).entry::<Node>().and_modify(|mut n| {
        n.width = percent(100);
        n.justify_content = JustifyContent::SpaceBetween;
    });
    let grouped = !state.decks.preview_ungrouped;
    let group_pill = controls::button_with_icon(
        commands,
        kit,
        '\u{f0ca}',
        Phrase::DecksGroupByType.text(lang),
        if grouped {
            Weight::Primary
        } else {
            Weight::Secondary
        },
        Live::Yes,
        None,
        Press::Decks(DecksPress::TogglePreviewGrouped),
    );
    let modes = [DecksView::List, DecksView::Gallery, DecksView::Compact];
    let p_view = state.decks.preview_view;
    let active_v = modes.iter().position(|&m| m == p_view).unwrap_or(0);
    let view_seg = controls::segmented_icons(
        commands,
        kit,
        &[
            ('\u{f03a}', Phrase::DecksViewList.text(lang)),
            ('\u{f009}', Phrase::DecksViewCardGrid.text(lang)),
            ('\u{f00a}', Phrase::DecksViewCompact.text(lang)),
        ],
        active_v,
        |i| Press::Decks(DecksPress::SetPreviewView(modes[i])),
    );
    commands.entity(bar).add_children(&[group_pill, view_seg]);
    body.push(bar);

    // 3. Card sections
    match &lib.preview {
        Some((id, snapshot)) if *id == deck.id => {
            // The commander stands in its own section, so the sections below
            // hold and count the other cards.
            let parted = snapshot.parted();
            if !parted.leaders.is_empty() {
                body.push(parts::caption(
                    commands,
                    kit,
                    &format!(
                        "{} ({})",
                        Phrase::LibraryCommanders.text(lang),
                        parted.leaders.len()
                    ),
                ));
                body.push(spawn_preview_section_container(
                    commands,
                    kit,
                    &parted.leaders,
                    p_view,
                ));
            }
            if !parted.cards.is_empty() {
                if grouped {
                    let mut buckets: std::collections::BTreeMap<(u8, &'static str), Vec<String>> =
                        std::collections::BTreeMap::new();
                    for line in &parted.cards {
                        let row = baylee_core::deckrow::parse(line).ok();
                        let name = row.as_ref().map_or(line.as_str(), |r| r.name.as_str());
                        let key = lookup_pool_card(name)
                            .map_or((5, Phrase::DecksSectionOther.text(lang)), |pc| {
                                preview_type_section(&pc.kinds, lang)
                            });
                        buckets.entry(key).or_default().push(line.clone());
                    }
                    for ((_, label), rows) in buckets {
                        let section_copies: usize = rows
                            .iter()
                            .map(|l| {
                                baylee_core::deckrow::parse(l)
                                    .map_or(1, |r| usize::try_from(r.count).unwrap_or(1))
                            })
                            .sum();
                        body.push(parts::caption(
                            commands,
                            kit,
                            &format!("{label} ({section_copies})"),
                        ));
                        body.push(spawn_preview_section_container(
                            commands, kit, &rows, p_view,
                        ));
                    }
                } else {
                    body.push(parts::caption(
                        commands,
                        kit,
                        Phrase::LibraryMain.text(lang),
                    ));
                    body.push(spawn_preview_section_container(
                        commands,
                        kit,
                        &parted.cards,
                        p_view,
                    ));
                }
            }
            if !snapshot.sideboard.is_empty() {
                body.push(parts::caption(
                    commands,
                    kit,
                    Phrase::LibrarySide.text(lang),
                ));
                body.push(spawn_preview_section_container(
                    commands,
                    kit,
                    &snapshot.sideboard,
                    p_view,
                ));
            }
        }
        _ => body.push(crate::shellkit::states::skeleton(commands, kit, 6)),
    }

    let close = controls::button(
        commands,
        kit,
        Phrase::ShellClose.text(lang),
        Weight::Ghost,
        Live::Yes,
        None,
        Press::Decks(DecksPress::CloseSheet),
    );
    let add = controls::button_with_icon(
        commands,
        kit,
        crate::hud::glyph::PLUS,
        Phrase::HouseAdd.text(lang),
        Weight::Primary,
        Live::Yes,
        None,
        Press::Decks(DecksPress::Add(index)),
    );
    orders::stop(commands, close, &orders::PREVIEW, "close");
    orders::stop(commands, add, &orders::PREVIEW, "add");
    let surface = surfaces::sheet_box_listed(
        commands,
        kit,
        SheetWidth::Large,
        &deck.name,
        &body,
        &[close, add],
        (
            Scrollable(List::RoomCards),
            ScrollPosition(Vec2::new(0.0, scrolled.get(List::RoomCards))),
        ),
    );
    let close_x = parts::icon_button(
        commands,
        kit,
        crate::hud::glyph::CLOSE,
        Press::Decks(DecksPress::CloseSheet),
    );
    let close_inset = px_fixed(kit.m.pad * 0.55);
    commands
        .entity(close_x)
        .insert(super::hint::HoverHint(
            Phrase::ShellClose.text(lang).to_string(),
        ))
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.position_type = PositionType::Absolute;
            n.top = close_inset;
            n.right = close_inset;
        });
    commands.entity(surface).add_child(close_x);
    let scrim = surfaces::sheet(commands, surface);
    commands
        .entity(scrim)
        .insert(Press::Decks(DecksPress::CloseSheet));
    commands
        .entity(surface)
        .insert(Press::Shared(SharedPress::PickerNothing));
    commands.entity(root).add_child(scrim);
}
