//! Team changes travel through the ordinary one-chair route. Only advance
//! after the room listing acknowledges the previous assignment.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::lobby::parts;
pub(in crate::lobby) mod drag;
mod labels;
pub(in crate::lobby) use labels::{Edit, editing, open, save};

/// Match the starting total on the chair, in its details and in the seat picker.
pub(super) fn life(setup: &baylee_core::preset::RoomSetup, at: u8) -> i32 {
    if let Some(baylee_core::preset::SpecialGameType::Archenemy(s)) = setup.game_type {
        return s.life(usize::from(at), setup.starting_life);
    }
    setup
        .seats
        .get(usize::from(at))
        .and_then(|s| s.life)
        .unwrap_or(setup.starting_life)
}

pub(super) fn label(game: &GameSummary, lang: Lang, team: u8) -> String {
    game.team_name(team).map_or_else(
        || Phrase::SeatSide.fill(lang, &[&team.to_string()]),
        str::to_owned,
    )
}

pub(super) fn side(game: &GameSummary, lang: Lang, at: u8, team: Option<u8>) -> String {
    if let Some(baylee_core::preset::SpecialGameType::Archenemy(s)) = game.setup.game_type {
        return (if at == s.boss {
            Phrase::Archenemy
        } else if at == u8::from(s.boss == 0) {
            Phrase::AllyLeader
        } else {
            Phrase::ArchenemyAlly
        })
        .text(lang)
        .to_owned();
    }
    if matches!(
        game.setup.game_type,
        Some(baylee_core::preset::SpecialGameType::HiddenTeams(_))
    ) {
        return Phrase::HiddenTeams.text(lang).to_owned();
    }
    team.map_or_else(
        || Phrase::RoomTeamFree.text(lang).to_owned(),
        |t| label(game, lang, t),
    )
}

pub(in crate::lobby) struct Batch {
    game: String,
    session: u64,
    expected: Vec<u8>,
    target: Vec<u8>,
    before: Option<Vec<u8>>,
    awaiting_move: bool,
}

fn current(game: &GameSummary) -> Vec<u8> {
    game.seats.iter().map(|s| s.team.unwrap_or(0)).collect()
}

fn balanced(count: usize, teams: u8) -> Vec<u8> {
    (0..count)
        .map(|i| {
            if teams == 0 {
                0
            } else {
                1 + u8::try_from(i).unwrap_or_default() % teams
            }
        })
        .collect()
}

pub(super) fn split_label(n: usize, teams: u8, lang: Lang) -> String {
    if teams == 0 {
        return Phrase::RoomEveryoneSolo.text(lang).to_owned();
    }
    (1..=teams)
        .map(|t| ((n + usize::from(teams - t)) / usize::from(teams)).to_string())
        .collect::<Vec<_>>()
        .join(" vs ")
}

pub(super) fn same_side(game: &GameSummary) -> bool {
    game.seats
        .first()
        .and_then(|s| s.team)
        .is_some_and(|t| t > 0 && game.seats.iter().all(|s| s.team == Some(t)))
}

pub(super) fn conflict(game: &GameSummary) -> Option<Phrase> {
    if game.setup.two_headed_giant {
        (!baylee_core::preset::two_headed_giant_teams(game.seats.iter().map(|s| s.team)))
            .then_some(Phrase::GiantTeamsRequired)
    } else {
        same_side(game).then_some(Phrase::RoomTeamConflict)
    }
}

pub(crate) fn tint(side: u8) -> Color {
    match side {
        1 => Color::srgb(0.35, 0.79, 1.0),
        2 => Color::srgb(1.0, 0.55, 0.41),
        3 => Color::srgb(0.54, 0.88, 0.49),
        4 => Color::srgb(0.81, 0.63, 1.0),
        5 => tokens::GOLD,
        6 => Color::srgb(1.0, 0.6, 0.86),
        7 => tokens::READY,
        8 => tokens::INK,
        _ => tokens::MUTED,
    }
}

pub(in crate::lobby) fn arrange(state: &mut LobbyState, mailbox: &Mailbox, teams: u8) {
    if !state.teams_edit || state.team_batch.is_some() || state.lobby.busy() {
        return;
    }
    let Some(game) = host_game(state) else {
        return;
    };
    if (game.setup.two_headed_giant && teams != 2)
        || (teams != 0 && !(2..=game.seats.len().min(8)).contains(&usize::from(teams)))
    {
        return;
    }
    state.team_batch = Some(Batch {
        game: game.id.clone(),
        session: state.lobby.session_serial(),
        expected: current(game),
        target: balanced(game.seats.len(), teams),
        before: Some(current(game)),
        awaiting_move: false,
    });
    advance(state, mailbox);
}

pub(in crate::lobby) enum Answer {
    Moved,
    Failed,
    Listed,
}

pub(in crate::lobby) fn answer(event: &LobbyEvent) -> Option<Answer> {
    match event {
        LobbyEvent::Moved => Some(Answer::Moved),
        LobbyEvent::Failed(_) => Some(Answer::Failed),
        LobbyEvent::Games(_) | LobbyEvent::HostedProfiles(_) => Some(Answer::Listed),
        _ => None,
    }
}

/// A pushed listing can arrive before the reply to `SetSeat`. Only a
/// listing after that reply acknowledges it. A refusal may follow an
/// applied change, so read back the table before undoing the split.
pub(in crate::lobby) fn answered(state: &mut LobbyState, mailbox: &Mailbox, event: Answer) {
    let Some(batch) = &mut state.team_batch else {
        return;
    };
    match event {
        Answer::Moved => batch.awaiting_move = false,
        Answer::Failed => {
            let Some(original) = batch.before.take() else {
                state.team_batch = None;
                state.lobby.tell(Phrase::RoomTeamInterrupted, &[]);
                return;
            };
            batch.target = original;
            batch.awaiting_move = false;
            if let Some(request) = state.lobby.refresh() {
                dispatch(state, mailbox, Some(request));
            } else {
                state.team_batch = None;
            }
        }
        Answer::Listed => advance(state, mailbox),
    }
}

pub(in crate::lobby) fn advance(state: &mut LobbyState, mailbox: &Mailbox) {
    let Some(mut batch) = state.team_batch.take() else {
        return;
    };
    let Some(game) = host_game(state) else {
        return;
    };
    if game.id != batch.game || state.lobby.session_serial() != batch.session {
        return;
    }
    if batch.awaiting_move || state.lobby.busy() {
        state.team_batch = Some(batch);
        return;
    }
    let listed = current(game);
    if listed.len() != batch.expected.len() {
        state.lobby.tell(Phrase::RoomTeamInterrupted, &[]);
        return;
    }
    if listed != batch.expected
        && let Some(original) = batch.before.take()
    {
        batch.target = original;
    }
    batch.expected = listed;
    let Some(i) = batch
        .target
        .iter()
        .zip(&batch.expected)
        .position(|(a, b)| a != b)
    else {
        if batch.before.is_none() {
            state.lobby.tell(Phrase::RoomTeamInterrupted, &[]);
        }
        return;
    };
    let target = batch.target[i];
    let seat = game.seats[i].seat;
    if let Some(req) = state.lobby.seat_team(&batch.game, seat, target) {
        batch.expected[i] = target;
        batch.awaiting_move = true;
        state.team_batch = Some(batch);
        dispatch(state, mailbox, Some(req));
    }
}

pub(super) fn roster(commands: &mut Commands, parent: Entity, kit: Kit, game: &GameSummary) {
    let side = current(game);
    if !side.iter().any(|t| *t > 0) {
        return;
    }
    badges(commands, parent, kit, game, &side);
}

pub(super) fn preview(
    commands: &mut Commands,
    parent: Entity,
    kit: Kit,
    game: &GameSummary,
    plan: &baylee_client_core::assistant::RoomPlan,
) {
    use baylee_client_core::assistant::RoomPlan;
    let sides = match plan {
        RoomPlan::Balance { teams } => balanced(game.seats.len(), *teams),
        RoomPlan::Team { seat, team } => {
            let mut sides = current(game);
            let Some(target) = seat
                .checked_sub(1)
                .and_then(|i| sides.get_mut(usize::from(i)))
            else {
                return;
            };
            *target = *team;
            sides
        }
        _ => return,
    };
    badges(commands, parent, kit, game, &sides);
}

fn badges(commands: &mut Commands, parent: Entity, kit: Kit, game: &GameSummary, sides: &[u8]) {
    let row = parts::row(commands, kit, true);
    for team in 0..=8 {
        let seats = sides
            .iter()
            .enumerate()
            .filter(|(_, side)| **side == team)
            .map(|(i, _)| format!("P{}", i + 1))
            .collect::<Vec<_>>();
        if seats.is_empty() {
            continue;
        }
        let name = if team == 0 {
            Phrase::RoomSolo.text(kit.lang()).to_owned()
        } else {
            label(game, kit.lang(), team)
        };
        let chip = parts::badge(
            commands,
            kit,
            &format!("{name}  ·  {}", seats.join(" + ")),
            tint(team),
        );
        commands.entity(row).add_child(chip);
    }
    commands.entity(parent).add_child(row);
}

pub(super) fn selector(
    commands: &mut Commands,
    line: Entity,
    kit: Kit,
    index: usize,
    seat: &client_core::lobby::GameSeat,
    game: &GameSummary,
) {
    let group = parts::row(commands, kit, true);
    let gap_size = kit.m.px(4.);
    commands
        .entity(group)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.column_gap = gap_size;
            node.max_width = percent(100);
        });
    for (team, new) in drag::targets(&current(game)) {
        let selected = seat.team.unwrap_or(0) == team;
        let name = if new {
            Phrase::RoomTeamNew.text(kit.lang()).to_owned()
        } else if team == 0 {
            Phrase::RoomSolo.text(kit.lang()).to_owned()
        } else {
            label(game, kit.lang(), team)
        };
        let label = if selected {
            format!("★ {name}")
        } else {
            name
        };
        let action = Press::Room(RoomPress::SeatTeam(index, seat.seat, team));
        let pick = controls::category_chip(commands, kit, &label, selected, tint(team), action);
        if selected {
            commands.entity(pick).insert(controls::Disabled);
        }
        commands.entity(group).add_child(pick);
    }
    commands.entity(line).add_child(group);
}

pub(super) fn panel(
    commands: &mut Commands,
    parent: Entity,
    state: &LobbyState,
    kit: Kit,
    game: &GameSummary,
) {
    let lang = kit.lang();
    let panel = super::panel(commands, parent, kit, tokens::ACCENT);
    let row = parts::row(commands, kit, true);
    let label = parts::glyph_line(
        commands,
        kit,
        '\u{f0c0}',
        Phrase::RoomBalance.text(lang),
        tokens::INK,
    );
    commands.entity(row).add_child(label);
    let n = game.seats.len();
    for teams in (2u8..=8).chain([0]) {
        if usize::from(teams) > n || (game.setup.two_headed_giant && teams != 2) {
            continue;
        }
        let text = if teams > 4 {
            format!("{teams} × {}", Phrase::RoomTeam.text(lang))
        } else {
            split_label(n, teams, lang)
        };
        let pick = controls::button(
            commands,
            kit,
            &text,
            Weight::Secondary,
            if state.team_batch.is_some() || state.lobby.busy() {
                Live::No(Phrase::VeilTalking.text(lang))
            } else {
                Live::Yes
            },
            None,
            Press::Room(RoomPress::Balance(teams)),
        );
        orders::item(commands, pick, &orders::ROOM, "balance", usize::from(teams));
        commands.entity(row).add_child(pick);
    }
    let note = parts::line(
        commands,
        kit,
        if state.team_batch.is_some() {
            Phrase::ArrangingTable
        } else {
            Phrase::RoomTeamHint
        }
        .text(lang),
        kit.m.small,
        tokens::MUTED,
    );
    commands.entity(panel).add_children(&[row, note]);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn splits_alternate_and_differ_by_at_most_one() {
        assert_eq!(balanced(4, 2), [1, 2, 1, 2]);
        assert_eq!(balanced(8, 0), [0; 8]);
        for n in 3..=8 {
            for count in 2..=u8::try_from(n).unwrap() {
                let teams = balanced(n, count);
                let mut sizes = vec![0; usize::from(count)];
                for t in teams {
                    sizes[usize::from(t - 1)] += 1;
                }
                assert!(sizes.iter().max().unwrap() - sizes.iter().min().unwrap() <= 1);
            }
        }
    }
}
