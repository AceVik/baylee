//! Drana, the Last Bloodchief — {3}{B}{B} — Legendary Creature — Vampire Cleric
//! Oracle: Flying
//! Oracle: Whenever Drana attacks, defending player chooses a nonlegendary creature card in your graveyard. You return that card to the battlefield with an additional +1/+1 counter on it. The creature is a Vampire in addition to its other types.
//! Set: ZNR #98 — Zendikar Rising | Scryfall ID: 5cd4154e-7681-444b-a0f2-33e887791ba7 | Oracle ID: 3ae3b901-4d36-40e2-b861-26209fa1e823
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static THEIR_PICK: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::HasSupertype(SupertypeSet::LEGENDARY)),
]);

card!(
    index = index::DRANA_THE_LAST_BLOODCHIEF,
    oracle_id = "3ae3b901-4d36-40e2-b861-26209fa1e823",
    scryfall_id = "5cd4154e-7681-444b-a0f2-33e887791ba7",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Drana, the Last Bloodchief",
        mana_cost = mana!("{3}{B}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::VAMPIRE, subtypes::creature::CLERIC],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::ChooseCardEx {
            chooser: PlayerRel::DefendingPlayer,
            zone: ChooseZone::Graveyard(PlayerRel::You),
            filter: &THEIR_PICK,
            min: 1,
            max: Amount::Fixed(1),
            reveal_chosen: false,
            movement: ChooseMove::None,
            not_chosen_movement: ChooseMove::None,
            then: &[Effect::MoveAndModify {
                subject: MoveSubject::Target(TargetSpec::EventObject),
                expected_origin: Some(ZoneRef::Graveyard),
                blink: false,
                owner_control: false,
                tapped: false,
                face: None,
                counters: Some((CounterKind::P1P1, Amount::Fixed(1))),
                modifiers: &[Modifier::AddSubtype(subtypes::creature::VAMPIRE)],
                duration: Duration::Indefinitely,
                attach_source: false,
                when_source_leaves: None
            }],
            for_unchosen: &[]
        }]
    ),],
);
