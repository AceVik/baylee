//! Costs that put cards of the payer's graveyard on the bottom of the
//! payer's library, activated and paid while resolving.

use super::*;
use baylee_cards_dsl::{Amount, CostFrom, CostPart, CostTo, Filter, MoveCost, PlayerRel};

const DIGGER: u32 = 99_780;
const AGENT: u32 = 99_781;
const PAGE: u32 = 99_782;
const SCROLL: u32 = 99_783;

static UNDER: MoveCost = MoveCost {
    from: CostFrom::YourGraveyard,
    to: CostTo::LibraryBottom,
    filter: &Filter::Any,
};
static ANY_CARD: CostPart = CostPart::MoveCard(&UNDER);
static GAIN_TWO: &[Effect] = &[Effect::GainLife {
    amount: Amount::Fixed(2),
}];

const THREE_CARDS: u32 = 0;
const UNLESS_ONE: u32 = 1;
static DIGGERS: &[AbilityDef] = &[
    paid(
        Cost {
            mana: ManaCost::ZERO,
            parts: &[ANY_CARD_PART, ANY_CARD_PART, ANY_CARD_PART],
        },
        GAIN_TWO,
        None,
    ),
    free(
        &[Effect::PlayerMayPayCostOr {
            player: PlayerRel::You,
            cost: &ANY_CARD,
            effect: &Effect::SacrificeSelf,
        }],
        None,
    ),
    process(&[CostPart::MoveCard(&PROCESSED)]),
    process(&[CostPart::MoveCard(&MINE_BACK)]),
    process(&[CostPart::MoveCard(&ON_TOP)]),
];
/// "Put a card an opponent owns from exile into that player's graveyard."
const PROCESS: u32 = 2;
static PROCESSED: MoveCost = MoveCost {
    from: CostFrom::Exile,
    to: CostTo::Graveyard,
    filter: &Filter::OwnedBy(PlayerRel::EachOpponent),
};
/// "Put a card exiled with this into its owner's graveyard."
const PROCESS_MINE: u32 = 3;
static MINE_BACK: MoveCost = MoveCost {
    from: CostFrom::ExiledWithThis,
    to: CostTo::Graveyard,
    filter: &Filter::Any,
};
/// "Put a card from your hand on top of your library."
const HAND_ON_TOP: u32 = 4;
static ON_TOP: MoveCost = MoveCost {
    from: CostFrom::YourHand,
    to: CostTo::LibraryTop,
    filter: &Filter::Any,
};
const fn process(parts: &'static [CostPart]) -> AbilityDef {
    paid(
        Cost {
            mana: ManaCost::ZERO,
            parts,
        },
        GAIN_TWO,
        None,
    )
}
const ANY_CARD_PART: CostPart = CostPart::MoveCard(&UNDER);
/// The Agent's: "{0}, Put this card from your graveyard on the bottom of your
/// library: You gain 2 life."
static AGENTS: &[AbilityDef] = &[AbilityDef::Activated {
    cost: Cost {
        mana: ManaCost::ZERO,
        parts: &[CostPart::PutSelfOnLibraryBottom],
    },
    effects: GAIN_TWO,
    targets: None,
    second_targets: None,
    third_targets: None,
    timing: ActivationTiming::InstantSpeed,
    mana_ability: false,
    zone: ActivationZone::Graveyard,
    limit: ActivationLimit::Unlimited,
    x_value: baylee_cards_dsl::ActivationX::Any,
    cost_reduction: None,
}];

/// The Digger on the battlefield and these cards in my graveyard, in my main
/// phase.
fn board(graveyard: &[u32]) -> Bench {
    let thing = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let mut engine = bench_at(
        baylee_core::preset::RULES_REVISION,
        780,
        vec![
            thing(DIGGER, "Digger", DIGGERS),
            thing(AGENT, "Agent", AGENTS),
            thing(PAGE, "Page", &[]),
            thing(SCROLL, "Scroll", &[]),
        ],
        [
            Seat::with(&[DIGGER]).holding(graveyard),
            Seat::with(&[]).holding(&[]),
        ],
    );
    let hand = engine.state().zones.list(ZoneLocation::Hand(me())).clone();
    for card in hand {
        engine
            .state
            .move_object(
                card,
                ZoneLocation::Graveyard(me()),
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .expect("the card moves");
    }
    to_main(&mut engine, me());
    engine
}

fn graveyard(engine: &Bench) -> Vec<ObjectId> {
    engine
        .state()
        .zones
        .list(ZoneLocation::Graveyard(me()))
        .clone()
}

/// The undermost `n` cards of my library, the bottom one first.
fn undermost(engine: &Bench, n: usize) -> Vec<ObjectId> {
    engine.state().zones.list(ZoneLocation::Library(me()))[..n].to_vec()
}

/// Answers a question for a card to put under the library.
#[track_caller]
fn put_under(engine: &mut Bench, chosen: &[ObjectId]) -> Vec<ObjectId> {
    let Pending::ChooseCards {
        player,
        options,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        panic!("a card is asked for, got {:?}", engine.pending())
    };
    assert_eq!(player, me());
    assert_eq!(prompt, crate::choice::ChoicePrompt::PutOnBottom);
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: chosen.to_vec(),
            },
        )
        .expect("a card that was offered pays");
    options
}

/// Three cards pay, each only once, and they go under one another in the
/// order they are chosen (CR 401.4).
#[test]
fn three_cards_go_under_the_library_in_the_order_chosen() {
    let mut engine = board(&[PAGE, SCROLL, PAGE, SCROLL]);
    let digger = the(&engine, ZoneLocation::Battlefield, DIGGER);
    let cards = graveyard(&engine);
    activate(&mut engine, me(), digger, THREE_CARDS);
    let asked: Vec<usize> = [cards[2], cards[0], cards[3]]
        .into_iter()
        .map(|card| put_under(&mut engine, &[card]).len())
        .collect();
    assert_eq!(asked, [4, 3, 2], "a card pays once");
    assert_eq!(undermost(&engine, 3), [cards[3], cards[0], cards[2]]);
    assert_eq!(graveyard(&engine), [cards[1]]);
    assert_eq!(life(&engine, me()), 20, "the cost is paid first");
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 22);
}

/// Two cards are not three.
#[test]
fn too_few_cards_do_not_pay() {
    let engine = board(&[PAGE, SCROLL]);
    let digger = the(&engine, ZoneLocation::Battlefield, DIGGER);
    let (_, legal) = offer(&engine);
    assert!(!legal.abilities.contains(&(digger, THREE_CARDS)));
}

/// A card in the graveyard pays with itself.
#[test]
fn this_card_goes_under_the_library_from_the_graveyard() {
    let mut engine = board(&[AGENT, PAGE]);
    let agent = the(&engine, ZoneLocation::Graveyard(me()), AGENT);
    activate(&mut engine, me(), agent, 0);
    assert_eq!(undermost(&engine, 1), [agent]);
    assert_eq!(graveyard(&engine).len(), 1);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 22);
}

/// "Sacrifice this unless you put a card from your graveyard on the bottom of
/// your library": paid, declined, and with an empty graveyard.
#[test]
fn a_card_put_under_the_library_keeps_the_permanent() {
    let mut paying = board(&[PAGE, SCROLL]);
    let digger = the(&paying, ZoneLocation::Battlefield, DIGGER);
    let page = the(&paying, ZoneLocation::Graveyard(me()), PAGE);
    activate(&mut paying, me(), digger, UNLESS_ONE);
    walk_until(&mut paying, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    assert_eq!(put_under(&mut paying, &[page]).len(), 2);
    settle(&mut paying, me());
    assert_eq!(undermost(&paying, 1), [page]);
    assert_eq!(the(&paying, ZoneLocation::Battlefield, DIGGER), digger);

    let mut declining = board(&[PAGE]);
    activate(&mut declining, me(), digger, UNLESS_ONE);
    walk_until(&mut declining, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    put_under(&mut declining, &[]);
    settle(&mut declining, me());
    assert!(objects(&declining, ZoneLocation::Battlefield, DIGGER).is_empty());

    let mut empty = board(&[]);
    activate(&mut empty, me(), digger, UNLESS_ONE);
    settle(&mut empty, me());
    assert!(objects(&empty, ZoneLocation::Battlefield, DIGGER).is_empty());
}

/// A commander that would go under the library may go to the command zone
/// instead (CR 903.9b), and the cost is paid either way.
#[test]
fn a_commander_that_pays_may_go_home() {
    for home in [true, false] {
        let mut engine = board(&[AGENT]);
        let agent = the(&engine, ZoneLocation::Graveyard(me()), AGENT);
        let arrived = engine.state().object(agent).expect("the card").timestamp;
        engine.state.commanders[0].push(crate::state::Commander {
            object: agent,
            casts: 0,
            answered: arrived,
        });
        activate(&mut engine, me(), agent, 0);
        assert!(
            matches!(
                engine.pending(),
                Pending::YesNo {
                    prompt: crate::choice::YesNoPrompt::CommanderReplace {
                        to_library: true,
                        ..
                    },
                    ..
                }
            ),
            "the owner is asked: {:?}",
            engine.pending()
        );
        engine
            .apply(me(), PlayerAction::YesNo(home))
            .expect("an answer");
        settle(&mut engine, me());
        assert_eq!(undermost(&engine, 1) == [agent], !home);
        assert_eq!(life(&engine, me()), 22);
    }
}

/// From the hand on top of the library is the library too: the question says
/// where the card would go, not where it comes from.
#[test]
fn a_commander_from_the_hand_is_asked_about_the_library() {
    let mut engine = board(&[AGENT]);
    let agent = the(&engine, ZoneLocation::Graveyard(me()), AGENT);
    engine
        .state
        .move_object(
            agent,
            ZoneLocation::Hand(me()),
            crate::zone::ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .expect("the card moves");
    let arrived = engine.state().object(agent).expect("the card").timestamp;
    engine.state.commanders[0].push(crate::state::Commander {
        object: agent,
        casts: 0,
        answered: arrived,
    });
    engine.refresh_offer();
    let digger = the(&engine, ZoneLocation::Battlefield, DIGGER);
    activate(&mut engine, me(), digger, HAND_ON_TOP);
    if matches!(engine.pending(), Pending::ChooseCards { .. }) {
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![agent],
                },
            )
            .expect("the card pays");
    }
    let Pending::YesNo {
        prompt: crate::choice::YesNoPrompt::CommanderReplace { card, to_library },
        ..
    } = engine.pending()
    else {
        panic!("where the commander goes, not {:?}", engine.pending());
    };
    assert_eq!((*card, *to_library), (agent, true));
}

/// Puts the top card of `owner`'s library into exile.
fn exile_top(engine: &mut Bench, owner: PlayerId) -> ObjectId {
    let card = *engine
        .state()
        .zones
        .list(ZoneLocation::Library(owner))
        .last()
        .expect("a card");
    engine
        .state
        .move_object(
            card,
            ZoneLocation::Exile(owner),
            crate::zone::ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .expect("the card moves");
    card
}

/// Activates and pays with the only card on offer.
#[track_caller]
fn pays_with(engine: &mut Bench, ability: u32, card: ObjectId) {
    let digger = the(engine, ZoneLocation::Battlefield, DIGGER);
    activate(engine, me(), digger, ability);
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("which card, not {:?}", engine.pending());
    };
    assert_eq!(options, [card]);
    engine
        .apply(me(), PlayerAction::ChooseObjects { objects: options })
        .expect("the card pays");
}

/// A card an opponent owns leaves exile for that player's graveyard; one of
/// my own does not pay.
#[test]
fn an_opponents_exiled_card_pays() {
    let mut engine = board(&[]);
    exile_top(&mut engine, me());
    engine.refresh_offer();
    let digger = the(&engine, ZoneLocation::Battlefield, DIGGER);
    assert!(!offer(&engine).1.abilities.contains(&(digger, PROCESS)));
    let theirs = exile_top(&mut engine, them());
    engine.refresh_offer();
    pays_with(&mut engine, PROCESS, theirs);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(them())),
        &[theirs]
    );
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 22);
}

/// Only a card exiled with this permanent pays its cost.
#[test]
fn a_card_exiled_with_this_pays() {
    let mut engine = board(&[]);
    let digger = the(&engine, ZoneLocation::Battlefield, DIGGER);
    exile_top(&mut engine, them());
    let with = exile_top(&mut engine, them());
    let version = engine.state().object(digger).expect("the Digger").version;
    engine
        .state
        .object_mut(with)
        .expect("the card")
        .riders
        .push(crate::object::Rider::ExiledWith {
            host: digger,
            version: u16::try_from(version).expect("a small version"),
        });
    engine.refresh_offer();
    pays_with(&mut engine, PROCESS_MINE, with);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(them())),
        &[with]
    );
}

/// A card from the hand goes on top of the library.
#[test]
fn a_card_from_the_hand_goes_on_top() {
    let mut engine = board(&[]);
    let digger = the(&engine, ZoneLocation::Battlefield, DIGGER);
    assert!(!offer(&engine).1.abilities.contains(&(digger, HAND_ON_TOP)));
    let hand = [0, 1].map(|_| {
        let card = *engine
            .state()
            .zones
            .list(ZoneLocation::Library(me()))
            .last()
            .expect("a card");
        engine
            .state
            .move_object(
                card,
                ZoneLocation::Hand(me()),
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .expect("the card moves");
        card
    });
    engine.refresh_offer();
    activate(&mut engine, me(), digger, HAND_ON_TOP);
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![hand[0]],
            },
        )
        .expect("a card pays");
    assert_eq!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Library(me()))
            .last(),
        Some(&hand[0])
    );
}
