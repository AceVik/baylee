//! Most Decrepit Old Bird // Speak Secrets before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MOST_DECREPIT_OLD_BIRD,
    oracle_id = "34d34f2c-06ff-4acf-8f2f-ff867774b777",
    scryfall_id = "2d838feb-89f2-4cdb-a5ab-ec880f28d873",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[
        face!(
            name = "Most Decrepit Old Bird",
            mana_cost = mana!("{U}"),
            types = TypeSet::CREATURE,
            subtypes = &[subtypes::creature::BIRD],
            power = Some(1),
            toughness = Some(1),
            keywords = KeywordSet::FLYING,
            abilities = &[static_ability!(
                Filter::This,
                Modifier::ModifyPT(1, 1),
                condition = Some(Condition::GraveyardCountAtLeast(7))
            ),],
        ),
        face!(
            name = "Speak Secrets",
            mana_cost = mana!("{1}{U}"),
            types = TypeSet::SORCERY,
            subtypes = &[subtypes::spell::ADVENTURE],
            abilities = &[spell!(&[Effect::CaptureAffected {
                first: &[Effect::Mill {
                    amount: Amount::Fixed(4),
                    target: PlayerRel::You
                }],
                then: &[Effect::ChooseCard {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Remembered,
                    filter: &Filter::INSTANT_OR_SORCERY,
                    min: 0,
                    max: Amount::Fixed(1),
                    movement: ChooseMove::Hand,
                    then: &[]
                }]
            }]),],
            adventure = true,
        ),
    ],
);
