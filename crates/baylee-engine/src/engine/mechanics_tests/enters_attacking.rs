//! "If a creature you control would enter while you control an attacking
//! creature, instead it enters tapped and attacking"
//! (`ReplacementRule::EnterTappedAttacking`, CR 508.4).

use super::*;
use crate::turn::Step;
use baylee_cards_dsl::{Condition, Filter, ReplacementRule, TokenDef};
use baylee_core::ids::Defender;

const CAPTAIN: u32 = 99_820;
const RAIDER: u32 = 99_821;
const TOOL: u32 = 99_822;
const WALKER: u32 = 99_823;

static RULE: &[AbilityDef] = &[AbilityDef::Replacement(
    ReplacementRule::EnterTappedAttacking {
        filter: &Filter::YOUR_CREATURE,
        condition: Condition::ControlCount(
            &Filter::And(&[Filter::YOUR_CREATURE, Filter::Attacking]),
            1,
        ),
    },
)];
static RECRUIT: TokenDef = TokenDef {
    name: "Recruit",
    types: TypeSet::CREATURE,
    power: Some(1),
    toughness: Some(1),
    ..TokenDef::DEFAULT
};
static TOOLS: &[AbilityDef] = &[free(&[Effect::CreateToken { token: &RECRUIT }], None)];

fn board<const N: usize>(seed: u64, others: [Seat; N]) -> Bench {
    let mut walker = face("Walker", "{0}", TypeSet::PLANESWALKER);
    walker.loyalty = Some(4);
    let cards = vec![
        card(
            CAPTAIN,
            face("Captain", "{0}", TypeSet::ENCHANTMENT),
            KeywordSet::EMPTY,
            RULE,
        ),
        card(
            RAIDER,
            creature_face("Raider", "{0}", 2, 2),
            KeywordSet::HASTE,
            &[],
        ),
        card(
            TOOL,
            face("Tool", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            TOOLS,
        ),
        card(WALKER, walker, KeywordSet::EMPTY, &[]),
    ];
    let mut seats = others.into_iter();
    let mine = Seat::with(&[CAPTAIN, RAIDER, TOOL]);
    let now = baylee_core::preset::RULES_REVISION;
    let mut engine = match N {
        1 => bench_at(now, seed, cards, [mine, seats.next().expect("a seat")]),
        _ => bench_at(
            now,
            seed,
            cards,
            [
                mine,
                seats.next().expect("a seat"),
                seats.next().expect("a seat"),
            ],
        ),
    };
    to_main(&mut engine, me());
    engine
}

/// The Raider attacks the next player and I hold priority with it attacking.
#[track_caller]
fn attack(engine: &mut Bench) {
    let raider = the(engine, ZoneLocation::Battlefield, RAIDER);
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(raider, Defender::Player(them()))],
            },
        )
        .expect("the Raider attacks");
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == me()),
    );
}

fn recruits(engine: &Bench) -> Vec<ObjectId> {
    engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| {
            engine
                .state()
                .object(*id)
                .is_some_and(|o| o.card.is_none() && o.controller == me())
        })
        .collect()
}

/// Makes a Recruit and stops at the first question that is not priority.
#[track_caller]
fn recruit(engine: &mut Bench) {
    let tool = the(engine, ZoneLocation::Battlefield, TOOL);
    let before = recruits(engine).len();
    activate(engine, me(), tool, 0);
    walk_until(engine, |e| {
        recruits(e).len() > before || !matches!(e.pending(), Pending::Priority { .. })
    });
}

fn attacked_by(engine: &Bench, creature: ObjectId) -> Option<Defender> {
    engine
        .state()
        .combat
        .attackers()
        .iter()
        .find(|a| a.creature == creature)
        .map(|a| a.defending)
}

fn tapped(engine: &Bench, id: ObjectId) -> bool {
    engine
        .state()
        .object(id)
        .is_some_and(|o| o.status.contains(crate::object::Status::TAPPED))
}

/// One player to attack: nothing is asked, and it deals its damage. Before
/// combat no creature attacks and it only enters.
#[test]
fn a_creature_joins_the_attack_as_it_enters() {
    let mut engine = board(820, [Seat::with(&[])]);
    recruit(&mut engine);
    let early = recruits(&engine)[0];
    assert!(!tapped(&engine, early), "no creature attacks yet");
    attack(&mut engine);
    recruit(&mut engine);
    let late = *recruits(&engine).last().expect("the second Recruit");
    assert!(tapped(&engine, late));
    assert_eq!(attacked_by(&engine, late), Some(Defender::Player(them())));
    assert_eq!(attacked_by(&engine, early), None);
    walk_until(&mut engine, |e| e.state().turn.step == Step::CombatEnd);
    assert_eq!(
        life(&engine, them()),
        17,
        "the Raider's 2 and the Recruit's 1"
    );
}

/// Its controller chooses the planeswalker instead of the player.
#[test]
fn it_may_attack_a_planeswalker() {
    let mut engine = board(821, [Seat::with(&[WALKER])]);
    let walker = the(&engine, ZoneLocation::Battlefield, WALKER);
    attack(&mut engine);
    recruit(&mut engine);
    // The client and the seats know the question by this shape and by the
    // combat phase (`interaction::asks_what_it_attacks`).
    let question = Pending::ChooseCards {
        player: me(),
        options: vec![walker],
        min: 0,
        max: 1,
        prompt: crate::choice::ChoicePrompt::Generic,
        total: None,
    };
    assert_eq!(format!("{:?}", engine.pending()), format!("{question:?}"));
    assert_eq!(engine.state().turn.phase, crate::turn::Phase::Combat);
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![walker],
            },
        )
        .expect("the planeswalker");
    let late = recruits(&engine)[0];
    assert_eq!(
        attacked_by(&engine, late),
        Some(Defender::Planeswalker(walker))
    );
}

/// With two opponents, which of them is asked first.
#[test]
fn it_may_attack_another_player() {
    let mut engine = board(822, [Seat::with(&[]), Seat::with(&[])]);
    let third = PlayerId::new(2);
    attack(&mut engine);
    recruit(&mut engine);
    let Pending::ChoosePlayer { player, options } = engine.pending().clone() else {
        panic!("which player, not {:?}", engine.pending());
    };
    assert_eq!(player, me());
    assert!(options.contains(&them()) && options.contains(&third));
    engine
        .apply(me(), PlayerAction::ChoosePlayer(third))
        .expect("the third player");
    let late = recruits(&engine)[0];
    assert_eq!(attacked_by(&engine, late), Some(Defender::Player(third)));
}
