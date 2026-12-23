//! Death's Oasis — {W}{B}{G} — Enchantment
//! Oracle: Whenever a nontoken creature you control dies, mill two cards. Then return a creature card with lesser mana value than the creature that died from your graveyard to your hand.
//! Oracle: {1}, Sacrifice this enchantment: You gain life equal to the greatest mana value among creatures you control.
//! Set: IKO #182 — Ikoria: Lair of Behemoths | Scryfall ID: 112e2cca-bae7-4296-9514-e6058f4b38a5 | Oracle ID: b10f6915-96b6-4e87-8171-4d3e96bfd48c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static LESSER_CREATURE_CARD: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::CmcAtMostAmount(&Amount::EventManaValue),
    Filter::Not(&Filter::CmcEqualsAmount(&Amount::EventManaValue)),
]);

static YOUR_NONTOKEN_CREATURE: Filter =
    Filter::And(&[Filter::NONTOKEN_CREATURE, Filter::ControlledByYou]);

card!(
    index = index::DEATH_S_OASIS,
    oracle_id = "b10f6915-96b6-4e87-8171-4d3e96bfd48c",
    scryfall_id = "112e2cca-bae7-4296-9514-e6058f4b38a5",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green, Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Death's Oasis",
        mana_cost = mana!("{W}{B}{G}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::Dies(&YOUR_NONTOKEN_CREATURE),
            &[
                Effect::Mill {
                    amount: Amount::Fixed(2),
                    target: PlayerRel::You
                },
                Effect::ChooseCard {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Graveyard(PlayerRel::You),
                    filter: &LESSER_CREATURE_CARD,
                    min: 1,
                    max: Amount::Fixed(1),
                    movement: ChooseMove::Hand,
                    then: &[]
                },
            ]
        ),
        activated!(
            cost!("{1}", SacrificeSelf),
            &[Effect::GainLife {
                amount: Amount::GreatestManaValueAmong(&Filter::YOUR_CREATURE)
            }]
        ),
    ],
);
