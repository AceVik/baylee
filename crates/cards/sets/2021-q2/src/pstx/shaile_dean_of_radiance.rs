//! Shaile, Dean of Radiance // Embrose, Dean of Shadow — {1}{W} // {2}{B}{B} — Legendary Creature — Bird Cleric // Legendary Creature — Human Warlock
//! Oracle: Flying, vigilance
//! Oracle: {T}: Put a +1/+1 counter on each creature that entered the battlefield under your control this turn.
//! Oracle: {T}: Put a +1/+1 counter on another target creature, then Embrose deals 2 damage to that creature.
//! Oracle: Whenever a creature you control with a +1/+1 counter on it dies, draw a card.
//! Set: STX #158 — Strixhaven: School of Mages | Scryfall ID: 938cee8f-ac2c-49a5-9ff7-1367d0edfabe | Oracle ID: b0907441-30fe-436a-b29c-585b57eabfc3
//! Face: Shaile, Dean of Radiance — {1}{W} — Legendary Creature — Bird Cleric
//! Face: Embrose, Dean of Shadow — {2}{B}{B} — Legendary Creature — Human Warlock
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_NEW_ONES: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Did(Deed::Arrived(Some(PlayerRel::You)), Since::ThisTurn),
]);
static COUNTED: Filter = Filter::And(&[
    Filter::YOUR_CREATURE,
    Filter::HasCounters(Some(CounterKind::P1P1)),
]);
static ANOTHER_CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::Another]);

card!(
    index = index::SHAILE_DEAN_OF_RADIANCE,
    oracle_id = "b0907441-30fe-436a-b29c-585b57eabfc3",
    scryfall_id = "938cee8f-ac2c-49a5-9ff7-1367d0edfabe",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Black]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Shaile, Dean of Radiance",
            mana_cost = mana!("{1}{W}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::BIRD, subtypes::creature::CLERIC],
            power = Some(1),
            toughness = Some(1),
            keywords = KeywordSet::FLYING.union(KeywordSet::VIGILANCE),
            abilities = &[activated!(
                cost!(TapSelf),
                &[Effect::AddCounterFilter {
                    filter: &YOUR_NEW_ONES,
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(1)
                }]
            ),],
        ),
        face!(
            name = "Embrose, Dean of Shadow",
            mana_cost = mana!("{2}{B}{B}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WARLOCK],
            power = Some(4),
            toughness = Some(4),
            abilities = &[
                activated!(
                    cost!(TapSelf),
                    &[
                        Effect::AddCounter {
                            kind: CounterKind::P1P1,
                            amount: Amount::Fixed(1)
                        },
                        Effect::DealDamage {
                            amount: Amount::Fixed(2),
                            target: TargetSpec::Object(&ANOTHER_CREATURE)
                        }
                    ],
                    target = Some(TargetSpec::Object(&ANOTHER_CREATURE))
                ),
                triggered!(Trigger::Dies(&COUNTED), &[Effect::draw(1)]),
            ],
        ),
    ],
);
