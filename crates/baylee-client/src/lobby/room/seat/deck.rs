//! What a chair says of its deck, and the way to choose another.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::hud::glyph::DICE;
use crate::lobby::room::aidecks::{self, Press as Pick};
use client_core::lobby::{ListedDeck, tablerules};

/// Font Awesome's thumbtack: one deck, always the same.
const PIN: char = '\u{f08d}';
/// Font Awesome's bookmark: as it was last time.
const KEPT: char = '\u{f02e}';

/// A room lists names, not deck IDs. Never borrow art from an unrelated
/// person's same-named deck, or guess between two local copies.
pub(super) fn local_deck(chair: Chair<'_>) -> Option<&client_core::lobby::DeckSummary> {
    let seat = chair.seat;
    if seat.deck.is_empty() || !(seat.you || seat.kind == SeatKind::Ai || !seat.taken) {
        return None;
    }
    // A confirmed private selection also disambiguates two saved decks
    // with the same name. The identifier never becomes a display field.
    #[cfg(not(target_arch = "wasm32"))]
    if seat.you
        && let Some((id, revision)) =
            crate::lobby::http::submitted::worn::confirmed_deck(chair.state)
    {
        if chair
            .state
            .central_handle()?
            .listed_deck_revision(id)
            .ok()?
            != revision
        {
            return None;
        }
        let wanted = id.to_string();
        return chair.state.lobby.decks().iter().find(|deck| {
            deck.id == wanted && deck.name == seat.deck && deck.format == seat.format
        });
    }
    let mut found = chair
        .state
        .lobby
        .decks()
        .iter()
        .filter(|deck| deck.name == seat.deck);
    let deck = found.next()?;
    found.next().is_none().then_some(deck)
}

fn warning(chair: Chair, game: &GameSummary, format: Option<&str>) -> Option<String> {
    let lang = chair.kit.lang();
    if chair.seat.off_list {
        return Some(Phrase::RoomOffList.text(lang).into());
    }
    let warned = chair.seat.deck_warning.as_ref();
    if warned.is_some_and(baylee_cardtext::DeckWarning::against_the_deck) {
        return Some(Phrase::RoomDeckWarnings.text(lang).into());
    }
    format?;
    (!tablerules::admits(game, &chair.seat.format)).then(|| {
        let theirs = tablerules::table_words(lang, game).unwrap_or_default();
        Phrase::RoomOtherFormat.fill(lang, &[&theirs])
    })
}

/// A card in a deck's colours where no picture stands, with a sign on it or
/// plain.
fn emblem(
    commands: &mut Commands,
    kit: Kit,
    width: f32,
    identity: &str,
    sign: Option<char>,
) -> Entity {
    let card = commands
        .spawn((
            Node {
                width: kit.m.px(width),
                height: kit.m.px(width * 457. / 626.),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(kit.m.px(6.)),
                ..default()
            },
            parts::identity_gradient(identity),
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .id();
    if let Some(sign) = sign {
        commands.entity(card).with_child((
            Text::new(sign.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.text),
            TextColor(tokens::ACCENT.with_alpha(0.86)),
            Pickable::IGNORE,
        ));
    }
    card
}

fn label(
    commands: &mut Commands,
    parent: Entity,
    kit: Kit,
    text: &str,
    size: f32,
    tint: Color,
) -> Entity {
    let line = commands
        .spawn((
            Text::new(text),
            crate::hud::tf_bold(kit.fonts, size),
            TextColor(tint),
            crate::buildui::ElideText::new(text),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(line);
    line
}

/// The room between the parts of a deck's face.
fn gap(chair: Chair) -> f32 {
    if chair.compact { 5. } else { 10. }
}

/// How tall the deck field stands.
fn field_height(chair: Chair) -> f32 {
    let tall = if chair.low {
        40.
    } else if chair.compact {
        58.
    } else {
        68.
    };
    chair.kit.m.hit.max(chair.kit.m.scaled(tall))
}

fn deck_face(commands: &mut Commands, chair: Chair, mine: bool) -> Entity {
    let kit = chair.kit;
    let ground = if mine {
        tokens::CONTROL.with_alpha(0.78)
    } else {
        tokens::OPAQUE.with_alpha(0.54)
    };
    let face = commands
        .spawn((
            if mine { Role::Button } else { Role::Row },
            Node {
                width: percent(100),
                min_width: px_fixed(0.),
                height: px_fixed(field_height(chair)),
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(kit.m.px(if chair.compact { 6. } else { 9. })),
                column_gap: kit.m.px(gap(chair)),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(kit.m.px(10.)),
                ..default()
            },
            BackgroundColor(ground),
            BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::new(tokens::INK.with_alpha(0.06), percent(0)),
                ColorStop::new(Color::NONE, percent(85)),
            ])),
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .id();
    if mine {
        controls::attach_live_feel(commands, kit.look(), face, ground, Weight::Secondary);
    }
    face
}

/// The decks an AI draws one of, laid over each other like a hand, the first
/// on top; and one credit line for all of their painters. A picture whose
/// painter has no room left on that line is a plain card in its deck's
/// colours instead: the credit would else be cut to nothing.
fn fan(
    commands: &mut Commands,
    chair: Chair,
    set: &[ListedDeck],
) -> Option<(Vec<Entity>, client_core::lobby::shelf::DeckArt)> {
    let kit = chair.kit;
    let game = &chair.state.lobby.games()[chair.index];
    let mut decks: Vec<_> = set
        .iter()
        .filter_map(|deck| aidecks::known(chair.state, game, chair.seat.seat, deck))
        .map(|deck| (deck.art(), deck.identity))
        .collect();
    // The pictures first, in the host's order.
    decks.sort_by_key(|(art, _)| art.is_none());
    decks.truncate(if chair.compact { 2 } else { 3 });
    let first = decks.first()?.0.clone()?;
    // A card's width, what is seen of each behind it, letters of credit.
    let (width, step, room) = if chair.compact {
        (36., 17., 18)
    } else {
        (46., 10., 18)
    };
    let mut credit = first.artist.trim().to_owned();
    let mut cards = Vec::new();
    for (at, (art, identity)) in decks.iter().enumerate() {
        let shown = art.as_ref().filter(|art| {
            let painter = art.artist.trim();
            if credit.split(" · ").any(|one| one == painter) {
                return true;
            }
            let longer = format!("{credit} · {painter}");
            let fits = longer.chars().count() <= room;
            if fits {
                credit = longer;
            }
            fits
        });
        let card = match shown {
            Some(art) => parts::art_picture(commands, kit, art, width),
            None => emblem(commands, kit, width, identity, None),
        };
        let back = kit.m.px(step - width - gap(chair));
        commands
            .entity(card)
            .insert(ZIndex(-i32::try_from(at).unwrap_or(0)))
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.flex_shrink = 0.;
                if at > 0 {
                    node.margin.left = back;
                }
            });
        cards.push(card);
    }
    let credit = client_core::lobby::shelf::DeckArt {
        artist: credit,
        ..first
    };
    Some((cards, credit))
}

/// A set's face has two forms: its pictures with their painters, and words
/// alone where the chair is too narrow for both. How wide it is only the
/// layout knows ([`fit_set_faces`]).
#[derive(Component)]
pub(in crate::lobby) struct SetFace {
    /// What stands from [`Self::from`] on, and what stands below it.
    wide: Vec<Entity>,
    tight: Vec<Entity>,
    /// In the kit's pixels.
    from: f32,
}

/// Shows each set's face in the form its width allows, and keeps that for
/// the next drawing of the room: its chairs are all equally wide.
pub(in crate::lobby) fn fit_set_faces(
    mut state: ResMut<crate::lobby::LobbyState>,
    faces: Query<(&SetFace, &ComputedNode), Changed<ComputedNode>>,
    mut nodes: Query<&mut Node>,
) {
    for (face, size) in &faces {
        let width = size.size().x * size.inverse_scale_factor();
        if width <= 0. {
            continue;
        }
        let wide = width >= face.from;
        for (parts, stands) in [(&face.wide, wide), (&face.tight, !wide)] {
            for &part in parts {
                if let Ok(mut node) = nodes.get_mut(part)
                    && (node.display != Display::None) != stands
                {
                    node.display = form(stands);
                }
            }
        }
        if state.ai_decks.wide_faces != wide {
            state.bypass_change_detection().ai_decks.wide_faces = wide;
        }
    }
}

fn form(stands: bool) -> Display {
    if stands { Display::Flex } else { Display::None }
}

/// What a chair with several decks shows: how many, and which.
fn set_preview(
    commands: &mut Commands,
    face: Entity,
    chair: Chair,
    name: &str,
    warning: Option<&str>,
    set: &[ListedDeck],
) {
    let kit = chair.kit;
    let fan = fan(commands, chair, set);
    let (mut wide, mut tight) = (Vec::new(), Vec::new());
    if let Some((cards, _)) = &fan {
        commands.entity(face).add_children(cards);
        wide.clone_from(cards);
    } else if !chair.compact {
        let placeholder = emblem(commands, kit, 66., "", Some(DICE));
        commands.entity(face).add_child(placeholder);
    }
    let words = words(commands, face);
    let size = kit.m.text * if chair.compact { 0.89 } else { 0.94 };
    let title = label(commands, words, kit, name, size, tokens::INK);
    if chair.compact {
        let count = Phrase::DecksTotal.text_count(kit.lang(), set.len());
        wide.push(title);
        tight.push(label(commands, words, kit, &count, size, tokens::INK));
    }
    let more = second_line(commands, words, chair, warning);
    if let Some((_, art)) = &fan {
        let credit = parts::art_credit(commands, kit, kit.lang(), art);
        commands.entity(words).add_child(credit);
        wide.push(credit);
        tight.extend(more);
    }
    let stands = chair.state.ai_decks.wide_faces;
    for (parts, stands) in [(&wide, stands), (&tight, !stands)] {
        for &part in parts {
            commands
                .entity(part)
                .entry::<Node>()
                .and_modify(move |mut node| node.display = form(stands));
        }
    }
    // The pictures, the marks, the gaps, and a painter's name of 16 letters.
    let from = kit.m.scaled(if chair.compact { 200. } else { 260. });
    commands.entity(face).insert(SetFace { wide, tight, from });
}

/// The column of words in a deck's face.
fn words(commands: &mut Commands, face: Entity) -> Entity {
    let words = commands
        .spawn((
            Node {
                flex_grow: 1.,
                flex_basis: px(0),
                min_width: px(0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(face).add_child(words);
    words
}

/// What is wrong with the chair's deck, else its format.
fn second_line(
    commands: &mut Commands,
    words: Entity,
    chair: Chair,
    warning: Option<&str>,
) -> Option<Entity> {
    let kit = chair.kit;
    if let Some(reason) = warning {
        // Four seats across leave the row little: one short word there, and
        // the tab beside it says the rest.
        let reason = if chair.compact {
            Phrase::RoomDeckWarned.text(kit.lang())
        } else {
            reason
        };
        return Some(label(
            commands,
            words,
            kit,
            reason,
            kit.m.small,
            tokens::GOLD,
        ));
    }
    // A low card names the deck alone where nothing is wrong with it.
    if chair.low || chair.seat.format.is_empty() {
        return None;
    }
    let format = client_core::lobby::shelf::format_label(kit.lang(), &chair.seat.format);
    let line = label(commands, words, kit, &format, kit.m.small, tokens::MUTED);
    // PLATFORM(browser): the ranked frame comes with the account code.
    #[cfg(not(target_arch = "wasm32"))]
    if chair.seat.you && !chair.seat.guest && !chair.seat.deck.is_empty() {
        super::deck_frame::caption(commands, line, chair);
    }
    Some(line)
}

fn preview(
    commands: &mut Commands,
    face: Entity,
    chair: Chair,
    mine: bool,
    name: &str,
    warning: Option<&str>,
    set: &[ListedDeck],
) {
    if set.len() > 1 {
        return set_preview(commands, face, chair, name, warning, set);
    }
    let kit = chair.kit;
    // One fixed deck of the server's is not among the player's own.
    let fixed = set.first().and_then(|one| {
        let game = &chair.state.lobby.games()[chair.index];
        aidecks::known(chair.state, game, chair.seat.seat, one)
    });
    let deck = if mine {
        fixed.as_ref().or_else(|| local_deck(chair))
    } else {
        None
    };
    // A warning always keeps its own line. Never draw the picture without
    // its artist on a dedicated, adjacent dark ground.
    let art = deck
        .filter(|_| warning.is_none())
        .and_then(client_core::lobby::DeckSummary::art);
    // At four seats across, a placeholder costs about a third of the
    // space for the name. Keep that space for text on every narrow seat.
    if let Some(art) = &art {
        let width = if matches!(kit.m.frame, ShellFrame::Phone | ShellFrame::Compact) {
            34.
        } else if chair.compact {
            38.
        } else {
            66.
        };
        let picture = parts::art_picture(commands, kit, art, width);
        commands.entity(face).add_child(picture);
    } else if !chair.compact {
        let placeholder = emblem(
            commands,
            kit,
            66.,
            deck.map_or("", |d| d.identity.as_str()),
            Some(crate::hud::glyph::LIBRARY),
        );
        commands.entity(face).add_child(placeholder);
    }
    let words = words(commands, face);
    // Keep the distinguishing suffix of long deck names, as for the
    // player above. Pixel elision still handles wide glyphs and resizing.
    let short = (chair.compact && !chair.seat.deck.is_empty())
        .then(|| display_name(name, if art.is_some() { 13 } else { 18 }));
    let shown = short.as_deref().unwrap_or(name);
    let size = kit.m.text * if chair.compact { 0.89 } else { 0.94 };
    label(commands, words, kit, shown, size, tokens::INK);
    if let Some(art) = &art {
        let credit = parts::art_credit(commands, kit, kit.lang(), art);
        commands.entity(words).add_child(credit);
    } else {
        second_line(commands, words, chair, warning);
    }
}

/// What a chair's deck says on the pointer: every deck it may play, where
/// they came from, the format and what is wrong with it.
fn hint(
    chair: Chair,
    name: &str,
    set: &[ListedDeck],
    remembered: bool,
    warning: Option<&str>,
    fits: bool,
) -> String {
    let lang = chair.kit.lang();
    let seat = chair.seat;
    let mut lines = vec![name.to_owned()];
    if set.len() > 1 {
        lines.extend(set.iter().map(|deck| format!("· {}", deck.name)));
    }
    if remembered {
        lines.push(Phrase::AiDecksRemembered.text(lang).to_owned());
    }
    if !seat.deck.is_empty() && !seat.format.is_empty() {
        lines.push(client_core::lobby::shelf::format_label(lang, &seat.format));
    }
    if let Some(reason) = warning {
        lines.push(reason.to_owned());
    } else if fits {
        lines.push(Phrase::RoomMatchFormat.text(lang).to_owned());
    }
    lines.join("\n")
}

/// A deck row the viewer may change: the whole of it opens the picker.
fn opener(commands: &mut Commands, chair: Chair, face: Entity, marks: Entity, tip: &str) -> Entity {
    let Chair {
        state, kit, seat, ..
    } = chair;
    let arrow = if state.room_deck_seat == Some(seat.seat) {
        crate::hud::glyph::CHEVRON_UP
    } else {
        crate::hud::glyph::CHEVRON_DOWN
    };
    mark(commands, marks, kit, arrow, tokens::MUTED);
    let hit = controls::hit(
        commands,
        kit,
        face,
        Press::Room(RoomPress::RoomDeckPicker(seat.seat)),
    );
    commands
        .entity(hit)
        .entry::<Node>()
        .and_modify(|mut node| node.width = percent(100));
    controls::attach_tooltip(commands, hit, kit, tip);
    hit
}

pub(super) fn summary(
    commands: &mut Commands,
    card: Entity,
    line: Entity,
    chair: Chair,
    walk: &mut impl FnMut(&mut Commands, Entity),
) {
    let Chair {
        state,
        kit,
        seat,
        index,
        ..
    } = chair;
    let game = &state.lobby.games()[index];
    let lang = kit.lang();
    let mine = can_pick_deck(game, seat, crate::lobby::lan::alone(state));
    let set = if aidecks::unmanned(seat) {
        state.lobby.chair_decks(&game.id, seat.seat)
    } else {
        &[]
    };
    let several = set.len() > 1;
    let one_of = Phrase::AiDecksOneOf.text_count(lang, set.len());
    let name = if several {
        one_of.as_str()
    } else if !seat.deck.is_empty() {
        seat.deck.as_str()
    } else if mine {
        Phrase::RoomPickDeck.text(lang)
    } else {
        Phrase::RoomNoDeck.text(lang)
    };
    let format = client_core::lobby::play::table_format(game).filter(|&f| {
        !seat.deck.is_empty() && !seat.format.is_empty() && f != client_core::lobby::play::DUEL
    });
    let warning = warning(chair, game, format);
    let face = deck_face(commands, chair, mine);
    if warning.is_some() {
        super::reasons::make_room(commands, face, kit);
    }
    preview(commands, face, chair, mine, name, warning.as_deref(), set);
    #[cfg(not(target_arch = "wasm32"))]
    if !seat.deck.is_empty() {
        super::deck_frame::attach(commands, face, chair);
        if seat.you && !seat.guest {
            super::deck_frame::medal(commands, face, chair);
        }
    }
    let remembered = state.ai_decks.remembered(&game.id, seat.seat) && !set.is_empty();
    let tip = hint(
        chair,
        name,
        set,
        remembered,
        warning.as_deref(),
        format.is_some(),
    );
    // One under the other where the words need the room beside a picture.
    let marks = if (chair.compact || several) && (mine || format.is_some()) {
        mark_column(commands, face, kit)
    } else {
        face
    };
    if remembered {
        mark(commands, marks, kit, KEPT, tokens::ACCENT);
    }
    if warning.is_none() && format.is_some() {
        mark(
            commands,
            marks,
            kit,
            crate::hud::glyph::CHECK,
            tokens::READY,
        );
    }
    let deck_line = if mine {
        let line = opener(commands, chair, face, marks, &tip);
        walk(commands, line);
        line
    } else {
        commands
            .entity(face)
            .insert((Pickable::default(), crate::lobby::hint::HoverHint(tip)));
        face
    };
    commands.entity(line).add_child(deck_line);
    if let Some(label) = &warning {
        let height = field_height(chair);
        let tab = super::reasons::tab(commands, line, chair, label, height);
        // The reasons stand under their own seat, also at the right edge.
        commands.entity(tab).insert(controls::TooltipFrame(card));
        walk(commands, tab);
    }
    if mine && (several || aidecks::has_ai(state, seat)) {
        // The row gives the button its place and keeps the rest.
        commands
            .entity(deck_line)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.width = Val::Auto;
                node.min_width = px(0);
                node.flex_grow = 1.;
                node.flex_basis = px(0);
            });
        let other = switch(commands, chair, several);
        walk(commands, other);
        commands.entity(line).add_child(other);
    }
}

/// The other way for an AI to have its deck, one click away: a fixed one
/// for a chair that draws, and for the rest the several it drew from last
/// time, or the picker where there are none yet.
fn switch(commands: &mut Commands, chair: Chair, several: bool) -> Entity {
    let Chair {
        state,
        kit,
        seat,
        index,
        ..
    } = chair;
    let lang = kit.lang();
    let again = if several {
        Vec::new()
    } else {
        aidecks::last_several(state, &state.lobby.games()[index], seat)
    };
    let (sign, words, press) = if several {
        (
            PIN,
            Phrase::AiDecksFixOne.text(lang).to_owned(),
            Pick::Open(seat.seat, false),
        )
    } else if again.len() > 1 {
        (
            DICE,
            Phrase::AiDecksAgain.text_count(lang, again.len()),
            Pick::Again(seat.seat),
        )
    } else {
        (
            DICE,
            Phrase::AiDecksRandom.text(lang).to_owned(),
            Pick::Open(seat.seat, true),
        )
    };
    let button = parts::icon_button(commands, kit, sign, Press::Room(RoomPress::AiDecks(press)));
    controls::attach_tooltip(commands, button, kit, &words);
    button
}

/// Share one slim column between the arrow by the name and the verdict by
/// the format, leaving the same room for text on editable and remote seats.
fn mark_column(commands: &mut Commands, face: Entity, kit: Kit) -> Entity {
    let rail = commands
        .spawn((
            Node {
                width: kit.m.px(16.),
                flex_direction: FlexDirection::ColumnReverse,
                align_items: AlignItems::Center,
                row_gap: kit.m.px(6.),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(face).add_child(rail);
    rail
}

fn mark(commands: &mut Commands, face: Entity, kit: Kit, symbol: char, tint: Color) {
    commands.entity(face).with_child((
        Text::new(symbol.to_string()),
        crate::hud::icon_tf(kit.fonts, kit.m.small * 0.85),
        TextColor(tint),
        Node {
            flex_shrink: 0.,
            ..default()
        },
        Pickable::IGNORE,
    ));
}

#[cfg(test)]
mod tests;
