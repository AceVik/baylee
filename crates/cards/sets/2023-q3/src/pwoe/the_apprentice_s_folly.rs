//! The Apprentice's Folly — {2}{U}{R} — Enchantment — Saga
//! Oracle: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! Oracle: I, II — Choose target nontoken creature you control that doesn't have the same name as a token you control. Create a token that's a copy of it, except it isn't legendary, is a Reflection in addition to its other types, and has haste.
//! Oracle: III — Sacrifice all Reflections you control.
//! Set: WOE #200 — Wilds of Eldraine | Scryfall ID: 0edb58bb-8ff3-4e34-b3d1-d83b5bd8c178 | Oracle ID: f45542a0-0d49-4b56-9c3e-663ff8d0529a
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_TOKEN: Filter = Filter::And(&[Filter::IsToken, Filter::ControlledByYou]);
static UNLIKE_MY_TOKENS: Filter = Filter::And(&[
    Filter::NONTOKEN_CREATURE,
    Filter::ControlledByYou,
    Filter::Not(&Filter::SharesNameWithPermanent(&YOUR_TOKEN)),
]);
static YOUR_REFLECTIONS: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::REFLECTION),
    Filter::ControlledByYou,
]);

card!(
    index = index::THE_APPRENTICE_S_FOLLY,
    oracle_id = "f45542a0-0d49-4b56-9c3e-663ff8d0529a",
    scryfall_id = "0edb58bb-8ff3-4e34-b3d1-d83b5bd8c178",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "The Apprentice's Folly",
        mana_cost = mana!("{2}{U}{R}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::SAGA],
    ),],
    abilities = &[
        chapters!(
            &[1, 2],
            &[Effect::CreateTokenCopy {
                target: TargetSpec::Object(&UNLIKE_MY_TOKENS),
                controller: PlayerRel::You,
                amount: Amount::Fixed(1),
                mods: &[
                    CopyMod::RemoveSupertype(SupertypeSet::LEGENDARY),
                    CopyMod::AddSubtype(subtypes::creature::REFLECTION),
                    CopyMod::AddKeyword(KeywordSet::HASTE)
                ],
                tapped: false,
                attacking: false,
                haste_until_eot: false,
                cleanup: CopyCleanup::None
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&UNLIKE_MY_TOKENS)))
        ),
        chapter!(
            3,
            &[Effect::SacrificeAll {
                filter: &YOUR_REFLECTIONS
            }]
        ),
    ],
);
