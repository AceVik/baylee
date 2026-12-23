//! Yenna, Redtooth Regent — {2}{G}{W} — Legendary Creature — Elf Noble
//! Oracle: {2}, {T}: Choose target enchantment you control that doesn't have the same name as another permanent you control. Create a token that's a copy of it, except it isn't legendary. If the token is an Aura, untap Yenna, then scry 2. Activate only as a sorcery.
//! Set: WOE #219 — Wilds of Eldraine | Scryfall ID: e635d461-254a-434e-8e5d-dea61dd8ca4f | Oracle ID: 0adede77-5181-4190-8066-4797cefe0189
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "Target enchantment you control that doesn't have the same name as another
/// permanent you control."
static ONE_OF_A_KIND: Filter = Filter::And(&[
    Filter::ENCHANTMENT,
    Filter::ControlledByYou,
    Filter::Not(&Filter::Shares(
        Shared::Name,
        SharedWith::AnotherPermanent(&Filter::ControlledByYou),
    )),
]);
static AN_AURA: Filter = Filter::HasSubtype(subtypes::enchantment::AURA);

card!(
    index = index::YENNA_REDTOOTH_REGENT,
    oracle_id = "0adede77-5181-4190-8066-4797cefe0189",
    scryfall_id = "e635d461-254a-434e-8e5d-dea61dd8ca4f",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Yenna, Redtooth Regent",
        mana_cost = mana!("{2}{G}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ELF, subtypes::creature::NOBLE],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[activated!(
        cost!("{2}", TapSelf),
        &[Effect::CaptureAffected {
            first: &[Effect::CreateTokenCopy {
                target: TargetSpec::Object(&ONE_OF_A_KIND),
                controller: PlayerRel::You,
                amount: Amount::Fixed(1),
                mods: &[CopyMod::RemoveSupertype(SupertypeSet::LEGENDARY)],
                tapped: false,
                attacking: false,
                haste_until_eot: false,
                cleanup: CopyCleanup::None
            }],
            then: &[Effect::IfCondition {
                condition: Condition::RememberedMatches(&AN_AURA),
                then: &[
                    Effect::UntapSelf,
                    Effect::Scry {
                        amount: Amount::Fixed(2)
                    }
                ],
                otherwise: &[]
            }]
        }],
        target = Some(TargetSpec::Object(&ONE_OF_A_KIND)),
        timing = ActivationTiming::SorcerySpeed
    ),],
);
