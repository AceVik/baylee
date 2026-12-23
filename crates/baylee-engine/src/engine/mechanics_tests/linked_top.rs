//! Cards exiled from the top of a library (`Effect::ExileTop`) are "exiled
//! with" what exiled them (CR 607.2a).

use super::*;
use baylee_cards_dsl::{Amount, CostPart, Filter, Modifier, PlayerRel, TargetSpec, static_ability};
use baylee_core::preset::RULES_REVISION;

const HERALD: u32 = 99_725;
const REAVER: u32 = 99_726;
const CHANT: u32 = 99_727;

static EXILES_THE_TOP: AbilityDef = free(
    &[Effect::ExileTop {
        who: PlayerRel::EachOpponent,
        count: Amount::Fixed(1),
    }],
    None,
);
/// "Your opponents can't cast spells with the same name as a card exiled
/// with this."
static HERALDS: &[AbilityDef] = &[
    EXILES_THE_TOP,
    static_ability!(
        Filter::Any,
        Modifier::OpponentsCantCast(&Filter::SameNameAsLinkedExile)
    ),
];
/// "Sacrifice this: Counter target spell with the same name as a card exiled
/// with this."
static REAVERS: &[AbilityDef] = &[
    EXILES_THE_TOP,
    paid(
        Cost {
            mana: ManaCost::ZERO,
            parts: &[CostPart::SacrificeSelf],
        },
        &[Effect::CounterTargetSpell],
        Some(TargetReq::one(TargetSpec::Spell(
            &Filter::SameNameAsLinkedExile,
        ))),
    ),
];
static NOTHING: &[AbilityDef] = &[baylee_cards_dsl::spell!(&[Effect::GainLife {
    amount: Amount::Fixed(1),
}])];

/// My `source` has exiled a Chant from the other player's library; another
/// Chant is in their hand, and they have priority.
fn board(revision: u16, source: u32) -> (Bench, ObjectId) {
    let artifact = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let cards = vec![
        artifact(HERALD, "Herald", HERALDS),
        artifact(REAVER, "Reaver", REAVERS),
        card(
            CHANT,
            face("Chant", "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            NOTHING,
        ),
    ];
    let mut engine = bench_at(
        revision,
        725,
        cards,
        [
            Seat::with(&[source]),
            Seat::with(&[]).holding(&[CHANT, CHANT]),
        ],
    );
    to_main(&mut engine, me());
    let theirs = objects(&engine, ZoneLocation::Hand(them()), CHANT);
    engine
        .state
        .move_object(
            theirs[0],
            ZoneLocation::Library(them()),
            crate::zone::ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .expect("on top of the library");
    let host = the(&engine, ZoneLocation::Battlefield, source);
    activate(&mut engine, me(), host, 0);
    settle(&mut engine, me());
    assert_eq!(
        objects(&engine, ZoneLocation::Exile(them()), CHANT).len(),
        1
    );
    engine
        .apply(me(), PlayerAction::PassPriority)
        .expect("priority is mine");
    (engine, theirs[1])
}

#[test]
fn a_spell_named_like_the_exiled_card_cannot_be_cast() {
    for (revision, castable) in [(5, true), (RULES_REVISION, false)] {
        let (engine, chant) = board(revision, HERALD);
        let (player, legal) = offer(&engine);
        assert_eq!(player, them());
        assert_eq!(legal.castable.contains(&chant), castable, "{revision}");
    }
}

/// The source is sacrificed to pay, and what it exiled is still known.
#[test]
fn a_departed_source_still_names_what_it_exiled() {
    let (mut engine, chant) = board(RULES_REVISION, REAVER);
    engine
        .apply(them(), PlayerAction::CastSpell { card: chant })
        .expect("a spell for nothing");
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == me()),
    );
    let reaver = the(&engine, ZoneLocation::Battlefield, REAVER);
    activate(&mut engine, me(), reaver, 1);
    if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![chant],
                    players: vec![],
                },
            )
            .expect("the Chant is a target");
    }
    settle(&mut engine, me());
    assert_eq!(life(&engine, them()), 20, "countered");
    assert_eq!(
        objects(&engine, ZoneLocation::Graveyard(them()), CHANT),
        [chant]
    );
}
