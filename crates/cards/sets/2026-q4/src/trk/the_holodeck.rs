//! The Holodeck — {7} — Legendary Artifact
//! Oracle: Once during each of your turns, you may play a permanent card you own from outside the game or from your graveyard.
//! Set: TRK #265 — Star Trek | Scryfall ID: 57e830f5-564d-4899-87c0-74192c561fc8 | Oracle ID: ecf28b5d-a719-47d4-8ad9-d24b6297ebde
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static PERMANENT_CARD: Filter = Filter::And(&[
    Filter::HasType(
        TypeSet::ARTIFACT
            .union(TypeSet::BATTLE)
            .union(TypeSet::CREATURE)
            .union(TypeSet::ENCHANTMENT)
            .union(TypeSet::LAND)
            .union(TypeSet::PLANESWALKER),
    ),
    Filter::OwnedByYou,
]);

card!(
    index = index::THE_HOLODECK,
    oracle_id = "ecf28b5d-a719-47d4-8ad9-d24b6297ebde",
    scryfall_id = "57e830f5-564d-4899-87c0-74192c561fc8",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "The Holodeck",
        mana_cost = mana!("{7}"),
        types = TypeSet::ARTIFACT,
        supertypes = SupertypeSet::LEGENDARY
    )],
    abilities = &[static_ability!(
        PERMANENT_CARD,
        Modifier::ZonePlayGrant(ZonePlayGrant {
            your_turn_only: true,
            ..ZonePlayGrant::exiled()
                .from_zones(AltCastZones::OwnGraveyardOrOutside)
                .with_lands()
                .once_each_turn()
        })
    )],
);
