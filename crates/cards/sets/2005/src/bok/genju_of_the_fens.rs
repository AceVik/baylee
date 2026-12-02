//! Genju of the Fens — {B} — Enchantment — Aura
//! Oracle: Enchant Swamp
//! Oracle: {2}: Until end of turn, enchanted Swamp becomes a 2/2 black Spirit creature with "{B}: This creature gets +1/+1 until end of turn." It's still a land.
//! Oracle: When enchanted Swamp is put into a graveyard, you may return this card from your graveyard to your hand.
//! Set: GVL #47 — Duel Decks Anthology: Garruk vs. Liliana | Scryfall ID: d8e06ff3-5fdd-444d-916e-3764f795456e | Oracle ID: f6c9c0e6-b851-4ede-8d7a-190c7cfd9051
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ENCHANT1: Filter = Filter::HasSubtype(subtypes::land::SWAMP);

card!(
    index = index::GENJU_OF_THE_FENS,
    oracle_id = "f6c9c0e6-b851-4ede-8d7a-190c7cfd9051",
    scryfall_id = "d8e06ff3-5fdd-444d-916e-3764f795456e",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Genju of the Fens",
        mana_cost = mana!("{B}"),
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
                    Modifier::SetColor(ColorSet::from_slice(&[Color::Black])),
                    Duration::UntilEndOfTurn
                ),
                Effect::continuous(
                    &Filter::AttachedToBySource,
                    Modifier::GrantActivated {
                        cost: cost!("{B}"),
                        effects: &[Effect::PumpFilter {
                            filter: &Filter::This,
                            controlled_by: None,
                            power: Amount::Fixed(1),
                            toughness: Amount::Fixed(1),
                            keywords: KeywordSet::EMPTY,
                            duration: Duration::UntilEndOfTurn
                        }],
                        mana_ability: false
                    },
                    Duration::UntilEndOfTurn
                ),
                Effect::continuous(
                    &Filter::AttachedToBySource,
                    Modifier::SetPT(2, 2),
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
