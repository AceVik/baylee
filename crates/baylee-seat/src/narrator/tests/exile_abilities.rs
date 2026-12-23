//! An ability that is activated from exile is offered to the seat, which is
//! told where the card lies.

use super::*;

#[test]
fn an_ability_of_a_card_in_exile_is_offered_with_its_place() {
    let mut view = ViewBuilder::new(2).build();
    view.exile[0].push(card(90, "Maskwood Nexus"));
    let pending = Pending::Priority {
        player: ME,
        legal: Box::new(LegalActions {
            can_pass: true,
            abilities: vec![(id(90), 1)],
            ..Default::default()
        }),
    };
    let request = request(view, pending, LogTail::default());
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    let line = wake
        .text
        .lines()
        .find(|line| line.trim_start().starts_with("a1") && line.contains("Maskwood Nexus #90"))
        .unwrap_or_else(|| panic!("the ability is offered:\n{}", wake.text));
    assert!(line.contains("exile"), "{line}");
    let answer = wake
        .menu
        .resolve(&Decision {
            ask: Some("q12".into()),
            pick: vec!["a1".into()],
            ..Default::default()
        })
        .unwrap();
    assert!(matches!(
        answer.act,
        Act::Now(PlayerAction::ActivateAbility { source, ability_index: 1 }) if source == id(90)
    ));
}
