//! Athreos, Shroud-Veiled — {4}{W}{B} — Legendary Enchantment Creature — God
//! Oracle: Indestructible
//! Oracle: As long as your devotion to white and black is less than seven, Athreos isn't a creature.
//! Oracle: At the beginning of your end step, put a coin counter on another target creature.
//! Oracle: Whenever a creature with a coin counter on it dies or is put into exile, return that card to the battlefield under your control.
//! Set: DSC #212 — Duskmourn: House of Horror Commander | Scryfall ID: f50ffa76-f704-4d53-a15c-8316b07c1d12 | Oracle ID: 9aacc1ce-8d0d-4a24-9a15-74635f2f127d
// IMPLEMENTED

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ANOTHER_CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::Another]);
static CREATURE_WITH_A_COIN: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasCounter(counters::COIN)]);

card!(
    index = index::ATHREOS_SHROUD_VEILED,
    oracle_id = "9aacc1ce-8d0d-4a24-9a15-74635f2f127d",
    scryfall_id = "f50ffa76-f704-4d53-a15c-8316b07c1d12",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::INDESTRUCTIBLE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Athreos, Shroud-Veiled",
        mana_cost = mana!("{4}{W}{B}"),
        types = TypeSet::ENCHANTMENT.union(TypeSet::CREATURE),
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::GOD],
        power = Some(4),
        toughness = Some(7),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::RemoveType(TypeSet::CREATURE),
            condition = Some(Condition::Not(&Condition::AmountAtLeast(
                Amount::Devotion {
                    who: PlayerRel::You,
                    colors: ColorSet::from_slice(&[Color::White, Color::Black])
                },
                7
            )))
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::You
            },
            &[Effect::AddCounter {
                kind: counters::COIN,
                amount: Amount::Fixed(1)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&ANOTHER_CREATURE)))
        ),
        triggered!(
            Trigger::DiesOrExiled(&CREATURE_WITH_A_COIN),
            &[Effect::MoveAndModify {
                subject: MoveSubject::Target(TargetSpec::EventObject),
                expected_origin: None,
                blink: false,
                owner_control: false,
                tapped: false,
                face: None,
                counters: None,
                modifiers: &[],
                duration: Duration::Indefinitely,
                attach_source: false,
                when_source_leaves: None
            }]
        ),
    ],
);
