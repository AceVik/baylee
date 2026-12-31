use super::*;
#[test]
fn shown_hands_are_browsable_but_do_not_grant_control_and_disappear_when_hidden() {
    let other = PlayerId::new(1);
    let mut view = ViewBuilder::new(2).build();
    view.shared_hands.push(baylee_view::SharedHand {
        player: other,
        public: true,
        cards: ViewBuilder::new(2)
            .with_hand(vec![("Shown Forest", 1, 20), ("Shown Bear", 2, 21)])
            .build()
            .hand,
    });
    let mut browser = Browser::new();
    let zone = BrowseZone::ShownHand(other);
    browser.open_at(zone);
    assert_eq!(zone.count_in(&view), 2);
    assert!(browser.zones(&view).contains(&zone));
    let rows = browser.rows(&view, None, Names::projected());
    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter()
            .all(|row| row.zone == zone && !row.standing.selectable)
    );
    assert_eq!(crate::decision::known_cards(&view).count(), 2);
    assert!(
        crate::decision::hand(&view).is_empty(),
        "visibility grants no control"
    );
    browser.toggle_compare();
    for row in &rows {
        browser.compare_card(&view, row.id);
    }
    assert!(browser.compares());
    browser.set_filter("Bear");
    assert_eq!(
        browser.rows(&view, None, Names::projected())[0].name,
        "Shown Bear"
    );
    view.shared_hands.clear();
    browser.saw_reveal(&view);
    assert!(browser.compared().is_empty());
    assert!(!browser.zones(&view).contains(&zone));
    assert!(browser.rows(&view, None, Names::projected()).is_empty());
    assert_eq!(crate::decision::known_cards(&view).count(), 0);
}

#[test]
fn shown_hand_search_matches_the_displayed_language_and_the_original_name() {
    let mut view = ViewBuilder::new(2).build();
    view.shared_hands.push(baylee_view::SharedHand {
        player: PlayerId::new(1),
        public: true,
        cards: ViewBuilder::new(2)
            .with_hand(vec![("Forest", 1, 20)])
            .build()
            .hand,
    });
    let translated = |_: &baylee_view::HandObject| Some("Wald".to_string());
    let names = Names {
        hand: &translated,
        ..Names::projected()
    };
    let mut browser = Browser::new();
    for needle in ["Wald", "Forest"] {
        browser.set_filter(needle);
        let rows = browser.rows(&view, None, names);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].name, "Wald");
    }
}

/// A shown hand names its cards to this seat, so its rows answer as a pile's.
#[test]
fn a_shown_hand_answers_what_the_table_says_of_the_cards_it_names() {
    use baylee_cardtext::{CardLine, PoolFactsBody, PoolSet};
    let mut view = ViewBuilder::new(2).build();
    view.shared_hands.push(baylee_view::SharedHand {
        player: PlayerId::new(1),
        public: true,
        cards: ViewBuilder::new(2)
            .with_hand(vec![("Forest", 1, 20)])
            .build()
            .hand,
    });
    let facts: crate::cardquery::PoolFacts = PoolFactsBody::assemble(
        vec![PoolSet {
            code: "m21".to_string(),
            name: "M21".to_string(),
        }],
        vec![CardLine {
            index: view.shared_hands[0].cards[0].card.index.get(),
            legalities: [("modern".to_string(), "legal".to_string())].into(),
            printed: vec![("m21".to_string(), "rare".to_string())],
        }],
    )
    .into();
    let names = Names {
        facts: Some(&facts),
        ..Names::projected()
    };
    let mut browser = Browser::new();
    for (line, rows) in [("r:rare s:m21", 1), ("f:modern", 1), ("r:common", 0)] {
        browser.set_filter(line);
        assert_eq!(browser.rows(&view, None, names).len(), rows, "`{line}`");
    }
    browser.set_filter("r:rare");
    assert!(browser.rows(&view, None, Names::projected()).is_empty());
}
