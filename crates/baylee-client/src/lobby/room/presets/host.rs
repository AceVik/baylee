//! Resolve one checked suggestion to an existing host control. No session,
//! credential, gateway operation or raw button id comes from the model.
#[allow(clippy::wildcard_imports)]
use super::*;
use RoomPress as Button;
use ai::{CardControl, Exchange, RoomPlan, SeatControl, TableControl};
use baylee_protocol::seating::{SeatAction, SeatCommand};

pub(super) fn examples(state: &LobbyState, game: &GameSummary) -> [(Phrase, String, RoomPlan); 4] {
    let lang = state.lobby.lang();
    let seat = game
        .seats
        .iter()
        .find(|s| {
            (1..8).contains(&s.seat)
                && !places::bound(state, s)
                && (s.open() || state.offline.is_some() && s.kind == SeatKind::Ai)
        })
        .and_then(|s| u8::try_from(s.seat + 1).ok())
        .unwrap_or(2);
    [
        (
            Phrase::RoomTeam,
            Phrase::HostTeamsExample.text(lang).into(),
            RoomPlan::Balance { teams: 2 },
        ),
        (
            Phrase::StartOpen,
            Phrase::HostStartExample.text(lang).into(),
            RoomPlan::Position {
                seats: vec![1, 2],
                life: Some(30),
                lands: false,
                cards: vec!["Sol Ring".into()],
                reset: false,
            },
        ),
        (
            Phrase::PlaceOpen,
            Phrase::HostMoveExample.text(lang).into(),
            RoomPlan::Move {
                from: 1,
                to: 2,
                operation: Exchange::SwapSetup,
            },
        ),
        (
            Phrase::RoomMcpPair,
            Phrase::HostPairExample.fill(lang, &[&seat.to_string()]),
            RoomPlan::Seat {
                seat,
                control: SeatControl::Pair,
                choice: None,
            },
        ),
    ]
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn revision(state: &LobbyState) -> Option<u64> {
    Some(host_game(state)?.places.as_ref()?.revision)
}

pub(super) struct Suggestion {
    pub(super) plan: RoomPlan,
    game: GameSummary,
    before: RoomSetup,
    chairs: usize,
    name: String,
    pub(super) resolved: Resolved,
}

#[derive(PartialEq, Eq)]
pub(super) struct Resolved {
    pub(super) title: String,
    pub(super) risk: bool,
    button: Option<Button>,
    // Bind a changing choice's identity as well as its visible label.
    binding: String,
}

impl Resolved {
    fn new(title: String, button: Button) -> Self {
        Self {
            title,
            risk: false,
            button: Some(button),
            binding: String::new(),
        }
    }

    fn bind(mut self, id: &str) -> Self {
        id.clone_into(&mut self.binding);
        self
    }
}

pub(super) fn propose(state: &mut LobbyState, plan: &RoomPlan) -> Option<()> {
    let game = host_game(state)?;
    let draft = state.lobby.room_draft()?;
    match plan {
        RoomPlan::Position {
            seats,
            life,
            lands,
            cards,
            reset,
        } => {
            let mask = if seats.is_empty() {
                everyone(draft.chairs)
            } else {
                seats.iter().try_fold(0u8, |bits, i| {
                    Some(bits | 1u8.checked_shl(u32::from(i.checked_sub(1)?))?)
                })?
            };
            let mut after = draft.setup.clone();
            if *reset {
                after = StartChange::Reset.preview(&after, draft.chairs, mask)?;
            } else {
                if life.is_some() || *lands {
                    after = StartChange::Rules {
                        life: life.map(i32::from),
                        mulligans: None,
                        lands: *lands,
                    }
                    .preview(&after, draft.chairs, mask)?;
                }
                if !cards.is_empty() {
                    after =
                        state
                            .lobby
                            .starting_names(cards)?
                            .preview(&after, draft.chairs, mask)?;
                }
            }
            state.starts.mask = mask;
            state.starts.preview = Some(Proposal {
                before: draft.setup.clone(),
                after,
                chairs: draft.chairs,
                mask,
            });
        }
        RoomPlan::Move {
            from,
            to,
            operation: Exchange::CopySetup,
        } => {
            state.starts.mask = 1u8.checked_shl(u32::from(to.checked_sub(1)?))?;
            preview(state, &StartChange::Copy(usize::from(from.checked_sub(1)?)));
        }
        _ => {
            let resolved = resolve(state, game, plan)?;
            state.starts.suggestion = Some(Suggestion {
                plan: plan.clone(),
                game: game.clone(),
                before: draft.setup.clone(),
                chairs: draft.chairs,
                name: state.lobby.field(Field::RoomName).to_owned(),
                resolved,
            });
        }
    }
    Some(())
}

pub(in crate::lobby) fn confirm(state: &mut LobbyState) -> Option<Button> {
    settle(state);
    if !here(state) || state.lobby.busy() || state.team_batch.is_some() || pending(state) {
        return None;
    }
    let old = state.starts.suggestion.take()?;
    let game = host_game(state)?;
    let draft = state.lobby.room_draft()?;
    if game != &old.game
        || draft.setup != old.before
        || draft.chairs != old.chairs
        || state.lobby.field(Field::RoomName) != old.name
        || resolve(state, game, &old.plan).as_ref() != Some(&old.resolved)
    {
        state.starts.problem = Some(Phrase::StartChanged);
        return None;
    }
    if let RoomPlan::Rules {
        name,
        players,
        life,
        mulligans,
    } = old.plan
    {
        let chairs = draft.chairs;
        let old_life = draft.setup.starting_life;
        let old_free = draft.setup.free_mulligans;
        if let Some(n) = players {
            let n = usize::from(n);
            for _ in 0..n.abs_diff(chairs) {
                state.lobby.adjust_room(Adjustment::Chairs(n > chairs));
            }
        }
        if let Some(n) = life {
            state
                .lobby
                .adjust_room(Adjustment::Life(i32::from(n) - old_life));
        }
        if let Some(n) = mulligans {
            for _ in 0..n.abs_diff(old_free) {
                state.lobby.adjust_room(Adjustment::Mulligans(n > old_free));
            }
        }
        if let Some(text) = name {
            state.lobby.set_field(Field::RoomName, &text);
        }
        close(state);
        return None;
    }
    let button = old.resolved.button?;
    close(state);
    if matches!(button, Button::Balance(_)) {
        state.teams_edit = true;
    }
    if let RoomPlan::Card { seat, .. } = old.plan {
        state.room_setup_seat = Some(seat - 1);
        state.room_card_edit = None;
    }
    Some(button)
}

fn table_button(
    state: &LobbyState,
    game: &GameSummary,
    index: usize,
    control: TableControl,
) -> Option<Resolved> {
    use TableControl as T;
    let l = &state.lobby;
    let lang = l.lang();
    let action = |word: Phrase, b| Some(Resolved::new(word.text(lang).to_owned(), b));
    match control {
        T::Rules => action(Phrase::RoomRules, Button::EditRules),
        T::Teams => action(Phrase::RoomSetTeams, Button::SetTeams),
        T::Presets => action(Phrase::StartOpen, Button::Preset(Action::Open(None))),
        T::Seating if game.places.is_some() => {
            action(Phrase::PlaceOpen, Button::Places(places::Action::Toggle))
        }
        T::Lists if state.can_use_banlists() => action(Phrase::RoomRulesChoose, Button::OpenLists),
        T::ClearList if state.can_use_banlists() && game.rules.list.is_some() => {
            action(Phrase::ListNone, Button::ChooseList(index, None))
        }
        T::Invite if state.can_play_online() => {
            action(Phrase::RoomCopyInvite, Button::CopyInvite(index))
        }
        T::Start if start_reason(state, game, lang).is_none() => {
            action(Phrase::Start, Button::StartRoom(index))
        }
        T::Leave => action(Phrase::Leave, Button::LeaveTable(index)),
        T::Save if l.room_dirty() && l.field(Field::RoomPassword).is_empty() => {
            action(Phrase::RoomSaveAll, Button::SaveRoom(false))
        }
        T::RemovePassword if game.locked && !l.room_dirty() => {
            action(Phrase::RoomUnlock, Button::SaveRoom(true))
        }
        _ => None,
    }
}

fn setup_button(state: &LobbyState, game: &GameSummary, plan: &RoomPlan) -> Option<Resolved> {
    let l = &state.lobby;
    let lang = l.lang();
    match plan {
        RoomPlan::Rules {
            name,
            players,
            life,
            mulligans,
        } => {
            if game.setup.two_headed_giant && (players.is_some() || life.is_some()) {
                return None;
            }
            let mut fields = Vec::new();
            if let Some(n) = players {
                if game
                    .seats
                    .iter()
                    .skip(usize::from(*n))
                    .any(|s| s.taken || s.delegated_by.is_some() || s.hosted.is_some())
                {
                    return None;
                }
                fields.push(format!("{} · {n}", Phrase::RoomPlayers.text(lang)));
            }
            if let Some(name) = name {
                fields.push(format!("{} · {name}", Phrase::RoomName.text(lang)));
            }
            if let Some(hp) = life {
                fields.push(Phrase::RoomSeatLife.fill(lang, &[&hp.to_string()]));
            }
            if let Some(n) = mulligans {
                fields.push(format!("{} · {n}", Phrase::CreateMulligans.text(lang)));
            }
            Some(Resolved {
                title: fields.join("    ·    "),
                button: None,
                risk: false,
                binding: String::new(),
            })
        }
        RoomPlan::Card {
            seat: n,
            card,
            operation,
        } => {
            let i = n.checked_sub(1)?;
            let at = usize::from(card.checked_sub(1)?);
            let name = l
                .room_draft()?
                .setup
                .seats
                .get(usize::from(i))?
                .permanents
                .get(at)?;
            let (label, b) = match operation {
                CardControl::Print => (Phrase::RoomCardAppearance, Button::RoomCardPrint(i, at)),
                CardControl::Edit => (Phrase::RoomCardCounters, Button::RoomCardEdit(i, at)),
                CardControl::AddCounter => (Phrase::RoomAddCounter, Button::RoomCounterAdd(i, at)),
                CardControl::Remove => (Phrase::RoomRemoveCard, Button::RoomCardRemove(i, at)),
            };
            Some(Resolved::new(
                format!("P{n} · {name} · {}", label.text(lang)),
                b,
            ))
        }
        _ => None,
    }
}

fn resolve(state: &LobbyState, game: &GameSummary, plan: &RoomPlan) -> Option<Resolved> {
    let l = &state.lobby;
    let lang = l.lang();
    let index = l.games().iter().position(|g| g.id == game.id)?;
    let seat = |n: u8| {
        let at = n.checked_sub(1)?;
        game.seats
            .get(usize::from(at))
            .filter(|s| s.seat == u32::from(at))
    };
    let mut result = match plan {
        RoomPlan::Table { control } => table_button(state, game, index, *control),
        RoomPlan::List { name } if state.can_use_banlists() => {
            let db = l.builder();
            let at = unique(db.lists().iter().map(|r| db.list_name(r, lang)), name)?;
            Some(
                Resolved::new(
                    format!("{} · {name}", Phrase::RoomRulesChoose.text(lang)),
                    Button::ChooseList(index, Some(at)),
                )
                .bind(&db.lists()[at].id),
            )
        }
        RoomPlan::Team { seat: n, team } => {
            let player = seat(*n)?;
            Some(Resolved::new(
                format!(
                    "P{n} → {}",
                    if *team == 0 {
                        Phrase::RoomSolo.text(lang).into()
                    } else {
                        format!("{} {team}", Phrase::RoomTeam.text(lang))
                    }
                ),
                Button::SeatTeam(index, player.seat, *team),
            ))
        }
        RoomPlan::Balance { teams } => {
            if game.setup.two_headed_giant && *teams != 2 {
                return None;
            }
            let title = teams::split_label(game.seats.len(), *teams, lang);
            Some(Resolved::new(title, Button::Balance(*teams)))
        }
        RoomPlan::Seat {
            seat: n,
            control,
            choice,
        } => seat_button(state, game, index, seat(*n)?, *control, choice.as_deref()),
        RoomPlan::Move {
            from,
            to,
            operation,
        } => {
            seat(*from)?;
            seat(*to)?;
            movement(state, game, from - 1, to - 1, *operation)
        }
        _ => setup_button(state, game, plan),
    }?;
    result.risk = matches!(
        result.button,
        Some(
            Button::HandOver(..)
                | Button::StartRoom(_)
                | Button::SaveRoom(true)
                | Button::LeaveTable(_)
                | Button::HostedOrder(..)
                | Button::HostedCancel(..)
                | Button::RoomCardRemove(..)
        )
    ) || matches!(
        plan,
        RoomPlan::Seat {
            control: SeatControl::Approve | SeatControl::Revoke,
            ..
        } | RoomPlan::Move {
            operation: Exchange::Assign,
            ..
        }
    );
    Some(result)
}

fn unique(items: impl Iterator<Item = String>, choice: &str) -> Option<usize> {
    let mut matches = items
        .enumerate()
        .filter(|(_, name)| name.to_lowercase() == choice.to_lowercase());
    let first = matches.next()?.0;
    matches.next().is_none().then_some(first)
}

mod chairs;
use chairs::{movement, seat_button};
