//! A price counted in mana symbols (Baron Helmut Zemo): the question states no
//! sum, so the seat is told what is wanted and what each card brings.

use super::carbon_b4::told;
use super::*;
use baylee_core::generated::index;
use baylee_engine::choice::ChoicePrompt;
use baylee_engine::engine::DecisionNote;

#[test]
fn a_price_in_symbols_says_how_many_each_card_brings() {
    let (mut view, log) = board();
    view.graveyards[0] = vec![card(300, "Griselbrand"), card(301, "Walking Corpse")];
    let options: Vec<_> = view.graveyards[0].iter().map(|o| o.id).collect();
    let mut asked = request(
        view,
        Pending::ChooseCards {
            player: ME,
            options,
            min: 1,
            max: 2,
            prompt: ChoicePrompt::CostExile,
            total: None,
        },
        log,
    );
    assert!(!told(&asked).contains("mana symbols among"), "no note");
    asked.note = Some(DecisionNote {
        printed: Some((index::BARON_HELMUT_ZEMO, 0)),
        ability: Some(1),
        ..DecisionNote::default()
    });
    let text = told(&asked);
    for said in [
        "must have 15 or more black mana symbols among their mana costs",
        "more is allowed",
        "Griselbrand #300 4",
        "Walking Corpse #301 1",
    ] {
        assert!(text.contains(said), "{said} is missing in:\n{text}");
    }
    assert!(!text.contains("you chose for it before"), "{text}");

    // A short answer was given already: its card is not offered again.
    let mut given = card(302, "Griselbrand");
    given.colors = baylee_core::color::ColorSet::from_slice(&[baylee_core::color::Color::Black]);
    asked.view.graveyards[0].push(given);
    let text = told(&asked);
    assert!(
        text.contains("The cards you chose for it before have 4 of them"),
        "{text}"
    );
}
