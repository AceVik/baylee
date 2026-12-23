//! "Target creature you control deals damage equal to its power to any other
//! target. Then sacrifice it."

use super::{read, refused};

fn burn(other: &str) -> String {
    format!(
        "Name:Test Burn\nManaCost:R\nTypes:Sorcery\n\
         A:SP$ TargetOnly | ValidTgts$ Creature.YouCtrl | RememberObjects$ ThisTargetedCard \
         | SubAbility$ Hit\n\
         SVar:Hit:DB$ DealDamage | {other} | DamageSource$ ParentTarget | NumDmg$ X \
         | SubAbility$ Sac\n\
         SVar:Sac:DB$ SacrificeAll | Defined$ Remembered | SubAbility$ End\n\
         SVar:End:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:ParentTargeted$CardPower"
    )
}

#[test]
fn a_creature_hits_any_other_target_and_is_sacrificed() {
    for other in [
        "ValidTgts$ Any | TargetUnique$ True",
        "ValidTgts$ Any.NotDefinedParentTarget,Player",
    ] {
        let text = read(&burn(other)).abilities.join("\n");
        for part in [
            "Effect::DamageEqualToPower { dealer: TargetSlot::First, to: TargetSlot::Second }",
            "Effect::RememberTargetsThen { then: &[Effect::SacrificeAll { filter: \
             &Filter::IsRemembered }] }",
            "second_targets = Some(TargetReq::one(TargetSpec::AnyTarget)\
             .with_constraint(TargetConstraint::DistinctFromPriorTargetGroups))",
        ] {
            assert!(text.contains(part), "{part} in {text}");
        }
    }
}

/// "Any target" may be the creature itself, and a creature nobody kept is not
/// the one sacrificed.
#[test]
fn what_is_kept_and_kept_apart_is_said() {
    let any = read(&burn("ValidTgts$ Any")).abilities.join("\n");
    assert!(!any.contains("DistinctFromPriorTargetGroups"), "{any}");
    let forgets = burn("ValidTgts$ Any").replace(" | RememberObjects$ ThisTargetedCard", "");
    assert!(refused(&forgets));
}
