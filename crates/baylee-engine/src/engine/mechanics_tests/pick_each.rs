//! `Effect::PickEach` against made-up cards: up to one card of each kind, a
//! card for one kind only, and every card moved in one event.

use super::command_and_combat_wave3::{CommanderSeat, commander_bench, commander_card};
use super::*;
use crate::choice::{ChoicePrompt, YesNoPrompt};
use crate::event::{Cause, GameEvent};
use baylee_cards_dsl::{
    Amount, CardPick, ChooseMove, ChooseZone, Filter, PickFrom, PlayerRel, Trigger, ZoneRef,
    triggered,
};

const DRIVER: u32 = 99_780;
const GROVE: u32 = 99_781;
const BEAR: u32 = 99_782;
const RELIC: u32 = 99_783;
const MEADOW: u32 = 99_784;
const HERALD: u32 = 99_785;
const COUNTING: u32 = 99_786;

const ENTER: ChooseMove = ChooseMove::Battlefield { tapped: false };
static TO_HAND: &[CardPick] = &[
    CardPick {
        filter: &Filter::CREATURE,
        to: ChooseMove::Hand,
    },
    CardPick {
        filter: &Filter::LAND,
        to: ChooseMove::Hand,
    },
];
static ONTO_BATTLEFIELD: &[CardPick] = &[
    CardPick {
        filter: &Filter::CREATURE,
        to: ENTER,
    },
    CardPick {
        filter: &Filter::LAND,
        to: ENTER,
    },
];
static CREATURE_IN_LAND_OUT: &[CardPick] = &[
    CardPick {
        filter: &Filter::CREATURE,
        to: ENTER,
    },
    CardPick {
        filter: &Filter::LAND,
        to: ChooseMove::Hand,
    },
];

/// The driver's abilities, by index.
const LOOK: u32 = 0;
const REVEAL: u32 = 1;
const FROM_HAND: u32 = 2;
const TWO_PLACES: u32 = 3;
static DRIVE: &[AbilityDef] = &[
    free(
        &[Effect::PickEach {
            from: PickFrom::LookedTop {
                count: Amount::Fixed(4),
                reveal_picked: true,
            },
            picks: TO_HAND,
            rest: ChooseMove::BottomOfLibraryChosenOrder,
        }],
        None,
    ),
    free(
        &[Effect::PickEach {
            from: PickFrom::RevealedTop(Amount::Fixed(4)),
            picks: TO_HAND,
            rest: ChooseMove::Graveyard,
        }],
        None,
    ),
    free(
        &[Effect::PickEach {
            from: PickFrom::Zone(ChooseZone::Hand(PlayerRel::You)),
            picks: ONTO_BATTLEFIELD,
            rest: ChooseMove::None,
        }],
        None,
    ),
    free(
        &[Effect::PickEach {
            from: PickFrom::RevealedTop(Amount::Fixed(4)),
            picks: CREATURE_IN_LAND_OUT,
            rest: ChooseMove::Graveyard,
        }],
        None,
    ),
];

/// One life for each batch of cards that leaves your library, ten for each
/// batch that enters.
static COUNTS: &[AbilityDef] = &[
    triggered!(
        Trigger::ChangesZoneAll {
            origin: Some(ZoneRef::Library),
            destination: None,
            filter: &Filter::Any,
            exclude_self: false,
        },
        &[Effect::gain_life(1)]
    ),
    triggered!(
        Trigger::ChangesZoneAll {
            origin: None,
            destination: Some(ZoneRef::Battlefield),
            filter: &Filter::Any,
            exclude_self: false,
        },
        &[Effect::gain_life(10)]
    ),
];
/// A hundred life for each land that enters.
static WELCOMES: &[AbilityDef] = &[triggered!(
    Trigger::EntersBattlefield(&Filter::LAND),
    &[Effect::gain_life(100)]
)];

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let mut grove = creature_face("Grove", "{0}", 1, 1);
    grove.types = TypeSet::CREATURE.union(TypeSet::LAND);
    vec![
        plain(DRIVER, face("Driver", "{0}", TypeSet::ARTIFACT), DRIVE),
        plain(GROVE, grove, &[]),
        plain(BEAR, creature_face("Bear", "{2}", 2, 2), &[]),
        plain(RELIC, face("Relic", "{1}", TypeSet::ARTIFACT), &[]),
        plain(MEADOW, face("Meadow", "", TypeSet::LAND), &[]),
        plain(HERALD, creature_face("Herald", "{2}", 2, 2), WELCOMES),
        plain(
            COUNTING,
            face("Counting", "{1}", TypeSet::ENCHANTMENT),
            COUNTS,
        ),
    ]
}

/// A board with `held` in hand, of which `stacked` then goes on top of the
/// library, the last one on top.
fn board(seed: u64, held: &[u32], stacked: &[u32]) -> Bench {
    let mut engine = bench(
        seed,
        cards(),
        [
            Seat::with(&[DRIVER, COUNTING]).holding(held),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    for &index in stacked {
        let card = the(&engine, ZoneLocation::Hand(me()), index);
        put_on_top(&mut engine, card);
    }
    engine
}

fn put_on_top(engine: &mut Bench, card: ObjectId) {
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .move_object(
            card,
            ZoneLocation::Library(me()),
            ZonePosition::Top,
            Cause::DevCommand,
        )
        .expect("the move");
}

fn use_driver(engine: &mut Bench, ability: u32) {
    let driver = the(engine, ZoneLocation::Battlefield, DRIVER);
    activate(engine, me(), driver, ability);
    walk_until(engine, |e| !matches!(e.pending(), Pending::Priority { .. }));
}

fn offered(engine: &Bench) -> (Vec<ObjectId>, ChoicePrompt) {
    let Pending::ChooseCards {
        player,
        options,
        min,
        prompt,
        ..
    } = engine.pending()
    else {
        panic!("a choice of cards, not {:?}", engine.pending())
    };
    assert_eq!((*player, *min), (me(), 0));
    let mut options = options.clone();
    options.sort_unstable();
    (options, *prompt)
}

fn pick(engine: &mut Bench, cards: &[ObjectId]) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: cards.to_vec(),
            },
        )
        .expect("an offered card");
}

fn sorted(mut cards: Vec<ObjectId>) -> Vec<ObjectId> {
    cards.sort_unstable();
    cards
}

fn revealed(engine: &Bench) -> Vec<ObjectId> {
    engine
        .state()
        .journal
        .entries()
        .iter()
        .filter_map(|entry| match &entry.event {
            GameEvent::Revealed { cards, .. } => Some(cards.clone()),
            _ => None,
        })
        .flatten()
        .collect()
}

fn is_in(engine: &Bench, card: ObjectId, zone: ZoneLocation) -> bool {
    engine.state().zones.list(zone).contains(&card)
}

/// The creature that is a land as well is taken as the creature and not
/// offered as the land. Nothing moves before the last answer, the opponent
/// learns the picked cards only, and all leave the library at once.
#[test]
fn looked_cards_are_picked_one_of_each_kind_and_move_together() {
    let held = [MEADOW, GROVE, BEAR, RELIC];
    let mut engine = board(780, &held, &held);
    let [meadow, grove, bear, relic] =
        held.map(|index| the(&engine, ZoneLocation::Library(me()), index));
    let before = life(&engine, me());
    let shown = revealed(&engine).len();
    use_driver(&mut engine, LOOK);
    assert_eq!(
        offered(&engine),
        (sorted(vec![grove, bear]), ChoicePrompt::PutIntoHand)
    );
    assert_eq!(
        sorted(engine.inspected_cards().to_vec()),
        sorted(vec![meadow, grove, bear, relic]),
        "the player sees the cards no pick fits as well"
    );
    assert!(engine.information_pending_for(them()).is_none());
    pick(&mut engine, &[grove]);
    assert_eq!(offered(&engine).0, vec![meadow]);
    assert!(is_in(&engine, grove, ZoneLocation::Library(me())));
    assert_eq!(revealed(&engine).len(), shown, "nothing is shown yet");
    pick(&mut engine, &[meadow]);
    let Pending::Arrange { player, cards, .. } = engine.pending().clone() else {
        panic!("the order of the rest, not {:?}", engine.pending())
    };
    assert_eq!((player, sorted(cards)), (me(), sorted(vec![bear, relic])));
    engine
        .apply(
            me(),
            PlayerAction::Arrange {
                piles: vec![vec![relic, bear]],
            },
        )
        .expect("an order");
    settle(&mut engine, me());
    assert_eq!(revealed(&engine)[shown..], [grove, meadow]);
    for card in [grove, meadow] {
        assert!(is_in(&engine, card, ZoneLocation::Hand(me())));
    }
    let library = engine.state().zones.list(ZoneLocation::Library(me()));
    assert_eq!(sorted(library[..2].to_vec()), sorted(vec![bear, relic]));
    assert_eq!(
        life(&engine, me()),
        before + 1,
        "one batch left the library"
    );
}

/// None of the looked-at cards fits: the player still sees them.
#[test]
fn looking_at_cards_that_do_not_fit_shows_them() {
    let held = [RELIC, COUNTING, RELIC, COUNTING];
    let mut engine = board(781, &held, &[]);
    for card in engine.state().zones.list(ZoneLocation::Hand(me())).clone() {
        put_on_top(&mut engine, card);
    }
    use_driver(&mut engine, LOOK);
    assert_eq!(offered(&engine), (vec![], ChoicePrompt::LookAtLibrary));
    assert_eq!(engine.inspected_cards().len(), 4);
    pick(&mut engine, &[]);
    assert!(matches!(engine.pending(), Pending::Arrange { cards, .. } if cards.len() == 4));
}

/// Revealed to everybody, a pick declined, and the rest into the graveyard.
#[test]
fn a_declined_card_goes_with_the_rest() {
    let held = [MEADOW, BEAR, RELIC, RELIC];
    let mut engine = board(782, &held, &[MEADOW, BEAR]);
    for relic in objects(&engine, ZoneLocation::Hand(me()), RELIC) {
        put_on_top(&mut engine, relic);
    }
    let (meadow, bear) = (
        the(&engine, ZoneLocation::Library(me()), MEADOW),
        the(&engine, ZoneLocation::Library(me()), BEAR),
    );
    let before = life(&engine, me());
    let shown = revealed(&engine).len();
    use_driver(&mut engine, REVEAL);
    assert_eq!(revealed(&engine).len(), shown + 4);
    assert!(engine.inspected_cards().is_empty());
    pick(&mut engine, &[]);
    pick(&mut engine, &[meadow]);
    settle(&mut engine, me());
    assert!(is_in(&engine, meadow, ZoneLocation::Hand(me())));
    assert!(is_in(&engine, bear, ZoneLocation::Graveyard(me())));
    assert_eq!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(me()))
            .len(),
        3
    );
    assert_eq!(life(&engine, me()), before + 1);
}

/// Permanents put onto the battlefield by one instruction enter together:
/// the creature sees the land enter, and "one or more" counts them once.
#[test]
fn picked_permanents_enter_together() {
    let mut engine = board(783, &[HERALD, MEADOW, RELIC], &[]);
    let [herald, meadow, relic] =
        [HERALD, MEADOW, RELIC].map(|index| the(&engine, ZoneLocation::Hand(me()), index));
    let before = life(&engine, me());
    use_driver(&mut engine, FROM_HAND);
    assert_eq!(
        offered(&engine),
        (vec![herald], ChoicePrompt::PutOntoBattlefield)
    );
    pick(&mut engine, &[herald]);
    assert!(is_in(&engine, herald, ZoneLocation::Hand(me())));
    pick(&mut engine, &[meadow]);
    settle(&mut engine, me());
    for card in [herald, meadow] {
        assert!(is_in(&engine, card, ZoneLocation::Battlefield));
    }
    assert!(is_in(&engine, relic, ZoneLocation::Hand(me())));
    assert_eq!(life(&engine, me()), before + 110);
}

/// Two destinations and the rest: three places, one event.
#[test]
fn cards_for_different_places_leave_in_one_event() {
    let held = [MEADOW, BEAR, RELIC, GROVE];
    let mut engine = board(784, &held, &held);
    let [meadow, bear, relic, grove] =
        held.map(|index| the(&engine, ZoneLocation::Library(me()), index));
    let before = life(&engine, me());
    use_driver(&mut engine, TWO_PLACES);
    pick(&mut engine, &[bear]);
    pick(&mut engine, &[grove]);
    settle(&mut engine, me());
    assert!(is_in(&engine, bear, ZoneLocation::Battlefield));
    assert!(is_in(&engine, grove, ZoneLocation::Hand(me())));
    for card in [meadow, relic] {
        assert!(is_in(&engine, card, ZoneLocation::Graveyard(me())));
    }
    assert_eq!(life(&engine, me()), before + 11);
}

/// A picked commander its owner sends to the command zone (CR 903.9b): asked
/// once, before anything moves, and the other card moves with it.
#[test]
fn a_picked_commander_may_go_home_instead() {
    const CAPTAIN: u32 = 99_787;
    for home in [true, false] {
        let mut face = creature_face("Captain", "{2}", 2, 2);
        face.supertypes = baylee_core::types::SupertypeSet::LEGENDARY;
        let mut cards = cards();
        cards.push(commander_card(CAPTAIN, face, KeywordSet::EMPTY, &[]));
        let mut engine = commander_bench(
            785,
            cards,
            [
                CommanderSeat {
                    commanders: vec![CAPTAIN],
                    battlefield: vec![DRIVER, COUNTING],
                    hand: vec![MEADOW],
                    ..CommanderSeat::default()
                },
                CommanderSeat::default(),
            ],
        );
        to_main(&mut engine, me());
        let captain = the(&engine, ZoneLocation::Command(me()), CAPTAIN);
        let meadow = the(&engine, ZoneLocation::Hand(me()), MEADOW);
        put_on_top(&mut engine, captain);
        put_on_top(&mut engine, meadow);
        let before = life(&engine, me());
        let shown = revealed(&engine).len();
        use_driver(&mut engine, LOOK);
        pick(&mut engine, &[captain]);
        pick(&mut engine, &[meadow]);
        assert!(
            matches!(
                engine.pending(),
                Pending::YesNo { player, prompt: YesNoPrompt::CommanderReplace { .. }, .. }
                    if *player == me()
            ),
            "{:?}",
            engine.pending()
        );
        assert!(is_in(&engine, meadow, ZoneLocation::Library(me())));
        engine
            .apply(me(), PlayerAction::YesNo(home))
            .expect("an answer");
        assert_eq!(revealed(&engine)[shown..], [captain, meadow], "shown once");
        let Pending::Arrange { cards, .. } = engine.pending().clone() else {
            panic!("the order of the rest, not {:?}", engine.pending())
        };
        engine
            .apply(me(), PlayerAction::Arrange { piles: vec![cards] })
            .expect("an order");
        settle(&mut engine, me());
        let went = if home {
            ZoneLocation::Command(me())
        } else {
            ZoneLocation::Hand(me())
        };
        assert!(is_in(&engine, captain, went), "home: {home}");
        assert!(is_in(&engine, meadow, ZoneLocation::Hand(me())));
        assert_eq!(life(&engine, me()), before + 1);
    }
}
