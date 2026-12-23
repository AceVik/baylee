//! Serum-Core Chimera — {2}{U}{R} — Creature — Phyrexian Chimera
//! Oracle: Flying
//! Oracle: Whenever you cast a noncreature spell, put an oil counter on this creature.
//! Oracle: Remove three oil counters from this creature: Draw a card. Then you may discard a nonland card. When you discard a card this way, this creature deals 3 damage to target creature or planeswalker. Activate only as a sorcery.
//! Set: ONE #215 — Phyrexia: All Will Be One | Scryfall ID: 31147651-9a5e-4329-923b-e464f67135e9 | Oracle ID: ed54a59b-b24c-4681-b862-fa634fe759fd
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_NONCREATURE_SPELL: Filter =
    Filter::And(&[Filter::NONCREATURE, Filter::ControlledByYou]);

static BURNABLE: Filter = Filter::HasType(TypeSet::CREATURE.union(TypeSet::PLANESWALKER));

card!(
    index = index::SERUM_CORE_CHIMERA,
    oracle_id = "ed54a59b-b24c-4681-b862-fa634fe759fd",
    scryfall_id = "31147651-9a5e-4329-923b-e464f67135e9",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Blue]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Serum-Core Chimera",
        mana_cost = mana!("{2}{U}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::PHYREXIAN, subtypes::creature::CHIMERA],
        power = Some(2),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::SpellCast(&YOUR_NONCREATURE_SPELL),
            &[Effect::AddCounter {
                kind: counters::OIL,
                amount: Amount::Fixed(1)
            }]
        ),
        activated!(
            cost!(RemoveCounterSelf {
                kind: counters::OIL,
                n: 3
            }),
            &[
                Effect::draw(1),
                Effect::PlayerMayPayCostThen {
                    player: PlayerRel::You,
                    cost: &CostPart::Discard(&Filter::NONLAND),
                    effect: &Effect::ReflexiveTrigger {
                        when: ReflexiveWhen::Always,
                        once: true,
                        condition: None,
                        targets: Some(TargetReq::one(TargetSpec::Object(&BURNABLE))),
                        remember: TriggerRemember::None,
                        effects: &[Effect::DealDamage {
                            amount: Amount::Fixed(3),
                            target: TargetSpec::Object(&BURNABLE)
                        }]
                    }
                }
            ],
            timing = ActivationTiming::SorcerySpeed
        ),
    ],
);
