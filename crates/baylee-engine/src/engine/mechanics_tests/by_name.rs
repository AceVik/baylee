//! "Search its controller's graveyard, hand, and library for any number of
//! cards with the same name as that creature and exile them. Then that player
//! shuffles."

use super::*;
use baylee_cards_dsl::{Amount, ChooseMove, ChooseZone, Filter, PlayerRel, TargetReq, TargetSpec};

const DRIVER: u32 = 99_790;
const BEAR: u32 = 99_791;
const ROCK: u32 = 99_792;
const HALVES: u32 = 99_793;
const ICE: u32 = 99_794;

const CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);

const fn purge(all: bool, most: Option<u8>) -> [Effect; 3] {
    [
        Effect::NameOf { card: CREATURE },
        Effect::Exile { target: CREATURE },
        Effect::ExileNamed {
            whose: PlayerRel::ControllerOfTarget,
            most,
            all,
            from_hand: false,
        },
    ]
}

static ANY: &[Effect] = &purge(false, None);
static ALL: &[Effect] = &purge(true, None);
static ONE: &[Effect] = &purge(false, Some(1));

const BURY: u32 = 0;
const TUCK: u32 = 1;
const EXILE_ANY: u32 = 2;
const EXILE_ALL: u32 = 3;
const EXILE_ONE: u32 = 4;
const EXILE_AND_PAY: u32 = 5;
const FROM_HAND: u32 = 6;
const NO_INSTANT: u32 = 7;
const COUNTED: u32 = 8;
static DRIVE: &[AbilityDef] = &[
    free(
        &[Effect::Destroy {
            target: CREATURE,
            no_regen: false,
        }],
        Some(TargetReq::exactly(CREATURE, 1)),
    ),
    free(
        &[Effect::ShuffleTargetsIntoOwnersLibraries],
        Some(TargetReq::exactly(CREATURE, 1)),
    ),
    free(ANY, Some(TargetReq::exactly(CREATURE, 1))),
    free(ALL, Some(TargetReq::exactly(CREATURE, 1))),
    free(ONE, Some(TargetReq::exactly(CREATURE, 1))),
    // "… then draws a card for each card exiled from their hand this way."
    free(
        &[
            Effect::NameOf { card: CREATURE },
            Effect::Exile { target: CREATURE },
            Effect::CaptureAffected {
                first: &[Effect::ExileNamed {
                    whose: PlayerRel::ControllerOfTarget,
                    most: None,
                    all: false,
                    from_hand: true,
                }],
                then: &[Effect::DrawCardsFor {
                    who: PlayerRel::ControllerOfTarget,
                    amount: Amount::RememberedCount,
                }],
            },
        ],
        Some(TargetReq::exactly(CREATURE, 1)),
    ),
    // "Target player reveals their hand, then you choose a card from it.
    // Search that player's graveyard, hand, and library for all cards with
    // the same name as the chosen card and exile them."
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::ChooseCard {
                chooser: PlayerRel::You,
                zone: ChooseZone::Hand(PlayerRel::Chosen),
                filter: &Filter::Any,
                min: 1,
                max: Amount::Fixed(1),
                movement: ChooseMove::None,
                then: &[],
            }],
            then: &[Effect::ForEachRemembered {
                filter: &Filter::Any,
                effects: &[
                    Effect::NameOf {
                        card: TargetSpec::EventObject,
                    },
                    Effect::ExileNamed {
                        whose: PlayerRel::Chosen,
                        most: None,
                        all: true,
                        from_hand: false,
                    },
                ],
            }],
        }],
        Some(TargetReq::one(TargetSpec::AnyPlayer)),
    ),
    // The same of an instant card.
    free(
        &[Effect::CaptureAffected {
            first: &[AN_INSTANT],
            then: &[
                Effect::NameOfRemembered,
                Effect::ExileNamed {
                    whose: PlayerRel::Chosen,
                    most: None,
                    all: true,
                    from_hand: false,
                },
            ],
        }],
        Some(TargetReq::one(TargetSpec::AnyPlayer)),
    ),
    // "Target player reveals their hand. You choose an instant card from it",
    // and one life for each card chosen this way.
    free(
        &[Effect::CaptureAffected {
            first: &[
                Effect::RevealHand {
                    who: PlayerRel::Chosen,
                },
                AN_INSTANT,
            ],
            then: &[Effect::GainLife {
                amount: Amount::RememberedCount,
            }],
        }],
        Some(TargetReq::one(TargetSpec::AnyPlayer)),
    ),
];

const AN_INSTANT: Effect = Effect::ChooseCardEx {
    chooser: PlayerRel::You,
    zone: ChooseZone::Hand(PlayerRel::Chosen),
    filter: &Filter::INSTANT,
    min: 1,
    max: Amount::Fixed(1),
    reveal_chosen: false,
    movement: ChooseMove::None,
    not_chosen_movement: ChooseMove::None,
    then: &[],
    for_unchosen: &[],
};

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let halves = plain(HALVES, face("Fire", "{0}", TypeSet::INSTANT), &[]);
    let halves: &'static CardDef = Box::leak(Box::new(CardDef {
        faces: Box::leak(Box::new([
            face("Fire", "{0}", TypeSet::INSTANT),
            face("Ice", "{0}", TypeSet::INSTANT),
        ])),
        ..*halves
    }));
    vec![
        plain(DRIVER, face("Driver", "{0}", TypeSet::ARTIFACT), DRIVE),
        plain(BEAR, creature_face("Bear", "{0}", 2, 2), &[]),
        plain(ROCK, creature_face("Rock", "{0}", 0, 4), &[]),
        plain(ICE, creature_face("Ice", "{0}", 0, 1), &[]),
        halves,
    ]
}

fn table(seed: u64, board: &[u32], hand: &[u32]) -> Bench {
    table_at(baylee_core::preset::RULES_REVISION, seed, board, hand)
}

fn table_at(revision: u16, seed: u64, board: &[u32], hand: &[u32]) -> Bench {
    let mut engine = bench_at(
        revision,
        seed,
        cards(),
        [Seat::with(&[DRIVER]), Seat::with(board).holding(hand)],
    );
    to_main(&mut engine, me());
    engine
}

fn aim(engine: &mut Bench, ability: u32, objects: Vec<ObjectId>, players: Vec<PlayerId>) {
    let driver = the(engine, ZoneLocation::Battlefield, DRIVER);
    activate(engine, me(), driver, ability);
    engine
        .apply(me(), PlayerAction::ChooseTargets { objects, players })
        .expect("the ability aims");
}

/// One bear in the graveyard, one in the library, one on the battlefield and
/// one in the hand, all of the opponent, who also holds a rock.
fn everywhere(seed: u64) -> (Bench, [ObjectId; 4]) {
    let mut engine = table(seed, &[BEAR, BEAR, BEAR], &[BEAR, ROCK]);
    let bears = objects(&engine, ZoneLocation::Battlefield, BEAR);
    let held = the(&engine, ZoneLocation::Hand(them()), BEAR);
    aim(&mut engine, BURY, vec![bears[0]], vec![]);
    settle(&mut engine, me());
    aim(&mut engine, TUCK, vec![bears[1]], vec![]);
    settle(&mut engine, me());
    assert!(is_in(&engine, ZoneLocation::Graveyard(them()), bears[0]));
    assert!(is_in(&engine, ZoneLocation::Library(them()), bears[1]));
    (engine, [bears[2], bears[0], held, bears[1]])
}

fn is_in(engine: &Bench, zone: ZoneLocation, card: ObjectId) -> bool {
    engine.state().zones.list(zone).contains(&card)
}

fn exiled(engine: &Bench, card: ObjectId) -> bool {
    is_in(engine, ZoneLocation::Exile(them()), card)
}

/// Lets the stack resolve until a card is asked for.
fn question(engine: &mut Bench) -> Option<(PlayerId, Vec<ObjectId>, u8, u8)> {
    for _ in 0..8 {
        match engine.pending().clone() {
            Pending::ChooseCards {
                player,
                options,
                min,
                max,
                ..
            } => return Some((player, options, min, max)),
            Pending::Priority { player, .. } if !engine.state().zones.stack_is_empty() => {
                engine
                    .apply(player, PlayerAction::PassPriority)
                    .expect("priority passes");
            }
            _ => return None,
        }
    }
    None
}

fn answer(engine: &mut Bench, cards: &[ObjectId]) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: cards.to_vec(),
            },
        )
        .expect("the cards are on the list");
    settle(engine, me());
}

/// "Any number": one question about the three zones, and what is not chosen
/// stays.
#[test]
fn any_number_of_the_other_copies_go() {
    let (mut engine, [target, buried, held, tucked]) = everywhere(841);
    aim(&mut engine, EXILE_ANY, vec![target], vec![]);
    let (player, options, min, max) = question(&mut engine).expect("the cards are asked for");
    assert_eq!((player, min, max), (me(), 0, 3));
    assert!(
        options.len() == 3
            && [buried, held, tucked]
                .iter()
                .all(|card| options.contains(card))
    );
    answer(&mut engine, &[held, tucked]);
    assert!(exiled(&engine, target) && exiled(&engine, held) && exiled(&engine, tucked));
    assert!(is_in(&engine, ZoneLocation::Graveyard(them()), buried));
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(them())).len(),
        1
    );
}

/// "All cards": what everybody sees goes, and a hidden card may stay unfound
/// (CR 701.23b).
#[test]
fn all_the_other_copies_go_but_hidden_ones_may_stay() {
    let (mut engine, [target, buried, held, tucked]) = everywhere(842);
    aim(&mut engine, EXILE_ALL, vec![target], vec![]);
    let (_, options, min, max) = question(&mut engine).expect("the hidden cards are asked for");
    assert_eq!((min, max), (0, 2));
    assert!(!options.contains(&buried));
    answer(&mut engine, &[]);
    assert!(exiled(&engine, target) && exiled(&engine, buried));
    assert!(!exiled(&engine, held) && !exiled(&engine, tucked));
}

#[test]
fn up_to_a_number_counts_all_three_zones() {
    let (mut engine, [target, ..]) = everywhere(843);
    aim(&mut engine, EXILE_ONE, vec![target], vec![]);
    let (_, options, min, max) = question(&mut engine).expect("a card is asked for");
    assert_eq!((options.len(), min, max), (3, 0, 1));
}

/// Three cards go, one of them from the hand: one card is drawn.
#[test]
fn only_cards_from_the_hand_are_paid_for() {
    let (mut engine, [target, buried, held, tucked]) = everywhere(844);
    let library = ZoneLocation::Library(them());
    let before = engine.state().zones.list(library).len();
    aim(&mut engine, EXILE_AND_PAY, vec![target], vec![]);
    question(&mut engine).expect("the cards are asked for");
    answer(&mut engine, &[buried, held, tucked]);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(them())).len(),
        2
    );
    assert_eq!(engine.state().zones.list(library).len(), before - 2);
}

/// The chosen card is one of those with its name.
#[test]
fn a_card_chosen_from_a_hand_names_itself_and_the_others() {
    let (mut engine, [target, buried, held, tucked]) = everywhere(845);
    aim(&mut engine, FROM_HAND, vec![], vec![them()]);
    let (_, options, ..) = question(&mut engine).expect("a card is chosen");
    assert_eq!(options.len(), 2);
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![held],
            },
        )
        .expect("the bear is chosen");
    let (_, options, ..) = question(&mut engine).expect("the hidden cards are asked for");
    assert!(options.len() == 2 && options.contains(&held) && options.contains(&tucked));
    answer(&mut engine, &[held, tucked]);
    assert!(
        [buried, held, tucked]
            .iter()
            .all(|&card| exiled(&engine, card))
    );
    assert!(!exiled(&engine, target));
}

/// A split card has both names in a hand (CR 709.4a).
#[test]
fn a_split_card_is_found_by_its_second_name() {
    let mut engine = table(846, &[ICE], &[HALVES, ROCK]);
    let ice = the(&engine, ZoneLocation::Battlefield, ICE);
    let halves = the(&engine, ZoneLocation::Hand(them()), HALVES);
    aim(&mut engine, EXILE_ANY, vec![ice], vec![]);
    let (_, options, ..) = question(&mut engine).expect("the split card is found");
    assert_eq!(options, vec![halves]);
}

/// The buried card alone goes, and it did not leave a hand: nothing is drawn.
#[test]
fn a_card_from_elsewhere_is_not_one_from_the_hand() {
    let (mut engine, [target, buried, ..]) = everywhere(847);
    let library = ZoneLocation::Library(them());
    let before = engine.state().zones.list(library).len();
    aim(&mut engine, EXILE_AND_PAY, vec![target], vec![]);
    question(&mut engine).expect("the cards are asked for");
    answer(&mut engine, &[buried]);
    assert!(exiled(&engine, target) && exiled(&engine, buried));
    assert_eq!(engine.state().zones.list(library).len(), before);
}

/// Without a chosen card the quality is undefined: the zones are searched,
/// nothing is found, and the library is shuffled (CR 701.23c).
#[test]
fn without_a_name_the_library_is_shuffled_all_the_same() {
    let mut engine = table(848, &[], &[BEAR, ROCK]);
    let library = ZoneLocation::Library(them());
    let before = engine.state().zones.list(library).clone();
    aim(&mut engine, NO_INSTANT, vec![], vec![them()]);
    assert_eq!(question(&mut engine), None);
    let after = engine.state().zones.list(library).clone();
    assert_eq!(after.len(), before.len());
    assert_ne!(after, before, "the library was shuffled");
    let hand = engine.state().zones.list(ZoneLocation::Hand(them())).len();
    assert_eq!(hand, 2);
}

/// Where nothing could be chosen nothing was, whatever the hand showed. The
/// older rules took the revealed hand for it.
#[test]
fn a_revealed_hand_is_no_choice() {
    for (revision, gained) in [(baylee_core::preset::RULES_REVISION, 0), (5, 2)] {
        let mut engine = table_at(revision, 849, &[], &[BEAR, ROCK]);
        let before = life(&engine, me());
        aim(&mut engine, COUNTED, vec![], vec![them()]);
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), before + gained, "revision {revision}");
    }
}
