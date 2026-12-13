//! One sheet edits a team's display name and its seated members. The edit
//! expires with the room or roster, never moving to the next owner's team.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_protocol::seating::{TeamNameCommand, TeamNameFault};

pub(in crate::lobby) struct Edit {
    pub(in crate::lobby) team: u8,
    pub(in crate::lobby) existing: bool,
    game: String,
    session: u64,
    revision: u64,
    shared: bool,
    sides: Vec<u8>,
}

pub(in crate::lobby) fn open(state: &mut LobbyState, team: u8, scroll: &mut Scrolled) {
    let Some(game) = host_game(state) else { return };
    let sides = current(game);
    if state.team_batch.is_some() || !drag::targets(&sides).iter().any(|&(t, _)| t == team) {
        return;
    }
    let name = game.team_name(team).unwrap_or_default().to_owned();
    let editor = Edit {
        team,
        existing: team != 0 && sides.contains(&team) && !game.rematch,
        game: game.id.clone(),
        session: state.lobby.session_serial(),
        revision: game.team_name_book().map_or(0, |names| names.revision),
        shared: game.team_names.is_some(),
        sides,
    };
    panes::close(state);
    state.room_target = Some(editor);
    state.lobby.set_field(Field::TeamName, &name);
    scroll.set(List::ChairSheet, 0.);
}

pub(in crate::lobby) fn editing(state: &LobbyState) -> bool {
    state
        .room_target
        .as_ref()
        .is_some_and(|editor| editor.existing && editor.current(state))
}

fn reason(fault: TeamNameFault) -> Phrase {
    match fault {
        TeamNameFault::Changed => Phrase::RoomTeamNameChanged,
        TeamNameFault::Invalid => Phrase::RoomTeamNameInvalid,
        TeamNameFault::Duplicate => Phrase::RoomTeamNameDuplicate,
    }
}

pub(in crate::lobby) fn save(state: &mut LobbyState, mailbox: &Mailbox, reset: bool) {
    let Some(editor) = state.room_target.as_ref() else {
        return;
    };
    if !editing(state) || state.team_batch.is_some() || state.lobby.busy() {
        return;
    }
    let name = if reset {
        ""
    } else {
        state.lobby.field(Field::TeamName)
    };
    let command = editor.command(name);
    match state
        .lobby
        .rename_team(&editor.game, editor.shared, command)
    {
        Ok(request) => {
            panes::close(state);
            dispatch(state, mailbox, request);
        }
        Err(fault) => state.lobby.tell_refusal(reason(fault), &[]),
    }
}

impl Edit {
    pub(in crate::lobby) fn current(&self, state: &LobbyState) -> bool {
        !state.room_away
            && state.lobby.session_serial() == self.session
            && host_game(state).is_some_and(|game| {
                game.id == self.game
                    && game.team_names.is_some() == self.shared
                    && game.team_name_book().map_or(0, |names| names.revision) == self.revision
                    && game
                        .seats
                        .iter()
                        .map(|s| s.team.unwrap_or(0))
                        .eq(self.sides.iter().copied())
            })
    }

    fn command(&self, name: &str) -> TeamNameCommand {
        TeamNameCommand {
            revision: self.revision,
            team: self.team,
            name: name.into(),
        }
    }

    pub(in crate::lobby::room) fn draw(
        &self,
        c: &mut Commands,
        parent: Entity,
        state: &LobbyState,
        kit: Kit,
        m: Metrics,
        game: &GameSummary,
    ) {
        let lang = kit.lang();
        field(
            c,
            parent,
            state,
            kit.fonts,
            m,
            Phrase::RoomTeamName.text(lang),
            Field::TeamName,
            false,
        );
        let cmd = self.command(state.lobby.field(Field::TeamName));
        let error = game.renamed_team(&cmd).err().map(reason);
        let hint = error.unwrap_or(Phrase::RoomTeamNameHint);
        let message = parts::line(
            c,
            kit,
            hint.text(lang),
            13.,
            if error.is_some() {
                tokens::GOLD
            } else {
                tokens::MUTED
            },
        );
        c.entity(parent).add_child(message);
        if !self.shared {
            let note = parts::line(
                c,
                kit,
                Phrase::RoomTeamNameLocal.text(lang),
                13.,
                tokens::GOLD,
            );
            c.entity(parent).add_child(note);
        }
        let row = parts::row(c, kit, true);
        let live = if state.lobby.busy() {
            Live::No(Phrase::VeilTalking.text(lang))
        } else if error.is_some() {
            Live::No(hint.text(lang))
        } else {
            Live::Yes
        };
        let save = controls::button_with_icon(
            c,
            kit,
            crate::hud::glyph::CHECK,
            Phrase::SeatSave.text(lang),
            Weight::Primary,
            live,
            None,
            Press::Room(RoomPress::SaveTeamName),
        );
        orders::item(c, save, &orders::ROOM, "team-actions", 0);
        c.entity(row).add_child(save);
        if game.team_name(self.team).is_some() {
            let reset = controls::button_with_icon(
                c,
                kit,
                '\u{f2ea}',
                Phrase::ImportReset.text(lang),
                Weight::Ghost,
                Live::Yes,
                None,
                Press::Room(RoomPress::ResetTeamName),
            );
            orders::item(c, reset, &orders::ROOM, "team-actions", 1);
            c.entity(row).add_child(reset);
        }
        c.entity(parent).add_child(row);
    }
}
