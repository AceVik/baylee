//! Glimmervoid Basin — (no cost) — Plane
//! Oracle: Whenever a player casts an instant or sorcery spell with a single target, that player copies that spell for each other spell, permanent, card not on the battlefield, and/or player the spell could target. Each copy targets a different one of them.
//! Oracle: Whenever chaos ensues, choose target creature. Each player except that creature's controller creates a token that's a copy of that creature.
//! Set: MOC #143 — March of the Machine Commander | Scryfall ID: a075316c-eb94-46a5-98f2-061b1674186f | Oracle ID: 43a23de7-0738-4b03-b87d-5a7d1144825c
// NOT SUPPORTED: The cast trigger needs a copy for each other legal target
// in the caster's chosen stack order (CR 707.10d).

use baylee_cards_dsl::prelude::*;

card!(
    index = index::GLIMMERVOID_BASIN,
    oracle_id = "43a23de7-0738-4b03-b87d-5a7d1144825c",
    scryfall_id = "a075316c-eb94-46a5-98f2-061b1674186f",
    coverage = Coverage::Partial(
        "Cannot copy a spell for every other legal target in the caster’s chosen order."
    ),
    faces = &[face!(
        name = "Glimmervoid Basin",
        types = TypeSet::PLANE,
        castable_from_hand = false,
    ),],
    abilities = &[triggered!(
        Trigger::ChaosEnsues,
        &[Effect::RememberTargetsThen {
            then: &[Effect::ForEachPlayer {
                players: PlayerRel::EachPlayer,
                effects: &[Effect::IfCondition {
                    condition: Condition::RememberedMatches(&Filter::ControlledBy(
                        PlayerRel::EventPlayer
                    )),
                    then: &[],
                    otherwise: &[Effect::CreateTokenCopy {
                        target: TargetSpec::Object(&Filter::CREATURE),
                        controller: PlayerRel::EventPlayer,
                        amount: Amount::Fixed(1),
                        mods: &[],
                        tapped: false,
                        attacking: false,
                        haste_until_eot: false,
                        cleanup: CopyCleanup::None,
                    }],
                }],
            }],
        }],
        zone = TriggerZone::Command,
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    )],
);
