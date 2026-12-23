//! Sedge Sliver — {2}{R} — Creature — Sliver
//! Oracle: All Sliver creatures have "This creature gets +1/+1 as long as you control a Swamp."
//! Oracle: All Slivers have "{B}: Regenerate this permanent." (The next time it would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
//! Set: TSR #187 — Time Spiral Remastered | Scryfall ID: 0af3c6b1-9139-46a3-ad41-91aabbdda55f | Oracle ID: 027b0223-173f-4f8b-a38c-59bab391f472
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SLIVER: Filter = Filter::HasSubtype(subtypes::creature::SLIVER);
static SWAMP: Filter = Filter::HasSubtype(subtypes::land::SWAMP);
// "This creature … as long as you control a Swamp", said by each Sliver of itself.
static ITSELF_BESIDE_A_SWAMP: Filter =
    Filter::And(&[Filter::This, Filter::ControllerControls(&SWAMP)]);

card!(
    index = index::SEDGE_SLIVER,
    oracle_id = "027b0223-173f-4f8b-a38c-59bab391f472",
    scryfall_id = "0af3c6b1-9139-46a3-ad41-91aabbdda55f",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sedge Sliver",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SLIVER],
        power = Some(2),
        toughness = Some(2)
    )],
    abilities = &[
        static_ability!(
            Filter::And(&[Filter::CREATURE, SLIVER]),
            Modifier::GrantStatic {
                filter: &ITSELF_BESIDE_A_SWAMP,
                modifier: &Modifier::ModifyPT(1, 1)
            }
        ),
        static_ability!(
            SLIVER,
            Modifier::GrantActivated {
                cost: cost!("{B}"),
                effects: &[Effect::Regenerate {
                    target: TargetSpec::ThisObject
                }],
                mana_ability: false
            }
        )
    ],
);
