//! Fixed printed mana plus one sacrifice. The filter can remain unknown
//! even when the cost is clear. No mana availability is inferred.
use super::{
    AbilityDef, ActivationLimit, ActivationTiming, ActivationZone, CostPart, ManaCost, TypeSet,
    accepts,
};
use baylee_cards::dsl::ActivationX;
use baylee_core::mana::ManaSymbol;

pub(super) fn printed(
    abilities: &[AbilityDef],
    types: TypeSet,
) -> Option<(ManaCost, Option<bool>)> {
    let [
        AbilityDef::Activated {
            cost,
            targets: None,
            second_targets: None,
            third_targets: None,
            timing: ActivationTiming::InstantSpeed,
            mana_ability: false,
            zone: ActivationZone::Battlefield,
            limit: ActivationLimit::Unlimited,
            x_value: ActivationX::Any,
            cost_reduction: None,
            effects: _,
        },
    ] = abilities
    else {
        return None;
    };
    let [CostPart::Sacrifice(filter)] = cost.parts else {
        return None;
    };
    let mana = cost.mana;
    if mana.cmc() == 0
        || !mana.symbols().all(|symbol| {
            matches!(
                symbol,
                ManaSymbol::Generic(1..)
                    | ManaSymbol::Colorless
                    | ManaSymbol::White
                    | ManaSymbol::Blue
                    | ManaSymbol::Black
                    | ManaSymbol::Red
                    | ManaSymbol::Green
            )
        })
    {
        return None;
    }
    Some((mana, accepts(filter, types)))
}

mod tests {
    use super::super::{Filter, front, spends};
    use super::{AbilityDef, ActivationX, CostPart, ManaCost, TypeSet, printed};
    use baylee_core::generated::index::{
        ATTRITION, CORRUPTED_HARVESTER, PHYREXIAN_VAULT, VAMPIRIC_RITES, VISCERA_SEER,
    };

    #[test]
    fn paid_outlets_preserve_the_exact_cost_and_filter_result() {
        for (id, mana) in [
            (CORRUPTED_HARVESTER, ManaCost::parse("{B}")),
            (VAMPIRIC_RITES, ManaCost::parse("{1}{B}")),
        ] {
            let abilities = front(id).unwrap();
            assert_eq!(spends(abilities, TypeSet::CREATURE), None);
            for (types, matched) in [
                (TypeSet::CREATURE, true),
                (TypeSet::CREATURE.union(TypeSet::ARTIFACT), true),
                (TypeSet::ARTIFACT, false),
            ] {
                assert_eq!(printed(abilities, types), Some((mana, Some(matched))));
            }
        }
        for id in [ATTRITION, PHYREXIAN_VAULT, VISCERA_SEER] {
            assert_eq!(printed(front(id).unwrap(), TypeSet::CREATURE), None);
        }
    }

    #[test]
    fn paid_outlets_require_fixed_positive_unambiguous_symbols() {
        let mut ability = front(VAMPIRIC_RITES).unwrap()[0];
        for literal in [
            "", "{0}", "{B}{X}", "{Y}", "{Z}", "{W/U}", "{2/W}", "{W/P}", "{W/U/P}", "{S}",
            "{B}{½}", "{B}{∞}",
        ] {
            let AbilityDef::Activated { cost, .. } = &mut ability else {
                unreachable!()
            };
            cost.mana = ManaCost::parse(literal);
            assert_eq!(printed(&[ability], TypeSet::CREATURE), None, "{literal}");
        }
    }

    #[test]
    fn unknown_filter_keeps_the_cost_but_other_activations_stay_out() {
        let mut ability = front(VAMPIRIC_RITES).unwrap()[0];
        let AbilityDef::Activated { cost, .. } = &mut ability else {
            unreachable!()
        };
        cost.parts = &[CostPart::Sacrifice(&Filter::Kicked)];
        assert_eq!(
            printed(&[ability], TypeSet::CREATURE),
            Some((ManaCost::parse("{1}{B}"), None))
        );
        let mut others = [front(VAMPIRIC_RITES).unwrap()[0]; 3];
        let [
            AbilityDef::Activated { cost, .. },
            AbilityDef::Activated { mana_ability, .. },
            AbilityDef::Activated { x_value, .. },
        ] = &mut others
        else {
            unreachable!()
        };
        cost.parts = &[CostPart::SacrificeSelf];
        *mana_ability = true;
        *x_value = ActivationX::AtLeast(1);
        for other in others {
            assert_eq!(printed(&[other], TypeSet::CREATURE), None);
        }
    }
}
