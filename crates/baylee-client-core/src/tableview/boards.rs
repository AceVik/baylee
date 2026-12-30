//! One board at a time.
//!
//! A phone's window holds one board with cards a finger can hit, so at a table
//! of three or more the others are looked at one after another. What must not
//! be missed on them is shown without being asked for: a fight between two
//! seats as the duel it is, and the board a question's cards lie on.

use baylee_core::ids::{Defender, PlayerId};
use baylee_view::PlayerView;

/// The seat whose board stands across from mine while the two of us fight:
/// the attacker of mine, or whom most of my creatures attack.
#[must_use]
pub fn opponent_in_combat(view: &PlayerView) -> Option<PlayerId> {
    let me = view.seat;
    let mut against: Vec<(PlayerId, usize)> = Vec::new();
    for attack in &view.combat.attackers {
        let attacker = view.object(attack.creature)?.controller;
        let defender = match attack.defending {
            Defender::Player(player) => Some(player),
            Defender::Planeswalker(id) => view.object(id).map(|o| o.controller),
            Defender::Battle(id) => view.object(id).and_then(|o| o.battle_protector),
        };
        let other = match defender {
            Some(defender) if defender == me => attacker,
            Some(defender) if attacker == me => defender,
            _ => continue,
        };
        if other == me {
            continue;
        }
        match against.iter_mut().find(|(seat, _)| *seat == other) {
            Some((_, count)) => *count += 1,
            None => against.push((other, 1)),
        }
    }
    // The first of the largest: `max_by_key` alone would take the last.
    against
        .into_iter()
        .rev()
        .max_by_key(|(_, count)| *count)
        .map(|(seat, _)| seat)
}

/// Where the table goes for a question whose cards lie on boards: nowhere
/// while one of them is on the board shown, else to the next seat round the
/// `ring` that has one.
#[must_use]
pub fn board_to_show(
    ring: &[PlayerId],
    shown: PlayerId,
    holds: impl Fn(PlayerId) -> bool,
) -> Option<PlayerId> {
    if holds(shown) {
        return None;
    }
    let at = ring.iter().position(|&seat| seat == shown)?;
    ring[at..]
        .iter()
        .chain(&ring[..at])
        .copied()
        .find(|&seat| holds(seat))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{ViewBuilder, token};
    use baylee_core::ids::ObjectId;
    use baylee_view::AttackerView;

    fn obj(slot: u32) -> ObjectId {
        ObjectId::new(slot, 0)
    }

    fn seat(id: u8) -> PlayerId {
        PlayerId::new(id)
    }

    fn fight(attacks: &[(u32, Defender)]) -> PlayerView {
        let mut view = ViewBuilder::new(4)
            .with_battlefield(
                0,
                vec![token(1, 0, "Bear", 2, 2), token(2, 0, "Bear", 2, 2)],
            )
            .with_battlefield(1, vec![token(3, 1, "Wolf", 2, 2)])
            .with_battlefield(2, vec![token(4, 2, "Wolf", 2, 2)])
            .build();
        view.combat.attackers = attacks
            .iter()
            .map(|&(creature, defending)| AttackerView {
                creature: obj(creature),
                defending,
                blocked: false,
            })
            .collect();
        view
    }

    #[test]
    fn a_fight_of_mine_names_the_other_side_and_nobody_elses_does() {
        assert_eq!(opponent_in_combat(&fight(&[])), None);
        let on_me = fight(&[
            (3, Defender::Player(seat(2))),
            (3, Defender::Player(seat(0))),
        ]);
        assert_eq!(opponent_in_combat(&on_me), Some(seat(1)), "I am attacked");
        let elsewhere = fight(&[(3, Defender::Player(seat(2)))]);
        assert_eq!(opponent_in_combat(&elsewhere), None, "two others fight");
        let mine = fight(&[
            (1, Defender::Player(seat(1))),
            (2, Defender::Player(seat(3))),
        ]);
        assert_eq!(opponent_in_combat(&mine), Some(seat(1)), "the first of two");
        let walker = fight(&[(1, Defender::Planeswalker(obj(4)))]);
        assert_eq!(
            opponent_in_combat(&walker),
            Some(seat(2)),
            "its planeswalker"
        );
    }

    #[test]
    fn a_question_leads_to_the_next_board_that_holds_an_answer() {
        let ring = [seat(0), seat(1), seat(2), seat(3)];
        let on = |boards: &'static [u8]| move |p: PlayerId| boards.contains(&p.get());
        assert_eq!(board_to_show(&ring, seat(0), on(&[0, 2])), None, "here");
        assert_eq!(board_to_show(&ring, seat(0), on(&[2, 3])), Some(seat(2)));
        assert_eq!(board_to_show(&ring, seat(3), on(&[1, 2])), Some(seat(1)));
        assert_eq!(
            board_to_show(&ring, seat(3), on(&[0])),
            Some(seat(0)),
            "home"
        );
        assert_eq!(board_to_show(&ring, seat(1), on(&[])), None, "on none");
    }
}
