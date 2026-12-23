//! "Second from the top or on the bottom" is asked with the question for "the
//! top or bottom" (`YesNoPrompt::TopOfLibrary`); the object that is resolving
//! tells the two apart.

use baylee_cards_dsl::{AbilityDef, Effect};
use baylee_view::PlayerView;

/// Whether "yes" to `YesNoPrompt::TopOfLibrary` puts the card second from the
/// top instead of on top.
///
/// The resolving object is the top one of the stack (CR 608.1), and the
/// ability it runs is printed on the card its `rules` name.
#[must_use]
pub fn puts_second_from_the_top(view: &PlayerView) -> bool {
    view.stack
        .last()
        .and_then(|object| object.rules)
        .and_then(|rules| baylee_cards::by_index(rules.card))
        .is_some_and(|def| prints_it(def.abilities))
}

/// The question's words when "yes" is second from the top.
#[must_use]
pub fn second_from_the_top_line(
    prompt: &super::Prompt,
    view: &PlayerView,
    lang: crate::Lang,
) -> Option<String> {
    let asks = matches!(
        prompt,
        super::Prompt::YesNo {
            question: baylee_engine::choice::YesNoPrompt::TopOfLibrary { .. },
            ..
        }
    );
    (asks && puts_second_from_the_top(view))
        .then(|| crate::Phrase::SecondFromTopOrBottom.text(lang).to_string())
}

fn prints_it(abilities: &'static [AbilityDef]) -> bool {
    let mut second = false;
    for ability in abilities {
        let (AbilityDef::Spell { effects, .. }
        | AbilityDef::Triggered { effects, .. }
        | AbilityDef::Activated { effects, .. }) = ability
        else {
            continue;
        };
        Effect::walk(effects, &mut 0, &mut |effect| {
            second |= matches!(effect, Effect::OwnerPutsSecondFromTopOrBottom { .. });
        });
    }
    second
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_cards_dsl::prelude::*;

    static SECOND: &[AbilityDef] = &[
        static_ability!(Filter::This, Modifier::CantBlock(&Filter::Any)),
        triggered!(
            Trigger::ETB,
            &[Effect::MayDo {
                effects: &[Effect::OwnerPutsSecondFromTopOrBottom {
                    target: TargetSpec::ThisObject
                }]
            }]
        ),
    ];
    static TOP: &[AbilityDef] = &[spell!(&[Effect::OwnerPutsOnTopOrBottom {
        target: TargetSpec::ThisObject
    }])];

    #[test]
    fn the_resolving_card_says_which_place_yes_means() {
        assert!(prints_it(SECOND), "also inside another instruction");
        assert!(!prints_it(TOP));
        assert_ne!(
            crate::Phrase::SecondFromTopOrBottom.text(crate::Lang::En),
            crate::Phrase::TopOfLibraryOrBottom.text(crate::Lang::En)
        );
    }
}
