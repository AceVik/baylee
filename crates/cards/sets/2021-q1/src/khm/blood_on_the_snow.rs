//! Blood on the Snow — {4}{B}{B} — Snow Sorcery
//! Oracle: Choose one —
//! Oracle: • Destroy all creatures.
//! Oracle: • Destroy all planeswalkers.
//! Oracle: Then return a creature or planeswalker card with mana value X or less from your graveyard to the battlefield, where X is the amount of {S} spent to cast this spell. ({S} is mana from a snow source.)
//! Set: KHM #79 — Kaldheim | Scryfall ID: d8606f40-0af4-443b-a413-a88dc3e8f32e | Oracle ID: 45f386ba-ad62-4c0e-b6ad-ae02ca8f2bec
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static WITHIN_THE_SNOW: Filter = Filter::And(&[
    Filter::CREATURE_OR_PLANESWALKER,
    Filter::CmcAtMostSnowManaSpent,
]);

static THEN_RETURN_ONE: Effect = Effect::ChooseCard {
    chooser: PlayerRel::You,
    zone: ChooseZone::Graveyard(PlayerRel::You),
    filter: &WITHIN_THE_SNOW,
    min: 1,
    max: Amount::Fixed(1),
    movement: ChooseMove::Battlefield { tapped: false },
    then: &[],
};

card!(
    index = index::BLOOD_ON_THE_SNOW,
    oracle_id = "45f386ba-ad62-4c0e-b6ad-ae02ca8f2bec",
    scryfall_id = "d8606f40-0af4-443b-a413-a88dc3e8f32e",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Blood on the Snow",
        mana_cost = mana!("{4}{B}{B}"),
        types = TypeSet::SORCERY,
        supertypes = SupertypeSet::SNOW,
    ),],
    abilities = &[AbilityDef::ModalSpell {
        choose: ModeCount::ONE,
        modes: &[
            mode!(&[Effect::destroy_all(&Filter::CREATURE), THEN_RETURN_ONE]),
            mode!(&[Effect::destroy_all(&Filter::PLANESWALKER), THEN_RETURN_ONE]),
        ],
    }],
);
