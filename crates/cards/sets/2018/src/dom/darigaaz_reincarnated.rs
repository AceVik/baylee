//! Darigaaz Reincarnated — {4}{B}{R}{G} — Legendary Creature — Dragon
//! Oracle: Flying, trample, haste
//! Oracle: If Darigaaz would die, instead exile it with three egg counters on it.
//! Oracle: At the beginning of your upkeep, if this card is exiled with an egg counter on it, remove an egg counter from it. Then if this card has no egg counters on it, return it to the battlefield.
//! Set: DOM #193 — Dominaria | Scryfall ID: 9459ffca-5a1f-4641-88d4-8a499b261faa | Oracle ID: c2f42c67-ff88-4248-bfa5-79a18c6473d5
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DARIGAAZ_REINCARNATED,
    oracle_id = "c2f42c67-ff88-4248-bfa5-79a18c6473d5",
    scryfall_id = "9459ffca-5a1f-4641-88d4-8a499b261faa",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red, Color::Green]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING
        .union(KeywordSet::TRAMPLE)
        .union(KeywordSet::HASTE),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Darigaaz Reincarnated",
        mana_cost = mana!("{4}{B}{R}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::DRAGON],
        power = Some(7),
        toughness = Some(7),
    ),],
    abilities = &[
        AbilityDef::Replacement(ReplacementRule::ExileInsteadOfGraveyardWithRider {
            filter: &Filter::This,
            origin: Some(ZoneRef::Battlefield),
            owner: None,
            controller_lki: None,
            damaged_by: DamagedByScope::Any,
            link_to_source: false,
            rider: GraveyardExileRider::CountersOnExiled {
                kind: counters::EGG,
                count: 3
            }
        }),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[
                Effect::RemoveCounterSelf {
                    kind: counters::EGG,
                    n: 1
                },
                Effect::IfNoCountersOnSelf {
                    kind: counters::EGG,
                    then: &[Effect::MoveAndModify {
                        subject: MoveSubject::Target(TargetSpec::ThisObject),
                        expected_origin: Some(ZoneRef::Exile),
                        blink: false,
                        owner_control: true,
                        tapped: false,
                        face: None,
                        counters: None,
                        modifiers: &[],
                        duration: Duration::Indefinitely,
                        attach_source: false,
                        when_source_leaves: None
                    }]
                }
            ],
            zone = TriggerZone::Exile,
            condition = Some(Condition::CountersOnSelf(counters::EGG, 1))
        ),
    ],
);
