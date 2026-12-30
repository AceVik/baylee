use super::*;
use baylee_draft::draft_sets;

fn answer() -> Vec<u8> {
    let sets = DraftSets {
        pick_seconds: 60,
        ..draft_sets(|_| true)
    };
    serde_json::to_vec(&sets).unwrap()
}

#[test]
fn limited_products_require_an_explicit_offer_from_this_gateway() {
    let mut shelf = SetShelf::default();
    assert!(shelf.answered(&answer()));
    assert!(shelf.offers(ProductKind::Sealed));
    assert!(shelf.offers(ProductKind::Chaos));
    let mut before: serde_json::Value = serde_json::from_slice(&answer()).unwrap();
    before.as_object_mut().unwrap().remove("products");
    assert!(shelf.answered(&serde_json::to_vec(&before).unwrap()));
    assert!(!shelf.offers(ProductKind::Sealed));
    assert!(!shelf.offers(ProductKind::Chaos));
    shelf.older_gateway();
    assert!(!shelf.offers(ProductKind::Sealed));
    assert!(!shelf.offers(ProductKind::Chaos));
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

    assert_eq!(
        (shelf.pick_seconds(), shelf.build_seconds()),
        (Some(60), None)
    );

    shelf.older_gateway();
    assert_eq!(shelf.pick_seconds(), None);
    let edition = DraftSource::Edition { set: "DRK".into() };
    assert_eq!(shelf.source(&dark), Some(edition));
    let [editions, unfinished] = shelf.search("");
    assert_eq!(editions.len(), 2);
    assert!(unfinished.is_empty());
    let listed = draft_sets(|_| true);
    for set in editions {
        let same = listed.sets.iter().find(|s| s.code == set.code).unwrap();
        assert!(shelf.real(set));
        assert_eq!(set.name, same.name);
        assert_eq!(set.released, same.released);
        assert_eq!((set.packs, set.size), (same.packs, same.size));
        assert_eq!(set.slots, same.slots);
        let source = shelf.source(set).unwrap();
        assert!(matches!(source, DraftSource::Edition { .. }), "{source:?}");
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
