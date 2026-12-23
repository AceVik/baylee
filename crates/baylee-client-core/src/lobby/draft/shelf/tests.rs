use super::*;

fn answer() -> Vec<u8> {
    serde_json::to_vec(&draft_sets(|_| true)).unwrap()
}

#[test]
fn a_gateway_with_a_list_opens_real_boosters_and_an_older_one_what_it_knows() {
    let mut shelf = SetShelf::default();
    assert!(shelf.is_empty());
    assert!(shelf.answered(&answer()));
    let dark = shelf.get("DRK").unwrap().clone();
    assert!(shelf.real(&dark));
    let booster = DraftSource::Booster { set: "DRK".into() };
    assert_eq!(shelf.source(&dark), Some(booster));
    let [real, unfinished] = shelf.search("");
    assert!(real.iter().any(|set| set.code == "DRK"));
    assert!(real.iter().all(|set| set.missing == 0));
    assert!(unfinished.iter().all(|set| set.missing > 0));

    shelf.older_gateway();
    let edition = DraftSource::Edition { set: "DRK".into() };
    assert_eq!(shelf.source(&dark), Some(edition));
    for set in shelf.search("").iter().flatten() {
        let source = shelf.source(set).unwrap();
        assert!(!matches!(source, DraftSource::Booster { .. }), "{source:?}");
    }
}

#[test]
fn search_takes_words_of_the_name_the_code_and_the_year() {
    let mut shelf = SetShelf::default();
    assert!(shelf.answered(&answer()));
    let codes = |query: &str| {
        let found = shelf.search(query);
        found
            .iter()
            .flatten()
            .map(|set| set.code.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(codes("the dark"), ["DRK"]);
    assert_eq!(codes("drk"), ["DRK"]);
    assert_eq!(codes("1994 empires"), ["FEM"]);
    assert!(codes("no such set").is_empty());
}

#[test]
fn an_answer_out_of_bounds_changes_nothing() {
    let mut shelf = SetShelf::default();
    assert!(shelf.answered(&answer()));
    let have = shelf.sets.len();
    let mut long = draft_sets(|_| true);
    long.sets[0].name = "x".repeat(MAX_NAME + 1);
    assert!(!shelf.answered(&serde_json::to_vec(&long).unwrap()));
    let mut path = draft_sets(|_| true);
    path.sets[0].code = "../x".into();
    assert!(!shelf.answered(&serde_json::to_vec(&path).unwrap()));
    assert!(!shelf.answered(b"{}"));
    assert_eq!(shelf.sets.len(), have);
}
