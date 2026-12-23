//! Shriekwood Devourer: the attack brings the lands back.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const DEVOURER: CardIndex = index::SHRIEKWOOD_DEVOURER;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const FOREST: CardIndex = index::FOREST;

/// "Whenever you attack with one or more creatures, untap up to X lands, where
/// X is the greatest power among those creatures": also when the strongest one
/// is gone by then, as it last was (CR 608.2h).
#[test]
fn as_many_lands_as_the_strongest_attacker() {
    for (dies, most) in [(false, 2), (true, 2)] {
        let mut e = kit::game_now(
            SEED,
            &[DEVOURER, BEARS, index::ORNITHOPTER, FOREST, FOREST, FOREST],
            &[],
            &[],
            &[index::MURDER],
        );
        let [bears, bird] = [BEARS, index::ORNITHOPTER].map(|c| kit::obj(&e, P0, c));
        kit::attackers_offered(&mut e);
        tap_all_mana(&mut e, P0);
        let attackers = vec![(bird, Defender::Player(P1)), (bears, Defender::Player(P1))];
        e.apply(P0, PlayerAction::DeclareAttackers { attackers })
            .unwrap();
        if dies {
            pass_until(
                &mut e,
                |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P1),
            );
            kit::float(&mut e, P1, &[(ManaColor::Black, 3)]);
            cast_with_floating(&mut e, P1, index::MURDER);
            kit::aim(&mut e, &[bears], &[]);
        }
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        assert_eq!(kit::zone_of(&e, bears) == Zone::Graveyard, dies);
        let Pending::ChooseCards {
            options, min, max, ..
        } = e.pending().clone()
        else {
            unreachable!()
        };
        assert_eq!((usize::from(min), usize::from(max)), (0, most));
        kit::choose(&mut e, &options[..2]);
        kit::settle(&mut e);
        assert!(options[..2].iter().all(|land| !kit::tapped(&e, *land)));
        assert!(kit::tapped(&e, options[2]));
    }
}
