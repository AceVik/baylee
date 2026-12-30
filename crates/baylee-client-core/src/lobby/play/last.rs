//! The table a host opened last, as this device remembers it for "same as
//! last time": everything the Create-table page asked, but neither the
//! table's name nor its password.

use super::kinds::Kind;
use super::{ClockChoice, ClockPreset, TableDraft};
use crate::lobby::Lobby;
use baylee_cardtext::{BansFrom, RulesPick};
use baylee_core::preset::RoomSetup;
use serde::{Deserialize, Serialize};

/// A table's whole setup. It is read leniently: a build that knows less than
/// the one that wrote it forgets the table and nothing else.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastTable {
    chairs: usize,
    /// Into how many teams, or none.
    #[serde(default)]
    teams: usize,
    setup: RoomSetup,
    #[serde(default)]
    rules: RulesPick,
    /// Seconds for a decision; zero is no clock.
    #[serde(default)]
    decide_secs: Option<u32>,
    #[serde(default)]
    spectators: Option<bool>,
}

impl LastTable {
    /// What `draft` opens, with the gateway's `clocks` to read its clock by.
    #[must_use]
    pub fn of(draft: &TableDraft, clocks: &[ClockPreset]) -> Self {
        Self {
            chairs: draft.players,
            teams: if draft.kind == Kind::Teams {
                draft.teams
            } else {
                0
            },
            setup: draft.setup(),
            rules: draft.rules.clone(),
            decide_secs: draft.clock.seconds(clocks),
            spectators: draft.spectators,
        }
    }
}

impl Lobby {
    /// `last` as a table opened now can be it: without a type, a mode or a
    /// ban list the gateway in use does not have.
    #[must_use]
    pub fn like_last(&self, last: &LastTable) -> TableDraft {
        let mut rules = last.rules.clone();
        let gone = |bans: BansFrom, list: Option<&String>| {
            let held = |id: &String| self.builder().lists().iter().any(|row| row.id == *id);
            bans == BansFrom::List && !list.is_some_and(held)
        };
        if gone(rules.bans, rules.list_id.as_ref()) {
            rules.bans = BansFrom::default();
            rules.list_id = None;
        }
        for one in &mut rules.formats {
            if one
                .bans
                .is_some_and(|bans| gone(bans, one.list_id.as_ref()))
            {
                one.bans = None;
                one.list_id = None;
            }
        }
        let mut draft = TableDraft::of_room(&last.setup, last.chairs, last.teams, rules);
        draft.seat(last.chairs);
        draft.divide(last.teams);
        draft.spectators = last.spectators;
        if let Some(clock) = last
            .decide_secs
            .and_then(|secs| ClockChoice::from_seconds(secs, &self.clocks()))
        {
            draft.clock = clock;
        }
        draft.only(&self.hosts());
        draft
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lobby::gateway_info::Hosts;
    use baylee_core::preset::TableMode;

    /// Every answer of the page comes back, through the file it is kept in.
    #[test]
    fn the_last_table_comes_back_as_it_was() {
        let mut lobby = Lobby::default();
        lobby.set_hosts(Hosts::here());
        let clocks = lobby.clocks();
        for (kind, chairs, teams) in [
            (Kind::FreeForAll, 2, 2),
            (Kind::Teams, 6, 3),
            (Kind::Giant, 4, 2),
            (Kind::Star, 5, 2),
            (Kind::Traitor, 7, 2),
            (Kind::Hidden, 7, 2),
            (Kind::Emperor, 6, 2),
            (Kind::Archenemy, 3, 2),
        ] {
            let mut draft = TableDraft::with_decks("modern");
            draft.play(kind);
            draft.seat(chairs);
            draft.divide(teams);
            draft.modes.switch(TableMode::FiveLands, true);
            draft.mulligans = 3;
            draft.clock = ClockChoice::Seconds(77);
            draft.spectators = Some(false);
            draft.rules.strict = true;
            draft.wished = super::super::Wished::default();
            let kept = serde_json::to_string(&LastTable::of(&draft, &clocks)).unwrap();
            let last: LastTable = serde_json::from_str(&kept).unwrap();
            assert_eq!(lobby.like_last(&last), draft);
        }
    }

    /// A gateway that plays less gets a table it can open.
    #[test]
    fn it_gives_up_what_the_gateway_does_not_have() {
        let mut lobby = Lobby::default();
        let mut draft = TableDraft::of(Kind::Star);
        draft.modes.switch(TableMode::FiveLands, true);
        draft.rules.bans = BansFrom::List;
        draft.rules.list_id = Some("somebody-s-list".into());
        let last = LastTable::of(&draft, &lobby.clocks());
        let now = lobby.like_last(&last);
        assert_eq!(now.kind, Kind::FreeForAll);
        assert_eq!(now.modes.each().count(), 0);
        assert_eq!(now.rules.bans, BansFrom::Format);
        lobby.set_hosts(Hosts::here());
        assert_eq!(lobby.like_last(&last).kind, Kind::Star);
    }
}
