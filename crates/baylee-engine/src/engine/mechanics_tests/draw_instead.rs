//! "If you would draw a card, … instead" (`ReplacementRule::DrawInstead`,
//! CR 121.6, 614.11).

use super::*;
use crate::choice::{CastModeKind, ChoicePrompt};
use crate::event::Cause;
use crate::object::{Rider, Status};
use crate::zone::ZonePosition;
use baylee_cards_dsl::{Amount, DrawInstead, ReplacementRule, counters::STUDY};

const RULE: u32 = 99_830;
const TOOL: u32 = 99_831;
const BEAR: u32 = 99_832;

static TOOLS: &[AbilityDef] = &[free(
    &[Effect::DrawCards {
        amount: Amount::Fixed(1),
    }],
    None,
)];

/// The table with one replacement, three Bears in hand.
fn board(rule: &'static [AbilityDef]) -> Bench {
    let thing = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let cards = vec![
        thing(RULE, "Rule", rule),
        thing(TOOL, "Tool", TOOLS),
        card(
            BEAR,
            creature_face("Bear", "{1}{G}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let mut engine = bench_at(
        baylee_core::preset::RULES_REVISION,
        830,
        cards,
        [Seat::with(&[TOOL]).holding(&[BEAR, RULE]), Seat::with(&[])],
    );
    to_main(&mut engine, me());
    // Only now, so that no draw step asks before the test does.
    let rule = the(&engine, ZoneLocation::Hand(me()), RULE);
    put(&mut engine, rule, ZoneLocation::Battlefield);
    settle(&mut engine, me());
    engine
}

fn put(engine: &mut Bench, id: ObjectId, zone: ZoneLocation) {
    engine
        .state
        .move_object(id, zone, ZonePosition::Top, Cause::Setup)
        .expect("a set-up move");
    engine.state.refresh_characteristics();
}

fn library(engine: &Bench) -> Vec<ObjectId> {
    engine
        .state()
        .zones
        .list(ZoneLocation::Library(me()))
        .clone()
}

fn hand(engine: &Bench) -> usize {
    engine.state().zones.list(ZoneLocation::Hand(me())).len()
}

/// Draws a card with the Tool, up to the first question.
#[track_caller]
fn draw(engine: &mut Bench) {
    let tool = the(engine, ZoneLocation::Battlefield, TOOL);
    activate(engine, me(), tool, 0);
    walk_until(engine, |e| {
        e.state().zones.stack_is_empty() || !matches!(e.pending(), Pending::Priority { .. })
    });
}

#[track_caller]
fn accept(engine: &mut Bench, yes: bool) {
    assert!(
        matches!(engine.pending(), Pending::YesNo { player, .. } if *player == me()),
        "{:?}",
        engine.pending()
    );
    engine
        .apply(me(), PlayerAction::YesNo(yes))
        .expect("an answer");
}

/// "You may put a study counter on this instead."
#[test]
fn a_counter_instead_of_a_card() {
    static LEARN: &[AbilityDef] = &[AbilityDef::Replacement(ReplacementRule::DrawInstead {
        optional: true,
        instead: DrawInstead::Counter(STUDY),
    })];
    let mut engine = board(LEARN);
    let rule = the(&engine, ZoneLocation::Battlefield, RULE);
    let counters = |e: &Bench| e.state().object(rule).map_or(0, |o| o.counters.get(STUDY));
    let held = hand(&engine);
    draw(&mut engine);
    accept(&mut engine, true);
    assert_eq!((hand(&engine), counters(&engine)), (held, 1));
    draw(&mut engine);
    accept(&mut engine, false);
    assert_eq!((hand(&engine), counters(&engine)), (held + 1, 1));
}

static ANY_ORDER: &[AbilityDef] = &[AbilityDef::Replacement(ReplacementRule::DrawInstead {
    optional: true,
    instead: DrawInstead::RevealUntilKind {
        random_order: false,
    },
})];
static RANDOM_ORDER: &[AbilityDef] = &[AbilityDef::Replacement(ReplacementRule::DrawInstead {
    optional: true,
    instead: DrawInstead::RevealUntilKind { random_order: true },
})];

/// Puts the Bear third from the top, under two Forests; returns those two,
/// top first.
fn bury_the_bear(engine: &mut Bench) -> [ObjectId; 2] {
    let before = library(engine);
    let [second, first] = before[before.len() - 2..] else {
        panic!("a library")
    };
    let bear = the(engine, ZoneLocation::Hand(me()), BEAR);
    for id in [bear, second, first] {
        put(engine, id, ZoneLocation::Library(me()));
    }
    assert_eq!(library(engine).last(), Some(&first));
    [first, second]
}

#[track_caller]
fn choose_kind(engine: &mut Bench, mode: usize) {
    let Pending::ChooseCastMode {
        player,
        object,
        options,
    } = engine.pending().clone()
    else {
        panic!("land or nonland, not {:?}", engine.pending());
    };
    assert_eq!(player, me());
    assert_eq!(object, the(engine, ZoneLocation::Battlefield, RULE));
    let kinds: Vec<_> = options.iter().map(|o| o.kind).collect();
    assert_eq!(kinds, [CastModeKind::Mode(0), CastModeKind::Mode(1)]);
    engine
        .apply(me(), PlayerAction::ChooseMode(mode))
        .expect("a kind");
}

/// "Choose land or nonland and reveal … until": the Bear comes, the Forests
/// above it go to the bottom.
#[test]
fn the_chosen_kind_is_found_and_the_rest_goes_to_the_bottom() {
    let mut engine = board(RANDOM_ORDER);
    let above = bury_the_bear(&mut engine);
    let cards = library(&engine).len();
    draw(&mut engine);
    accept(&mut engine, true);
    choose_kind(&mut engine, 1);
    the(&engine, ZoneLocation::Hand(me()), BEAR);
    let now = library(&engine);
    assert_eq!(now.len(), cards - 1);
    assert!(above.iter().all(|id| now[..2].contains(id)), "{now:?}");
    assert!(matches!(engine.pending(), Pending::Priority { .. }));
    // A land is on top now: it comes alone.
    let top = *library(&engine).last().expect("a card");
    draw(&mut engine);
    accept(&mut engine, true);
    choose_kind(&mut engine, 0);
    assert_eq!(library(&engine), now[..now.len() - 1]);
    assert_eq!(
        engine.state().object(top).map(|o| o.zone),
        Some(crate::zone::Zone::Hand)
    );
}

/// "In any order": the player puts them there one after the other.
#[test]
fn the_rest_goes_to_the_bottom_in_the_players_order() {
    let mut engine = board(ANY_ORDER);
    let [first, second] = bury_the_bear(&mut engine);
    draw(&mut engine);
    accept(&mut engine, true);
    choose_kind(&mut engine, 1);
    assert!(matches!(
        engine.pending(),
        Pending::ChooseCards {
            prompt: ChoicePrompt::PutOnBottom,
            ..
        }
    ));
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![second],
            },
        )
        .expect("an order");
    assert_eq!(library(&engine)[..2], [first, second]);
    the(&engine, ZoneLocation::Hand(me()), BEAR);
}

/// "Return a card from your graveyard to your hand instead. If you can't, you
/// lose the game."
#[test]
fn a_card_from_the_graveyard_instead_of_a_draw() {
    static CRYPT: &[AbilityDef] = &[AbilityDef::Replacement(ReplacementRule::DrawInstead {
        optional: false,
        instead: DrawInstead::ReturnFromGraveyardOrLose,
    })];
    let mut engine = board(CRYPT);
    let bear = the(&engine, ZoneLocation::Hand(me()), BEAR);
    put(&mut engine, bear, ZoneLocation::Graveyard(me()));
    let cards = library(&engine).len();
    draw(&mut engine);
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("which card, not {:?}", engine.pending());
    };
    engine
        .apply(me(), PlayerAction::ChooseObjects { objects: options })
        .expect("the only card");
    the(&engine, ZoneLocation::Hand(me()), BEAR);
    assert_eq!(library(&engine).len(), cards);
    // Only the Tool's own way to the graveyard is left: nothing is there.
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(me()))
            .is_empty()
    );
    let tool = the(&engine, ZoneLocation::Battlefield, TOOL);
    activate(&mut engine, me(), tool, 0);
    for _ in 0..4 {
        if let Pending::Priority { player, .. } = *engine.pending() {
            engine
                .apply(player, PlayerAction::PassPriority)
                .expect("a pass");
        }
    }
    assert!(matches!(engine.pending(), Pending::GameOver(_)));
}

/// Asmodeus: "If you would draw a card, exile the top card of your library
/// face down instead", and "return all cards exiled with this to their
/// owner's hand and you lose that much life".
static CONTRACT: &[AbilityDef] = &[
    AbilityDef::Replacement(ReplacementRule::DrawInstead {
        optional: false,
        instead: DrawInstead::ExileTopFaceDown,
    }),
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::ReturnLinkedExile {
                to: baylee_cards_dsl::ZoneRef::Hand,
            }],
            then: &[Effect::LoseLife {
                amount: Amount::RememberedCount,
                target: baylee_cards_dsl::PlayerRel::You,
            }],
        }],
        None,
    ),
];

/// The other ability finds what the replacement exiled, once.
#[test]
fn the_cards_exiled_instead_come_back() {
    let mut engine = board(CONTRACT);
    let rule = the(&engine, ZoneLocation::Battlefield, RULE);
    let held = hand(&engine);
    let top: Vec<ObjectId> = library(&engine).iter().rev().take(2).copied().collect();
    draw(&mut engine);
    draw(&mut engine);
    assert_eq!(hand(&engine), held);
    for lost in [2, 0] {
        let before = life(&engine, me());
        activate(&mut engine, me(), rule, 1);
        settle(&mut engine, me());
        assert_eq!(before - life(&engine, me()), lost);
        for card in &top {
            assert_eq!(
                engine.state().object(*card).expect("the card").zone,
                crate::zone::Zone::Hand
            );
        }
    }
}

/// "Exile the top card of your library face down instead."
#[test]
fn the_top_card_face_down_instead_of_a_draw() {
    let mut engine = board(CONTRACT);
    let rule = the(&engine, ZoneLocation::Battlefield, RULE);
    let top = *library(&engine).last().expect("a card");
    let held = hand(&engine);
    draw(&mut engine);
    assert_eq!(hand(&engine), held);
    let exiled = engine.state().object(top).expect("the card");
    assert_eq!(exiled.zone, crate::zone::Zone::Exile);
    assert!(exiled.status.contains(Status::FACE_DOWN));
    assert!(
        exiled
            .riders
            .iter()
            .any(|r| matches!(r, Rider::ExiledWith { host, .. } if *host == rule))
    );
    // It has no characteristics there (CR 406.3a), and all of them once it
    // has left.
    assert!(exiled.characteristics().types.is_empty());
    engine
        .state
        .move_object(
            top,
            ZoneLocation::Hand(me()),
            crate::zone::ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .expect("the card moves");
    let card = engine.state().object(top).expect("the card");
    assert!(!card.characteristics().types.is_empty());
    assert!(!card.status.contains(Status::FACE_DOWN));
}
