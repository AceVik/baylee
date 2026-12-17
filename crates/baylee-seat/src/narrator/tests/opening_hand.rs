//! Gemstone Caverns' opening-hand offer (CR 103.6a, report 01a27940), as
//! the seat is asked it: the engine's plain yes-or-no, whose source is the
//! card's rule, said with what yes does and what it costs.

use super::*;
use baylee_cards_dsl::{AbilityDef, ReplacementRule};
use baylee_core::ids::AbilityRef;
use baylee_engine::choice::YesNoPrompt;
use baylee_view::LogTail;

fn told(source: Option<AbilityRef>) -> (String, Vec<String>) {
    let view = ViewBuilder::new(2).build();
    let pending = Pending::YesNo {
        player: ME,
        prompt: YesNoPrompt::Generic,
        source,
    };
    let request = request(view, pending, LogTail::default());
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    let labels = wake
        .menu
        .offered()
        .iter()
        .map(|o| o.text.clone())
        .collect();
    (wake.text, labels)
}

#[test]
fn gemstone_caverns_offer_names_the_luck_counter_and_the_exiled_card() {
    let card = baylee_cards::by_oracle_id("c0adbddc-b070-4c5f-afe0-0474c72a9251").unwrap();
    let at = card
        .abilities_for_face(0)
        .iter()
        .position(|a| {
            matches!(
                a,
                AbilityDef::Replacement(
                    ReplacementRule::OpeningHandBattlefieldWithLuckCounterExilingHandCard
                )
            )
        })
        .unwrap();
    let (text, labels) = told(Some(AbilityRef::new(
        card.index,
        u32::try_from(at).unwrap(),
    )));
    assert!(text.contains("Gemstone Caverns"), "{text}");
    assert!(text.contains("luck counter"), "{text}");
    assert!(text.contains("exile a card from your hand"), "{text}");
    assert!(!text.contains("Yes or no?"), "{text}");
    assert!(
        labels.iter().any(|l| l.contains("exile a card")),
        "{labels:?}"
    );
    // Any other plain question stays one.
    let (text, _) = told(None);
    assert!(text.contains("Yes or no?"), "{text}");
}
