//! Seating is a view of one acknowledged revision. Never optimistically
//! exchange player identities while a host or another person is deciding.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::lobby::parts;
use baylee_protocol::seating::{SeatAction as Move, SeatCommand, SeatLayout, SeatOffer};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Toggle,
    Inspect(u8),
    Close,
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
        Action::Close => state.place_picker = None,
        Action::Toggle | Action::Inspect(_) => {
            let to = match action {
                Action::Inspect(i) if i != me && usize::from(i) < game.seats.len() => Some(i),
                _ => None,
            };
            state.room_detail = None;
            let open = state.place_picker.is_none() || matches!(action, Action::Inspect(_));
            state.place_picker = open.then_some(Picker {
                revision,
                from: me,
                to,
            });
            state.teams_edit = false;
            presets::close(state);
            state.room_setup_seat = None;
            state.room_deck_seat = None;
            state.room_card_edit = None;
            state.lobby.park_caret();
            scroll.set(List::ChairSheet, 0.);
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

pub(super) fn name(game: &GameSummary, kit: Kit, i: u8) -> String {
    let Some(s) = game.seats.get(usize::from(i)) else {
        return String::new();
    };
    format!("P{} · {}", i + 1, occupant(s, kit.lang()))
}

pub(in crate::lobby) fn occupant(
    s: &client_core::lobby::GameSeat,
    lang: client_core::Lang,
) -> String {
    let label = if s.kind == SeatKind::Ai {
        crate::lobby::ai_name(lang, s.ai.as_deref().unwrap_or("steady"))
    } else {
        let handle = s
            .player
            .as_deref()
            .unwrap_or_else(|| Phrase::PlaceAvailable.text(lang));
        handle.rsplit_once('#').map_or(handle, |(n, _)| n)
    };
    seat::display_name(label, 16)
}

pub(super) fn bound(state: &LobbyState, s: &client_core::lobby::GameSeat) -> bool {
    s.delegated_by.is_some()
        || s.hosted
            .as_ref()
            .is_some_and(client_core::lobby::hosted::HostedChair::standing)
        || state.llm.planned(s.seat).is_some()
        || (crate::lobby::lan::alone(state) && s.kind == SeatKind::Human && !s.you)
}

fn blocked(state: &LobbyState, game: &GameSummary, from: u8, to: u8) -> Option<Phrase> {
    let layout = game.places.as_ref()?;
    if layout.pinned(from) || layout.pinned(to) {
        Some(Phrase::PlaceFixed)
    } else if [from, to]
        .iter()
        .any(|&i| bound(state, &game.seats[usize::from(i)]))
    {
        Some(Phrase::PlaceBound)
    } else if layout
        .offers
        .iter()
        .any(|o| o.involves(from) || o.involves(to))
    {
        Some(Phrase::PlaceWaiting)
    } else {
        None
    }
}

/// Exactly the host's Assign and lock button, including its revision.
pub(in crate::lobby) fn assign(
    state: &LobbyState,
    from: u8,
    to: u8,
    revision: u64,
) -> Result<Press, Phrase> {
    let game = host_game(state).ok_or(Phrase::PlaceChanged)?;
    if game
        .places
        .as_ref()
        .is_none_or(|layout| layout.revision != revision)
        || from == to
        || usize::from(to) >= game.seats.len()
        || game
            .seats
            .get(usize::from(from))
            .is_none_or(client_core::lobby::GameSeat::open)
    {
        return Err(Phrase::PlaceChanged);
    }
    if let Some(reason) = blocked(state, game, from, to) {
        return Err(reason);
    }
    if state.lobby.room_dirty() {
        return Err(Phrase::PlaceSaveFirst);
    }
    if state.lobby.busy() || state.team_batch.is_some() {
        return Err(Phrase::VeilTalking);
    }
    Ok(press(Action::Submit(SeatCommand {
        from,
        to,
        revision,
        action: Move::Place,
    })))
}

fn custom(game: &GameSummary, i: u8) -> bool {
    game.setup
        .seats
        .get(usize::from(i))
        .is_some_and(|s| s.life.is_some() || !s.permanents.is_empty())
}

fn position(game: &GameSummary, kit: Kit, i: u8) -> String {
    let setup = game.setup.seats.get(usize::from(i));
    let life = teams::life(&game.setup, i);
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
    let label = parts::glyph_line(
        c,
        kit,
        super::seat::figure(source),
        &name(game, kit, p.from),
        tokens::ACCENT,
    );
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
    if kit.m.touch() {
        let legend = parts::glyph_line(
            c,
            kit,
            '\u{f362}',
            Phrase::RoomSeatMapHint.text(lang),
            tokens::GOLD,
        );
        c.entity(panel).add_child(legend);
    }
    let targets = parts::row(c, kit, true);
    c.entity(targets)
        .entry::<Node>()
        .and_modify(|mut n| n.justify_content = JustifyContent::Center);
    for i in 0..game.seats.len().min(8) {
        row(
            c,
            targets,
            state,
            kit,
            game,
            u8::try_from(i).unwrap_or_default(),
        );
    }
    c.entity(panel).add_child(targets);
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
    if let Some(reason) = blocked(state, game, p.from, to) {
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

fn row(c: &mut Commands, parent: Entity, state: &LobbyState, kit: Kit, game: &GameSummary, i: u8) {
    let Some(layout) = &game.places else { return };
    let Some(p) = selection(state, game, layout) else {
        return;
    };
    let s = &game.seats[usize::from(i)];
    let fixed = layout.pinned(i) || bound(state, s);
    let active = p.to == Some(i) || p.from == i;
    let group = c
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                width: kit.m.px(182.),
                max_width: percent(100),
                row_gap: kit.m.px(3.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let label = name(game, kit, i);
    let button = controls::button_with_icon(
        c,
        kit,
        if fixed {
            parts::LOCK
        } else if active {
            crate::hud::glyph::CHECK
        } else {
            '\u{f362}'
        },
        &seat::display_name(&label, 15),
        if active {
            Weight::Primary
        } else {
            Weight::Secondary
        },
        Live::Yes,
        None,
        press(Action::Destination(i)),
    );
    if game.yours {
        c.entity(group).insert(crate::lobby::carry::Target::Seat(i));
    }
    // Both glyphs share the same target, including the first frame after selection.
    c.entity(button).entry::<Node>().and_modify(|mut node| {
        node.width = percent(100);
        node.min_width = px(0);
        node.max_width = percent(100);
    });
    let hint = if layout.pinned(i) {
        Phrase::PlaceFixed.text(kit.lang())
    } else if fixed {
        Phrase::PlaceBound.text(kit.lang())
    } else {
        &label
    };
    controls::attach_tooltip(c, button, kit, hint);
    orders::item(
        c,
        button,
        &orders::ROOM,
        "place-options",
        8 + usize::from(i),
    );
    let side = s.team.map_or_else(
        || Phrase::RoomTeamFree.text(kit.lang()).to_string(),
        |t| teams::label(game, kit.lang(), t),
    );
    let info = parts::line(c, kit, &side, kit.m.small, teams::tint(s.team.unwrap_or(0)));
    let setup = parts::line(c, kit, &position(game, kit, i), kit.m.small, tokens::MUTED);
    c.entity(group).add_children(&[button, info, setup]);
    c.entity(parent).add_child(group);
}

/// The gold pip stays under the viewer. The ring follows the represented chair.
pub(super) fn map_button(c: &mut Commands, kit: Kit, game: &GameSummary, at: u8) -> Entity {
    let size = if kit.m.touch() {
        px_fixed(kit.m.hit - 4.)
    } else {
        px_fixed(kit.m.scaled(35.).min(kit.m.hit))
    };
    let face = c
        .spawn((
            Node {
                width: size,
                height: size,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::MAX,
                border: UiRect::all(px_fixed(1.)),
                ..default()
            },
            BorderColor::all(tokens::BORDER),
            BackgroundColor(tokens::PANEL),
            baylee_client_kit::feel::Feel::tinting_to(
                tokens::PANEL,
                tokens::ACCENT.with_alpha(0.3),
            ),
        ))
        .id();
    let n = game.seats.len().max(1) as f32;
    for (i, s) in game.seats.iter().take(8).enumerate() {
        let angle = (i as f32 + 0.5) * std::f32::consts::TAU / n;
        let ring = usize::from(at) == i;
        let radius = if ring { 14. } else { 9. };
        let ink = if s.you {
            tokens::GOLD
        } else {
            teams::tint(s.team.unwrap_or(0))
        };
        let dot = c
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(50. - angle.cos() * 36. - radius),
                    top: percent(50. - angle.sin() * 36. - radius),
                    width: percent(2. * radius),
                    height: percent(2. * radius),
                    border_radius: BorderRadius::MAX,
                    border: UiRect::all(px_fixed(if ring { 1.6 } else { 0. })),
                    ..default()
                },
                BorderColor::all(tokens::INK),
                BackgroundColor(ink),
                Pickable::IGNORE,
            ))
            .id();
        c.entity(face).add_child(dot);
    }
    let hit = controls::hit(c, kit, face, press(Action::Inspect(at)));
    if kit.m.touch() {
        let swap = c
            .spawn((
                Text::new("\u{f362}"),
                crate::hud::icon_tf(kit.fonts, kit.m.hit * 0.24),
                TextColor(tokens::INK),
                Pickable::IGNORE,
            ))
            .id();
        c.entity(face).add_child(swap);
    }
    controls::attach_tooltip(c, hit, kit, Phrase::RoomSeatMapHint.text(kit.lang()));
    hit
}
