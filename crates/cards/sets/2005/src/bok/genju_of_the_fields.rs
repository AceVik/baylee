//! Genju of the Fields — {W} — Enchantment — Aura
//! Oracle: Enchant Plains
//! Oracle: {2}: Until end of turn, enchanted Plains becomes a 2/5 white Spirit creature with "Whenever this creature deals damage, its controller gains that much life." It's still a land.
//! Oracle: When enchanted Plains is put into a graveyard, you may return this card from your graveyard to your hand.
//! Set: BOK #5 — Betrayers of Kamigawa | Scryfall ID: e0cf9142-be8e-48d8-a1b4-9a7fb71718d0 | Oracle ID: 5cd35d18-115b-4d7c-8d05-3d4c8303f46e
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ENCHANT1: Filter = Filter::HasSubtype(subtypes::land::PLAINS);

static GRANTED_TRIGGER_2: AbilityDef = triggered!(
    Trigger::DealsDamage(&Filter::This),
    &[Effect::GainLife {
        amount: Amount::EventAmount
    }]
);

card!(
    index = index::GENJU_OF_THE_FIELDS,
    oracle_id = "5cd35d18-115b-4d7c-8d05-3d4c8303f46e",
    scryfall_id = "e0cf9142-be8e-48d8-a1b4-9a7fb71718d0",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Genju of the Fields",
        mana_cost = mana!("{W}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&ENCHANT1)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&ENCHANT1)))
        ),
        activated!(
            cost!("{2}"),
            &[
                Effect::continuous(
                    &Filter::AttachedToBySource,
                    Modifier::AddType(TypeSet::CREATURE),
                    Duration::UntilEndOfTurn
                ),
                Effect::continuous(
                    &Filter::AttachedToBySource,
                    Modifier::AddSubtype(subtypes::creature::SPIRIT),
                    Duration::UntilEndOfTurn
                ),
                Effect::continuous(
                    &Filter::AttachedToBySource,
                    Modifier::SetColor(ColorSet::from_slice(&[Color::White])),
                    Duration::UntilEndOfTurn
                ),
                Effect::continuous(
                    &Filter::AttachedToBySource,
                    Modifier::GrantTriggeredDefinition(&GRANTED_TRIGGER_2),
                    Duration::UntilEndOfTurn
                ),
                Effect::continuous(
                    &Filter::AttachedToBySource,
                    Modifier::SetPT(2, 5),
                    Duration::UntilEndOfTurn
                )
            ]
        ),
        triggered!(
            Trigger::Dies(&Filter::AttachedToBySource),
            &[Effect::MayDo {
                effects: &[Effect::ChooseFromYourGraveyard {
                    filter: &Filter::This,
                    destination: SearchDest::Hand,
                    tapped: false,
                    optional: false
                }]
            }]
        ),
    ],
);
