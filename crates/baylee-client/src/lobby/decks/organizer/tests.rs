use super::*;
use baylee_client_core::prefs::DeckPlayStats;

#[test]
fn smart_collections_reclassify_when_results_or_legality_change() {
    let mut prefs = Preferences::default();
    let mut deck = DeckSummary {
        id: "x".into(),
        ..default()
    };
    assert!(Group::Unplayed.accepts(&deck, &prefs));
    assert!(Group::Unfiled.accepts(&deck, &prefs));
    prefs.deck_stats.insert(
        "x".into(),
        DeckPlayStats {
            games_played: 4,
            wins: 3,
            ..default()
        },
    );
    prefs.edit_labels("x", |l| {
        l.folder = "Open".into();
        l.tags = vec!["Cats".into()];
    });
    assert!(!Group::Unplayed.accepts(&deck, &prefs));
    assert!(Group::Winning.accepts(&deck, &prefs));
    assert!(!Group::Unfiled.accepts(&deck, &prefs));
    assert!(Group::Folder("OPEN".into()).accepts(&deck, &prefs));
    assert!(Group::Tag("cats".into()).accepts(&deck, &prefs));
    deck.legality.standing = "illegal".into();
    assert!(Group::Check.accepts(&deck, &prefs));
}

#[test]
fn moving_a_deck_uses_its_id_even_if_a_background_refresh_changes_the_order() {
    let mut state = LobbyState::default();
    state.read_book(Chapter::Decks);
    state.lobby.apply(LobbyEvent::LoggedIn {
        token: "test".into(),
        username: None,
    });
    let deck = |id: &str| DeckSummary {
        id: id.into(),
        ..default()
    };
    state
        .lobby
        .apply(LobbyEvent::Decks(vec![deck("a"), deck("b")]));
    let mut prefs = crate::prefs::Prefs::default();
    Action::File(0).handle(&mut state, &mut prefs);
    state.lobby.set_field(Field::DeckFolder, "League");
    state.lobby.set_field(Field::DeckTags, "#Cats, dogs");
    state
        .lobby
        .apply(LobbyEvent::Decks(vec![deck("b"), deck("a")]));
    Action::Save.handle(&mut state, &mut prefs);
    assert_eq!(prefs.all().deck_labels["a"].tags, ["Cats", "dogs"]);
    assert!(!prefs.all().deck_labels.contains_key("b"));
    assert_eq!(state.lobby.field(Field::DeckTags), "");
    assert!(state.decks.filing.editing.is_none());
}

#[test]
fn filing_a_deck_by_drop_keeps_its_tags_and_ignores_smart_collections() {
    let mut state = LobbyState::default();
    state.lobby.apply(LobbyEvent::LoggedIn {
        token: "test".into(),
        username: None,
    });
    state.read_book(Chapter::Decks);
    state.lobby.apply(LobbyEvent::Decks(vec![
        DeckSummary {
            id: "a".into(),
            ..default()
        },
        DeckSummary {
            id: "b".into(),
            ..default()
        },
    ]));
    let mut prefs = crate::prefs::Prefs::default();
    prefs
        .edit()
        .edit_labels("a", |l| l.tags = vec!["Cats".into()]);
    prefs
        .edit()
        .edit_labels("b", |l| l.folder = "League".into());
    let folder = groups(&state, prefs.all())
        .iter()
        .position(|(g, _)| matches!(g, Group::Folder(_)))
        .unwrap();
    Action::Into(0, folder).handle(&mut state, &mut prefs);
    Action::Into(0, 1).handle(&mut state, &mut prefs);
    assert_eq!(prefs.all().deck_labels["a"].tags, ["Cats"]);
    assert_eq!(prefs.all().deck_labels["a"].folder, "League");
}
