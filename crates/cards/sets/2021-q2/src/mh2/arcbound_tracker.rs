//! Arcbound Tracker — {2}{R} — Artifact Creature — Dog
//! Oracle: Menace
//! Oracle: Modular 2 (This creature enters with two +1/+1 counters on it. When it dies, you may put its +1/+1 counters on target artifact creature.)
//! Oracle: Whenever you cast a spell other than your first spell each turn, put a +1/+1 counter on this creature.
//! Set: MH2 #112 — Modern Horizons 2 | Scryfall ID: 881175c4-fee5-4c39-ad25-145ef73569ce | Oracle ID: ff86f385-dc3e-4bfe-83e7-9229afab4aa9
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ARCBOUND_TRACKER,
    oracle_id = "ff86f385-dc3e-4bfe-83e7-9229afab4aa9",
    scryfall_id = "881175c4-fee5-4c39-ad25-145ef73569ce",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::MENACE.union(KeywordSet::MODULAR),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Arcbound Tracker",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::DOG],
        power = Some(0),
        toughness = Some(0),
        enter_modifiers = &[EnterModifier::modular(2)],
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&Filter::ControlledByYou),
        &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1)
        }],
        condition = Some(Condition::TriggerOnly(&Condition::AmountAtLeast(
            Amount::SpellsCastThisTurn(PlayerRel::You),
            2
        )))
    ),],
);
