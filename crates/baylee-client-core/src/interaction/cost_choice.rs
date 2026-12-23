//! An additional cost can use the engine's binary answer without making
//! players infer from the printed text what "yes" and "no" will spend.

use baylee_cards_dsl::{AbilityDef, Cost, CostPart, CounterKind, Filter, ManaCost};
use baylee_core::ids::AbilityRef;
use baylee_engine::choice::{Pending, YesNoPrompt};

use crate::{Lang, Phrase};

/// Resolve an engine choice using only the source already present in the
/// seat's question. The ordinal counts Either clauses, not all cost parts.
/// A spell uses ability index zero. If several faces (or ability zero)
/// would give different prices, the question cannot distinguish them.
#[must_use]
pub fn either_cost_branch(source: AbilityRef, index: u8) -> Option<(&'static Cost, &'static Cost)> {
    let def = baylee_cards::by_index(source.card)?;
    let pick = |parts: &[CostPart]| {
        parts
            .iter()
            .filter_map(|part| match part {
                CostPart::Either(a, b) => Some((*a, *b)),
                _ => None,
            })
            .nth(usize::from(index))
    };
    let asked = def.abilities.get(source.index as usize);
    // An activation can be asked this for a cost another ability offers.
    let instead = || {
        let either = asked.filter(|_| index == 0)?;
        baylee_cards_dsl::cost_or_instead(def.abilities, either)
    };
    let ability = match asked {
        Some(
            AbilityDef::Activated { cost, .. }
            | AbilityDef::ActivatedConditional { cost, .. }
            | AbilityDef::ModalActivated { cost, .. },
        ) => pick(cost.parts),
        _ => None,
    };
    if source.index != 0 {
        return ability.or_else(instead);
    }
    let mut candidates = ability.into_iter().chain(
        def.faces
            .iter()
            .filter_map(|face| pick(face.mandatory_additional_costs)),
    );
    let Some(pair) = candidates.next() else {
        return instead();
    };
    candidates.all(|other| other == pair).then_some(pair)
}

const YOUR_PLANESWALKER: Filter = Filter::And(&[Filter::PLANESWALKER, Filter::ControlledByYou]);

enum Label {
    Plain(Phrase),
    Mana(ManaCost),
    Life(u16),
    Reveal(&'static str),
    Blight(u32),
    Crew(u8),
}

impl Label {
    fn of(cost: &Cost) -> Option<Self> {
        use CostPart::{
            Crew, Discard, ExileFromGraveyard, Forage, PayLife, PutCounterOnOther,
            RemoveAnyCounter, RevealFromHand, Sacrifice, TapN,
        };
        if cost.mana != ManaCost::ZERO {
            return cost.parts.is_empty().then_some(Self::Mana(cost.mana));
        }
        // Never omit an unfamiliar filter, condition or component. Both
        // labels fall back together to the original unambiguous ordinals.
        Some(match cost.parts {
            [PayLife(n)] => Self::Life(*n),
            [Sacrifice(filter)] => Self::Plain(sacrifice(filter)?),
            [Discard(filter)] => Self::Plain(discard(filter)?),
            [
                ExileFromGraveyard(Filter::Any),
                ExileFromGraveyard(Filter::Any),
            ] => Self::Plain(Phrase::CostChoiceExileTwo),
            [TapN { filter, count: 1 }] if **filter == Filter::YOUR_ARTIFACT => {
                Self::Plain(Phrase::CostChoiceTapArtifact)
            }
            [Forage] => Self::Plain(Phrase::CostChoiceForage),
            [RevealFromHand(Filter::HasSubtype(id))] => {
                Self::Reveal(baylee_core::generated::subtypes::name(*id)?)
            }
            [
                PutCounterOnOther {
                    filter,
                    kind: CounterKind::M1M1,
                    n,
                },
            ] if **filter == Filter::YOUR_CREATURE => Self::Blight(u32::from(*n)),
            [Crew(power)] => Self::Crew(*power),
            [
                RemoveAnyCounter {
                    count: 1,
                    kind: Some(CounterKind::Loyalty),
                    filter,
                },
            ] if **filter == YOUR_PLANESWALKER => Self::Plain(Phrase::CostChoiceLoyalty),
            _ => return None,
        })
    }

    fn text(&self, lang: Lang) -> String {
        match self {
            Self::Plain(p @ (Phrase::BuybackPriceSacrifice | Phrase::BuybackPriceDiscard)) => {
                p.text_count(lang, 1)
            }
            Self::Plain(p) => p.text(lang).to_owned(),
            Self::Mana(ManaCost::ZERO) => Phrase::CostChoiceMana.fill(lang, &["{0}"]),
            Self::Mana(mana) => Phrase::CostChoiceMana.fill(lang, &[&mana.to_string()]),
            Self::Life(life) => Phrase::BuybackPriceLife.fill(lang, &[&life.to_string()]),
            Self::Reveal(kind) => Phrase::CostChoiceReveal.fill(lang, &[kind]),
            Self::Blight(n) => Phrase::CostChoiceBlight.fill(lang, &[&n.to_string()]),
            Self::Crew(n) => Phrase::CrewWithPower.fill(lang, &[&n.to_string()]),
        }
    }
}

fn discard(filter: &Filter) -> Option<Phrase> {
    if *filter == Filter::Any {
        Some(Phrase::BuybackPriceDiscard)
    } else if *filter == Filter::CREATURE {
        Some(Phrase::OptionDiscardCreature)
    } else if *filter == Filter::NONLAND {
        Some(Phrase::OptionDiscardNonland)
    } else {
        None
    }
}

fn sacrifice(filter: &Filter) -> Option<Phrase> {
    const FOOD: Filter = Filter::HasSubtype(baylee_core::generated::subtypes::artifact::FOOD);
    if *filter == Filter::YOUR_CREATURE {
        return Some(Phrase::CostChoiceCreature);
    }
    if *filter == Filter::YOUR_ARTIFACT {
        return Some(Phrase::CostChoiceArtifact);
    }
    if *filter == Filter::ControlledByYou {
        return Some(Phrase::BuybackPriceSacrifice);
    }
    if *filter == Filter::YOUR_LAND {
        return Some(Phrase::OptionSacrificeLand);
    }
    if *filter == Filter::And(&[FOOD, Filter::ControlledByYou]) {
        return Some(Phrase::OptionSacrificeFood);
    }
    if *filter == Filter::And(&[Filter::NONLAND, Filter::ControlledByYou]) {
        return Some(Phrase::OptionSacrificeNonland);
    }
    if *filter
        == Filter::And(&[
            Filter::NotRemembered,
            Filter::NONLAND,
            Filter::ControlledByYou,
        ])
    {
        return Some(Phrase::OptionSacrificeOtherNonland);
    }
    let Filter::Or([a, b]) = filter else {
        return None;
    };
    let other = if *a == Filter::YOUR_CREATURE {
        b
    } else if *b == Filter::YOUR_CREATURE {
        a
    } else {
        return None;
    };
    if *other == Filter::YOUR_ARTIFACT {
        Some(Phrase::CostChoiceArtifactCreature)
    } else if *other == Filter::And(&[Filter::ENCHANTMENT, Filter::ControlledByYou]) {
        Some(Phrase::CostChoiceCreatureEnchantment)
    } else if *other == Filter::And(&[Filter::PLANESWALKER, Filter::ControlledByYou]) {
        Some(Phrase::CostChoiceCreatureWalker)
    } else {
        None
    }
}

fn labels(pending: &Pending) -> Option<[Label; 2]> {
    let Pending::YesNo {
        prompt: YesNoPrompt::ChooseFirstCostBranch { index },
        source: Some(source),
        ..
    } = pending
    else {
        return None;
    };
    let (a, b) = either_cost_branch(*source, *index)?;
    labels_of(a, b)
}

/// Both complete costs in words, or neither.
fn labels_of(a: &Cost, b: &Cost) -> Option<[Label; 2]> {
    let price = |cost: &Cost| {
        // A cycled card is discarded whichever of the two is paid.
        let parts = cost.parts;
        let parts = parts
            .strip_suffix(&[CostPart::DiscardSelf])
            .unwrap_or(parts);
        if cost.mana == ManaCost::ZERO && parts.is_empty() {
            return Some(Label::Mana(ManaCost::ZERO));
        }
        Label::of(&Cost {
            mana: cost.mana,
            parts,
        })
    };
    Some([price(a)?, price(b)?])
}

pub(super) fn recognised(pending: &Pending) -> bool {
    labels(pending).is_some()
}

/// The two complete button labels, in Yes then No order.
#[must_use]
pub fn cost_choice_labels(pending: &Pending, lang: Lang) -> Option<[String; 2]> {
    Some(labels(pending)?.map(|label| label.text(lang)))
}

/// One price in words, `None` where nothing here names it exactly.
#[must_use]
pub fn cost_words(part: &'static CostPart, lang: Lang) -> Option<String> {
    let label = Label::of(&Cost {
        mana: ManaCost::ZERO,
        parts: std::slice::from_ref(part),
    })?;
    Some(label.text(lang))
}

/// [`cost_words`] of sacrificing a permanent `filter` matches.
#[must_use]
pub fn sacrifice_words(filter: &Filter, lang: Lang) -> Option<String> {
    Some(Label::Plain(sacrifice(filter)?).text(lang))
}

/// A reminder of a printed price, using the same filter names as the
/// decision itself. Never turn a restricted sacrifice into “any permanent”
/// or show an unknown component as a free payment.
#[must_use]
pub fn nonmana_price(lang: Lang, parts: &'static [CostPart]) -> String {
    let label = |parts| {
        Label::of(&Cost {
            mana: ManaCost::ZERO,
            parts,
        })
    };
    if let Some(full) = label(parts) {
        return full.text(lang);
    }
    let mut lines = Vec::new();
    let mut incomplete = false;
    for part in parts {
        let line = match part {
            CostPart::Either(left, right) => Label::of(left)
                .zip(Label::of(right))
                .map(|(a, b)| format!("{} / {}", a.text(lang), b.text(lang))),
            CostPart::DiscardRandom => Some(Phrase::BuybackPriceDiscardRandom.text_count(lang, 1)),
            _ => label(std::slice::from_ref(part)).map(|label| label.text(lang)),
        };
        if let Some(line) = line {
            lines.push(line);
        } else {
            incomplete = true;
        }
    }
    if incomplete {
        lines.push(Phrase::GuideOther.text(lang).to_owned());
    }
    lines.join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::ids::PlayerId;

    #[test]
    fn preview_preserves_filtered_sacrifices_discards_and_unknown_components() {
        let line = nonmana_price(
            Lang::De,
            &[
                CostPart::Sacrifice(&Filter::YOUR_CREATURE),
                CostPart::Discard(&Filter::Any),
                CostPart::PayLife(2),
                CostPart::PayEnergy(1),
            ],
        );
        assert!(line.starts_with("Eine Kreatur opfern"));
        assert!(line.contains(&Phrase::BuybackPriceDiscard.text_count(Lang::De, 1)));
        assert!(line.contains(&Phrase::BuybackPriceLife.fill(Lang::De, &["2"])));
        assert!(line.ends_with(Phrase::GuideOther.text(Lang::De)));
        assert!(nonmana_price(Lang::De, &[]).is_empty());
    }

    fn pending(source: Option<AbilityRef>, index: u8) -> Pending {
        Pending::YesNo {
            player: PlayerId::new(0),
            prompt: YesNoPrompt::ChooseFirstCostBranch { index },
            source,
        }
    }

    /// What another permanent lets a player pay instead stands beside the
    /// printed cost in the same words.
    #[test]
    fn a_cost_paid_instead_is_said_in_full() {
        let sacrifice = Cost {
            mana: ManaCost::ZERO,
            parts: &[CostPart::Sacrifice(&Filter::YOUR_CREATURE)],
        };
        let loyalty = Cost {
            mana: ManaCost::ZERO,
            parts: &[CostPart::RemoveAnyCounter {
                count: 1,
                kind: Some(CounterKind::Loyalty),
                filter: &YOUR_PLANESWALKER,
            }],
        };
        let crew = Cost {
            mana: ManaCost::ZERO,
            parts: &[CostPart::Crew(3)],
        };
        let cycling = |parts| Cost {
            mana: ManaCost::ZERO,
            parts,
        };
        let words = |a: &Cost, b: &Cost| labels_of(a, b).map(|pair| pair.map(|l| l.text(Lang::En)));
        assert_eq!(
            words(&Cost::FREE, &sacrifice),
            Some(["Pay {0}".to_owned(), "Sacrifice a creature".to_owned()])
        );
        let [first, second] = words(&loyalty, &crew).expect("both are known");
        assert!(first.contains("loyalty counter") && second.starts_with("Crew 3"));
        let [first, second] = words(
            &cycling(&[CostPart::DiscardSelf]),
            &cycling(&[CostPart::PayLife(2), CostPart::DiscardSelf]),
        )
        .expect("the discard goes without saying");
        assert_eq!(first, "Pay {0}");
        assert!(second.contains('2'));
    }

    #[test]
    fn eaten_alive_keeps_sacrifice_on_yes_and_the_mana_payment_on_no() {
        let card = baylee_cards::by_oracle_id("d437ecc2-2fd3-4ad3-b23e-217f55e58dae").unwrap();
        let source = Some(AbilityRef::new(card.index, 0));
        let p = pending(source, 0);
        let question = crate::Interaction::new(p.clone(), PlayerId::new(0));
        assert!(matches!(question.prompt(), crate::Prompt::CostChoice));
        for choice in [true, false] {
            assert_eq!(
                question.answer_yes_no(choice),
                Some(baylee_engine::choice::PlayerAction::YesNo(choice))
            );
        }
        let en = cost_choice_labels(&p, Lang::En).unwrap();
        assert_eq!(en, ["Sacrifice a creature", "Pay {3}{B}"]);
        let de = cost_choice_labels(&p, Lang::De).unwrap();
        assert_eq!(de, ["Eine Kreatur opfern", "{3}{B} bezahlen"]);
        assert_eq!(
            nonmana_price(Lang::De, card.faces[0].mandatory_additional_costs),
            de.join(" / ")
        );
        let unknown = pending(None, 0);
        assert!(!recognised(&unknown));
        let fallback = crate::Interaction::new(unknown, PlayerId::new(0));
        assert_eq!(
            fallback
                .prompt()
                .headline(Lang::De, crate::Turn::Mine, None, false),
            Phrase::ChooseFirstCostBranchAsk.text(Lang::De)
        );
        assert!(!recognised(&pending(source, 1)));
        assert!(!recognised(&pending(
            Some(AbilityRef::new(card.index, u32::MAX)),
            0
        )));
    }

    #[test]
    fn every_current_either_spell_has_two_concrete_costs() {
        let mut count = 0;
        for card in baylee_cards::all() {
            for face in card.faces {
                let choices = face
                    .mandatory_additional_costs
                    .iter()
                    .filter(|part| matches!(part, CostPart::Either(..)));
                for (i, _) in choices.enumerate() {
                    let p = pending(
                        Some(AbilityRef::new(card.index, 0)),
                        u8::try_from(i).unwrap(),
                    );
                    let [a, b] = cost_choice_labels(&p, Lang::En)
                        .unwrap_or_else(|| panic!("missing costs for {}", card.oracle_id));
                    assert!(!a.is_empty() && !b.is_empty() && a != b);
                    count += 1;
                }
            }
        }
        assert!(count > 0);
    }

    /// Report 01a26484 named a spell, but the chooser is the activation's
    /// too (`abilities/activation.rs` asks the same question with the
    /// ability's own `AbilityRef`): every activated ability that prints
    /// "A or B" as part of its cost names both halves on its buttons, so no
    /// card falls back to "Pay the first cost option?".
    ///
    /// No activation prints one yet (17.12.2026: every `CostPart::Either` is
    /// a spell's additional cost), so this stands guard for the first that
    /// does.
    #[test]
    fn every_current_either_activation_has_two_concrete_costs() {
        for card in baylee_cards::all() {
            for (at, ability) in card.abilities.iter().enumerate() {
                let parts = match ability {
                    AbilityDef::Activated { cost, .. }
                    | AbilityDef::ActivatedConditional { cost, .. }
                    | AbilityDef::ModalActivated { cost, .. } => cost.parts,
                    _ => continue,
                };
                let choices = parts
                    .iter()
                    .filter(|part| matches!(part, CostPart::Either(..)));
                for (i, _) in choices.enumerate() {
                    let p = pending(
                        Some(AbilityRef::new(card.index, u32::try_from(at).unwrap())),
                        u8::try_from(i).unwrap(),
                    );
                    let [a, b] = cost_choice_labels(&p, Lang::En).unwrap_or_else(|| {
                        panic!("missing costs for {} ability {at}", card.oracle_id)
                    });
                    assert!(!a.is_empty() && !b.is_empty() && a != b);
                }
            }
        }
    }
}
