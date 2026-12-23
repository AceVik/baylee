//! Darksteel Garrison — {2} — Artifact — Fortification
//! Oracle: Fortified land has indestructible.
//! Oracle: Whenever fortified land becomes tapped, target creature gets +1/+1 until end of turn.
//! Oracle: Fortify {3} ({3}: Attach to target land you control. Fortify only as a sorcery. This card enters unattached and stays on the battlefield if the land leaves.)
//! Set: FUT #167 — Future Sight | Scryfall ID: e77eaaa0-40f9-40e4-b0ba-5a8addd764d3 | Oracle ID: 48bf020e-45b9-4c27-82e0-80d942656a67
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DARKSTEEL_GARRISON,
    oracle_id = "48bf020e-45b9-4c27-82e0-80d942656a67",
    scryfall_id = "e77eaaa0-40f9-40e4-b0ba-5a8addd764d3",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Darksteel Garrison",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::FORTIFICATION],
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[Filter::LAND, Filter::AttachedToBySource]),
            Modifier::AddKeyword(KeywordSet::INDESTRUCTIBLE)
        ),
        triggered!(
            Trigger::BecomesTapped(&Filter::AttachedToBySource),
            &[Effect::PumpTarget {
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        // Fortify is equip for lands.
        activated!(
            cost!("{3}"),
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::YOUR_LAND)
            }],
            target = Some(TargetSpec::Object(&Filter::YOUR_LAND)),
            timing = ActivationTiming::SorcerySpeed
        ),
    ],
);
