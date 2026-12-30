//! Ms. Marvel, Kamala Khan before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MS_MARVEL_KAMALA_KHAN,
    oracle_id = "ebedff30-ae43-4861-aab2-afe1fc88337e",
    scryfall_id = "9dd2d627-10fc-4045-8545-03bcf75e60ca",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::VIGILANCE.union(KeywordSet::REACH),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Ms. Marvel, Kamala Khan",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::MUTANT,
            subtypes::creature::INHUMAN,
            subtypes::creature::HERO
        ],
        power = Some(1),
        toughness = Some(4),
    ),],
    abilities = &[
        static_ability!(Filter::Any, Modifier::NoMaxHandSize),
        triggered!(
            Trigger::SpellCastTargeting {
                who: PlayerRel::You,
                spell: &Filter::Any,
                target: Some(&Filter::YOUR_CREATURE),
                targets_you: false,
                only: false
            },
            &[
                Effect::draw(1),
                Effect::continuous(
                    &Filter::This,
                    Modifier::SetPowerToCount(PtCount::CardsInHand(PlayerRel::You)),
                    Duration::UntilEndOfTurn
                )
            ]
        ),
    ],
);
