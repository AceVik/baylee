//! Find // Finality: two creatures back, or four off everything but what you raise.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const FIND: CardIndex = index::FIND;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const SERRA: CardIndex = index::SERRA_ANGEL;

fn cast_half(e: &mut Engine<RegistryLookup>, half: usize) {
    cast_with_floating(e, P0, FIND);
    if let Pending::ChooseCastMode { options, .. } = e.pending().clone() {
        use baylee_engine::choice::CastModeKind;
        let wanted = |kind: CastModeKind| match kind {
            CastModeKind::Normal => half == 0,
            CastModeKind::Face(face) => usize::from(face) == half,
            _ => false,
        };
        let at = options
            .iter()
            .position(|o| wanted(o.kind))
            .expect("the half is offered");
        e.apply(P0, PlayerAction::ChooseMode(at)).unwrap();
    }
}

/// "Return up to two target creature cards from your graveyard to your hand."
#[test]
fn find_brings_two_creatures_back() {
    let mut e = kit::game_now(SEED, &[], &[], &[FIND, BEARS, SERRA, index::MURDER], &[]);
    let cards = [BEARS, SERRA].map(|c| kit::into_graveyard(&mut e, P0, c));
    let murder = kit::into_graveyard(&mut e, P0, index::MURDER);
    kit::float(&mut e, P0, &[(ManaColor::Green, 1), (ManaColor::Black, 1)]);
    cast_half(&mut e, 0);
    let Pending::ChooseTargets { options, max, .. } = e.pending().clone() else {
        panic!("targets were expected, got {:?}", e.pending());
    };
    assert!(max == 2 && !options.contains(&murder));
    kit::aim(&mut e, &cards, &[]);
    kit::settle(&mut e);
    assert_eq!(cards.map(|c| kit::zone_of(&e, c)), [Zone::Hand; 2]);
}

/// "You may put two +1/+1 counters on a creature you control. Then all
/// creatures get -4/-4 until end of turn."
#[test]
fn finality_spares_the_creature_that_was_raised() {
    for raise in [true, false] {
        let mut e = kit::game_now(SEED, &[SERRA, BEARS], &[SERRA], &[FIND], &[]);
        let [serra, bears] = [SERRA, BEARS].map(|c| kit::obj(&e, P0, c));
        let theirs = kit::obj(&e, P1, SERRA);
        kit::float(&mut e, P0, &[(ManaColor::Green, 3), (ManaColor::Black, 3)]);
        cast_half(&mut e, 1);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let (player, options) = kit::card_choice(&mut e);
        assert!(player == P0 && options.len() == 2 && !options.contains(&theirs));
        kit::choose(
            &mut e,
            if raise {
                std::slice::from_ref(&serra)
            } else {
                &[]
            },
        );
        kit::settle(&mut e);
        let after = if raise {
            Zone::Battlefield
        } else {
            Zone::Graveyard
        };
        assert_eq!(
            [serra, bears, theirs].map(|c| kit::zone_of(&e, c)),
            [after, Zone::Graveyard, Zone::Graveyard]
        );
        if raise {
            assert_eq!(pt(&e, serra), (2, 2));
            kit::next_main(&mut e, P1);
            assert_eq!(pt(&e, serra), (6, 6));
        }
    }
}
