//! Explain an already masked edge without supplying a new interaction label.
use super::super::{CardIndex, card, lord_type, printed_creature};
use anyhow::{Context as _, Result, ensure};
use baylee_cards::dsl::{AbilityDef, CardDef, Modifier};
use baylee_core::types::TypeSet;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Reason {
    NotFound,
    MultiFace,
    NotFullyRead,
    NotCreature,
    Disguise,
    Prototype,
    NoStaticModifyPt,
    MultipleStaticModifyPt,
    UnrecognizedStaticModifyPt,
}

// Use the order of the guards in printed_creature. An unsupported face can
// also be unread, and an unread definition may lack trustworthy types.
fn excluded(def: Option<&CardDef>) -> Option<Reason> {
    let Some(def) = def else {
        return Some(Reason::NotFound);
    };
    let [face] = def.faces else {
        return Some(Reason::MultiFace);
    };
    if !def.is_fully_read() {
        Some(Reason::NotFullyRead)
    } else if !face.types.contains(TypeSet::CREATURE) {
        Some(Reason::NotCreature)
    } else if face.disguise.is_some() {
        Some(Reason::Disguise)
    } else if face.prototype.is_some() {
        Some(Reason::Prototype)
    } else {
        None
    }
}

pub(super) fn unsupported(abilities: &[AbilityDef]) -> Result<Reason> {
    ensure!(!abilities.is_empty(), "a vanilla source is a known miss");
    ensure!(
        lord_type(abilities).is_none(),
        "recognized bonus was masked"
    );
    let adjustments = abilities
        .iter()
        .filter(|a| {
            matches!(a, AbilityDef::Static(sa) if matches!(sa.modifier, Modifier::ModifyPT(..)))
        })
        .count();
    Ok(match adjustments {
        0 => Reason::NoStaticModifyPt,
        1 => Reason::UnrecognizedStaticModifyPt,
        _ => Reason::MultipleStaticModifyPt,
    })
}

pub(super) fn explain(source: CardIndex, recipient: CardIndex) -> Result<Reason> {
    for id in [source, recipient] {
        if printed_creature(id).is_none() {
            return excluded(card(id)).context("unexplained printed creature exclusion");
        }
    }
    unsupported(
        card(source)
            .context("missing printed source")?
            .abilities_for_face(0),
    )
}

mod tests {
    use super::{AbilityDef, CardDef, Reason, Result, card, excluded, explain, unsupported};
    use baylee_cards::dsl::{Condition, FaceDef};
    use baylee_core::generated::index::{
        CRADLE_CLEARCUTTER, ELVISH_VANGUARD, FOREST, LORD_OF_ATLANTIS, NORWOOD_RANGER,
        SHADY_INFORMANT,
    };

    #[test]
    fn census_coverage_printed_exclusions_precede_unsupported_source_effects() -> Result<()> {
        let many = CardDef {
            faces: &[FaceDef::DEFAULT, FaceDef::DEFAULT],
            ..CardDef::DEFAULT
        };
        let unread = CardDef {
            faces: &[FaceDef::DEFAULT],
            ..CardDef::DEFAULT
        };
        assert_eq!(excluded(None), Some(Reason::NotFound));
        assert_eq!(excluded(Some(&many)), Some(Reason::MultiFace));
        assert_eq!(excluded(Some(&unread)), Some(Reason::NotFullyRead));
        for (id, why) in [
            (FOREST, Reason::NotCreature),
            (SHADY_INFORMANT, Reason::Disguise),
            (CRADLE_CLEARCUTTER, Reason::Prototype),
        ] {
            assert_eq!(explain(id, NORWOOD_RANGER)?, why);
            assert_eq!(explain(ELVISH_VANGUARD, id)?, why);
        }
        Ok(())
    }

    #[test]
    fn census_coverage_static_adjustments_only_explain_unknown_sources() -> Result<()> {
        assert!(unsupported(&[]).is_err());
        assert_eq!(
            explain(ELVISH_VANGUARD, NORWOOD_RANGER)?,
            Reason::NoStaticModifyPt
        );
        let abilities = card(LORD_OF_ATLANTIS).unwrap().abilities_for_face(0);
        assert!(unsupported(abilities).is_err());
        let AbilityDef::Static(mut bonus) = abilities[0] else {
            panic!("expected a static bonus")
        };
        bonus.condition = Some(Condition::Revolt);
        let item = AbilityDef::Static(bonus);
        assert_eq!(unsupported(&[item])?, Reason::UnrecognizedStaticModifyPt);
        assert_eq!(unsupported(&[item, item])?, Reason::MultipleStaticModifyPt);
        Ok(())
    }
}
