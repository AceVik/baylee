//! What several sources deal by one instruction is one damage event (CR
//! 120.4, 608.2f), and what is dealt at once is dealt one time (CR 603.2c):
//! "whenever this creature is dealt damage", its first time each turn, the
//! player's side of it, and "whenever this creature deals damage".

use super::*;
use baylee_cards_dsl::{Amount, Filter, PlayerRel, TargetSpec, Trigger, activated, triggered};

const TOOL: u32 = 99_920;
const BEAR: u32 = 99_921;
const HERO: u32 = 99_922;
const LICH: u32 = 99_923;
const LEECH: u32 = 99_924;

const EACH_HITS_THE_HERO: u32 = 0;
const EACH_BURNS_YOU: u32 = 1;
const TWO_SENTENCES: u32 = 2;
const REPEATED: u32 = 3;

static BEARS: Filter = Filter::PowerAtMost(2);
const THE_TARGET: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
const ONE: Effect = Effect::DealDamage {
    target: THE_TARGET,
    amount: Amount::Fixed(1),
};

static TOOLS: &[AbilityDef] = &[
    // "Each creature with power 2 or less deals damage equal to its power to
    // target creature."
    activated!(
        Cost::FREE,
        &[Effect::ForEachMatching {
            filter: &BEARS,
            effects: &[Effect::EventObjectDealsDamageEqualToPower { target: THE_TARGET }],
        }],
        target = Some(THE_TARGET)
    ),
    activated!(
        Cost::FREE,
        &[Effect::ForEachMatching {
            filter: &BEARS,
            effects: &[Effect::EventObjectDealsDamage {
                amount: Amount::Fixed(1),
                target: TargetSpec::Player(PlayerRel::You),
            }],
        }]
    ),
    // "It deals 1 damage to target creature. Draw a card. It deals 1 damage to
    // that creature."
    activated!(
        Cost::FREE,
        &[ONE, Effect::draw(1), ONE],
        target = Some(THE_TARGET)
    ),
    activated!(
        Cost::FREE,
        &[Effect::RepeatEachObject {
            zone: baylee_cards_dsl::ZoneSel::Battlefield,
            filter: &BEARS,
            only_found: false,
            then: &[Effect::EventObjectDealsDamage {
                amount: Amount::Fixed(1),
                target: TargetSpec::Player(PlayerRel::You),
            }],
        }]
    ),
];

const THAT_MUCH: Effect = Effect::GainLife {
    amount: Amount::EventAmount,
};
static HEROES: &[AbilityDef] = &[triggered!(
    Trigger::DealtDamageFirstTimeEachTurn(&Filter::This),
    &[THAT_MUCH]
)];
static LICHES: &[AbilityDef] = &[triggered!(
    Trigger::PlayerDealtDamage(PlayerRel::You),
    &[Effect::draw(1), THAT_MUCH]
)];
static LEECHES: &[AbilityDef] = &[
    triggered!(
        Trigger::DealsDamage(&Filter::This),
        &[Effect::draw(1), THAT_MUCH]
    ),
    activated!(
        Cost::FREE,
        &[Effect::DealDamageEach {
            amount: Amount::Fixed(1),
            filter: &Filter::CREATURE,
        }]
    ),
];

fn board(revision: u16, seed: u64, mine: &[u32]) -> Bench {
    let none = KeywordSet::EMPTY;
    let cards = vec![
        card(TOOL, face("Tool", "{0}", TypeSet::ARTIFACT), none, TOOLS),
        card(BEAR, creature_face("Bear", "{1}{G}", 2, 2), none, &[]),
        card(HERO, creature_face("Hero", "{1}{W}", 3, 9), none, HEROES),
        card(
            LICH,
            face("Lich", "{B}", TypeSet::ENCHANTMENT),
            none,
            LICHES,
        ),
        card(LEECH, creature_face("Leech", "{B}", 4, 9), none, LEECHES),
    ];
    let mut engine = bench_at(revision, seed, cards, [Seat::with(mine), Seat::with(&[])]);
    to_main(&mut engine, me());
    engine
}

/// Uses an ability of `source` and lets everything it starts resolve: the
/// life gained and the cards drawn.
fn after(engine: &mut Bench, source: u32, ability: u32, target: Option<u32>) -> (i32, usize) {
    let hand = |e: &Bench| e.state().zones.list(ZoneLocation::Hand(me())).len();
    let before = (life(engine, me()), hand(engine));
    let object = the(engine, ZoneLocation::Battlefield, source);
    activate(engine, me(), object, ability);
    if let Some(target) = target {
        let objects = vec![the(engine, ZoneLocation::Battlefield, target)];
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects,
                    players: vec![],
                },
            )
            .expect("a legal target");
    }
    settle(engine, me());
    (life(engine, me()) - before.0, hand(engine) - before.1)
}

#[test]
fn the_first_time_counts_everything_dealt_at_once() {
    let mut engine = board(6, 920, &[TOOL, BEAR, BEAR, HERO]);
    let hit = after(&mut engine, TOOL, EACH_HITS_THE_HERO, Some(HERO));
    assert_eq!(hit, (4, 0), "2 and 2 are one 4");
    let again = after(&mut engine, TOOL, EACH_HITS_THE_HERO, Some(HERO));
    assert_eq!(again, (0, 0), "a second time this turn");
}

#[test]
fn two_sentences_are_two_times() {
    let mut engine = board(6, 921, &[TOOL, HERO]);
    let hit = after(&mut engine, TOOL, TWO_SENTENCES, Some(HERO));
    assert_eq!(hit, (1, 1), "the first of them alone");
    let marked = the(&engine, ZoneLocation::Battlefield, HERO);
    assert_eq!(engine.state().object(marked).unwrap().damage, 2);
}

#[test]
fn a_player_is_dealt_the_damage_of_several_creatures_once() {
    for (seed, ability) in [(922, EACH_BURNS_YOU), (923, REPEATED)] {
        let mut engine = board(6, seed, &[TOOL, BEAR, BEAR, LICH]);
        // 2 damage taken, 2 life gained back, by one trigger.
        assert_eq!(after(&mut engine, TOOL, ability, None), (0, 1));
        let mut engine = board(5, seed, &[TOOL, BEAR, BEAR, LICH]);
        assert_eq!(
            after(&mut engine, TOOL, ability, None),
            (0, 2),
            "a game of revision 5 plays on as it did"
        );
    }
}

#[test]
fn a_source_deals_damage_to_several_creatures_once() {
    let mut engine = board(6, 924, &[BEAR, BEAR, LEECH]);
    assert_eq!(after(&mut engine, LEECH, 1, None), (3, 1));
    let mut engine = board(5, 924, &[BEAR, BEAR, LEECH]);
    assert_eq!(after(&mut engine, LEECH, 1, None), (3, 3));
}

/// Pyrotechnic Performer: "Whenever this creature or another creature you
/// control is turned face up, that creature deals damage equal to its power to
/// each opponent." Pine Walker: "… untap that creature."
#[test]
fn the_creature_turned_face_up_is_that_creature() {
    const HIDDEN: u32 = 99_925;
    let real = |name: &str| {
        let index = baylee_cards::decks::by_name(name).expect("a card of the pool");
        (
            index.get(),
            baylee_cards::by_index(index).expect("in the pool"),
        )
    };
    let (performer, performer_def) = real("Pyrotechnic Performer");
    let (walker, walker_def) = real("Pine Walker");
    for (revision, damage) in [(6, 4), (5, 0)] {
        let hidden = card(
            HIDDEN,
            FaceDef {
                rare: rare(FaceRare {
                    morph: Some(baylee_core::mana::ManaCost::parse("{G}")),
                    ..FaceRare::NONE
                }),
                ..creature_face("Hidden Ox", "{3}{G}", 4, 4)
            },
            KeywordSet::EMPTY,
            &[],
        );
        let mut engine = bench_at(
            revision,
            926,
            vec![performer_def, walker_def, hidden],
            [
                Seat::with(&[performer, walker]).holding(&[HIDDEN]),
                Seat::default(),
            ],
        );
        to_main(&mut engine, me());
        let ox = the(&engine, ZoneLocation::Hand(me()), HIDDEN);
        engine.state.players[0]
            .mana_pool
            .add(baylee_core::mana::ManaColor::Green, 3);
        engine.pending = Pending::Priority {
            player: me(),
            legal: Box::new(engine.compute_legal(me())),
        };
        engine
            .apply(me(), PlayerAction::CastSpell { card: ox })
            .expect("castable face down");
        settle(&mut engine, me());
        engine.state.set_tapped(ox, true);
        engine.state.players[0]
            .mana_pool
            .add(baylee_core::mana::ManaColor::Green, 1);
        engine.pending = Pending::Priority {
            player: me(),
            legal: Box::new(engine.compute_legal(me())),
        };
        let before = life(&engine, them());
        engine
            .apply(
                me(),
                PlayerAction::ActivateAbility {
                    source: ox,
                    ability_index: crate::choice::TURN_FACE_UP,
                },
            )
            .expect("turned face up");
        settle(&mut engine, me());
        assert_eq!(before - life(&engine, them()), damage, "{revision}");
        let tapped = engine
            .state()
            .object(ox)
            .unwrap()
            .status
            .contains(crate::object::Status::TAPPED);
        assert_eq!(tapped, revision < 6, "untapped by Pine Walker");
    }
}

/// Band Together: "Up to two target creatures you control each deal damage
/// equal to their power to another target creature." Ripjaw Raptor:
/// "Whenever this creature is dealt damage, draw a card."
#[test]
fn a_raptor_two_creatures_hit_together_draws_one_card() {
    let real = |name: &str| {
        let index = baylee_cards::decks::by_name(name).expect("a card of the pool");
        (
            index.get(),
            baylee_cards::by_index(index).expect("in the pool"),
        )
    };
    let (band, band_def) = real("Band Together");
    let (raptor, raptor_def) = real("Ripjaw Raptor");
    for (revision, cards) in [(6, 1), (5, 2)] {
        let bear = card(
            BEAR,
            creature_face("Bear", "{1}{G}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        );
        let mut engine = bench_at(
            revision,
            925,
            vec![band_def, raptor_def, bear],
            [
                Seat::with(&[BEAR, BEAR]).holding(&[band]),
                Seat::with(&[raptor]),
            ],
        );
        to_main(&mut engine, me());
        engine.state.players[0]
            .mana_pool
            .add(baylee_core::mana::ManaColor::Green, 5);
        engine.pending = Pending::Priority {
            player: me(),
            legal: Box::new(engine.compute_legal(me())),
        };
        let bears = objects(&engine, ZoneLocation::Battlefield, BEAR);
        let raptor = the(&engine, ZoneLocation::Battlefield, raptor);
        let spell = the(&engine, ZoneLocation::Hand(me()), band);
        engine
            .apply(me(), PlayerAction::CastSpell { card: spell })
            .expect("castable");
        for objects in [bears, vec![raptor]] {
            engine
                .apply(
                    me(),
                    PlayerAction::ChooseTargets {
                        objects,
                        players: vec![],
                    },
                )
                .expect("legal targets");
        }
        let hand = engine.state().zones.list(ZoneLocation::Hand(them())).len();
        settle(&mut engine, me());
        assert_eq!(
            engine.state().object(raptor).expect("4 damage on 5").damage,
            4
        );
        let now = engine.state().zones.list(ZoneLocation::Hand(them())).len();
        assert_eq!(now - hand, cards, "revision {revision}");
    }
}
