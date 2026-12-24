//! Printed filters only. Assume one unchanged token under our control,
//! distinct from both other permanents. The death check assumes it actually
//! reached the graveyard. Neither payment nor death is a recorded event here.
use super::{
    AbilityDef, Amount, CardIndex, Cost, CostPart, Effect, Filter, ManaCost, Trigger, TypeSet,
    ZoneSel,
};
use baylee_cards::dsl::{ActivationLimit, ActivationTiming, ActivationZone, TriggerZone};

mod contrast;
mod entry;
mod mana;
mod survey;
pub(crate) use contrast::sacrifice_contrasts;
pub(crate) use survey::report;

/// Unsupported clauses mask the whole expression, even inside a disjunction.
fn accepts(filter: &Filter, types: TypeSet) -> Option<bool> {
    Some(match filter {
        Filter::Any | Filter::ControlledByYou | Filter::Another | Filter::IsToken => true,
        Filter::This => false,
        Filter::HasType(set) => types.intersects(*set),
        Filter::LacksType(set) => !types.intersects(*set),
        Filter::Not(inner) => !accepts(inner, types)?,
        Filter::And(parts) | Filter::Or(parts) if !parts.is_empty() => {
            let all = matches!(filter, Filter::And(_));
            let mut result = all;
            for part in *parts {
                let matched = accepts(part, types)?;
                result = if all {
                    result && matched
                } else {
                    result || matched
                };
            }
            result
        }
        _ => return None,
    })
}

fn spends(abilities: &[AbilityDef], types: TypeSet) -> Option<bool> {
    let [
        AbilityDef::Activated {
            cost,
            targets,
            second_targets,
            third_targets,
            zone: ActivationZone::Battlefield,
            limit: ActivationLimit::Unlimited,
            timing: ActivationTiming::InstantSpeed,
            cost_reduction: None,
            ..
        },
    ] = abilities
    else {
        return None;
    };
    if cost.mana != ManaCost::ZERO {
        return None;
    }
    match cost.parts {
        [CostPart::Sacrifice(filter)]
            if targets.is_none() && second_targets.is_none() && third_targets.is_none() =>
        {
            accepts(filter, types)
        }
        // Even a targeted ability cannot pay its self cost with another object.
        [CostPart::SacrificeSelf] => Some(false),
        _ => None,
    }
}

fn observes(abilities: &[AbilityDef], types: TypeSet) -> Option<bool> {
    let mut matched = None;
    for ability in abilities {
        match ability {
            AbilityDef::Triggered {
                trigger: Trigger::Dies(filter),
                zone: TriggerZone::Battlefield,
                once_per_turn: false,
                condition: None,
                ..
            } if matched.is_none() => matched = Some(accepts(filter, types)?),
            AbilityDef::Triggered {
                trigger: Trigger::EntersBattlefield(_),
                ..
            } => (),
            _ => return None,
        }
    }
    matched
}

fn front(id: CardIndex) -> Option<&'static [AbilityDef]> {
    let def = baylee_cards::by_index(id)?;
    (def.is_fully_read() && def.faces.len() == 1).then(|| def.abilities_for_face(0))
}

fn produced(id: CardIndex) -> Option<TypeSet> {
    let abilities = front(id)?;
    let effects = match abilities {
        [AbilityDef::Triggered { .. }] => return entry::fixed_token(abilities),
        [
            AbilityDef::Spell {
                effects,
                targets: None,
                second_targets: None,
                third_targets: None,
                condition: None,
            },
        ] => *effects,
        [
            AbilityDef::Activated {
                cost,
                effects,
                targets: None,
                second_targets: None,
                third_targets: None,
                zone: ActivationZone::Battlefield,
                limit: ActivationLimit::Unlimited,
                timing: ActivationTiming::InstantSpeed,
                cost_reduction: None,
                ..
            },
        ] if *cost == Cost::TAP => *effects,
        _ => return None,
    };
    let token = match effects {
        [Effect::CreateToken { token }] => token,
        // Test the type of one token. More identical copies do not
        // contribute additional evidence for this combination.
        [
            Effect::CreateTokenN {
                token,
                amount: Amount::Fixed(2..),
            },
        ] if matches!(abilities, [AbilityDef::Spell { .. }]) => token,
        [
            Effect::CreateTokenN {
                token,
                amount:
                    Amount::CountOf {
                        filter: Filter::And([Filter::HasSubtype(kind), Filter::ControlledByYou]),
                        zone: ZoneSel::Battlefield,
                    },
            },
        ] if baylee_cards::by_index(id)?.faces[0].subtypes.contains(kind) => token,
        _ => return None,
    };
    token.back_face.is_none().then_some(token.types)
}

#[derive(Debug, Clone, Copy)]
struct Links {
    creature: bool,
    payment: Option<bool>,
    paid: Option<(ManaCost, Option<bool>)>,
    death: Option<bool>,
}

impl Links {
    fn compatible(self) -> Option<bool> {
        self.compatible_with(self.payment)
    }

    fn compatible_with(self, filter: Option<bool>) -> Option<bool> {
        let payment = filter?;
        let death = self.death?;
        Some(self.creature && payment && death)
    }
}

fn links([source, outlet, observer]: [CardIndex; 3]) -> Option<Links> {
    if source == outlet || source == observer || outlet == observer {
        return None;
    }
    let types = produced(source)?;
    let abilities = front(outlet);
    Some(Links {
        creature: types.contains(TypeSet::CREATURE),
        payment: abilities.and_then(|a| spends(a, types)),
        paid: abilities.and_then(|a| mana::printed(a, types)),
        death: front(observer).and_then(|abilities| observes(abilities, types)),
    })
}

mod tests {
    use super::super::{
        ATOG, BLOOD_ARTIST, DEATH_CULTIST, FOREST, KRENKO_MOB_BOSS, MIDNIGHT_REAPER,
        SOLEMN_SIMULACRUM, STRIKE_IT_RICH, VISCERA_SEER, face,
    };
    use super::{CardIndex, Filter, Links, TypeSet, accepts, links, observes, spends};
    use baylee_core::generated::index::{
        BLOOD_BAIRN, BLOODTHRONE_VAMPIRE, CALL_OF_THE_CONCLAVE, CALL_OF_THE_HERD,
        CHATTER_OF_THE_SQUIRREL, GRISMOLD_THE_DREADSOWER, JOEL_RESOLUTE_SURVIVOR,
        PITILESS_PLUNDERER, VINDICTIVE_VAMPIRE,
    };

    fn compatible(trio: [CardIndex; 3]) -> Option<bool> {
        links(trio).and_then(Links::compatible)
    }

    #[test]
    fn fixed_spell_counts_preserve_token_types_and_mask_conditional_forms() {
        use baylee_core::generated::index::{
            BRASS_S_BOUNTY, INCREASING_DEVOTION, KRENKO_S_COMMAND, MASTER_S_CALL, PIRATE_S_PILLAGE,
            RAISE_THE_ALARM, SCATTER_THE_SEEDS, SERVO_EXHIBITION, SPELL_SWINDLE,
        };
        for spell in [RAISE_THE_ALARM, KRENKO_S_COMMAND, SCATTER_THE_SEEDS] {
            assert_eq!(compatible([spell, BLOOD_BAIRN, BLOOD_ARTIST]), Some(true));
            assert_eq!(compatible([spell, ATOG, BLOOD_ARTIST]), Some(false));
        }
        for spell in [MASTER_S_CALL, SERVO_EXHIBITION] {
            assert_eq!(compatible([spell, BLOOD_BAIRN, BLOOD_ARTIST]), Some(true));
            assert_eq!(compatible([spell, ATOG, BLOOD_ARTIST]), Some(true));
            assert_eq!(compatible([spell, ATOG, MIDNIGHT_REAPER]), Some(false));
        }
        for spell in [
            INCREASING_DEVOTION,
            BRASS_S_BOUNTY,
            SPELL_SWINDLE,
            PIRATE_S_PILLAGE,
        ] {
            assert_eq!(compatible([spell, ATOG, BLOOD_ARTIST]), None);
        }
    }

    #[test]
    fn spell_tokens_match_other_outlets_and_observers() {
        for spell in [
            CALL_OF_THE_CONCLAVE,
            CALL_OF_THE_HERD,
            CHATTER_OF_THE_SQUIRREL,
        ] {
            for outlet in [BLOOD_BAIRN, BLOODTHRONE_VAMPIRE] {
                for observer in [PITILESS_PLUNDERER, VINDICTIVE_VAMPIRE] {
                    assert_eq!(compatible([spell, outlet, observer]), Some(true));
                    assert_eq!(compatible([spell, ATOG, observer]), Some(false));
                    assert_eq!(compatible([STRIKE_IT_RICH, outlet, observer]), Some(false));
                }
                for observer in [GRISMOLD_THE_DREADSOWER, JOEL_RESOLUTE_SURVIVOR] {
                    let partial = links([spell, outlet, observer]).unwrap();
                    assert_eq!(partial.payment, Some(true));
                    assert_eq!(partial.death, None);
                    assert_eq!(partial.compatible(), None);
                }
            }
        }
    }

    #[test]
    fn real_fronts_distinguish_all_four_role_collisions_and_self_payment() {
        let valid = [KRENKO_MOB_BOSS, VISCERA_SEER, BLOOD_ARTIST];
        assert_eq!(compatible(valid), Some(true));
        for (slot, replacement) in [
            (0, STRIKE_IT_RICH),
            (1, ATOG),
            (1, DEATH_CULTIST),
            (2, MIDNIGHT_REAPER),
            (2, SOLEMN_SIMULACRUM),
        ] {
            let mut ids = valid;
            ids[slot] = replacement;
            assert_eq!(compatible(ids), Some(false));
        }
        for slot in 0..3 {
            let mut ids = valid;
            ids[slot] = FOREST;
            assert_eq!(compatible(ids), None);
        }
        assert_eq!(compatible([STRIKE_IT_RICH, ATOG, FOREST]), None);
        assert_eq!(
            compatible([KRENKO_MOB_BOSS, VISCERA_SEER, VISCERA_SEER]),
            None
        );
    }

    #[test]
    fn same_token_must_pass_both_filters() {
        for (types, seer, atog, artist) in [
            (TypeSet::CREATURE, true, false, true),
            (TypeSet::ARTIFACT, false, true, false),
            (TypeSet::CREATURE.union(TypeSet::ARTIFACT), true, true, true),
        ] {
            assert_eq!(spends(face(VISCERA_SEER), types), Some(seer));
            assert_eq!(spends(face(ATOG), types), Some(atog));
            assert_eq!(spends(face(DEATH_CULTIST), types), Some(false));
            assert_eq!(observes(face(BLOOD_ARTIST), types), Some(artist));
            assert_eq!(observes(face(MIDNIGHT_REAPER), types), Some(false));
            assert_eq!(observes(face(SOLEMN_SIMULACRUM), types), Some(false));
        }
    }

    #[test]
    fn unsupported_forms_are_never_negative_labels() {
        for filter in [
            Filter::Or(&[Filter::Another, Filter::Kicked]),
            Filter::And(&[Filter::This, Filter::Kicked]),
            Filter::Not(&Filter::Kicked),
            Filter::Or(&[]),
        ] {
            assert_eq!(accepts(&filter, TypeSet::CREATURE), None);
        }
        assert_eq!(spends(face(FOREST), TypeSet::CREATURE), None);
        assert_eq!(observes(face(FOREST), TypeSet::CREATURE), None);
        let death = face(BLOOD_ARTIST)[0];
        assert_eq!(observes(&[death, death], TypeSet::CREATURE), None);
    }
}
