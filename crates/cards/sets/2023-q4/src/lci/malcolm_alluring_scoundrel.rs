//! Malcolm, Alluring Scoundrel — {1}{U} — Legendary Creature — Siren Pirate
//! Oracle: Flash
//! Oracle: Flying
//! Oracle: Whenever Malcolm deals combat damage to a player, put a chorus counter on it. Draw a card, then discard a card. If there are four or more chorus counters on Malcolm, you may cast the discarded card without paying its mana cost.
//! Set: LCI #63 — The Lost Caverns of Ixalan | Scryfall ID: 19d6834d-afa3-4747-a62d-0654f4d9729f | Oracle ID: 3bba3b36-f8d7-4fd6-892a-797226210b6e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MALCOLM_ALLURING_SCOUNDREL,
    oracle_id = "3bba3b36-f8d7-4fd6-892a-797226210b6e",
    scryfall_id = "19d6834d-afa3-4747-a62d-0654f4d9729f",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLASH.union(KeywordSet::FLYING),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Malcolm, Alluring Scoundrel",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::SIREN, subtypes::creature::PIRATE],
        power = Some(2),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::DealsCombatDamageToPlayer(&Filter::This),
        &[
            Effect::AddCounterFilter {
                filter: &Filter::This,
                kind: counters::CHORUS,
                amount: Amount::Fixed(1)
            },
            Effect::draw(1),
            Effect::CaptureAffected {
                first: &[Effect::DiscardForPlayers {
                    who: PlayerRel::You,
                    count: 1
                }],
                then: &[Effect::IfCondition {
                    condition: Condition::AmountAtLeast(
                        Amount::CountersOnSource(counters::CHORUS),
                        4
                    ),
                    then: &[Effect::ForEachRemembered {
                        filter: &Filter::Any,
                        effects: &[Effect::Play {
                            source: PlaySource::Subject(TargetSpec::EventObject),
                            filter: &Filter::Any,
                            controller: PlayerRel::You,
                            count: PlayCount::One,
                            cost: PlayCostMode::WithoutPayingManaCost,
                            cast_only: true,
                            copy: false,
                            exile_instead_of_graveyard: false,
                            optional: true
                        }]
                    }],
                    otherwise: &[]
                }]
            }
        ]
    ),],
);
