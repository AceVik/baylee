//! Aggregates only complete, unambiguous two-seat commander matchups.

use std::collections::BTreeMap;

use baylee_client_core::replay::library::{Entry, Outcome};

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Matchup {
    pub own: u32,
    pub opponent: u32,
    pub wins: usize,
    pub losses: usize,
    pub draws: usize,
}

impl Matchup {
    pub fn games(&self) -> usize {
        self.wins + self.losses + self.draws
    }
}

/// Each pair names commanders, not deck versions; incomplete or ambiguous
/// entries must never be treated as a loss or assigned to a deck.
pub(super) fn matchups(entries: &[Entry]) -> Vec<Matchup> {
    let mut groups = BTreeMap::<(u32, u32), Matchup>::new();
    for entry in entries {
        if entry.players.len() != 2
            || !matches!(entry.result, Outcome::Won | Outcome::Lost | Outcome::Draw)
        {
            continue;
        }
        let Some(opponent) = entry.players.iter().find(|p| p.seat != entry.seat) else {
            continue;
        };
        let commander = |seat| {
            let mut cards = entry.decks.iter().filter(|d| d.seat == seat);
            let first = cards.next()?.commander?;
            cards.next().is_none().then_some(first)
        };
        let (Some(own), Some(other)) = (commander(entry.seat), commander(opponent.seat)) else {
            continue;
        };
        let group = groups.entry((own, other)).or_insert(Matchup {
            own,
            opponent: other,
            wins: 0,
            losses: 0,
            draws: 0,
        });
        match entry.result {
            Outcome::Won => group.wins += 1,
            Outcome::Lost => group.losses += 1,
            Outcome::Draw => group.draws += 1,
            Outcome::Unknown | Outcome::Unfinished => unreachable!(),
        }
    }
    let mut groups: Vec<_> = groups.into_values().collect();
    groups.sort_by_key(|group| (std::cmp::Reverse(group.games()), group.own, group.opponent));
    groups
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::replay::library::{DeckMark, Entry, LocalSeat, LocalSummary};

    fn entry(outcome: Outcome) -> Entry {
        let summary = LocalSummary {
            complete: true,
            seats: vec![
                LocalSeat {
                    commander: Some(1),
                    ..Default::default()
                },
                LocalSeat {
                    commander: Some(2),
                    house: Some("expert".into()),
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let mut entry = Entry::of_record("game", &summary, "build", "you");
        entry.result = outcome;
        entry
    }

    #[test]
    fn counts_only_known_two_seat_pairs_and_keeps_draws() {
        let win = entry(Outcome::Won);
        let mut missing = entry(Outcome::Lost);
        missing.decks[1].commander = None;
        let mut ambiguous = entry(Outcome::Lost);
        ambiguous.decks.push(DeckMark {
            seat: 1,
            commander: Some(3),
            ..Default::default()
        });
        let mut multiplayer = entry(Outcome::Lost);
        multiplayer.players.push(multiplayer.players[1].clone());
        let result = matchups(&[
            win,
            entry(Outcome::Draw),
            entry(Outcome::Unfinished),
            missing,
            ambiguous,
            multiplayer,
        ]);
        assert_eq!(
            result,
            vec![Matchup {
                own: 1,
                opponent: 2,
                wins: 1,
                losses: 0,
                draws: 1
            }]
        );
    }
}
