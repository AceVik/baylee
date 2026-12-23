//! An offer to cast a spell from among the cards exiled with its source asks
//! each face for itself (CR 601.3e), and a plain no to "you may" leaves no
//! trace in the state's hash.
use super::lane_zones2::{CHAOS, on_top};
use super::*;
use crate::choice::CastModeKind;
use baylee_cards_dsl::{Amount, NumberChoiceKind, PlayerRel};

const CHAOTIC: u32 = 8630;
const BEAST_FIRST: u32 = 8631;
const BEAST_LAST: u32 = 8632;
const ASKER: u32 = 8633;

/// A creature on one side and an artifact on the other, each castable.
fn two_sided(index: u32, creature_first: bool) -> &'static CardDef {
    let mut faces = [
        creature_face("Beast", "{5}", 4, 4),
        face("Den", "{5}", TypeSet::ARTIFACT),
    ];
    if !creature_first {
        faces.reverse();
    }
    Box::leak(Box::new(CardDef {
        index: CardIndex::new(index),
        faces: Box::leak(Box::new(faces)),
        coverage: Coverage::Implemented,
        ..CardDef::DEFAULT
    }))
}

/// "You may cast a noncreature spell from among cards exiled with this
/// artifact": of either card the artifact, and never the creature.
#[test]
fn a_free_cast_is_offered_the_faces_that_qualify() {
    static ABILITIES: &[AbilityDef] = &[free(CHAOS, None)];
    let table = |revision| {
        let mut e = bench_at(
            revision,
            8630,
            vec![
                card(
                    CHAOTIC,
                    face("Chaos", "{0}", TypeSet::ARTIFACT),
                    KeywordSet::EMPTY,
                    ABILITIES,
                ),
                two_sided(BEAST_FIRST, true),
                two_sided(BEAST_LAST, false),
            ],
            [
                Seat::with(&[CHAOTIC]).holding(&[BEAST_FIRST, BEAST_LAST]),
                Seat::default(),
            ],
        );
        to_main(&mut e, me());
        let first = on_top(&mut e, me(), BEAST_FIRST);
        let last = on_top(&mut e, me(), BEAST_LAST);
        let source = the(&e, ZoneLocation::Battlefield, CHAOTIC);
        activate(&mut e, me(), source, 0);
        walk_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let Pending::ChooseCards { options, .. } = e.pending().clone() else {
            unreachable!("walked to the question")
        };
        (e, first, last, options)
    };
    let choose = |e: &mut Bench, card| {
        e.apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![card],
            },
        )
        .expect("the card was offered");
    };

    for beast_first in [true, false] {
        let (mut e, first, last, mut options) = table(baylee_core::preset::RULES_REVISION);
        let mut both = vec![first, last];
        both.sort_unstable();
        options.sort_unstable();
        assert_eq!(options, both);
        let card = if beast_first { first } else { last };
        choose(&mut e, card);
        let which = matches!(e.pending(), Pending::ChooseCastMode { .. });
        assert!(!which, "the creature is no choice: {:?}", e.pending());
        settle(&mut e, me());
        let den = e.state().object(card).expect("it was cast");
        assert_eq!(den.zone, crate::zone::Zone::Battlefield);
        assert_eq!(den.characteristics().types, TypeSet::ARTIFACT);
    }

    // A recorded game asked the front and then offered every face.
    let (mut e, _, last, options) = table(5);
    assert_eq!(options, [last]);
    choose(&mut e, last);
    let Pending::ChooseCastMode { options, .. } = e.pending() else {
        panic!("one of two faces, not {:?}", e.pending())
    };
    let kinds: Vec<_> = options.iter().map(|option| option.kind).collect();
    assert_eq!(kinds, [CastModeKind::Normal, CastModeKind::Face(1)]);
}

/// The number chosen before "you may" is written into the state by the branch
/// that is run. A plain no runs none, so at rest the state hashes as if there
/// had been no number, in a recorded game and in a new one.
#[test]
fn a_plain_no_leaves_the_hash_as_it_was_recorded() {
    static ASK: &[AbilityDef] = &[free(
        &[
            Effect::ChooseNumberEx {
                chooser: PlayerRel::You,
                min: Amount::Fixed(1),
                max: Amount::Fixed(3),
                prompt: NumberChoiceKind::Choice,
                pay_cost: None,
                then: &[],
            },
            Effect::MayDo {
                effects: &[Effect::GainLife {
                    amount: Amount::ResolutionChosenNumber,
                }],
            },
        ],
        None,
    )];
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let asker = face("Asker", "{0}", TypeSet::ARTIFACT);
        let mut e = bench_at(
            revision,
            8631,
            vec![card(ASKER, asker, KeywordSet::EMPTY, ASK)],
            [Seat::with(&[ASKER]), Seat::default()],
        );
        to_main(&mut e, me());
        let source = the(&e, ZoneLocation::Battlefield, ASKER);
        activate(&mut e, me(), source, 0);
        walk_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseNumber { .. })
        });
        e.apply(me(), PlayerAction::ChooseNumber(2))
            .expect("a number in range");
        assert!(matches!(e.pending(), Pending::YesNo { .. }));
        e.apply(me(), PlayerAction::YesNo(false))
            .expect("a plain no");
        settle(&mut e, me());
        let mut without = e.state().clone();
        without.resolution_chosen_number = None;
        without.resolution_remembered = None;
        assert_eq!(e.state().snapshot_hash(), without.snapshot_hash());
    }
}
