//! The party's sheet over a running game.
//!
//! No clock runs at a LAN table: a chair whose person is away waits until they
//! are back, or until the host lets the house play it. And somebody whose
//! client was started again comes in as a new person until the host says who
//! they are. So the host is called to the sheet while they play. It stands
//! over the table as the settings do (`table_settings`), and goes by itself
//! once nobody needs the host any more.

use super::super::LobbyState;
use crate::DuelPhase;
use baylee_party_client::Inside;
use baylee_party_client::room::{Sitter, TableState};
use bevy::input::keyboard::Key;
use bevy::prelude::*;
use std::time::Duration;

/// How long somebody is away before the host is called: a connection that
/// breaks off calls again by itself within a few seconds.
const PATIENCE: Duration = Duration::from_secs(6);

/// What the host is needed for.
#[derive(Clone, Default, PartialEq, Debug)]
pub(super) struct Need {
    /// Who may be somebody from before.
    same: Option<u32>,
    /// Whose chair at a running game nobody plays.
    away: Vec<u32>,
}

impl Need {
    pub(super) fn of(inside: &Inside) -> Self {
        if !inside.hosting() {
            return Self::default();
        }
        let party = &inside.party;
        let playing = party
            .tables
            .iter()
            .filter(|table| table.state == TableState::Playing);
        let away = playing
            .flat_map(|table| &table.chairs)
            .filter(|chair| !chair.stand_in)
            .filter_map(|chair| match chair.sitter {
                Sitter::Person(id) => party.person(id).filter(|person| !person.here),
                Sitter::Nobody | Sitter::House(_) => None,
            })
            .map(|person| person.id)
            .collect();
        Self {
            same: inside.same.as_ref().map(|same| same.person),
            away,
        }
    }

    /// Whether there is anything in it the host has not been called for.
    fn goes_beyond(&self, told: &Self) -> bool {
        self.same.is_some_and(|new| told.same != Some(new))
            || self.away.iter().any(|id| !told.away.contains(id))
    }
}

/// What the host was called for, and what waits.
#[derive(Default)]
pub(super) struct Called {
    told: Need,
    waits: Need,
    since: Duration,
}

/// Calls the host to the sheet, and lets them go again.
pub(super) fn call(
    time: Res<Time<Real>>,
    phase: Option<Res<State<DuelPhase>>>,
    mut state: ResMut<LobbyState>,
    mut called: Local<Called>,
) {
    let playing = phase.is_some_and(|phase| *phase.get() == DuelPhase::Playing);
    let party = state
        .offline
        .as_ref()
        .and_then(|offline| offline.lan.as_ref());
    let inside = party.and_then(super::party::Party::inside);
    let need = inside
        .filter(|_| playing)
        .map_or_else(Need::default, Need::of);
    let mut stands = state.lan.over_table;
    if need == Need::default() {
        stands = false;
    }
    if need != called.waits {
        called.since = time.elapsed();
        // Whoever came back is called for anew the next time.
        called.told.away.retain(|id| need.away.contains(id));
        called.waits = need;
    }
    if called.waits.goes_beyond(&called.told) && time.elapsed() >= called.since + PATIENCE {
        called.told = called.waits.clone();
        stands = true;
    }
    if state.lan.over_table != stands {
        state.lan.over_table = stands;
    }
}

/// `Esc` puts the sheet away before the table hears it.
pub(super) fn escape(
    mut codes: ResMut<ButtonInput<KeyCode>>,
    logical: Option<ResMut<ButtonInput<Key>>>,
    mut state: ResMut<LobbyState>,
) {
    if !state.lan.over_table || !codes.just_pressed(KeyCode::Escape) {
        return;
    }
    codes.clear_just_pressed(KeyCode::Escape);
    if let Some(mut logical) = logical {
        logical.clear_just_pressed(Key::Escape);
    }
    state.lan.over_table = false;
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_party_client::samples;

    /// The small party with its game going on and this person away.
    fn playing(you: u32, away: u32) -> Inside {
        let mut party = samples::small(you);
        party.tables[0].state = TableState::Playing;
        for person in &mut party.people {
            person.here = person.id != away;
        }
        if you == party.host {
            samples::host(party, samples::door())
        } else {
            samples::guest(party)
        }
    }

    #[test]
    fn the_host_is_called_once_for_a_chair_nobody_plays() {
        let none = Need::default();
        let need = Need::of(&playing(1, 2));
        assert_eq!(need.away, [2]);
        assert!(need.goes_beyond(&none));
        assert!(!need.goes_beyond(&need), "called for it already");
        assert_eq!(Need::of(&playing(2, 1)), none, "a guest decides nothing");
        assert_eq!(Need::of(&playing(1, 3)), none, "who only looks on");
        let mut taken_over = playing(1, 2);
        taken_over.party.tables[0].chairs[1].stand_in = true;
        assert_eq!(Need::of(&taken_over), none, "the house plays it");
        let mut gathering = playing(1, 2);
        gathering.party.tables[0].state = TableState::Gathering;
        assert_eq!(Need::of(&gathering), none, "no game waits");
    }
}
