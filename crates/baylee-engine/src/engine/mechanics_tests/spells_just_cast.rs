//! What an ability says of the spell that triggered it: "that creature enters
//! with … additional counters on it" (`Effect::EventSpellEntersWith`) and
//! "exile that card instead of putting it into your graveyard as it resolves"
//! (`Effect::ExileEventSpellAsItResolves`).

use super::*;
use crate::object::Rider;
use baylee_cards_dsl::{
    Amount, CounterKind, ExiledSpell, ExiledSpellThen, Filter, TargetSpec, Trigger, spell,
    triggered,
};

/// "Whenever you cast a creature spell, that creature enters with X
/// additional +1/+1 counters on it, where X is its mana value, and with an
/// additional trample counter."
const HERALD: u32 = 9760;
/// A 1/1 for nothing.
const CUB: u32 = 9761;
/// A 1/1 for {2}.
const BEAR: u32 = 9762;
/// "Whenever you cast an instant spell, exile that card instead of putting
/// it into your graveyard as it resolves. …"
const KEEPERS: [(u32, ExiledSpell); 4] = [
    (9763, plain(ExiledSpellThen::ReturnsToHandAtNextEndStep)),
    (
        9764,
        ExiledSpell {
            counter: Some((CounterKind::Time, 3)),
            then: ExiledSpellThen::GainsSuspend,
        },
    ),
    (9765, plain(ExiledSpellThen::BecomesPlotted)),
    (
        9766,
        ExiledSpell {
            counter: Some((CounterKind::Charge, 1)),
            then: ExiledSpellThen::Stays,
        },
    ),
];
/// "{0} instant: You gain 3 life."
const TONIC: u32 = 9767;
/// "{0} instant: Counter target spell."
const DENY: u32 = 9768;

const fn plain(then: ExiledSpellThen) -> ExiledSpell {
    ExiledSpell {
        counter: None,
        then,
    }
}

static HERALD_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&Filter::YOUR_CREATURE),
    &[
        Effect::EventSpellEntersWith {
            kind: CounterKind::P1P1,
            amount: Amount::EventManaValue,
        },
        Effect::EventSpellEntersWith {
            kind: CounterKind::Trample,
            amount: Amount::Fixed(1),
        },
    ]
)];
static TONIC_ABILITIES: &[AbilityDef] = &[spell!(&[Effect::gain_life(3)])];
static DENY_ABILITIES: &[AbilityDef] = &[spell!(
    &[Effect::CounterTargetSpell],
    targets = Some(TargetReq::one(TargetSpec::Spell(&Filter::Any)))
)];

fn keeper(what: ExiledSpell) -> &'static [AbilityDef] {
    let effects: &'static [Effect] =
        Box::leak(Box::new([Effect::ExileEventSpellAsItResolves(what)]));
    Box::leak(Box::new([triggered!(
        Trigger::SpellCast(&Filter::And(&[Filter::INSTANT, Filter::ControlledByYou])),
        effects
    )]))
}

fn board(mine: &[u32], hand: &[u32], theirs: &[u32]) -> Bench {
    let of = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let enchantment = |name| face(name, "{2}", TypeSet::ENCHANTMENT);
    let instant = |name| face(name, "{0}", TypeSet::INSTANT);
    let mut cards = vec![
        of(HERALD, enchantment("Herald"), HERALD_ABILITIES),
        of(CUB, creature_face("Cub", "{0}", 1, 1), &[]),
        of(BEAR, creature_face("Bear", "{2}", 1, 1), &[]),
        of(TONIC, instant("Tonic"), TONIC_ABILITIES),
        of(DENY, instant("Deny"), DENY_ABILITIES),
    ];
    for (index, what) in KEEPERS {
        cards.push(of(index, enchantment("Keeper"), keeper(what)));
    }
    let mut engine = bench_now(
        3_517,
        cards,
        [
            Seat::with(mine).holding(hand),
            Seat::default().holding(theirs),
        ],
    );
    to_main(&mut engine, me());
    engine
}

/// Casts the first card of `seat`'s hand that is `index`.
fn cast(engine: &mut Bench, seat: PlayerId, index: u32) -> ObjectId {
    let card = the(engine, ZoneLocation::Hand(seat), index);
    engine
        .apply(seat, PlayerAction::CastSpell { card })
        .expect("castable");
    card
}

/// The next end step has begun and what it triggered is over.
fn past_the_end_step(engine: &mut Bench) {
    walk_until(engine, |e| {
        e.state().turn.step == crate::turn::Step::End
            && matches!(e.pending(), Pending::Priority { .. })
    });
    walk_until(engine, |e| {
        e.state().zones.stack_is_empty() && e.state().turn.step != crate::turn::Step::End
    });
}

#[test]
fn the_creature_it_becomes_enters_with_the_counters() {
    let mut engine = board(&[HERALD], &[BEAR, CUB], &[]);
    add_pool(
        &mut engine,
        me(),
        baylee_core::mana::ManaColor::Colorless,
        2,
    );
    for (index, plus) in [(BEAR, 2), (CUB, 0)] {
        let id = cast(&mut engine, me(), index);
        settle(&mut engine, me());
        let now = engine.state().object(id).expect("resolved");
        assert_eq!(now.counters.get(CounterKind::P1P1), plus, "{index}");
        let characteristics = now.characteristics();
        assert_eq!(
            characteristics.power,
            Some(1 + i16::try_from(plus).unwrap())
        );
        assert!(characteristics.keywords.contains(KeywordSet::TRAMPLE));
    }
}

/// CR 608.2n: the card of a resolving spell goes to the graveyard last of
/// all, and this takes its place.
#[test]
fn a_resolving_spell_is_exiled_and_what_was_promised_happens() {
    for (index, what) in KEEPERS {
        let mut engine = board(&[index], &[TONIC], &[]);
        let tonic = cast(&mut engine, me(), TONIC);
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), 23, "the spell did what it does");
        let card = engine.state().object(tonic).expect("the card");
        assert_eq!(card.zone, Zone::Exile, "{what:?}");
        let counted = what.counter.map_or(0, |(kind, _)| card.counters.get(kind));
        assert_eq!(counted, what.counter.map_or(0, |(_, n)| u16::from(n)));
        let has = |rider| card.riders.contains(&rider);
        assert_eq!(
            has(Rider::Suspend),
            what.then == ExiledSpellThen::GainsSuspend
        );
        assert_eq!(
            has(Rider::Plotted),
            what.then == ExiledSpellThen::BecomesPlotted
        );
        past_the_end_step(&mut engine);
        let back = what.then == ExiledSpellThen::ReturnsToHandAtNextEndStep;
        assert_eq!(
            objects(&engine, ZoneLocation::Hand(me()), TONIC).len(),
            usize::from(back)
        );
    }
}

/// A countered spell does not resolve (CR 701.6a), and another player's spell
/// is not meant.
#[test]
fn a_spell_that_does_not_resolve_goes_to_the_graveyard() {
    let (index, _) = KEEPERS[0];
    let mut engine = board(&[index], &[TONIC], &[DENY]);
    let tonic = cast(&mut engine, me(), TONIC);
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == them()),
    );
    let deny = cast(&mut engine, them(), DENY);
    if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
        engine
            .apply(
                them(),
                PlayerAction::ChooseTargets {
                    objects: vec![tonic],
                    players: vec![],
                },
            )
            .expect("the spell");
    }
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 20);
    for card in [tonic, deny] {
        assert_eq!(
            engine.state().object(card).expect("there").zone,
            Zone::Graveyard
        );
    }
}
