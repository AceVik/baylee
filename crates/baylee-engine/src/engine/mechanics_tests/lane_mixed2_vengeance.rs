//! A creature card with an inset spell that says "cast only from your
//! graveyard. Then exile it" (a Vengeance).

use super::*;
use baylee_cards_dsl::{Amount, PlayerRel, spell};

const DEATH: u32 = 9900;

static DEBT: &[AbilityDef] = &[spell!(&[Effect::LoseLife {
    amount: Amount::Fixed(3),
    target: PlayerRel::EachOpponent,
}])];

#[test]
fn a_vengeance_is_cast_from_the_graveyard_only_and_then_exiled() {
    let creature = || creature_face("Death", "{4}", 6, 6);
    let faces: &'static [FaceDef] = Box::leak(Box::new([
        creature(),
        FaceDef {
            castable_from_hand: false,
            aftermath: true,
            abilities: DEBT,
            ..face("Debt", "{1}", TypeSet::SORCERY)
        },
    ]));
    let death: &'static CardDef = Box::leak(Box::new(CardDef {
        faces,
        ..*card(DEATH, creature(), KeywordSet::EMPTY, &[])
    }));
    assert!(
        !death.is_split_spell_card(),
        "a creature with an inset spell"
    );
    assert!(!death.is_double_faced(), "one face, so it never transforms");

    let mut engine = bench_now(
        9900,
        vec![death],
        [Seat::default().holding(&[DEATH]), Seat::default()],
    );
    to_main(&mut engine, me());
    let id = the(&engine, ZoneLocation::Hand(me()), DEATH);
    let pay = |engine: &mut Bench, n| {
        let state = engine.dev_state_mut(me()).expect("dev commands");
        state.players[0]
            .mana_pool
            .add(baylee_core::mana::ManaColor::Colorless, n);
        engine.refresh_offer();
    };

    // One mana would pay for the spell, but not out of the hand.
    pay(&mut engine, 1);
    assert!(!offer(&engine).1.castable.contains(&id));

    let state = engine.dev_state_mut(me()).expect("dev commands");
    let id = state
        .move_object(
            id,
            ZoneLocation::Graveyard(me()),
            crate::zone::ZonePosition::Top,
            crate::event::Cause::DevCommand,
        )
        .expect("the card dies");
    engine.refresh_offer();
    let mana_value = |engine: &Bench| {
        let card = engine.state().object(id).expect("still there");
        card.characteristics().mana_value()
    };
    assert_eq!(
        mana_value(&engine),
        4,
        "in the graveyard it is the creature"
    );
    // Enough for the creature as well, which is no spell of the graveyard.
    pay(&mut engine, 5);
    let before = life(&engine, them());
    engine
        .apply(me(), PlayerAction::CastSpell { card: id })
        .expect("the inset spell from the graveyard");
    assert_eq!(mana_value(&engine), 1, "on the stack it is the spell");
    settle(&mut engine, me());
    assert_eq!(life(&engine, them()), before - 3);
    assert_eq!(
        engine.state().object(id).map(|o| o.zone),
        Some(crate::zone::Zone::Exile)
    );
}
