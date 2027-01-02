//! Deck rows and their quantity actions.

#[allow(clippy::wildcard_imports)] // the builder module's shared vocabulary
use super::*;

/// The ink a deck's card is named in: red for one no game here takes, be it
/// blocked or not written yet.
pub(crate) fn card_ink(deck: &DeckBuilder, card: &PoolCard) -> Color {
    if deck.blocked(card.index).is_some() || !card.plays() {
        tokens::DANGER
    } else {
        tokens::INK
    }
}

/// What the check has against a card, in a word; the sentence is the
/// overview's and the card's. A card on trial is allowed, and wears its mark
/// in gold. Both say why and since when to a pointer over them. A deck row
/// and the commander's own place wear it alike.
pub(crate) fn check_mark(
    commands: &mut Commands,
    kit: Kit,
    state: &LobbyState,
    slot: usize,
) -> Option<Entity> {
    let deck = state.lobby.builder();
    let lang = state.lobby.lang();
    let said = state.lobby.ban_mark(deck.card(slot)?.index, lang);
    let trial = said.as_ref().is_some_and(|mark| mark.trial);
    let (word, ink) = deck
        .badge(slot)
        .map(|word| (word, tokens::DANGER))
        .or_else(|| trial.then_some((Phrase::BansOnTrial, tokens::GOLD)))?;
    let badge = crate::buildui::legality::badge(commands, kit, word.text(lang), ink);
    if let Some(mark) = said {
        commands.entity(badge).insert((
            crate::lobby::HoverHint(mark.text),
            Pickable {
                should_block_lower: false,
                is_hoverable: true,
            },
        ));
    }
    Some(badge)
}

/// One deck row: print, name (and its printing), pips, `− n +`, `⋯`. A card
/// no game takes says so under its name, on a red ground. Its
/// number is the copies the list holds, one fewer than the deck's for a card
/// that leads it.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // one row: where, which, and what it reads
pub(crate) fn deck_row(
    commands: &mut Commands,
    kit: Kit,
    state: &LobbyState,
    prefs: Option<&baylee_client_core::prefs::Preferences>,
    zone: Zone,
    at: usize,
    order: usize,
    top: f32,
    pitch: f32,
) -> Option<Entity> {
    let deck = state.lobby.builder();
    let entry = deck.entries(zone).get(at)?;
    let card = deck.card(entry.slot)?;
    let (is_deck_fav, is_global_fav) = super::pool::fav_flags(state, prefs, &card.english_name);
    let m = kit.m;
    let height = pitch - m.scaled(4.0);
    let hover = crate::buildui::print_hover(deck, card, Some(&entry.print), state.lobby.lang());
    let mut row_node = frame(kit, top, height);
    row_node.column_gap = m.px(6.0);
    let (ground, hot) = row_ground(card);
    let row = commands
        .spawn((
            Role::Row,
            row_node,
            BackgroundColor(ground),
            crate::ambience::Feel::tinting_to(ground, hot),
            Press::Build(BuildPress::InspectRow(at)),
            hover.clone(),
            DeckRowAt(order, ground),
            crate::lobby::carry::Row(entry.slot, zone),
        ))
        .id();
    let thumb = print(
        commands,
        &hover,
        (height - m.scaled(6.0)).max(m.scaled(20.0)),
    );
    crate::lobby::preview::editions::track(commands, row, thumb, entry.slot, &entry.print);
    commands.entity(thumb).insert((
        Press::Build(if m.touch() || deck.adventure() {
            BuildPress::InspectRow(at)
        } else {
            BuildPress::PickRowPrint(at)
        }),
        Pickable::default(),
    ));
    let ink = card_ink(deck, card);
    let r_dot =
        super::pool::rarity_dot(commands, kit, deck.entry_rarity(entry), state.lobby.lang());
    // Stack the optional printing badge directly under the card name instead of
    // competing with it horizontally, so long German names stay readable and
    // print marks never collapse to an illegible `...`.
    let mut under = Vec::new();
    if let Some(why) = card.waiting() {
        under.push(waiting::tag(commands, kit, why, m.small * 0.85));
    }
    let chosen = print_mark(&entry.print);
    if !chosen.is_empty() && deck.limited().is_none() {
        let mark = cell(
            commands,
            kit,
            &chosen,
            m.small * 0.85,
            tokens::ACCENT,
            false,
        );
        under.push(mark);
    }
    let name = cell(commands, kit, &card.name, m.text, ink, false);
    let title_block = if under.is_empty() {
        commands.entity(name).insert(Node {
            min_width: m.px(92.0),
            flex_shrink: 1.0,
            flex_grow: 2.0,
            flex_basis: px_fixed(0.0),
            overflow: Overflow::clip_x(),
            ..default()
        });
        name
    } else {
        commands.entity(name).insert(Node {
            width: Val::Percent(100.0),
            min_width: px_fixed(0.0),
            overflow: Overflow::clip_x(),
            ..default()
        });
        let mark = line(commands, kit, &under);
        commands.entity(mark).insert(Node {
            width: Val::Percent(100.0),
            min_width: px_fixed(0.0),
            align_items: AlignItems::Center,
            column_gap: m.px(6.0),
            overflow: Overflow::clip_x(),
            ..default()
        });
        let col = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    row_gap: px_fixed(0.0),
                    min_width: m.px(92.0),
                    flex_shrink: 1.0,
                    flex_grow: 2.0,
                    flex_basis: px_fixed(0.0),
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(col).add_children(&[name, mark]);
        col
    };
    let mut kids = vec![thumb, r_dot, title_block];
    if is_deck_fav || is_global_fav {
        let star = commands
            .spawn((
                Text::new("\u{f005}"),
                icon_tf(kit.fonts, m.small * 0.88),
                TextColor(if is_deck_fav {
                    tokens::READY
                } else {
                    tokens::GOLD
                }),
                TextLayout::no_wrap(),
                Node {
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        kids.push(star);
    }
    if let Some(badge) = check_mark(commands, kit, state, entry.slot) {
        kids.push(badge);
    }
    if let Some(cost) =
        crate::manaui::spawn_cost_or_text(commands, kit.fonts, &card.mana_cost, m.small * 1.15)
    {
        // Keep the mana renderer's scaled gap between complete symbols.
        kids.push(cost);
    }
    kids.push(quantity::bounded_stepper(
        commands,
        kit,
        &deck.listed(at, zone).to_string(),
        Press::Build(BuildPress::RemoveRow(at)),
        Press::Build(BuildPress::AddRow(at)),
        add_limit(deck, entry.slot),
    ));
    kids.push(icon_button(
        commands,
        kit,
        mark::MORE,
        state.build.menu == Some(BuildMenu::Deck(at)),
        (
            Press::Build(BuildPress::DeckMenu(at)),
            focus::MenuOpener(BuildMenu::Deck(at)),
        ),
    ));
    commands.entity(row).add_children(&kids);
    Some(row)
}
