//! Lucius the Eternal — {3}{B}{R} — Legendary Creature — Astartes Warrior
//! Oracle: Haste
//! Oracle: Armour of Shrieking Souls — When Lucius the Eternal dies, exile it and choose target creature an opponent controls. When that creature leaves the battlefield, return this card from exile to the battlefield under its owner's control.
//! Set: 40K #130 — Warhammer 40,000 Commander | Scryfall ID: 6b86f229-0cbd-4d32-a1dc-ea4b24f835f2 | Oracle ID: fa726aac-f4ae-4e34-ac08-36c1f50215f3
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::LUCIUS_THE_ETERNAL,
    oracle_id = "fa726aac-f4ae-4e34-ac08-36c1f50215f3",
    scryfall_id = "6b86f229-0cbd-4d32-a1dc-ea4b24f835f2",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::HASTE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Lucius the Eternal",
        mana_cost = mana!("{3}{B}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ASTARTES, subtypes::creature::WARRIOR],
        power = Some(5),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::Dies(&Filter::This),
        &[
            Effect::exile(TargetSpec::EventObject),
            Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::OnTrigger {
                    trigger: &Trigger::LeavesBattlefield(&Filter::This),
                    watch: TriggerRemember::FirstTarget,
                    duration: DelayedDuration::OneShot
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::EachExiledThisWay,
                effects: &[Effect::MoveAndModify {
                    subject: MoveSubject::Target(TargetSpec::EventObject),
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
            },
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(
            &Filter::OPPONENT_CREATURE
        )))
    )],
);
