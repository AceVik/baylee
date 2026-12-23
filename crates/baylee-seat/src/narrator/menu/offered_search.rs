//! The words of "you may search your library".

use baylee_cards_dsl::Effect;
use baylee_core::ids::AbilityRef;
use baylee_engine::engine::ability_effects;

/// The question, the yes and the no where the only thing the ability offers
/// is a search of a library. The no says what it is: who declines has not
/// searched, which is not the same as a search that finds nothing.
///
/// The question names its ability and not which of its "you may"s is asked, so
/// an ability that offers anything else beside the search gets the plain words.
/// The ability is read as the current rules have it: the view does not tell a
/// seat the revision, and below revision 6 a search now offered asked nothing.
pub(super) fn words(source: Option<AbilityRef>) -> Option<(String, String, String)> {
    let source = source?;
    let ability = baylee_cards::by_index(source.card)?
        .abilities
        .get(usize::try_from(source.index).ok()?)?;
    let mut searches = 0_usize;
    let mut others = 0_usize;
    Effect::walk(
        ability_effects(ability, None),
        &mut 0,
        &mut |effect| match effect {
            Effect::OptionalBasicLandSearchFor { .. } => searches += 1,
            Effect::MayDo { effects } | Effect::MayDoFor { effects, .. } => match *effects {
                [Effect::SearchLibrary { .. } | Effect::SearchLibraryOf { .. }] => searches += 1,
                _ => others += 1,
            },
            Effect::MayDoOnceEachTurn { .. }
            | Effect::RepeatProcess { optional: true, .. }
            | Effect::RepeatProcessFor { .. } => others += 1,
            _ => {}
        },
    );
    (searches > 0 && others == 0).then(|| {
        (
            "Search the library, as the ability says you may? (No means you have not searched: \
             you see none of it and it is not shuffled.)"
                .into(),
            "search the library".into(),
            "don't search".into(),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::words;
    use baylee_core::generated::index;
    use baylee_core::ids::{AbilityRef, CardIndex};

    fn asked(card: CardIndex, index: u32) -> Option<(String, String, String)> {
        words(Some(AbilityRef { card, index }))
    }

    #[test]
    fn a_may_that_is_a_search_says_what_declining_it_is() {
        let (question, _, no) = asked(index::SOLEMN_SIMULACRUM, 0).expect("the enters trigger");
        assert!(question.contains("not shuffled"), "{question}");
        assert_eq!(no, "don't search");
        // Path to Exile's effect asks the same.
        assert!(asked(index::PATH_TO_EXILE, 0).is_some());
        // "You may draw a card" is another question.
        assert!(asked(index::SOLEMN_SIMULACRUM, 1).is_none());
        assert!(words(None).is_none());
    }
}
