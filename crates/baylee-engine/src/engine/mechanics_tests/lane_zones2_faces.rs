//! An offer to cast a spell, from among the cards exiled with its source or out
//! of a zone, asks each face for itself (CR 601.3e), and a plain no to "you
//! may" leaves no trace in the state's hash.
use super::lane_zones2::{CHAOS, on_top};
use super::*;
use crate::choice::CastModeKind;
use baylee_cards_dsl::parts::{Part, Parts};
use baylee_cards_dsl::{
    Amount, Filter, NumberChoiceKind, PlayCostMode, PlayCount, PlaySource, PlayerRel, ZoneRef,
};

const CHAOTIC: u32 = 8630;
const BEAST_FIRST: u32 = 8631;
const BEAST_LAST: u32 = 8632;
const ASKER: u32 = 8633;
const TOME: u32 = 8634;
const DEAR_BEHIND: u32 = 8635;
const DEAR_BEFORE: u32 = 8636;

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

const fn free_from(zone: ZoneRef, filter: &'static Filter) -> Effect {
    Effect::Play {
        source: PlaySource::Zone {
            zone,
            owner: PlayerRel::You,
        },
        filter,
        controller: PlayerRel::You,
        count: PlayCount::One,
        cost: PlayCostMode::WithoutPayingManaCost,
        cast_only: true,
        copy: false,
        exile_instead_of_graveyard: false,
        optional: true,
    }
}

/// "You may cast a spell with mana value 2 or less" (Kari Zev's Expertise) and
/// "a noncreature spell" (Yue, the Moon Spirit), from the hand or the
/// graveyard, without paying: the side that qualifies is offered, whether it
/// is the front or the back, and the other one is not.
///
/// `COMPAT(rules_revision 7)`: below it the front was asked and stood for both.
#[test]
fn a_free_cast_out_of_a_zone_is_offered_the_faces_that_qualify() {
    static CHEAP: Filter = Filter::CmcAtMost(2);
    static ABILITIES: &[AbilityDef] = &[
        free(&[free_from(ZoneRef::Hand, &CHEAP)], None),
        free(&[free_from(ZoneRef::Hand, &Filter::NONCREATURE)], None),
        free(&[free_from(ZoneRef::Graveyard, &CHEAP)], None),
        free(&[free_from(ZoneRef::Graveyard, &Filter::NONCREATURE)], None),
    ];
    let dear = |index, cheap_first: bool| {
        let mut faces = [
            face("Trinket", "{2}", TypeSet::ARTIFACT),
            face("Colossus", "{7}", TypeSet::ARTIFACT),
        ];
        if !cheap_first {
            faces.reverse();
        }
        &*Box::leak(Box::new(CardDef {
            index: CardIndex::new(index),
            faces: Box::leak(Box::new(faces)),
            coverage: Coverage::Implemented,
            ..CardDef::DEFAULT
        }))
    };
    // What is offered of `cards`, and the side each one is cast as (`None`
    // where its player is asked which side).
    let offered = |revision, ability: u32, cards: [u32; 2]| {
        cards.map(|chosen| {
            let mut e = bench_at(
                revision,
                8632,
                vec![
                    card(
                        TOME,
                        face("Tome", "{0}", TypeSet::ARTIFACT),
                        KeywordSet::EMPTY,
                        ABILITIES,
                    ),
                    two_sided(BEAST_FIRST, true),
                    two_sided(BEAST_LAST, false),
                    dear(DEAR_BEHIND, true),
                    dear(DEAR_BEFORE, false),
                ],
                [Seat::with(&[TOME]).holding(&cards), Seat::default()],
            );
            to_main(&mut e, me());
            let mut zone = ZoneLocation::Hand(me());
            if ability >= 2 {
                for index in cards {
                    let held = the(&e, zone, index);
                    e.state
                        .move_object(
                            held,
                            ZoneLocation::Graveyard(me()),
                            crate::zone::ZonePosition::Top,
                            crate::event::Cause::Setup,
                        )
                        .expect("a card in hand");
                }
                zone = ZoneLocation::Graveyard(me());
            }
            let chosen = the(&e, zone, chosen);
            let tome = the(&e, ZoneLocation::Battlefield, TOME);
            activate(&mut e, me(), tome, ability);
            walk_until(&mut e, |e| {
                matches!(e.pending(), Pending::ChooseCards { .. })
            });
            let objects = vec![chosen];
            if e.apply(me(), PlayerAction::ChooseObjects { objects })
                .is_err()
            {
                return None;
            }
            if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
                return Some(None);
            }
            settle(&mut e, me());
            let cast = e.state().object(chosen).expect("it was cast");
            assert_eq!(cast.zone, crate::zone::Zone::Battlefield);
            let cast = cast.characteristics();
            Some(Some((cast.types, cast.mana_value())))
        })
    };
    let names = |revision, ability, cards| {
        offered(revision, ability, cards).map(|card| card.map(|side| side.is_some()))
    };
    for ability in [0, 1, 2, 3] {
        let cards = if ability % 2 == 0 {
            [DEAR_BEHIND, DEAR_BEFORE]
        } else {
            [BEAST_LAST, BEAST_FIRST]
        };
        let [front, back] = offered(baylee_core::preset::RULES_REVISION, ability, cards);
        assert!(front.flatten().is_some(), "one side, ability {ability}");
        assert_eq!(front, back, "the same side of either, ability {ability}");
        assert_eq!(
            names(6, ability, cards),
            [Some(false), None],
            "a recorded game, ability {ability}"
        );
    }
}

/// The cards of the pool whose words ask about the card and not about the
/// spell ("if it's a creature card …, you may cast it"), so that any side of
/// one that passes may be cast. A card that joins them has to say so; one
/// that prints "cast a … spell" is not among them.
#[test]
fn few_free_casts_ask_about_the_card() {
    let mut about_the_card = Vec::new();
    let mut about_the_spell = 0;
    for def in baylee_cards::all() {
        def.any_part(&mut |part| {
            if let Part::Effect(&Effect::Play {
                source,
                filter,
                cast_only: true,
                copy,
                ..
            }) = part
                && !matches!(filter, Filter::Any)
            {
                if crate::resolve::play_cards::asks_the_card(source, filter, copy) {
                    about_the_card.push(def.faces[0].name);
                } else {
                    about_the_spell += 1;
                }
            }
            false
        });
    }
    about_the_card.sort_unstable();
    assert_eq!(
        about_the_card,
        [
            "Chaos Wand",
            "Dazzling Sphinx",
            "Descendants' Path",
            "Gr\u{ed}ma, Saruman's Footman",
            "Jacob Frye",
            "Reversal of Fortune",
            "Zethi, Arcane Blademaster",
        ]
    );
    assert!(about_the_spell >= 60, "only {about_the_spell} casts read");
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
