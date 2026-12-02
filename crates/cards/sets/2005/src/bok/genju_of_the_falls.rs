//! Genju of the Falls — {U} — Enchantment — Aura
//! Oracle: Enchant Island
//! Oracle: {2}: Enchanted Island becomes a 3/2 blue Spirit creature with flying until end of turn. It's still a land.
//! Oracle: When enchanted Island is put into a graveyard, you may return this card from your graveyard to your hand.
//! Set: A25 #59 — Masters 25 | Scryfall ID: c6ba3a2f-0224-4ace-bb49-8dc41b34fb57 | Oracle ID: c546747a-1935-4c59-a45f-cad7da41fe38
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ENCHANT1: Filter = Filter::HasSubtype(subtypes::land::ISLAND);

card!(
    index = index::GENJU_OF_THE_FALLS,
    oracle_id = "c546747a-1935-4c59-a45f-cad7da41fe38",
    scryfall_id = "c6ba3a2f-0224-4ace-bb49-8dc41b34fb57",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Genju of the Falls",
        mana_cost = mana!("{U}"),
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
                    Modifier::SetColor(ColorSet::from_slice(&[Color::Blue])),
                    Duration::UntilEndOfTurn
                ),
                Effect::continuous(
                    &Filter::AttachedToBySource,
                    Modifier::AddKeyword(KeywordSet::FLYING),
                    Duration::UntilEndOfTurn
                ),
                Effect::continuous(
                    &Filter::AttachedToBySource,
                    Modifier::SetPT(3, 2),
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
