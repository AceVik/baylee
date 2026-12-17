//! Grimgrin, Corpse-Born as rules revision 2 holds it: its +1/+1 counter line
//! followed the ability's target instead of going on the card itself. The
//! reader has written the source since Nurturing Pixie's rule (06.12.2026);
//! this file was not regenerated until the full run of 17.12.2026. Fixed in
//! revision 3 (`COMPAT(rules_revision 3)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COST1: Filter = Filter::And(&[Filter::CREATURE, Filter::Another, Filter::ControlledByYou]);

static TARGET2: Filter = Filter::And(&[Filter::CREATURE, Filter::ControlledByDefendingPlayer]);

card!(
    index = index::GRIMGRIN_CORPSE_BORN,
    oracle_id = "a2aa2c8f-7058-4020-9881-663b104ea051",
    scryfall_id = "3c257fe6-1038-4167-ae78-90309974b925",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Grimgrin, Corpse-Born",
        mana_cost = mana!("{3}{U}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ZOMBIE, subtypes::creature::WARRIOR],
        power = Some(5),
        toughness = Some(5),
        enter_modifiers = &[EnterModifier::Tapped],
    ),],
    abilities = &[
        static_ability!(Filter::This, Modifier::DoesNotUntap),
        activated!(
            cost!(Sacrifice(&COST1)),
            &[
                Effect::UntapSelf,
                Effect::AddCounter {
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(1)
                }
            ]
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[
                Effect::destroy(TargetSpec::Object(&TARGET2)),
                Effect::AddCounter {
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(1)
                }
            ],
            targets = Some(TargetReq::one(TargetSpec::Object(&TARGET2)))
        ),
    ],
);
