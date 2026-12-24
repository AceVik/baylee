//! One unconditional trigger on the source's own entry. Only the printed
//! type of one of the identical tokens is used for the two other filters.
use super::{AbilityDef, Amount, Effect, Filter, Trigger, TriggerZone, TypeSet};

pub(super) fn fixed_token(abilities: &[AbilityDef]) -> Option<TypeSet> {
    let [
        AbilityDef::Triggered {
            trigger: Trigger::EntersBattlefield(Filter::This),
            zone: TriggerZone::Battlefield,
            effects,
            targets: None,
            second_targets: None,
            third_targets: None,
            once_per_turn: false,
            condition: None,
            resolves_if_targets_illegal: false,
        },
    ] = abilities
    else {
        return None;
    };
    let [
        Effect::CreateToken { token }
        | Effect::CreateTokenN {
            token,
            amount: Amount::Fixed(1..),
        },
    ] = *effects
    else {
        return None;
    };
    token.back_face.is_none().then_some(token.types)
}

mod tests {
    use super::super::{Links, links, produced};
    use super::TypeSet;
    use baylee_core::generated::index::{
        ATOG, AVIATION_PIONEER, BLOOD_ARTIST, ELFSWORN_GIANT, EVANGEL_OF_HELIOD,
        EXPERIMENTAL_AVIATOR, GOBLIN_INSTIGATOR, HUNTED_DRAGON, MIDNIGHT_REAPER, MYR_SIRE,
        PRIZED_STATUE, REDCAP_THIEF, SAILOR_OF_MEANS, VISCERA_SEER, WAKEDANCER,
        WEAPONCRAFT_ENTHUSIAST, WHIRLER_ROGUE, WOLFBRIAR_ELEMENTAL,
    };

    #[test]
    fn one_or_more_thopters_are_both_artifacts_and_creatures() {
        for source in [AVIATION_PIONEER, EXPERIMENTAL_AVIATOR] {
            assert_eq!(
                produced(source),
                Some(TypeSet::CREATURE.union(TypeSet::ARTIFACT))
            );
            for outlet in [ATOG, VISCERA_SEER] {
                assert_eq!(
                    links([source, outlet, BLOOD_ARTIST]).and_then(Links::compatible),
                    Some(true)
                );
                assert_eq!(
                    links([source, outlet, MIDNIGHT_REAPER]).and_then(Links::compatible),
                    Some(false)
                );
            }
        }
    }

    #[test]
    fn entering_creatures_can_make_noncreature_tokens() {
        for source in [REDCAP_THIEF, SAILOR_OF_MEANS] {
            assert_eq!(produced(source), Some(TypeSet::ARTIFACT));
            let treasure = links([source, ATOG, BLOOD_ARTIST]).unwrap();
            assert_eq!(treasure.payment, Some(true));
            assert_eq!(treasure.death, Some(false));
            assert_eq!(treasure.compatible(), Some(false));
        }
        assert_eq!(produced(GOBLIN_INSTIGATOR), Some(TypeSet::CREATURE));
        assert_eq!(
            links([GOBLIN_INSTIGATOR, ATOG, BLOOD_ARTIST]).and_then(Links::compatible),
            Some(false)
        );
        assert_eq!(
            links([GOBLIN_INSTIGATOR, VISCERA_SEER, BLOOD_ARTIST]).and_then(Links::compatible),
            Some(true)
        );
    }

    #[test]
    fn other_events_conditions_counts_and_choices_remain_unknown() {
        for source in [
            WAKEDANCER,
            ELFSWORN_GIANT,
            WOLFBRIAR_ELEMENTAL,
            EVANGEL_OF_HELIOD,
            HUNTED_DRAGON,
            MYR_SIRE,
            PRIZED_STATUE,
            WEAPONCRAFT_ENTHUSIAST,
            WHIRLER_ROGUE,
        ] {
            assert_eq!(produced(source), None, "{source:?}");
            assert!(links([source, VISCERA_SEER, BLOOD_ARTIST]).is_none());
        }
    }
}
