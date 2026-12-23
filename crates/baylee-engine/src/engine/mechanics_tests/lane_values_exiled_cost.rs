//! A card in exile as a price (`CostPart::MoveCard` out of exile): "put a card
//! an opponent owns from exile into that player's graveyard".

use super::*;
use crate::choice::ChoicePrompt;
use baylee_cards_dsl::{
    CostFrom, CostTo, Filter, MoveCost, PlayerRel, TargetSpec, activated, spell,
};

const ORACLE: u32 = 99_976;
const STRIDER: u32 = 99_977;
const ASSAULT: u32 = 99_978;
const BANISHER: u32 = 99_979;
const MINE: u32 = 99_980;
const THEIRS: u32 = 99_981;
const THEIR_OTHER: u32 = 99_982;

static OPPONENTS: Filter = Filter::OwnedBy(PlayerRel::EachOpponent);
const A_CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
const PRICE: CostPart = CostPart::MoveCard(&MoveCost {
    from: CostFrom::Exile,
    to: CostTo::Graveyard,
    filter: &OPPONENTS,
});

const ONE: u32 = 0;
const TWO: u32 = 1;
static ORACLES: &[AbilityDef] = &[
    activated!(
        Cost {
            mana: ManaCost::ZERO,
            parts: &[PRICE]
        },
        &[Effect::gain_life(3)]
    ),
    activated!(
        Cost {
            mana: ManaCost::ZERO,
            parts: &[PRICE, PRICE]
        },
        &[Effect::gain_life(10)]
    ),
];
static STRIDERS: &[AbilityDef] = &[activated!(
    Cost::FREE,
    &[Effect::PlayerMayPayCostThen {
        player: PlayerRel::You,
        cost: &PRICE,
        effect: &Effect::gain_life(5),
    }]
)];
static ASSAULTS: &[AbilityDef] = &[spell!(
    &[Effect::destroy(A_CREATURE)],
    targets = Some(TargetReq::one(A_CREATURE))
)];
static BANISHERS: &[AbilityDef] = &[activated!(
    Cost::FREE,
    &[Effect::exile(A_CREATURE)],
    target = Some(A_CREATURE)
)];

fn board(seed: u64) -> Bench {
    let none = KeywordSet::EMPTY;
    let assault = FaceDef {
        mandatory_additional_costs: &[PRICE],
        ..face("Assault", "{0}", TypeSet::SORCERY)
    };
    let artifact = |name| face(name, "{0}", TypeSet::ARTIFACT);
    let mut engine = bench_now(
        seed,
        vec![
            card(ORACLE, artifact("Oracle"), none, ORACLES),
            card(STRIDER, artifact("Strider"), none, STRIDERS),
            card(ASSAULT, assault, none, ASSAULTS),
            card(BANISHER, artifact("Banisher"), none, BANISHERS),
            card(MINE, creature_face("Mine", "{0}", 2, 2), none, &[]),
            card(THEIRS, creature_face("Theirs", "{0}", 2, 2), none, &[]),
            card(THEIR_OTHER, creature_face("Other", "{0}", 3, 3), none, &[]),
        ],
        [
            Seat::with(&[ORACLE, STRIDER, BANISHER, MINE]).holding(&[ASSAULT]),
            Seat::with(&[THEIRS, THEIR_OTHER]),
        ],
    );
    to_main(&mut engine, me());
    engine
}

fn on_board(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

/// Names one of what a question of targets or cards offers.
#[track_caller]
fn choose(engine: &mut Bench, one: ObjectId) {
    let objects = vec![one];
    let answer = match engine.pending() {
        Pending::ChooseTargets { .. } => PlayerAction::ChooseTargets {
            objects,
            players: vec![],
        },
        Pending::ChooseCards { .. } => PlayerAction::ChooseObjects { objects },
        other => panic!("no question of objects: {other:?}"),
    };
    engine.apply(me(), answer).expect("one of the offer");
}

fn banish(engine: &mut Bench, index: u32) -> ObjectId {
    let (source, target) = (on_board(engine, BANISHER), on_board(engine, index));
    activate(engine, me(), source, 0);
    choose(engine, target);
    settle(engine, me());
    target
}

fn offered(engine: &Bench, source: ObjectId, ability: u32) -> bool {
    offer(engine).1.abilities.contains(&(source, ability))
}

fn in_their_graveyard(engine: &Bench) -> usize {
    objects(engine, ZoneLocation::Graveyard(them()), THEIRS).len()
        + objects(engine, ZoneLocation::Graveyard(them()), THEIR_OTHER).len()
}

/// Only an opponent's card pays, it goes to its owner's graveyard before the
/// ability resolves, and two of them pay for two.
#[test]
fn an_opponents_card_in_exile_pays_for_an_ability() {
    let mut engine = board(980);
    let oracle = on_board(&engine, ORACLE);
    banish(&mut engine, MINE);
    assert!(!offered(&engine, oracle, ONE), "my own card does not pay");
    let first = banish(&mut engine, THEIRS);
    assert!(offered(&engine, oracle, ONE));
    assert!(!offered(&engine, oracle, TWO), "one card is not two");
    let second = banish(&mut engine, THEIR_OTHER);
    assert!(offered(&engine, oracle, TWO));

    activate(&mut engine, me(), oracle, ONE);
    let Pending::ChooseCards {
        options, prompt, ..
    } = engine.pending().clone()
    else {
        panic!("not a question of cards");
    };
    assert_eq!(options, vec![first, second]);
    assert_eq!(prompt, ChoicePrompt::PutIntoGraveyard);
    choose(&mut engine, second);
    assert_eq!(in_their_graveyard(&engine), 1, "paid at once");
    let before = life(&engine, me());
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), before + 3);
    assert!(!offered(&engine, oracle, TWO));
}

/// "You may put … If you do": paid, declined, and not asked with no card.
#[test]
fn a_card_in_exile_pays_as_an_ability_resolves() {
    for pays in [true, false] {
        let mut engine = board(981);
        let strider = on_board(&engine, STRIDER);
        let before = life(&engine, me());
        activate(&mut engine, me(), strider, 0);
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), before, "nothing to pay with");
        let card = banish(&mut engine, THEIRS);
        activate(&mut engine, me(), strider, 0);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let objects = if pays { vec![card] } else { vec![] };
        engine
            .apply(me(), PlayerAction::ChooseObjects { objects })
            .expect("paid or not");
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), before + if pays { 5 } else { 0 });
        assert_eq!(in_their_graveyard(&engine), usize::from(pays));
    }
}

/// As an additional cost the spell cannot be cast without it.
#[test]
fn a_card_in_exile_pays_for_a_spell() {
    let mut engine = board(982);
    let assault = the(&engine, ZoneLocation::Hand(me()), ASSAULT);
    let castable = |engine: &Bench| offer(engine).1.castable.contains(&assault);
    assert!(!castable(&engine));
    let card = banish(&mut engine, THEIRS);
    assert!(castable(&engine));
    let other = on_board(&engine, THEIR_OTHER);
    engine
        .apply(me(), PlayerAction::CastSpell { card: assault })
        .expect("castable");
    for _ in 0..2 {
        let targets = matches!(engine.pending(), Pending::ChooseTargets { .. });
        choose(&mut engine, if targets { other } else { card });
    }
    assert_eq!(in_their_graveyard(&engine), 1);
    settle(&mut engine, me());
    assert_eq!(in_their_graveyard(&engine), 2);
}
