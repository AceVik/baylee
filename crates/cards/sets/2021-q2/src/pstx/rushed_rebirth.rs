//! Rushed Rebirth — {B}{G} — Instant
//! Oracle: Choose target creature. When that creature dies this turn, search your library for a creature card with lesser mana value, put it onto the battlefield tapped, then shuffle.
//! Set: STX #228 — Strixhaven: School of Mages | Scryfall ID: 07b7c952-5ab7-4546-8369-4d213bf868bf | Oracle ID: 8ee64f9d-54c4-4a75-a8ac-6bb0a060b960
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static NO_CARD: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::CREATURE)]);

card!(
    index = index::RUSHED_REBIRTH,
    oracle_id = "8ee64f9d-54c4-4a75-a8ac-6bb0a060b960",
    scryfall_id = "07b7c952-5ab7-4546-8369-4d213bf868bf",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Rushed Rebirth",
        mana_cost = mana!("{B}{G}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::RegisterDelayedTrigger {
            when: DelayedTriggerWhen::OnTrigger {
                trigger: &Trigger::Dies(&Filter::This),
                watch: TriggerRemember::FirstTarget,
                duration: DelayedDuration::OneShotThisTurn
            },
            condition: None,
            targets: None,
            remember: TriggerRemember::None,
            effects: &[Effect::IfCondition {
                condition: Condition::AmountAtLeast(Amount::EventManaValue, 1),
                then: &[Effect::SearchLibraryOf {
                    library: PlayerRel::You,
                    owner_searches: true,
                    filter: &Filter::CREATURE,
                    mana_value: Some(ManaValueBound {
                        cmp: ManaValueCmp::AtMost,
                        amount: Amount::SaturatingSub {
                            base: &Amount::EventManaValue,
                            subtract: 1
                        }
                    }),
                    finds: &[Find::BATTLEFIELD_TAPPED],
                    optional: false
                }],
                // Nothing has a mana value below 0: the search finds nothing.
                otherwise: &[Effect::SearchLibrary {
                    filter: &NO_CARD,
                    finds: &[Find::BATTLEFIELD_TAPPED],
                    optional: false
                }]
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
