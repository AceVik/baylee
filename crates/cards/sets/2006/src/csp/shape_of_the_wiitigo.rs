//! Shape of the Wiitigo — {3}{G}{G}{G} — Enchantment — Aura
//! Oracle: Enchant creature
//! Oracle: When this Aura enters, put six +1/+1 counters on enchanted creature.
//! Oracle: At the beginning of your upkeep, put a +1/+1 counter on enchanted creature if it attacked or blocked since your last upkeep. Otherwise, remove a +1/+1 counter from it.
//! Set: CSP #120 — Coldsnap | Scryfall ID: 5436d55d-d2d0-4f22-b399-93f1d48e080f | Oracle ID: 16950554-0e39-4705-aab4-7a8734771844
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static IT_FOUGHT: Filter = Filter::Did(Deed::AttackedOrBlocked, Since::YourLastUpkeep);

card!(
    index = index::SHAPE_OF_THE_WIITIGO,
    oracle_id = "16950554-0e39-4705-aab4-7a8734771844",
    scryfall_id = "5436d55d-d2d0-4f22-b399-93f1d48e080f",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Shape of the Wiitigo",
        mana_cost = mana!("{3}{G}{G}{G}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::CREATURE)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        triggered!(
            Trigger::ETB,
            &[Effect::AddCounterFilter {
                filter: &Filter::AttachedToBySource,
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(6)
            }]
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::IfCondition {
                condition: Condition::AttachedMatches(&IT_FOUGHT),
                then: &[Effect::AddCounterFilter {
                    filter: &Filter::AttachedToBySource,
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(1)
                }],
                otherwise: &[Effect::RemoveCounters {
                    subject: RemoveCounterSubject::Attached,
                    kind: Some(CounterKind::P1P1),
                    count: RemoveCounterCount::Exact(Amount::Fixed(1))
                }]
            }]
        ),
    ],
);
