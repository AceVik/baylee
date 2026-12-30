//! An individual chair in the waiting room.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::hud::glyph::{AI_MODEL, HOUSE, PERSON};
use crate::lobby::parts;

mod deck;
mod deck_frame;
pub(in crate::lobby) use deck_frame::install as install_deck_frames;
mod frame;
pub(super) mod grid;
mod identity;
pub(in crate::lobby) mod motion;
pub(super) mod picker;
pub(in crate::lobby) mod reasons;
pub(in crate::lobby) use deck::fit_set_faces;
pub(super) use identity::display_name;

/// Font Awesome's cloud: a model the gateway runs.
const HOSTED: char = '\u{f0c2}';

/// The sign of whoever plays the chair, where no portrait stands.
pub(in crate::lobby) fn figure(seat: &client_core::lobby::GameSeat) -> char {
    let hosted = seat
        .hosted
        .as_ref()
        .is_some_and(client_core::lobby::hosted::HostedChair::standing);
    if hosted || seat.delegated_by.is_some() {
        AI_MODEL
    } else if seat.kind == SeatKind::Ai {
        HOUSE
    } else {
        PERSON
    }
}

#[derive(Clone, Copy)]
struct Chair<'a> {
    state: &'a LobbyState,
    kit: Kit<'a>,
    index: usize,
    seat: &'a client_core::lobby::GameSeat,
    at: u8,
    compact: bool,
    two_rows: bool,
    /// The low card ([`low_cards`]).
    low: bool,
}

pub(super) fn two_touch_rows(kit: Kit, game: &GameSummary) -> bool {
    kit.m.touch()
        && game.seats.len() > 4
        && matches!(kit.m.frame, ShellFrame::Wide | ShellFrame::Vast)
}

/// Whether the seats stand in several rows where the window has not the height
/// for full cards: each is then as low as its picture beside its name, with
/// one row for its deck, and all of them are in sight above the chat. A
/// finger's targets do not shrink: on a phone, where every table's seats are
/// low cards two across, they stand in one row beside the name.
pub(super) fn low_cards(kit: Kit, game: &GameSummary) -> bool {
    let across = match kit.m.frame {
        ShellFrame::Wide | ShellFrame::Vast => 4,
        ShellFrame::Narrow => 2,
        ShellFrame::Phone => return kit.m.touch(),
        ShellFrame::Compact => return false,
    };
    kit.m.low && !kit.m.touch() && game.seats.len() > across
}

/// This kit with controls `side` high, or as high as a finger needs.
pub(super) fn sized(kit: Kit, side: f32) -> Kit {
    let side = kit
        .m
        .scaled(side)
        .max(if kit.m.touch() { kit.m.hit } else { 0. });
    let m = crate::shellkit::ShellMetrics {
        hit: side,
        control: side,
        ..kit.m
    };
    Kit { m, ..kit }
}

/// One seat's card: number, who, deck, the fit or the warning, Ready on the
/// player's own, `⋯` for the host. Answers the anchor its open menu hangs
/// from: `(seat, entity, is the AI ▾)`.
#[allow(clippy::too_many_lines, clippy::too_many_arguments)] // one seat's card, in visual order
fn seat_card(
    commands: &mut Commands,
    parent: Entity,
    details: Entity,
    state: &LobbyState,
    m: Metrics,
    kit: Kit,
    index: usize,
    seat: &client_core::lobby::GameSeat,
    walked: &mut usize,
) -> Option<(u8, Entity, bool)> {
    // Every control of every seat is one item of the seats' grid, in
    // reading order (`KEYBOARD.md` §1.4 "Grid of rows").
    let mut walk = |commands: &mut Commands, control: Entity| {
        crate::lobby::orders::item(
            commands,
            control,
            &crate::lobby::orders::ROOM,
            "seats",
            *walked,
        );
        *walked += 1;
    };
    let lobby = &state.lobby;
    let game = &lobby.games()[index];
    let lang = lobby.lang();
    let at = u8::try_from(seat.seat).unwrap_or(0);
    let mut anchor = None;
    let compact =
        game.seats.len() > 3 || !matches!(kit.m.frame, ShellFrame::Wide | ShellFrame::Vast);
    let accent = seat.team.map_or(
        if seat.you {
            tokens::ACCENT
        } else {
            tokens::MUTED
        },
        teams::tint,
    );
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    let online_card = mcp::online::card(state, game, at);
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    let online_status = online_card.as_ref().map(|(phrase, _)| *phrase);
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    let online_status: Option<Phrase> = None;
    let chair = Chair {
        state,
        kit,
        index,
        seat,
        at,
        compact,
        two_rows: two_touch_rows(kit, game),
        low: low_cards(kit, game),
    };
    // A low card's deck row, and the small controls beside its name.
    let (chair, kit) = if chair.low {
        let deck = sized(kit, 40.);
        (Chair { kit: deck, ..chair }, sized(kit, 28.))
    } else {
        (chair, kit)
    };
    let card = frame::card(commands, parent, chair, accent);
    let header = parts::row(commands, kit, false);
    let sides = frame::Sides::of(commands, chair);
    let (empty, name) = identity::draw(commands, sides, header, card, chair, accent, online_status);
    teams::drag::source(commands, card, state, game, seat, &name);
    commands.entity(header).add_child(sides.number);
    if !chair.low {
        commands.entity(header).add_child(sides.tools);
    }
    let tools = sides.tools;
    let line = frame::deck_row(commands, chair, accent);
    commands.entity(card).add_child(line);
    if game.places.is_some() {
        if game.yours {
            commands
                .entity(card)
                .insert(crate::lobby::carry::Target::Seat(at));
        }
        let map = places::map_button(commands, kit, game, at);
        walk(commands, map);
        commands.entity(sides.map).add_child(map);
    }
    let agents = parts::row(commands, kit, !chair.low);
    commands
        .entity(agents)
        .entry::<Node>()
        .and_modify(|mut n| n.justify_content = JustifyContent::Center);
    if empty {
        // An open chair: the host may give it to the house or a model.
        if game.yours && !crate::lobby::lan::alone(state) {
            let ai = parts::icon_button(
                commands,
                kit,
                '\u{f544}',
                Press::Shared(SharedPress::OpenMenu(ShellMenu::SeatAi(at))),
            );
            controls::attach_tooltip(commands, ai, kit, Phrase::RoomAi.text(lang));
            walk(commands, ai);
            anchor = Some((at, ai, true));
            commands.entity(agents).add_child(ai);
            // Desktop builds only (M-3): nothing to spawn elsewhere. A
            // desktop without its bridge shows the control off, with why.
            let press = Press::Room(RoomPress::OpenChair(index, seat.seat));
            let llm = match state.llm.offer() {
                crate::tableseats::Offer::Absent => None,
                crate::tableseats::Offer::Ready | crate::tableseats::Offer::Missing => {
                    Some(parts::icon_button(commands, kit, AI_MODEL, press))
                }
            };
            if let Some(llm) = llm {
                let hint = if matches!(state.llm.offer(), crate::tableseats::Offer::Missing) {
                    commands.entity(llm).insert(controls::Disabled);
                    Phrase::RoomNoBridge
                } else {
                    Phrase::RoomLanguageModel
                };
                controls::attach_tooltip(commands, llm, kit, hint.text(lang));
                walk(commands, llm);
                commands.entity(agents).add_child(llm);
            }
            // A model the gateway runs: any platform, registered hosts only,
            // and only when one is open to this account.
            if lobby.offers_hosted() {
                let press = Press::Room(RoomPress::HostedOpen(index, seat.seat));
                let name = Phrase::HostedEntry.text(lang);
                let hosted = if chair.low {
                    let sign = parts::icon_button(commands, kit, HOSTED, press);
                    controls::attach_tooltip(commands, sign, kit, name);
                    sign
                } else {
                    parts::menu_button(commands, kit, name, Weight::Secondary, press)
                };
                walk(commands, hosted);
                commands.entity(agents).add_child(hosted);
            }
        }
        // An order that failed left the chair open: say why.
        if let Some(failed) = seat.hosted.as_ref().filter(|h| !h.standing()) {
            let said = crate::lobby::parts::line(
                commands,
                kit,
                &failed.said(lang),
                kit.m.small,
                tokens::GOLD,
            );
            commands.entity(card).add_child(said);
        }
    }

    deck::summary(commands, card, line, chair, &mut walk);
    if !game.setup.modes.same_deck
        && let Some(drawn) = state.ai_decks.drawn(&game.id, seat.seat)
    {
        let said = parts::line(
            commands,
            kit,
            &Phrase::AiDecksDrawnNow.fill(lang, &[drawn]),
            kit.m.small,
            tokens::GOLD,
        );
        commands.entity(card).add_child(said);
    }
    // Ready: a large toggle on my own card (the host starts instead).
    if seat.you && !game.yours {
        let ready = game.i_am_ready();
        let has_deck = if game.setup.modes.same_deck {
            game.shared_deck.is_some()
        } else {
            !seat.deck.is_empty()
        };
        let words = crate::lobby::parts::line(
            commands,
            kit,
            Phrase::Ready.text(lang),
            kit.m.text,
            tokens::INK,
        );
        let toggle = controls::toggle(
            commands,
            kit,
            ready,
            Press::Room(RoomPress::Ready(index, !ready)),
        );
        if !has_deck || lobby.busy() {
            commands
                .entity(toggle)
                .insert(crate::shellkit::controls::Disabled);
            controls::attach_tooltip(
                commands,
                toggle,
                kit,
                if has_deck {
                    Phrase::VeilTalking.text(lang)
                } else if game.setup.modes.same_deck {
                    Phrase::RoomSharedWait.text(lang)
                } else {
                    Phrase::PlayPickToStart.text(lang)
                },
            );
        }
        walk(commands, toggle);
        // A localized deck action can use the entire row, especially before
        // the guest has picked a deck. Never shrink it under the ready switch.
        // A low card has no row to spare and no menu for a guest: it stands
        // where the host's controls would.
        let readiness = parts::row(commands, kit, false);
        commands
            .entity(readiness)
            .add_children(&[words, toggle])
            .entry::<Node>()
            .and_modify(|mut n| n.justify_content = JustifyContent::Center);
        let holder = if chair.low { tools } else { card };
        commands.entity(holder).add_child(readiness);
    }
    let setup = if game.yours {
        lobby.room_draft().map_or(&game.setup, |d| &d.setup)
    } else {
        &game.setup
    };
    let personal = setup.seats.get(seat.seat as usize);
    let life = teams::life(setup, at);
    if game.yours || personal.is_some_and(|s| !s.permanents.is_empty()) {
        let hp = parts::badge_with(commands, kit, '\u{f004}', &life.to_string(), tokens::GOLD);
        let pos = controls::hit(commands, kit, hp, Press::Room(RoomPress::Position(at)));
        controls::attach_tooltip(commands, pos, kit, Phrase::RoomStartingPosition.text(lang));
        walk(commands, pos);
        commands.entity(sides.life).add_child(pos);
    } else {
        let hp = parts::badge_with(commands, kit, '\u{f004}', &life.to_string(), tokens::GOLD);
        commands.entity(sides.life).add_child(hp);
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    let offer_online = mcp::online::can_offer(state, game, seat) && online_status.is_none();
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    let offer_online = false;
    // The local AI's pairing action is also the first item of its menu.
    // Two rows need the height of that duplicate shortcut for the decks.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    let setup = online_card.as_ref().is_some_and(|(s, p)| {
        *s != Phrase::RoomMcpOnlineRetiring && p.as_ref().is_some_and(|p| p.api.is_none())
    }) || state.offline.as_ref().is_some_and(|o| {
        o.mcp()
            .and_then(|table| table.pairing(at))
            .is_some_and(|p| p.api.is_none())
    });
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    let pair_shortcut = setup
        || offer_online
        || (!chair.two_rows
            && !chair.low
            && game.yours
            && crate::lobby::lan::alone(state)
            && at != 0
            && !seat.you
            && seat.kind == SeatKind::Ai);
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    let pair_shortcut = false;
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    if pair_shortcut {
        let press = Press::Room(RoomPress::Mcp(if setup {
            mcp::Press::Setup(at)
        } else {
            mcp::Press::Pair(at)
        }));
        let caption = if !compact && !empty {
            Phrase::McpSetupTitle.text(lang)
        } else {
            "MCP"
        };
        let link = agent_button(
            commands,
            kit,
            chair.low,
            ('\u{f0c1}', caption),
            Weight::Ghost,
            press,
        );
        controls::attach_tooltip(
            commands,
            link,
            kit,
            if setup {
                Phrase::McpSetupTitle
            } else {
                Phrase::RoomMcpPair
            }
            .text(lang),
        );
        walk(commands, link);
        commands.entity(agents).add_child(link);
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    let proposal = mcp::online::proposal(state, game, seat) && online_status.is_none();
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    let proposal = false;
    if proposal {
        let (caption, hint) = if let Some(o) = seat.mcp_offer {
            let source = format!(
                "P{} · {}",
                o.from.saturating_add(1),
                if o.api { "API" } else { "MCP" }
            );
            let status = if o.approved {
                Phrase::AgentApproved
            } else {
                Phrase::AgentPending
            };
            (source, status.text(lang))
        } else {
            ("MCP / API".into(), Phrase::AgentPropose.text(lang))
        };
        let link = agent_button(
            commands,
            kit,
            chair.low,
            (
                if seat.mcp_offer.is_some_and(|o| o.approved) {
                    '\u{f00c}'
                } else {
                    '\u{f0c1}'
                },
                &caption,
            ),
            if seat.mcp_offer.is_some() {
                Weight::Primary
            } else {
                Weight::Ghost
            },
            Press::Shared(SharedPress::OpenMenu(ShellMenu::Seat(at))),
        );
        if chair.low {
            controls::attach_tooltip(commands, link, kit, &format!("{caption}\n{hint}"));
        } else {
            controls::attach_tooltip(commands, link, kit, hint);
        }
        walk(commands, link);
        commands.entity(agents).add_child(link);
        if state.menu == Some(ShellMenu::Seat(at)) {
            anchor = Some((at, link, false));
        }
    }
    if (game.yours && empty && !crate::lobby::lan::alone(state)) || pair_shortcut || proposal {
        let holder = if chair.low { tools } else { card };
        commands.entity(holder).add_child(agents);
    } else {
        commands.entity(agents).despawn();
    }
    if (game.yours && (!empty || offer_online)) || online_status.is_some() {
        let more = crate::lobby::parts::icon_button(
            commands,
            kit,
            crate::lobby::parts::ELLIPSIS,
            Press::Shared(SharedPress::OpenMenu(ShellMenu::Seat(at))),
        );
        crate::lobby::widgets::elevate_hit_button(commands, more);
        walk(commands, more);
        if !proposal && (!empty || state.menu == Some(ShellMenu::Seat(at))) {
            anchor = Some((at, more, false));
        }
        commands.entity(tools).add_child(more);
    }
    // A language model of this client's in this chair: what it plays.
    if let Some(planned) = state.llm.planned(seat.seat).filter(|_| game.yours) {
        let current = state.llm.current(seat.seat);
        let caption = current.as_ref().map_or_else(
            || planned.model.clone(),
            baylee_client_core::llmseat::models::Resolved::caption,
        );
        let effort = planned
            .effort
            .clone()
            .unwrap_or_else(|| Phrase::RoomLlmEffortOwn.text(lang).to_string());
        let plays = crate::lobby::parts::line(
            commands,
            kit,
            &Phrase::RoomLlmPlays.fill(lang, &[&caption, &effort]),
            kit.m.small,
            tokens::INK,
        );
        let said = state
            .llm
            .said(seat.seat)
            .unwrap_or_else(|| Phrase::RoomLlmStarting.text(lang).to_string());
        let status = crate::lobby::parts::line(commands, kit, &said, kit.m.small, tokens::MUTED);
        let edit = controls::button(
            commands,
            kit,
            Phrase::ShellEdit.text(lang),
            Weight::Ghost,
            Live::Yes,
            None,
            Press::Room(RoomPress::OpenChair(index, seat.seat)),
        );
        let row_ = crate::lobby::parts::row(commands, kit, true);
        commands.entity(row_).add_children(&[plays, status, edit]);
        commands.entity(card).add_child(row_);
    }
    // A hosted model: its state and where the game's data goes, for
    // everyone at the table; Take back for the host.
    if let Some(hosted) = seat.hosted.as_ref().filter(|h| h.standing()) {
        let row_ = crate::lobby::parts::row(commands, kit, true);
        let said =
            crate::lobby::parts::line(commands, kit, &hosted.said(lang), kit.m.small, tokens::INK);
        commands.entity(row_).add_child(said);
        if let Some(caption) = hosted.model_caption() {
            let model =
                crate::lobby::parts::line(commands, kit, &caption, kit.m.small, tokens::MUTED);
            commands.entity(row_).add_child(model);
        }
        let goes = crate::lobby::parts::line(
            commands,
            kit,
            &hosted.data_goes(lang),
            kit.m.small,
            tokens::MUTED,
        );
        commands.entity(row_).add_child(goes);
        if game.yours {
            let back = controls::button(
                commands,
                kit,
                Phrase::HostedTakeBack.text(lang),
                Weight::Ghost,
                Live::Yes,
                None,
                Press::Room(RoomPress::HostedCancel(index, seat.seat)),
            );
            walk(commands, back);
            commands.entity(row_).add_child(back);
        }
        commands.entity(card).add_child(row_);
    }
    if state.room_setup_seat == Some(at) {
        let drawer = super::panel(commands, details, kit, tokens::GOLD);
        let header = parts::row(commands, kit, true);
        let caption = parts::caption(commands, kit, &places::name(game, kit, at));
        commands.entity(header).add_child(caption);
        if game.yours {
            let gap = parts::grow(commands);
            let wizard = controls::button_with_icon(
                commands,
                kit,
                crate::hud::glyph::ASSIST,
                Phrase::StartAssistant.text(lang),
                Weight::Secondary,
                Live::Yes,
                None,
                Press::Room(RoomPress::Preset(presets::Action::Open(Some(at)))),
            );
            walk(commands, wizard);
            commands.entity(header).add_children(&[gap, wizard]);
        }
        commands.entity(drawer).add_child(header);
        if game.yours && !game.setup.two_headed_giant && game.setup.game_type.is_none() {
            let adjust =
                |delta| Press::Room(RoomPress::RoomAdjust(Adjustment::SeatLife(at, delta)));
            let values = parts::row(commands, kit, true);
            let label = parts::glyph_line(
                commands,
                kit,
                '\u{f004}',
                Phrase::RoomLife.text(lang),
                tokens::INK,
            );
            let step = controls::stepper_room(
                commands,
                kit,
                &life.to_string(),
                "999",
                adjust(-1),
                adjust(1),
            );
            commands.entity(values).add_children(&[label, step]);
            for value in [20, 30, 40] {
                let quick = controls::chip(
                    commands,
                    kit,
                    &value.to_string(),
                    life == value,
                    None,
                    false,
                    adjust(value - life),
                );
                if value == life {
                    commands.entity(quick).insert(controls::Disabled);
                } else {
                    walk(commands, quick);
                }
                commands.entity(values).add_child(quick);
            }
            if personal.is_some_and(|s| s.life.is_some()) {
                let reset = controls::button(
                    commands,
                    kit,
                    Phrase::RoomDefault.text(lang),
                    Weight::Ghost,
                    Live::Yes,
                    None,
                    adjust(0),
                );
                walk(commands, reset);
                commands.entity(values).add_child(reset);
            }
            commands.entity(drawer).add_child(values);
        }
        cards::draw(commands, drawer, state, kit, m, at, personal, game.yours);
        if game.yours && lobby.room_dirty() {
            let apply = controls::button(
                commands,
                kit,
                Phrase::SheetApply.text(lang),
                Weight::Primary,
                Live::Yes,
                None,
                Press::Room(RoomPress::SaveRoom(false)),
            );
            commands.entity(drawer).add_child(apply);
        }
    } else if personal.is_some_and(|p| !p.permanents.is_empty()) {
        let count = personal.map_or(0, |s| s.permanents.len());
        let note = crate::lobby::parts::line(
            commands,
            kit,
            &Phrase::RoomStartingCards.fill(lang, &[&count.to_string()]),
            kit.m.small,
            tokens::MUTED,
        );
        commands.entity(card).add_child(note);
    }
    anchor
}

/// A chair's way to an agent: named, or its sign alone where the card is low
/// and the tooltip names it.
fn agent_button(
    commands: &mut Commands,
    kit: Kit,
    low: bool,
    (sign, caption): (char, &str),
    weight: Weight,
    press: Press,
) -> Entity {
    if low {
        parts::icon_button(commands, kit, sign, press)
    } else {
        controls::button_with_icon(commands, kit, sign, caption, weight, Live::Yes, None, press)
    }
}
