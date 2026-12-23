//! Sigurd, Jarl of Ravensthorpe — {R}{G}{W} — Legendary Creature — Human Warrior
//! Oracle: Vigilance, trample, lifelink
//! Oracle: Boast — {1}: Put a lore counter on target Saga you control or remove one from it. (Activate only if this creature attacked this turn and only once each turn.)
//! Oracle: Whenever you put a lore counter on a Saga you control, put a +1/+1 counter on up to one other target creature.
//! Set: ACR #66 — Assassin's Creed | Scryfall ID: 25ceade9-f12a-4724-b198-312fb4b1210b | Oracle ID: eedd74c4-42d1-41ba-9051-dc518e45ebbb
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_SAGA: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::enchantment::SAGA),
    Filter::ControlledByYou,
]);

card!(
    index = index::SIGURD_JARL_OF_RAVENSTHORPE,
    oracle_id = "eedd74c4-42d1-41ba-9051-dc518e45ebbb",
    scryfall_id = "25ceade9-f12a-4724-b198-312fb4b1210b",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Red, Color::Green]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::VIGILANCE
        .union(KeywordSet::TRAMPLE)
        .union(KeywordSet::LIFELINK),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sigurd, Jarl of Ravensthorpe",
        mana_cost = mana!("{R}{G}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WARRIOR],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        activated!(
            cost!("{1}"),
            &[Effect::ChooseOne {
                choices: &[
                    Effect::AddCounter {
                        kind: CounterKind::Lore,
                        amount: Amount::Fixed(1)
                    },
                    Effect::RemoveCounters {
                        subject: RemoveCounterSubject::Targets,
                        kind: Some(CounterKind::Lore),
                        count: RemoveCounterCount::Exact(Amount::Fixed(1))
                    }
                ]
            }],
            target = Some(TargetSpec::Object(&YOUR_SAGA)),
            limit = ActivationLimit::Boast
        ),
        triggered!(
            Trigger::CountersPlaced {
                filter: &YOUR_SAGA,
                kind: CounterKind::Lore,
                by: PlayerRel::You,
                first_this_turn: false
            },
            &[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }],
            targets = Some(TargetReq::up_to_one(TargetSpec::Object(
                &Filter::ANOTHER_CREATURE
            )))
        ),
    ],
);
