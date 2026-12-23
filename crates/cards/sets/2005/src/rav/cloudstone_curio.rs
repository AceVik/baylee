//! Cloudstone Curio — {3} — Artifact
//! Oracle: Whenever a nonartifact permanent you control enters, you may return another permanent you control that shares a permanent type with it to its owner's hand.
//! Set: RVR #255 — Ravnica Remastered | Scryfall ID: 6146bf98-3cab-4044-a1a2-cf2203f617aa | Oracle ID: 5cd2fd32-4da2-40eb-b003-c0b9a9ec91c1
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static NONARTIFACT: Filter =
    Filter::And(&[Filter::Not(&Filter::ARTIFACT), Filter::ControlledByYou]);
/// "Another permanent you control that shares a permanent type with it."
static ANOTHER_OF_ITS_TYPE: Filter = Filter::And(&[
    Filter::ControlledByYou,
    Filter::Not(&Filter::Reference),
    Filter::Shares(Shared::PermanentType, SharedWith::Reference),
]);

card!(
    index = index::CLOUDSTONE_CURIO,
    oracle_id = "5cd2fd32-4da2-40eb-b003-c0b9a9ec91c1",
    scryfall_id = "6146bf98-3cab-4044-a1a2-cf2203f617aa",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Cloudstone Curio",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[triggered!(
        Trigger::EntersBattlefield(&NONARTIFACT),
        &[Effect::MayDo {
            effects: &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Battlefield,
                filter: &ANOTHER_OF_ITS_TYPE,
                min: 1,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::Hand,
                not_chosen_movement: ChooseMove::None,
                then: &[],
                for_unchosen: &[]
            }]
        }]
    ),],
);
