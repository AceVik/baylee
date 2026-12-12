//! Seating is a view of one acknowledged revision. Never optimistically
//! exchange player identities while a host or another person is deciding.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::lobby::parts;
use baylee_protocol::seating::{SeatAction as Move, SeatCommand, SeatLayout, SeatOffer};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Toggle,
    Source(u8),
    Destination(u8),
    Submit(SeatCommand),
}

#[derive(Clone, Copy)]
pub(in crate::lobby) struct Picker {
    revision: u64,
    from: u8,
    to: Option<u8>,
}

fn mine(game: &GameSummary) -> Option<u8> {
    u8::try_from(game.my_seat()?).ok().filter(|&i| i < 8)
}

fn selection(state: &LobbyState, game: &GameSummary, layout: &SeatLayout) -> Option<Picker> {
    let picker = state.place_picker?;
    let me = mine(game)?;
    if picker.revision != layout.revision || (!game.yours && picker.from != me) {
        return Some(Picker {
            revision: layout.revision,
            from: me,
            to: None,
        });
    }
    Some(picker)
}

pub(super) fn handle(
    action: Action,
    state: &mut LobbyState,
    mailbox: &Mailbox,
    scroll: &mut Scrolled,
) {
    let Some(game) = state
        .lobby
        .awaiting()
        .and_then(|h| state.lobby.games().iter().find(|g| g.id == h.game_id))
    else {
        return;
    };
    let (Some(me), Some(layout)) = (mine(game), game.places.as_ref()) else {
        return;
    };
    let revision = layout.revision;
    match action {
        Action::Toggle => {
            let open = state.place_picker.is_none();
            state.place_picker = open.then_some(Picker {
                revision,
                from: me,
                to: None,
            });
            state.teams_edit = false;
            presets::close(state);
            state.room_setup_seat = None;
            state.room_deck_seat = None;
            state.room_card_edit = None;
            state.lobby.park_caret();
            scroll.set(List::Table, 0.);
        }
        Action::Source(from) if game.yours && usize::from(from) < game.seats.len() => {
            state.place_picker = Some(Picker {
                revision,
                from,
                to: None,
            });
        }
        Action::Destination(to) if usize::from(to) < game.seats.len() => {
            if let Some(mut picker) = selection(state, game, layout) {
                picker.to = (picker.from != to && picker.to != Some(to)).then_some(to);
                state.place_picker = Some(picker);
            }
        }
        Action::Submit(cmd) => {
            if state.team_batch.is_some() || state.lobby.busy() {
                return;
            }
            if cmd.revision != revision {
                state.lobby.tell(Phrase::PlaceChanged, &[]);
                return;
            }
            let request = state.lobby.seating(cmd);
            dispatch(state, mailbox, request);
        }
        _ => {}
    }
}

fn press(a: Action) -> Press {
    Press::Room(RoomPress::Places(a))
}

fn name(game: &GameSummary, kit: Kit, i: u8) -> String {
    let Some(s) = game.seats.get(usize::from(i)) else {
        return String::new();
    };
    let label = if s.kind == SeatKind::Ai {
        crate::lobby::ai_name(kit.lang(), s.ai.as_deref().unwrap_or("steady")).to_string()
    } else {
        let handle = s
            .player
            .as_deref()
            .unwrap_or_else(|| Phrase::PlaceAvailable.text(kit.lang()));
        handle
            .rsplit_once('#')
            .map_or(handle, |(n, _)| n)
            .to_string()
    };
    format!("P{} · {}", i + 1, seat::display_name(&label, 16))
}

pub(super) fn bound(state: &LobbyState, s: &client_core::lobby::GameSeat) -> bool {
    s.delegated_by.is_some()
        || s.hosted
            .as_ref()
            .is_some_and(client_core::lobby::hosted::HostedChair::standing)
        || state.llm.planned(s.seat).is_some()
        || (state.offline.is_some() && s.kind == SeatKind::Human && !s.you)
}

fn custom(game: &GameSummary, i: u8) -> bool {
    game.setup
        .seats
        .get(usize::from(i))
        .is_some_and(|s| s.life.is_some() || !s.permanents.is_empty())
}

fn position(game: &GameSummary, kit: Kit, i: u8) -> String {
    let setup = game.setup.seats.get(usize::from(i));
    let life = setup
        .and_then(|s| s.life)
        .unwrap_or(game.setup.starting_life);
    let hp = Phrase::RoomSeatLife.fill(kit.lang(), &[&life.to_string()]);
    let count = setup.map_or(0, |s| s.permanents.len());
    let cards = Phrase::RoomStartingCards.fill(kit.lang(), &[&count.to_string()]);
    format!("{hp}  ·  {cards}")
}

struct Actions<'a> {
    kit: Kit<'a>,
    state: &'a LobbyState,
    line: Entity,
    from: u8,
    to: u8,
    revision: u64,
    order: usize,
}
impl Actions<'_> {
    fn add(&mut self, c: &mut Commands, action: Move, glyph: char, text: &str, weight: Weight) {
        let command = SeatCommand {
            revision: self.revision,
            from: self.from,
            to: self.to,
            action,
        };
        let live = if self.state.lobby.room_dirty() && action != Move::Cancel {
            Live::No(Phrase::PlaceSaveFirst.text(self.kit.lang()))
        } else if self.state.team_batch.is_some() || self.state.lobby.busy() {
            Live::No(Phrase::VeilTalking.text(self.kit.lang()))
        } else {
            Live::Yes
        };
        let e = controls::button_with_icon(
            c,
            self.kit,
            glyph,
            text,
            weight,
            live,
            None,
            press(Action::Submit(command)),
        );
        orders::item(c, e, &orders::ROOM, "place-answers", self.order);
        self.order += 1;
        c.entity(self.line).add_child(e);
    }
}

pub(super) fn rail(
    c: &mut Commands,
    parent: Entity,
    state: &LobbyState,
    kit: Kit,
    game: &GameSummary,
) {
    let (Some(layout), Some(me)) = (game.places.as_ref(), mine(game)) else {
        return;
    };
    let lang = kit.lang();
    let open = state.place_picker.is_some();
    let label = if open {
        Phrase::PlaceClose
    } else {
        Phrase::PlaceOpen
    };
    let toggle = controls::button_with_icon(
        c,
        kit,
        '\u{f362}',
        label.text(lang),
        if open {
            Weight::Primary
        } else {
            Weight::Secondary
        },
        Live::Yes,
        None,
        press(Action::Toggle),
    );
    orders::stop(c, toggle, &orders::ROOM, "places");
    c.entity(parent).add_child(toggle);
    if layout.pinned(me) {
        let note = parts::glyph_line(
            c,
            kit,
            parts::LOCK,
            Phrase::PlaceFixed.text(lang),
            tokens::GOLD,
        );
        c.entity(parent).add_child(note);
    }
}

pub(super) fn editor(
    c: &mut Commands,
    parent: Entity,
    state: &LobbyState,
    kit: Kit,
    game: &GameSummary,
) {
    let (Some(layout), Some(me)) = (game.places.as_ref(), mine(game)) else {
        return;
    };
    for (index, offer) in layout.offers.iter().take(4).enumerate() {
        if usize::from(offer.from) >= game.seats.len()
            || usize::from(offer.to) >= game.seats.len()
            || offer.from >= 8
            || offer.to >= 8
        {
            continue;
        }
        if offer.involves(me) || game.yours && offer.setup {
            decision(c, parent, state, kit, game, *offer, index);
        }
    }
    if let Some(picker) = selection(state, game, layout) {
        choices(c, parent, state, kit, game, picker);
    }
}

fn decision(
    c: &mut Commands,
    parent: Entity,
    state: &LobbyState,
    kit: Kit,
    game: &GameSummary,
    o: SeatOffer,
    index: usize,
) {
    let Some(layout) = &game.places else {
        return;
    };
    let lang = kit.lang();
    let panel = super::panel(c, parent, kit, tokens::GOLD);
    let incoming = !o.setup && game.my_seat() == Some(u32::from(o.to));
    let decide = o.setup && game.yours;
    let title = if decide {
        Phrase::PlaceChooseSetup
    } else if incoming {
        Phrase::PlaceIncoming
    } else {
        Phrase::PlaceWaiting
    };
    let summary = format!(
        "{}   ·   {}  ↔  {}",
        title.text(lang),
        name(game, kit, o.from),
        name(game, kit, o.to)
    );
    let head = parts::glyph_line(c, kit, '\u{f362}', &summary, tokens::GOLD);
    c.entity(panel).add_child(head);
    if decide {
        for i in [o.from, o.to] {
            let cards = game
                .setup
                .seats
                .get(usize::from(i))
                .map_or_default(starting_cards);
            let line = parts::line(
                c,
                kit,
                &format!("P{}  ·  {}{}", i + 1, position(game, kit, i), cards),
                kit.m.small,
                tokens::INK,
            );
            c.entity(panel).add_child(line);
        }
    }
    let line = parts::row(c, kit, true);
    c.entity(panel).add_child(line);
    let mut bar = Actions {
        kit,
        state,
        line,
        from: o.from,
        to: o.to,
        revision: layout.revision,
        order: index * 8,
    };
    if decide {
        bar.add(
            c,
            Move::Keep,
            '\u{f08d}',
            Phrase::PlaceKeep.text(lang),
            Weight::Primary,
        );
        bar.add(
            c,
            Move::Follow,
            '\u{f362}',
            Phrase::PlaceFollow.text(lang),
            Weight::Secondary,
        );
        for (src, dst, action) in [(o.from, o.to, Move::CopyFrom), (o.to, o.from, Move::CopyTo)] {
            if custom(game, src) {
                let label = format!(
                    "{}  P{} → P{}",
                    Phrase::PlaceCopy.text(lang),
                    src + 1,
                    dst + 1
                );
                bar.add(c, action, '\u{f0c5}', &label, Weight::Secondary);
            }
        }
    } else if incoming {
        bar.add(
            c,
            Move::Accept,
            crate::hud::glyph::CHECK,
            Phrase::PlaceAccept.text(lang),
            Weight::Primary,
        );
    }
    let cancel = if incoming || decide {
        Phrase::PlaceDecline
    } else {
        Phrase::PlaceCancel
    };
    bar.add(
        c,
        Move::Cancel,
        '\u{f00d}',
        cancel.text(lang),
        Weight::Ghost,
    );
}

fn choices(
    c: &mut Commands,
    parent: Entity,
    state: &LobbyState,
    kit: Kit,
    game: &GameSummary,
    p: Picker,
) {
    let Some(layout) = &game.places else {
        return;
    };
    let Some(source) = game.seats.get(usize::from(p.from)) else {
        return;
    };
    let lang = kit.lang();
    let panel = super::panel(c, parent, kit, tokens::ACCENT);
    let line = parts::row(c, kit, true);
    let label = parts::glyph_line(c, kit, '\u{f007}', &name(game, kit, p.from), tokens::ACCENT);
    let width = kit.m.px(210.);
    c.entity(label).entry::<Node>().and_modify(move |mut n| {
        n.width = width;
        n.overflow = Overflow::clip_x();
    });
    c.entity(line).add_child(label);
    if game.yours {
        let pick = parts::caption(c, kit, Phrase::PlaceSource.text(lang));
        c.entity(line).add_child(pick);
        for (i, s) in game.seats.iter().take(8).enumerate() {
            let at = u8::try_from(i).unwrap_or_default();
            let button = controls::category_chip(
                c,
                kit,
                &format!("P{}", at + 1),
                at == p.from,
                teams::tint(s.team.unwrap_or(0)),
                press(Action::Source(at)),
            );
            controls::attach_tooltip(c, button, kit, &name(game, kit, at));
            orders::item(c, button, &orders::ROOM, "place-options", i);
            c.entity(line).add_child(button);
        }
    }
    let available = !source.open() && !bound(state, source);
    let pinned = layout.pinned(p.from);
    if game.yours && available {
        let mut bar = Actions {
            kit,
            state,
            line,
            from: p.from,
            to: p.from,
            revision: p.revision,
            order: 32,
        };
        let (act, title) = if pinned {
            (Move::Unlock, Phrase::PlaceUnlock)
        } else {
            (Move::Lock, Phrase::PlaceLock)
        };
        bar.add(c, act, parts::LOCK, title.text(lang), Weight::Ghost);
    }
    let desc = parts::line(
        c,
        kit,
        Phrase::PlaceExplain.text(lang),
        kit.m.small,
        tokens::MUTED,
    );
    c.entity(panel).add_children(&[line, desc]);
    destination_actions(c, panel, state, kit, game, p);
}

fn destination_actions(
    c: &mut Commands,
    panel: Entity,
    state: &LobbyState,
    kit: Kit,
    game: &GameSummary,
    p: Picker,
) {
    let Some(layout) = &game.places else {
        return;
    };
    let Some(source) = game.seats.get(usize::from(p.from)) else {
        return;
    };
    let lang = kit.lang();
    let actions = parts::row(c, kit, true);
    let h = kit.m.hit;
    c.entity(actions)
        .entry::<Node>()
        .and_modify(move |mut n| n.min_height = px_fixed(h));
    c.entity(panel).add_child(actions);
    let hint = if state.lobby.room_dirty() {
        Phrase::PlaceSaveFirst
    } else {
        Phrase::PlaceNote
    };
    let Some((to, target)) =
        p.to.and_then(|i| game.seats.get(usize::from(i)).map(|s| (i, s)))
    else {
        let note = parts::glyph_line(c, kit, '\u{f05a}', hint.text(lang), tokens::INK);
        c.entity(actions).add_child(note);
        return;
    };
    let route = parts::caption(c, kit, &format!("P{}  ↔  P{}", p.from + 1, to + 1));
    c.entity(actions).add_child(route);
    let mut bar = Actions {
        kit,
        state,
        line: actions,
        from: p.from,
        to,
        revision: p.revision,
        order: 33,
    };
    let pending = layout
        .offers
        .iter()
        .any(|o| o.involves(p.from) || o.involves(to));
    let blocked = if layout.pinned(p.from) || layout.pinned(to) {
        Some(Phrase::PlaceFixed)
    } else if bound(state, source) || bound(state, target) {
        Some(Phrase::PlaceBound)
    } else if pending {
        Some(Phrase::PlaceWaiting)
    } else {
        None
    };
    if let Some(reason) = blocked {
        let note = parts::glyph_line(c, kit, parts::LOCK, reason.text(lang), tokens::GOLD);
        c.entity(actions).add_child(note);
    } else if !source.open() {
        if source.you {
            let label = if target.open() {
                Phrase::PlaceGo
            } else if target.kind == SeatKind::Ai {
                Phrase::PlaceHouse
            } else {
                Phrase::PlaceSwap
            };
            bar.add(
                c,
                Move::Choose,
                '\u{f362}',
                label.text(lang),
                Weight::Primary,
            );
        }
        if game.yours {
            bar.add(
                c,
                Move::Place,
                parts::LOCK,
                Phrase::PlaceMove.text(lang),
                Weight::Secondary,
            );
        }
    }
    if game.yours && !pending && (custom(game, p.from) || custom(game, to)) {
        bar.add(
            c,
            Move::SwapSetup,
            '\u{f2f1}',
            Phrase::PlaceSwapSetup.text(lang),
            Weight::Secondary,
        );
    }
}

pub(super) fn row(
    c: &mut Commands,
    line: Entity,
    state: &LobbyState,
    kit: Kit,
    game: &GameSummary,
    i: u8,
) -> bool {
    let Some(layout) = &game.places else {
        return false;
    };
    let Some(s) = game.seats.get(usize::from(i)) else {
        return false;
    };
    let fixed = layout.pinned(i) || bound(state, s);
    let Some(p) = selection(state, game, layout) else {
        if fixed {
            let lock = parts::glyph_line(c, kit, parts::LOCK, "", tokens::GOLD);
            c.entity(line).add_child(lock);
        }
        return false;
    };
    let details = parts::glyph_line(c, kit, '\u{f004}', &position(game, kit, i), tokens::INK);
    let gap = parts::grow(c);
    c.entity(line).add_children(&[details, gap]);
    if let Some(t) = s.team {
        let team = parts::badge(
            c,
            kit,
            &Phrase::SeatSide.fill(kit.lang(), &[&t.to_string()]),
            teams::tint(t),
        );
        c.entity(line).add_child(team);
    }
    let active = p.to == Some(i) || p.from == i;
    let label = if p.from == i {
        Phrase::PlaceAt
    } else if p.to == Some(i) {
        Phrase::PlaceTo
    } else {
        Phrase::PlacePick
    };
    let button = controls::button_with_icon(
        c,
        kit,
        if fixed { parts::LOCK } else { '\u{f362}' },
        label.text(kit.lang()),
        if active {
            Weight::Primary
        } else {
            Weight::Ghost
        },
        Live::Yes,
        None,
        press(Action::Destination(i)),
    );
    let width = kit.m.px(184.);
    c.entity(button)
        .entry::<Node>()
        .and_modify(move |mut n| n.width = width);
    if fixed {
        let hint = if layout.pinned(i) {
            Phrase::PlaceFixed
        } else {
            Phrase::PlaceBound
        };
        controls::attach_tooltip(c, button, kit, hint.text(kit.lang()));
    }
    orders::item(
        c,
        button,
        &orders::ROOM,
        "place-options",
        8 + usize::from(i),
    );
    c.entity(line).add_child(button);
    true
}
