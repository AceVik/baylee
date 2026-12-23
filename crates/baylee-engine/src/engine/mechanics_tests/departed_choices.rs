//! A player who concedes while the state asks them something: what replaces a
//! destruction, in which order counters are put, what lost mana becomes
//! (CR 800.4a, 800.4f). Three seats, so that the game goes on.

use super::*;
use crate::choice::YesNoPrompt;
use crate::turn::Step;
use baylee_cards_dsl::{
    Amount, CounterKind, Duration, Filter, Modifier, PlayerRel, ReplacementRule, TargetSpec,
    TokenDef, static_ability,
};
use baylee_core::generated::subtypes::enchantment;
use baylee_core::mana::ManaColor;

const TOOL: u32 = 99_780;
const BEAR: u32 = 99_781;
const UMBRA: u32 = 99_782;
const TROLL: u32 = 99_783;
const RED: u32 = 99_784;
const COLORLESS: u32 = 99_785;
const ADDER: u32 = 99_786;
const DOUBLER: u32 = 99_787;
const HALF: u32 = 99_788;
const OTHER_HALF: u32 = 99_789;

const CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
const SWEEP: u32 = 0;
const COUNTERS: u32 = 1;
const LOSE_MANA: u32 = 2;
const TAKE: u32 = 3;
/// What every one of them goes on to do once the question is out of the way.
const AFTERWARDS: Effect = Effect::GainLife {
    amount: Amount::Fixed(1),
};
static TOOLS: &[AbilityDef] = &[
    free(
        &[
            Effect::DestroyAll {
                filter: &Filter::CREATURE,
                no_regen: false,
            },
            AFTERWARDS,
        ],
        None,
    ),
    free(
        &[
            Effect::AddCounterFilter {
                filter: &Filter::CREATURE,
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1),
            },
            AFTERWARDS,
        ],
        None,
    ),
    free(
        &[
            Effect::LoseUnspentMana {
                who: PlayerRel::EachPlayer,
            },
            AFTERWARDS,
        ],
        None,
    ),
    free(
        &[Effect::continuous(
            &Filter::This,
            Modifier::GainControl,
            Duration::Indefinitely,
        )],
        Some(TargetReq::one(TargetSpec::Object(&Filter::Any))),
    ),
];
static UMBRAS: &[AbilityDef] = &[baylee_cards_dsl::spell!(
    &[Effect::AttachSelf { target: CREATURE }],
    targets = Some(TargetReq::one(CREATURE))
)];
static TROLLS: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::RegenerateInsteadOfDestroy
)];
static TURNS_RED: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::UnspentManaBecomes(ManaColor::Red)
)];
static TURNS_COLORLESS: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::UnspentManaBecomes(ManaColor::Colorless)
)];
static ADDS: &[AbilityDef] = &[static_ability!(
    Filter::YOUR_CREATURE,
    Modifier::AdditionalCounterPlacement { n: 1 }
)];
static DOUBLES: &[AbilityDef] = &[AbilityDef::Replacement(
    ReplacementRule::DoubleCounterPlacement {
        object_filter: &Filter::YOUR_CREATURE,
    },
)];

static WHOLE: TokenDef = TokenDef {
    name: "Whole",
    types: TypeSet::CREATURE,
    power: Some(5),
    toughness: Some(5),
    ..TokenDef::DEFAULT
};
static MELDS: &[AbilityDef] = &[free(
    &[
        Effect::MeldPair {
            source_name: "Half",
            partner_name: "Other Half",
            partner_types: TypeSet::CREATURE,
            require_attacking: false,
            enters_tapped: false,
            enters_attacking: false,
            melded: &WHOLE,
        },
        Effect::LoseLife {
            amount: Amount::Fixed(1),
            target: PlayerRel::EachPlayer,
        },
    ],
    None,
)];

fn third() -> PlayerId {
    PlayerId::new(2)
}

/// The first seat holds an umbra Aura and the Tool; the others what is given.
fn table(second: &[u32], last: &[u32]) -> Bench {
    table_at(baylee_core::preset::RULES_REVISION, second, last)
}

fn table_at(revision: u16, second: &[u32], last: &[u32]) -> Bench {
    let artifact = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let creature = |index, name, abilities| {
        card(
            index,
            creature_face(name, "{0}", 2, 2),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let half = |index, name, other, abilities| {
        card(
            index,
            FaceDef {
                meld_partner: Some(other),
                ..creature_face(name, "{0}", 2, 2)
            },
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let mut engine = bench_at(
        revision,
        780,
        vec![
            half(HALF, "Half", "Other Half", MELDS),
            half(OTHER_HALF, "Other Half", "Half", &[]),
            artifact(TOOL, "Tool", TOOLS),
            creature(BEAR, "Bear", &[]),
            creature(TROLL, "Troll", TROLLS),
            artifact(RED, "Red", TURNS_RED),
            artifact(COLORLESS, "Colorless", TURNS_COLORLESS),
            artifact(ADDER, "Adder", ADDS),
            artifact(DOUBLER, "Doubler", DOUBLES),
            card(
                UMBRA,
                FaceDef {
                    subtypes: &[enchantment::AURA],
                    ..face("Umbra", "{0}", TypeSet::ENCHANTMENT)
                },
                KeywordSet::UMBRA_ARMOR,
                UMBRAS,
            ),
        ],
        [
            Seat::with(&[TOOL, RED, COLORLESS]).holding(&[UMBRA]),
            Seat::with(second),
            Seat::with(last),
        ],
    );
    to_main(&mut engine, me());
    engine
}

fn tool(engine: &mut Bench, ability: u32) {
    let tool = the(engine, ZoneLocation::Battlefield, TOOL);
    activate(engine, me(), tool, ability);
}

fn at(engine: &mut Bench, object: ObjectId) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![object],
                players: vec![],
            },
        )
        .expect("a target");
}

fn of(engine: &Bench, index: u32, seat: PlayerId) -> ObjectId {
    objects(engine, ZoneLocation::Battlefield, index)
        .into_iter()
        .find(|id| engine.state().object(*id).unwrap().owner == seat)
        .expect("theirs")
}

fn set(engine: &mut Bench, creature: ObjectId, regenerations: u8, shields: u16) {
    let object = engine.state.object_mut(creature).unwrap();
    object.regeneration_shields = regenerations;
    object.counters.set(CounterKind::Shield, shields);
    engine.refresh_offer();
}

/// Who is asked a yes-or-no question right now, and which.
fn asked(engine: &Bench) -> Option<(PlayerId, YesNoPrompt)> {
    match engine.pending() {
        Pending::YesNo { player, prompt, .. } => Some((*player, *prompt)),
        _ => None,
    }
}

fn walk_to(engine: &mut Bench, seat: PlayerId) -> YesNoPrompt {
    walk_until(engine, |e| asked(e).is_some());
    let (player, prompt) = asked(engine).unwrap();
    assert_eq!(player, seat);
    prompt
}

fn concede(engine: &mut Bench, seat: PlayerId) {
    engine
        .apply(seat, PlayerAction::Concede)
        .expect("anybody may leave at any time");
}

fn say(engine: &mut Bench, seat: PlayerId, yes: bool) {
    engine
        .apply(seat, PlayerAction::YesNo(yes))
        .expect("an answer");
}

/// What was resolving finished, once.
#[track_caller]
fn finished(engine: &mut Bench) {
    settle(engine, me());
    assert_eq!(life(engine, me()), 21);
}

/// Each question about a destruction, the next player's asked after it.
#[test]
fn a_destruction_goes_on_without_the_player_choosing_what_replaces_it() {
    // An umbra Aura and a regeneration shield.
    let mut engine = table(&[BEAR], &[TROLL]);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    let umbra = objects(&engine, ZoneLocation::Hand(me()), UMBRA)[0];
    engine
        .apply(me(), PlayerAction::CastSpell { card: umbra })
        .expect("a spell for nothing");
    at(&mut engine, bear);
    settle(&mut engine, me());
    let troll = the(&engine, ZoneLocation::Battlefield, TROLL);
    set(&mut engine, bear, 1, 0);
    set(&mut engine, troll, 1, 0);
    tool(&mut engine, SWEEP);
    let first = walk_to(&mut engine, them());
    assert!(matches!(
        first,
        YesNoPrompt::UseDamageClearingReplacement { .. }
    ));
    concede(&mut engine, them());
    let next = walk_to(&mut engine, third());
    assert!(matches!(next, YesNoPrompt::UseRegenerationShield { .. }));
    say(&mut engine, third(), true);
    finished(&mut engine);
    assert_eq!(
        engine.state().object(troll).unwrap().regeneration_shields,
        0
    );

    // A shield counter and a regeneration shield; two ways to regenerate.
    for (creature, shields) in [(BEAR, 1), (TROLL, 0)] {
        let mut engine = table(&[creature], &[creature]);
        for seat in [them(), third()] {
            let id = of(&engine, creature, seat);
            set(&mut engine, id, 1, shields);
        }
        tool(&mut engine, SWEEP);
        let prompt = walk_to(&mut engine, them());
        assert_eq!(
            matches!(prompt, YesNoPrompt::UseShieldCounter { .. }),
            shields > 0,
            "{prompt:?}"
        );
        concede(&mut engine, them());
        walk_to(&mut engine, third());
        concede(&mut engine, third());
        assert!(matches!(engine.pending(), Pending::GameOver(_)));
    }
}

/// The order in which counters are put is asked the same way.
#[test]
fn counters_are_put_without_the_player_choosing_their_order() {
    let mut engine = table(&[BEAR, ADDER, DOUBLER], &[BEAR, ADDER, DOUBLER]);
    tool(&mut engine, COUNTERS);
    let prompt = walk_to(&mut engine, them());
    assert!(matches!(
        prompt,
        YesNoPrompt::ApplyAdditionalCountersNext { .. }
    ));
    concede(&mut engine, them());
    walk_to(&mut engine, third());
    say(&mut engine, third(), true);
    finished(&mut engine);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    let counters = &engine.state().object(bear).unwrap().counters;
    assert_eq!(counters.get(CounterKind::P1P1), 4);
}

/// `COMPAT(rules_revision 6)`: below it a question of somebody still in the game
/// stands as it was when another player leaves; either way it is theirs.
#[test]
fn a_question_stays_with_its_player_when_another_one_leaves() {
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let mut engine = table_at(revision, &[BEAR, ADDER, DOUBLER], &[BEAR, ADDER, DOUBLER]);
        let bear = of(&engine, BEAR, them());
        tool(&mut engine, COUNTERS);
        let prompt = walk_to(&mut engine, them());
        concede(&mut engine, third());
        assert_eq!(asked(&engine), Some((them(), prompt)), "{revision}");
        say(&mut engine, them(), true);
        finished(&mut engine);
        let counters = &engine.state().object(bear).unwrap().counters;
        assert_eq!(counters.get(CounterKind::P1P1), 4, "{revision}");
    }
}

/// An Aura that leaves with its owner saves nothing any more, though somebody
/// else was choosing about it.
#[test]
fn what_left_with_its_owner_replaces_no_destruction() {
    let mut engine = table(&[BEAR], &[]);
    let (bear, umbra) = (
        the(&engine, ZoneLocation::Battlefield, BEAR),
        the(&engine, ZoneLocation::Hand(me()), UMBRA),
    );
    // The first seat's Aura, given to the last one, on the second's creature.
    engine
        .apply(me(), PlayerAction::CastSpell { card: umbra })
        .expect("a spell for nothing");
    at(&mut engine, bear);
    settle(&mut engine, me());
    engine.state.object_mut(umbra).unwrap().owner = third();
    set(&mut engine, bear, 1, 0);
    tool(&mut engine, SWEEP);
    walk_to(&mut engine, them());
    concede(&mut engine, third());
    finished(&mut engine);
    let object = engine.state().object(bear).unwrap();
    assert_eq!(object.zone, crate::zone::Zone::Battlefield);
    assert_eq!(object.regeneration_shields, 0, "the only one left applied");
}

fn mana(engine: &mut Bench, seats: &[usize]) {
    for &seat in seats {
        engine.state.players[seat]
            .mana_pool
            .add(ManaColor::Green, 1);
    }
}

fn unspent(engine: &Bench, seat: usize) -> [u64; 3] {
    let pool = &engine.state().players[seat].mana_pool;
    [ManaColor::Red, ManaColor::Green, ManaColor::Colorless].map(|c| pool.unspent(Some(c)))
}

/// The step was ending when its question was asked, and goes on ending: no
/// player gets priority in it again, whoever leaves.
#[test]
fn a_step_ends_once_though_a_player_leaves_at_its_question() {
    let both = [RED, COLORLESS];
    for leaver in [me(), them(), third()] {
        let mut engine = table(&both, &both);
        mana(&mut engine, &[0, 1, 2]);
        let step = engine.state().turn.step;
        walk_until(&mut engine, |e| asked(e).is_some());
        for seat in [me(), them(), third()] {
            assert_eq!(asked(&engine), Some((seat, YesNoPrompt::MayDo)));
            assert_eq!(engine.state().turn.step, step);
            if seat == leaver {
                concede(&mut engine, seat);
            } else {
                say(&mut engine, seat, true);
            }
        }
        assert_ne!(engine.state().turn.step, step, "{leaver:?} left");
        for seat in [me(), them(), third()].into_iter().filter(|s| *s != leaver) {
            assert_eq!(unspent(&engine, usize::from(seat.get())), [1, 0, 0]);
        }
    }
}

/// Somebody else's leaving takes what they own: with one effect left there is
/// nothing to choose.
#[test]
fn an_effect_that_left_with_its_owner_is_no_choice() {
    for resolving in [false, true] {
        let mut engine = table(&[RED], &[COLORLESS]);
        let red = of(&engine, RED, me());
        let borrowed = of(&engine, COLORLESS, third());
        // The first seat keeps its Red and borrows the last one's Colorless.
        let own = of(&engine, COLORLESS, me());
        engine
            .state
            .move_object(
                own,
                ZoneLocation::Hand(me()),
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .unwrap();
        engine.refresh_offer();
        tool(&mut engine, TAKE);
        at(&mut engine, borrowed);
        settle(&mut engine, me());
        assert_eq!(engine.state().object(red).unwrap().controller, me());
        mana(&mut engine, &[0]);
        let step = engine.state().turn.step;
        if resolving {
            tool(&mut engine, LOSE_MANA);
        }
        walk_to(&mut engine, me());
        concede(&mut engine, third());
        assert_eq!(unspent(&engine, 0), [1, 0, 0]);
        if resolving {
            assert_eq!(engine.state().turn.step, step);
            finished(&mut engine);
        } else {
            assert_ne!(engine.state().turn.step, step);
        }
    }
}

/// "Loses all unspent mana" goes on to the next player, and to what the
/// ability says after it.
#[test]
fn an_effect_empties_the_other_pools_without_the_leaver() {
    let both = [RED, COLORLESS];
    let mut engine = table(&both, &both);
    mana(&mut engine, &[1, 2]);
    tool(&mut engine, LOSE_MANA);
    walk_to(&mut engine, them());
    concede(&mut engine, them());
    assert_eq!(walk_to(&mut engine, third()), YesNoPrompt::MayDo);
    say(&mut engine, third(), false);
    assert_eq!(unspent(&engine, 2), [0, 0, 1]);
    assert_eq!(life(&engine, me()), 21);
    assert_eq!(engine.state().turn.step, Step::Main);
}

/// The partner a card melds with is chosen by the player it belongs to, who
/// takes both halves along. What the ability says after it still happens.
#[test]
fn nothing_melds_for_a_player_who_leaves_at_the_choice_of_a_partner() {
    let mut engine = table(&[HALF, OTHER_HALF, OTHER_HALF], &[]);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Priority { player, .. } if *player == them())
            && e.state().turn.active == them()
            && e.state().turn.step == Step::Main
    });
    let half = the(&engine, ZoneLocation::Battlefield, HALF);
    activate(&mut engine, them(), half, 0);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    else {
        unreachable!("just walked to it");
    };
    assert_eq!((player, options.len()), (them(), 2));
    concede(&mut engine, them());
    assert!(matches!(engine.pending(), Pending::Priority { .. }));
    assert!(objects(&engine, ZoneLocation::Battlefield, HALF).is_empty());
    assert_eq!([me(), third()].map(|seat| life(&engine, seat)), [19, 19]);
}
