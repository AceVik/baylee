//! A card type chosen while something resolves (CR 205.2a, CR 608.2d),
//! played by a card nobody printed: the types on offer are the ones the card
//! names, and what stands beside the chosen one is done, and only that.

use super::*;
use baylee_cards_dsl::{Amount, PlayerRel};

const COMPASS: u32 = 7598;

static COMPASS_ABILITIES: &[AbilityDef] = &[free(
    &[
        Effect::ChooseCardType {
            types: &[TypeSet::CREATURE, TypeSet::LAND],
            choices: &[
                Effect::gain_life(1),
                Effect::Sequence(&[
                    Effect::gain_life(4),
                    Effect::LoseLife {
                        target: PlayerRel::EachOpponent,
                        amount: Amount::Fixed(3),
                    },
                ]),
            ],
        },
        Effect::gain_life(10),
    ],
    None,
)];

fn asked() -> Bench {
    let mut engine = bench_now(
        7_598,
        vec![card(
            COMPASS,
            face("Compass", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            COMPASS_ABILITIES,
        )],
        [Seat::with(&[COMPASS]).at(20), Seat::with(&[]).at(20)],
    );
    to_main(&mut engine, me());
    let compass = the(&engine, ZoneLocation::Battlefield, COMPASS);
    activate(&mut engine, me(), compass, 0);
    walk_until(&mut engine, |engine| {
        matches!(engine.pending(), Pending::ChooseCardType { .. })
    });
    engine
}

#[test]
fn the_chosen_type_decides_what_is_done() {
    for (chosen, mine, theirs) in [(TypeSet::CREATURE, 31, 20), (TypeSet::LAND, 34, 17)] {
        let mut engine = asked();
        let Pending::ChooseCardType { player, options } = engine.pending().clone() else {
            unreachable!("walked to it");
        };
        assert_eq!(player, me());
        assert_eq!(options, [TypeSet::CREATURE, TypeSet::LAND]);
        engine
            .apply(me(), PlayerAction::ChooseCardType(chosen))
            .expect("a type on offer");
        settle(&mut engine, me());
        assert_eq!((life(&engine, me()), life(&engine, them())), (mine, theirs));
    }
}

#[test]
fn a_type_that_is_not_on_offer_is_no_answer() {
    let mut engine = asked();
    assert!(
        engine
            .apply(me(), PlayerAction::ChooseCardType(TypeSet::SORCERY))
            .is_err()
    );
    assert!(matches!(engine.pending(), Pending::ChooseCardType { .. }));
}
