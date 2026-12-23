//! Imperial Mask — {4}{W} — Enchantment
//! Oracle: When this enchantment enters, if it's not a token, each of your teammates creates a token that's a copy of this enchantment.
//! Oracle: You have hexproof. (You can't be the target of spells or abilities your opponents control.)
//! Set: FUT #23 — Future Sight | Scryfall ID: bb02f692-80a9-4740-afde-cb4792d24774 | Oracle ID: e4c92768-00a1-450f-8fca-81b28b353bb6
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::IMPERIAL_MASK,
    oracle_id = "e4c92768-00a1-450f-8fca-81b28b353bb6",
    scryfall_id = "bb02f692-80a9-4740-afde-cb4792d24774",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Imperial Mask",
        mana_cost = mana!("{4}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::EntersBattlefield(&Filter::This),
            &[Effect::CreateTokenCopy {
                target: TargetSpec::ThisObject,
                controller: PlayerRel::Teammates,
                amount: Amount::Fixed(1),
                mods: &[],
                tapped: false,
                attacking: false,
                haste_until_eot: false,
                cleanup: CopyCleanup::None,
            }],
            condition = Some(Condition::SourceMatches(&Filter::Not(&Filter::IsToken)))
        ),
        static_ability!(
            Filter::Any,
            Modifier::PlayerHexproof {
                who: PlayerRel::You
            }
        ),
    ],
);
