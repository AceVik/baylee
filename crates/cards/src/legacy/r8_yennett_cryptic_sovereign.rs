//! Yennett, Cryptic Sovereign before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::YENNETT_CRYPTIC_SOVEREIGN,
    oracle_id = "4eec6838-3565-407f-8941-ce9421402f0b",
    scryfall_id = "28ee11c9-fa23-4863-8a18-25a008f18da5",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING
        .union(KeywordSet::VIGILANCE)
        .union(KeywordSet::MENACE),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Yennett, Cryptic Sovereign",
        mana_cost = mana!("{2}{W}{U}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::SPHINX],
        power = Some(3),
        toughness = Some(5),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::CaptureAffected {
            first: &[Effect::PeekAndReveal {
                library: PlayerRel::You,
                count: Amount::Fixed(1),
                reveal_all: true,
                reveal_chosen: false,
                filter: &Filter::Any,
                min_pick: 0,
                max_pick: 0,
                picked: PeekPickDest::StayOnTop,
                rest: PeekRestDest::StayInOrder,
                if_picked: &[]
            }],
            then: &[
                Effect::IfCondition {
                    condition: Condition::Not(&Condition::AmountIsEven(
                        Amount::RememberedManaValue
                    )),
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
                },
                Effect::ForEachRemembered {
                    filter: &Filter::InZone(ZoneRef::Library),
                    effects: &[Effect::DrawCards {
                        amount: Amount::Fixed(1)
                    }]
                }
            ]
        }]
    ),],
);
