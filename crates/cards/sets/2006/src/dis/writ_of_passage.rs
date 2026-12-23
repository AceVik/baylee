//! Writ of Passage — {U} — Enchantment — Aura
//! Oracle: Enchant creature
//! Oracle: Whenever enchanted creature attacks, if its power is 2 or less, it can't be blocked this turn.
//! Oracle: Forecast — {1}{U}, Reveal this card from your hand: Target creature with power 2 or less can't be blocked this turn. (Activate only during your upkeep and only once each turn.)
//! Set: DIS #37 — Dissension | Scryfall ID: abd58eee-1108-49be-9ae7-da179fb081c2 | Oracle ID: 1ea7f839-e3b8-4aff-b850-c0a98b06ae14
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SMALL: Filter = Filter::And(&[Filter::CREATURE, Filter::PowerAtMost(2)]);

card!(
    index = index::WRIT_OF_PASSAGE,
    oracle_id = "1ea7f839-e3b8-4aff-b850-c0a98b06ae14",
    scryfall_id = "abd58eee-1108-49be-9ae7-da179fb081c2",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Writ of Passage",
        mana_cost = mana!("{U}"),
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
            Trigger::Attacks(&Filter::AttachedToBySource),
            &[Effect::ModifyAttached {
                modifier: Modifier::AddKeyword(KeywordSet::UNBLOCKABLE),
                duration: Duration::UntilEndOfTurn
            }],
            condition = Some(Condition::AttachedMatches(&SMALL))
        ),
        // Forecast (CR 702.57a).
        activated!(
            cost!("{1}{U}", RevealSelfFromHand),
            &[Effect::PumpTarget {
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::UNBLOCKABLE,
                duration: Duration::UntilEndOfTurn
            }],
            target = Some(TargetSpec::Object(&SMALL)),
            zone = ActivationZone::Hand,
            limit = ActivationLimit::PerTurn(1),
            condition = Some(Condition::All(&[
                Condition::YourTurn,
                Condition::DuringStep(StepKind::Upkeep)
            ]))
        ),
    ],
);
