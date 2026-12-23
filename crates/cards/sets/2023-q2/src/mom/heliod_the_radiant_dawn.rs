//! Heliod, the Radiant Dawn // Heliod, the Warped Eclipse — {2}{W}{W} — Legendary Enchantment Creature — God // Legendary Enchantment Creature — Phyrexian God
//! Oracle: When Heliod enters, return target enchantment card that isn't a God from your graveyard to your hand.
//! Oracle: {3}{U/P}: Transform Heliod. Activate only as a sorcery. ({U/P} can be paid with either {U} or 2 life.)
//! Oracle: You may cast spells as though they had flash.
//! Oracle: Spells you cast cost {1} less to cast for each card your opponents have drawn this turn.
//! Set: MOM #17 — March of the Machine | Scryfall ID: a7113c93-6c6d-410f-aeec-abc5ee121cdf | Oracle ID: c27c6ba9-8d72-4101-b3a5-1e8d81755568
//! Face: Heliod, the Radiant Dawn — {2}{W}{W} — Legendary Enchantment Creature — God
//! Face: Heliod, the Warped Eclipse —  — Legendary Enchantment Creature — Phyrexian God
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static NOT_A_GOD: Filter = Filter::And(&[
    Filter::ENCHANTMENT,
    Filter::Not(&Filter::HasSubtype(subtypes::creature::GOD)),
]);

const RETURNED: TargetSpec = TargetSpec::CardInGraveyard(&NOT_A_GOD, PlayerRel::You);

card!(
    index = index::HELIOD_THE_RADIANT_DAWN,
    oracle_id = "c27c6ba9-8d72-4101-b3a5-1e8d81755568",
    scryfall_id = "a7113c93-6c6d-410f-aeec-abc5ee121cdf",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Heliod, the Radiant Dawn",
            mana_cost = mana!("{2}{W}{W}"),
            types = TypeSet::ENCHANTMENT.union(TypeSet::CREATURE),
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::GOD],
            power = Some(4),
            toughness = Some(4),
            abilities = &[
                triggered!(
                    Trigger::ETB,
                    &[Effect::GraveyardToHand { target: RETURNED }],
                    targets = Some(TargetReq::one(RETURNED))
                ),
                activated!(
                    cost!("{3}{U/P}"),
                    &[Effect::TransformSource],
                    timing = ActivationTiming::SorcerySpeed
                ),
            ],
        ),
        face!(
            name = "Heliod, the Warped Eclipse",
            types = TypeSet::ENCHANTMENT.union(TypeSet::CREATURE),
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::PHYREXIAN, subtypes::creature::GOD],
            power = Some(4),
            toughness = Some(6),
            color_indicator = ColorSet::from_slice(&[Color::White, Color::Blue]),
            castable_from_hand = false,
            abilities = &[
                static_ability!(
                    Filter::Any,
                    Modifier::GrantFlash {
                        who: PlayerRel::You,
                        filter: &Filter::Any
                    }
                ),
                static_ability!(
                    Filter::ControlledByYou,
                    Modifier::SpellsCostLessByAmount(Amount::CardsDrawnThisTurn(
                        PlayerRel::EachOpponent
                    ))
                ),
            ],
        ),
    ],
);
