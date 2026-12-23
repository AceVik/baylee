//! The room's deck picker: the shared sheet, for the player's own chair and
//! for an AI's. A person has one deck; an AI may have several, and the
//! server's own decks are offered to it beside the player's.
use super::deck::local_deck;
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::lobby::deck_picker::{self, Dialog, LeagueMark, StatusBadge, TileConfig};
use crate::lobby::form::{self, Tone};
use crate::lobby::room::aidecks::{self, Group, Press as Pick, Shelf};
use client_core::lobby::{DeckSummary, Support};
use std::borrow::Cow;

/// Tiles on one page: the house offers some hundred decks.
const PAGE: usize = 12;

/// One deck of the list.
struct Entry<'a> {
    shelf: Shelf,
    group: Group,
    at: usize,
    deck: Cow<'a, DeckSummary>,
}

/// Every deck this chair may be offered, by group.
fn offered(state: &LobbyState, unmanned: bool) -> Vec<Entry<'_>> {
    let shared = if unmanned && state.lobby.several_decks() != Support::No {
        &state.lobby.library().house[..]
    } else {
        &[]
    };
    let own = state.lobby.decks().iter().enumerate();
    let mut all: Vec<Entry> = own
        // Offline the decks every install brings are in both lists.
        .filter(|(_, deck)| !shared.iter().any(|one| one.id == deck.id))
        .map(|(at, deck)| Entry {
            shelf: Shelf::Mine,
            group: Group::Mine,
            at,
            deck: Cow::Borrowed(deck),
        })
        .collect();
    for group in [Group::House, Group::Preconstructed] {
        all.extend(
            shared
                .iter()
                .enumerate()
                .filter(|(_, deck)| {
                    (deck.kind == "preconstructed") == (group == Group::Preconstructed)
                })
                .map(|(at, deck)| Entry {
                    shelf: Shelf::Shared,
                    group,
                    at,
                    deck: Cow::Owned(aidecks::shared(state, deck)),
                }),
        );
    }
    all
}

/// The entries that pass the picker's search and filters, group by group,
/// those the table takes first.
fn sifted<'a, 'b>(
    chair: Chair,
    all: &'b [Entry<'a>],
    fitting: impl Fn(&DeckSummary) -> bool,
) -> Vec<&'b Entry<'a>> {
    let lobby = &chair.state.lobby;
    let mut found = Vec::new();
    for group in [Group::Mine, Group::House, Group::Preconstructed] {
        let members: Vec<&Entry> = all.iter().filter(|entry| entry.group == group).collect();
        let decks: Vec<DeckSummary> = members
            .iter()
            .map(|entry| entry.deck.clone().into_owned())
            .collect();
        let mut kept: Vec<&Entry> = deck_picker::filter_and_sort(
            &decks,
            lobby.staged_delete(),
            None,
            lobby.field(Field::DeckSearch),
            &chair.state.deck_picker,
        )
        .into_iter()
        .map(|at| members[at])
        .filter(|entry| !chair.state.deck_picker.only_fitting || fitting(&entry.deck))
        .collect();
        kept.sort_by_key(|entry| !fitting(&entry.deck));
        found.extend(kept);
    }
    found
}

fn title_of(group: Group) -> Phrase {
    match group {
        Group::All | Group::Chosen => Phrase::AiDecksAllGroups,
        Group::Mine => Phrase::ShellMyDecks,
        Group::House => Phrase::ShellHouseDecks,
        Group::Preconstructed => Phrase::AiDecksPrecons,
    }
}

pub(in crate::lobby::room) fn draw(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    kit: Kit,
    scroll: &Scrolled,
    index: usize,
) {
    let game = &state.lobby.games()[index];
    let Some(seat) = game
        .seats
        .iter()
        .find(|seat| state.room_deck_seat == Some(seat.seat))
        .filter(|seat| can_pick_deck(game, seat, crate::lobby::lan::alone(state)))
    else {
        return;
    };
    let chair = Chair {
        state,
        kit,
        index,
        seat,
        at: u8::try_from(seat.seat).unwrap_or(0),
        compact: false,
        two_rows: false,
        low: false,
    };
    let lang = kit.lang();
    let unmanned = aidecks::unmanned(seat);
    let choice = &state.ai_decks;
    let several = unmanned && choice.several();

    let all = offered(state, unmanned);
    let fitting = |deck: &DeckSummary| {
        if unmanned {
            aidecks::refusal(game, deck, lang).is_none()
        } else {
            deck.blocked.is_empty()
                && (!aidecks::names_formats(game)
                    || client_core::lobby::tablerules::admits(game, &deck.format))
        }
    };
    let found = sifted(chair, &all, fitting);
    let chosen = |entry: &Entry| choice.chosen().contains(&entry.deck.id);
    let shown: Vec<&Entry> = found
        .iter()
        .copied()
        .filter(|entry| match choice.group() {
            _ if !unmanned => true,
            Group::All => true,
            Group::Chosen => chosen(entry),
            group => entry.group == group,
        })
        .collect();

    let lead = lead(commands, chair, several, &all, &found);
    let pages = shown.len().div_ceil(PAGE);
    let page = state.deck_picker.page.min(pages.saturating_sub(1));
    let body = page_of(commands, chair, &shown, page);

    let filter = aidecks::names_formats(game).then(|| {
        deck_picker::filter_button(
            commands,
            kit,
            Phrase::RoomMatchFormat.text(lang),
            state.deck_picker.only_fitting,
            deck_picker::DeckPickerPress::ToggleFitting,
        )
    });
    let mut footer: Vec<Entity> = deck_picker::pager(commands, kit, page, pages)
        .into_iter()
        .collect();
    if several {
        footer.extend(settle(commands, chair));
    }
    let title = format!(
        "P{}  ·  {}",
        seat.seat + 1,
        if unmanned {
            Phrase::AiDecksTitle
        } else {
            Phrase::RoomPickDeck
        }
        .text(lang)
    );
    deck_picker::dialog(
        commands,
        root,
        state,
        kit,
        scroll,
        Dialog {
            title: &title,
            lead: &lead,
            filter,
            format: None,
            close: Press::Room(RoomPress::AiDecks(Pick::Close)),
            tiles: &[],
            extra: &body,
            matches: shown.len(),
            footer: &footer,
        },
    );
}

/// What stands above the decks: the two ways and the groups for an AI, the
/// frame's question for a player.
fn lead(
    commands: &mut Commands,
    chair: Chair,
    several: bool,
    all: &[Entry],
    found: &[&Entry],
) -> Vec<Entity> {
    let Chair {
        state, kit, seat, ..
    } = chair;
    let mut lead = Vec::new();
    if aidecks::unmanned(seat) {
        lead.push(mode(commands, chair, several));
        if state.lobby.several_decks() == Support::No {
            let words = Phrase::AiDecksOneHere.text(kit.lang());
            lead.push(form::status(commands, kit, Tone::Warn, words));
        }
        if let Some(why) = state.ai_decks.refused() {
            lead.push(form::status(commands, kit, Tone::Bad, why));
        }
        lead.push(groups(commands, kit, state.ai_decks.group(), all, found));
    } else {
        // PLATFORM(browser): the ranked frame comes with the account code.
        #[cfg(not(target_arch = "wasm32"))]
        if !seat.guest {
            let place = super::panes::column(commands, kit);
            super::deck_frame::ask(commands, place, chair, &mut |commands, control| {
                orders::stop(commands, control, &orders::PICKER, "rating");
            });
            lead.push(place);
        }
    }
    lead
}

/// One page of the decks, each group under its name.
fn page_of(commands: &mut Commands, chair: Chair, shown: &[&Entry], page: usize) -> Vec<Entity> {
    let Chair {
        state, kit, seat, ..
    } = chair;
    let lang = kit.lang();
    let choice = &state.ai_decks;
    let unmanned = aidecks::unmanned(seat);
    let several = unmanned && choice.several();
    let chosen = |entry: &Entry| choice.chosen().contains(&entry.deck.id);
    let full = several && choice.chosen().len() >= state.lobby.most_decks();
    let active = if several { None } else { local_deck(chair) };
    let fixed = choice.chosen().first().filter(|_| unmanned);
    let mut body = Vec::new();
    let mut tiles: Vec<Entity> = Vec::new();
    let mut under: Option<Group> = None;
    let captions = unmanned && matches!(choice.group(), Group::All | Group::Chosen);
    for (place, entry) in shown.iter().skip(page * PAGE).take(PAGE).enumerate() {
        if captions && under != Some(entry.group) {
            flush(commands, kit, &mut body, &mut tiles);
            body.push(parts::caption(
                commands,
                kit,
                title_of(entry.group).text(lang),
            ));
            under = Some(entry.group);
        }
        let selected = if several {
            chosen(entry)
        } else if let Some(fixed) = fixed {
            *fixed == entry.deck.id
        } else {
            active.is_some_and(|deck| deck.id == entry.deck.id)
        };
        let tile = tile(commands, chair, entry, selected, full && !selected);
        orders::item(commands, tile, &orders::PICKER, "tiles", place);
        tiles.push(tile);
    }
    flush(commands, kit, &mut body, &mut tiles);
    if unmanned && state.lobby.library().loading {
        body.push(form::status(
            commands,
            kit,
            Tone::Plain,
            Phrase::AiDecksLoading.text(lang),
        ));
    }
    body
}

/// The tiles gathered so far, as one grid.
fn flush(commands: &mut Commands, kit: Kit, body: &mut Vec<Entity>, tiles: &mut Vec<Entity>) {
    if !tiles.is_empty() {
        body.push(deck_picker::choice_grid(commands, kit, tiles));
        tiles.clear();
    }
}

/// One fixed deck or one of several, what that means, the AI's own deck and
/// whether its next table starts from this choice.
fn mode(commands: &mut Commands, chair: Chair, several: bool) -> Entity {
    let Chair {
        state, kit, seat, ..
    } = chair;
    let lang = kit.lang();
    let line = parts::row(commands, kit, true);
    let modes = controls::segmented(
        commands,
        kit,
        &[
            Phrase::AiDecksFixed.text(lang),
            Phrase::AiDecksRandom.text(lang),
        ],
        usize::from(several),
        |at| Press::Room(RoomPress::AiDecks(Pick::Several(at == 1))),
    );
    orders::items_of(commands, modes, &orders::PICKER, "mode");
    commands.entity(line).add_child(modes);
    // An older server cannot take a chair's deck back.
    if state.lobby.several_decks() != Support::No {
        let own = controls::button_with_icon(
            commands,
            kit,
            '\u{f0e2}',
            Phrase::AiDecksOwn.text(lang),
            Weight::Ghost,
            Live::Yes,
            None,
            Press::Room(RoomPress::AiDecks(Pick::Own)),
        );
        orders::stop(commands, own, &orders::PICKER, "own");
        commands.entity(line).add_child(own);
    }
    if let Some(on) = aidecks::remembers(state, seat) {
        let space = parts::grow(commands);
        let words = parts::line(
            commands,
            kit,
            Phrase::AiDecksRemember.text(lang),
            kit.m.small,
            tokens::INK,
        );
        let toggle = controls::toggle(
            commands,
            kit,
            on,
            Press::Room(RoomPress::AiDecks(Pick::Remember(!on))),
        );
        orders::stop(commands, toggle, &orders::PICKER, "remember");
        let pair = parts::row(commands, kit, false);
        commands.entity(pair).add_children(&[words, toggle]);
        commands.entity(line).add_children(&[space, pair]);
    }
    let column = super::panes::column(commands, kit);
    let hint = form::status(
        commands,
        kit,
        Tone::Plain,
        if several {
            Phrase::AiDecksRandomHint
        } else {
            Phrase::AiDecksFixedHint
        }
        .text(lang),
    );
    commands
        .entity(column)
        .add_children(&[line, hint])
        .entry::<Node>()
        .and_modify(|mut node| node.row_gap = px(6));
    column
}

/// The groups there are decks in, each with what the filters leave of it.
fn groups(
    commands: &mut Commands,
    kit: Kit,
    open: Group,
    entries: &[Entry],
    found: &[&Entry],
) -> Entity {
    let lang = kit.lang();
    let mut all = vec![Group::All, Group::Mine, Group::House, Group::Preconstructed];
    all.retain(|&group| group == Group::All || entries.iter().any(|entry| entry.group == group));
    let count = |group: Group| {
        let held = found
            .iter()
            .filter(|entry| group == Group::All || entry.group == group);
        Some(u32::try_from(held.count()).unwrap_or(u32::MAX))
    };
    let items: Vec<_> = all
        .iter()
        .map(|&group| (title_of(group).text(lang), count(group)))
        .collect();
    let tabs = controls::tabs(
        commands,
        kit,
        &items,
        all.iter()
            .position(|&group| group == open)
            .unwrap_or(usize::MAX),
        |at| Press::Room(RoomPress::AiDecks(Pick::Group(all[at]))),
    );
    commands
        .entity(tabs)
        .entry::<Node>()
        .and_modify(|mut node| node.flex_wrap = FlexWrap::Wrap);
    orders::items_of(commands, tabs, &orders::PICKER, "groups");
    tabs
}

fn tile(
    commands: &mut Commands,
    chair: Chair,
    entry: &Entry,
    selected: bool,
    full: bool,
) -> Entity {
    let Chair {
        state,
        kit,
        seat,
        index,
        ..
    } = chair;
    let lang = kit.lang();
    let game = &state.lobby.games()[index];
    let unmanned = aidecks::unmanned(seat);
    let deck = &*entry.deck;
    let refused = if unmanned {
        aidecks::refusal(game, deck, lang)
    } else {
        // A deck holding a card blocked on this gateway is shown and not
        // offered: the gateway would refuse it, and says why here.
        deck.blocked.first().map(|card| card.sentence(lang))
    };
    // A deck chosen before the table changed its format can still be put
    // back.
    let refused = refused.filter(|_| !(selected && unmanned && state.ai_decks.several()));
    let most = state.lobby.most_decks().to_string();
    let refused = refused.or_else(|| full.then(|| Phrase::AiDecksFull.fill(lang, &[&most])));
    // Its main deck plays as it stands: that is said in place of a verdict
    // that would call the choice wrong.
    let aside = unmanned && deck.legality.only_its_sideboard();
    let mut deck = std::borrow::Cow::Borrowed(deck);
    if aside {
        deck.to_mut().legality = client_core::lobby::DeckLegality::default();
    }
    let deck = &*deck;
    let badge = match &refused {
        Some(why) if unmanned => Some(StatusBadge {
            icon: Some(parts::WARNING),
            text: why.clone(),
            color: tokens::GOLD,
        }),
        _ if aside => Some(StatusBadge {
            icon: None,
            text: Phrase::AiDecksNoSideboard.text(lang).to_owned(),
            color: tokens::MUTED,
        }),
        _ => client_core::lobby::play::table_format(game)
            .filter(|&theirs| theirs != client_core::lobby::play::DUEL)
            .and_then(|_| fit(game, deck, lang)),
    };
    let press = if unmanned && (entry.shelf == Shelf::Shared || state.ai_decks.several()) {
        RoomPress::AiDecks(Pick::Pick(entry.shelf, entry.at))
    } else {
        RoomPress::RoomDeck(index, seat.seat, entry.at)
    };
    let league = LeagueMark::recorded(state, deck, lang).filter(|_| entry.shelf == Shelf::Mine);
    // PLATFORM(browser): the ranked frame comes with the account code.
    #[cfg(not(target_arch = "wasm32"))]
    let framed = league.is_none() && selected && seat.you;
    let tile = deck_picker::deck_tile(
        commands,
        kit,
        lang,
        deck,
        TileConfig {
            selected,
            enabled: refused.is_none(),
            press: Press::Room(press),
            disabled_hint: refused,
            league,
            extra_badge: badge,
            compact: true,
        },
    );
    // PLATFORM(browser): the ranked frame comes with the account code.
    #[cfg(not(target_arch = "wasm32"))]
    if framed {
        super::deck_frame::attach(commands, tile, chair);
    }
    tile
}

/// Whether a deck is of the table's format. Matching format names do not
/// override the deck's verdict. A mismatch, on the other hand, is useful
/// even for a draft.
fn fit(
    game: &GameSummary,
    deck: &DeckSummary,
    lang: client_core::i18n::Lang,
) -> Option<StatusBadge> {
    if !client_core::lobby::tablerules::admits(game, &deck.format) {
        let theirs = client_core::lobby::tablerules::table_words(lang, game).unwrap_or_default();
        return Some(StatusBadge {
            icon: Some(parts::WARNING),
            text: Phrase::RoomOtherFormat.fill(lang, &[&theirs]),
            color: tokens::GOLD,
        });
    }
    (!deck.legality.illegal() && deck.blocked.is_empty()).then(|| StatusBadge {
        icon: None,
        text: Phrase::RoomFits.text(lang).to_owned(),
        color: tokens::ACCENT,
    })
}

/// How many are chosen, which shows them, and the button that uses them.
fn settle(commands: &mut Commands, chair: Chair) -> [Entity; 2] {
    let Chair { state, kit, .. } = chair;
    let lang = kit.lang();
    let choice = &state.ai_decks;
    let count = choice.chosen().len();
    let on = choice.group() == Group::Chosen;
    let said = Phrase::AiDecksChosen.fill(
        lang,
        &[&count.to_string(), &state.lobby.most_decks().to_string()],
    );
    let held = if count == 0 {
        // Where the chip will stand, so the footer keeps its shape.
        let words = parts::line(commands, kit, &said, kit.m.small, tokens::MUTED);
        let place = parts::row(commands, kit, false);
        commands
            .entity(place)
            .add_child(words)
            .entry::<Node>()
            .and_modify(|mut node| node.justify_content = JustifyContent::Center);
        place
    } else {
        let to = if on { Group::All } else { Group::Chosen };
        let press = Press::Room(RoomPress::AiDecks(Pick::Group(to)));
        let chip = controls::chip(commands, kit, &said, on, None, false, press);
        orders::stop(commands, chip, &orders::PICKER, "chosen");
        chip
    };
    let apply = controls::button_with_icon(
        commands,
        kit,
        crate::hud::glyph::CHECK,
        if count == 1 {
            Phrase::AiDecksUseOne
        } else {
            Phrase::AiDecksUse
        }
        .text(lang),
        Weight::Primary,
        if count == 0 {
            Live::No(Phrase::AiDecksPickFirst.text(lang))
        } else if state.lobby.busy() {
            Live::No(Phrase::VeilTalking.text(lang))
        } else {
            Live::Yes
        },
        None,
        Press::Room(RoomPress::AiDecks(Pick::Use)),
    );
    orders::stop(commands, apply, &orders::PICKER, "use");
    [held, apply]
}
