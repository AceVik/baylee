//! Genju of the Spires — {R} — Enchantment — Aura
//! Oracle: Enchant Mountain
//! Oracle: {2}: Enchanted Mountain becomes a 6/1 red Spirit creature until end of turn. It's still a land.
//! Oracle: When enchanted Mountain is put into a graveyard, you may return this card from your graveyard to your hand.
//! Set: A25 #132 — Masters 25 | Scryfall ID: 777cc6bb-638c-4535-8072-f8a2a1ba5b45 | Oracle ID: c040882e-48ba-469e-9fc6-02e8b68dd58c
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ENCHANT1: Filter = Filter::HasSubtype(subtypes::land::MOUNTAIN);

card!(
    index = index::GENJU_OF_THE_SPIRES,
    oracle_id = "c040882e-48ba-469e-9fc6-02e8b68dd58c",
    scryfall_id = "777cc6bb-638c-4535-8072-f8a2a1ba5b45",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Genju of the Spires",
        mana_cost = mana!("{R}"),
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
                    Modifier::SetColor(ColorSet::from_slice(&[Color::Red])),
                    Duration::UntilEndOfTurn
                ),
                Effect::continuous(
                    &Filter::AttachedToBySource,
                    Modifier::SetPT(6, 1),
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
