//! Lazav, Familiar Stranger as rules revision 2 holds it: the definition the
//! reader wrote before reader rules this file had not been regenerated through,
//! until the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::LAZAV_FAMILIAR_STRANGER,
    oracle_id = "ca60623a-1a98-4153-a0ee-2f34981de5cb",
    scryfall_id = "00293326-3eb2-492c-b565-7abafa037d8c",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Lazav, Familiar Stranger",
        mana_cost = mana!("{1}{U}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::SHAPESHIFTER],
        power = Some(1),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::COMMITTED_CRIME_ONCE_PER_TURN,
        &[
            Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            },
            Effect::CaptureAffected {
                first: &[Effect::ChooseCard {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Graveyard(PlayerRel::EachPlayer),
                    filter: &Filter::Any,
                    min: 0,
                    max: Amount::Fixed(1),
                    movement: ChooseMove::Exile,
                    then: &[]
                }],
                then: &[Effect::ForEachRemembered {
                    filter: &Filter::CREATURE,
                    effects: &[Effect::MayDo {
                        effects: &[Effect::BecomeCopy {
                            subject: TargetSlot::This,
                            subject_filter: None,
                            original: TargetSpec::EventObject,
                            original_is_second_target: false,
                            until_eot: true,
                            mods: &[]
                        }]
                    }]
                }]
            }
        ]
    ),],
);
