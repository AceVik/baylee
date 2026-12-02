//! Genju of the Cedars — {G} — Enchantment — Aura
//! Oracle: Enchant Forest
//! Oracle: {2}: Enchanted Forest becomes a 4/4 green Spirit creature until end of turn. It's still a land.
//! Oracle: When enchanted Forest is put into a graveyard, you may return this card from your graveyard to your hand.
//! Set: GVL #13 — Duel Decks Anthology: Garruk vs. Liliana | Scryfall ID: 1254929b-0be1-4068-af69-7e59840c8b98 | Oracle ID: ada3c285-3449-4037-8b44-42e128456a65
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ENCHANT1: Filter = Filter::HasSubtype(subtypes::land::FOREST);

card!(
    index = index::GENJU_OF_THE_CEDARS,
    oracle_id = "ada3c285-3449-4037-8b44-42e128456a65",
    scryfall_id = "1254929b-0be1-4068-af69-7e59840c8b98",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Genju of the Cedars",
        mana_cost = mana!("{G}"),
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
                    Modifier::SetColor(ColorSet::from_slice(&[Color::Green])),
                    Duration::UntilEndOfTurn
                ),
                Effect::continuous(
                    &Filter::AttachedToBySource,
                    Modifier::SetPT(4, 4),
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
