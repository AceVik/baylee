//! Binding an exported catalog to this build's, on small real catalogs.
use super::*;
use crate::cardstructure::catalog;

fn index(name: &str) -> u32 {
    baylee_cards::all()
        .find(|c| c.name() == name)
        .unwrap_or_else(|| panic!("{name} is a card"))
        .index
        .get()
}

/// Three cards by ascending index: the first is the one a test adds, so
/// every node this build compiles for the other two moves.
fn three() -> [u32; 3] {
    let mut cards = [index("Mana Leak"), index("Negate"), index("Remove Soul")];
    cards.sort_unstable();
    cards
}

/// A catalog as an exported model reads it back: serialized and parsed.
fn exported(cards: &[u32]) -> Forest {
    let forest = catalog(cards).unwrap();
    serde_json::from_slice(&serde_json::to_vec(&forest).unwrap()).unwrap()
}

/// `exported(cards)` with every key of card `from` renamed to card `to`:
/// the model learned `to` with `from`'s rules, as if `to` changed since.
fn exported_with_changed(cards: &[u32], from: u32, to: u32) -> Forest {
    let mut forest = exported(cards);
    forest.roots = std::mem::take(&mut forest.roots)
        .into_iter()
        .map(|(key, node)| {
            let mut parts: Vec<String> = key.split('/').map(str::to_owned).collect();
            if compat::owner(&key) == format!("card/{from}") {
                parts[1] = to.to_string();
            }
            (parts.join("/"), node)
        })
        .collect();
    forest
}

fn refs(keys: &[&str]) -> Vec<RuleRef> {
    keys.iter()
        .map(|key| RuleRef {
            key: (*key).to_owned(),
            role: 1,
            slot: None,
            ability: None,
        })
        .collect()
}

fn bound(model: Forest, current: &Forest, policy: CatalogPolicy4) -> anyhow::Result<RuleRoots> {
    let expected = digest(&model).unwrap();
    bind(model, current, &expected, policy)
}

#[test]
fn the_same_catalog_binds_under_every_policy_and_leaves_nothing_out() {
    let cards = [index("Mana Leak"), index("Negate")];
    for policy in [
        CatalogPolicy4::Exact,
        CatalogPolicy4::Superset,
        CatalogPolicy4::Drift,
    ] {
        let roots = bound(exported(&cards), &catalog(&cards).unwrap(), policy).unwrap();
        assert!(roots.binding.identical);
        assert!(roots.unknown.is_empty() && roots.binding.withdrawn.is_empty());
    }
}

#[test]
fn planar_rules_leave_other_rules_on_their_learned_nodes() {
    let cards = three();
    let roots = bound(
        exported(&cards),
        &catalog(&cards).unwrap(),
        CatalogPolicy4::Exact,
    )
    .unwrap();
    let id = baylee_cards::planes().next().unwrap().index.get();
    let known = format!("c/{}/0", cards[0]);
    let rows = [refs(&[
        &format!("c/{id}/0"),
        &format!("a/{id}/0/0"),
        &known,
    ])];
    let (width, packed, omitted) = pack(&rows, 1, &roots).unwrap();
    assert_eq!((width, omitted), (1, 2));
    assert_eq!(packed[0], i64::from(roots.roots[&known]));
    assert!(pack(&[refs(&[&format!("a/{id}/0/999")])], 1, &roots).is_err());
}

#[test]
fn an_old_export_can_play_through_reserved_token_abilities() {
    use baylee_cards::tokens;

    let reserved = [
        tokens::SPIRIT_X_X_WHITE_ID,
        tokens::INCUBATOR_TOKEN_ID,
        tokens::PHYREXIAN_TOKEN_ID,
    ];
    let current = catalog(&[]).unwrap();
    let mut previous = exported(&[]);
    previous.roots.retain(|key, _| {
        !reserved
            .iter()
            .any(|id| compat::owner(key) == format!("token/{id}"))
    });
    let roots = bound(previous, &current, CatalogPolicy4::Superset).unwrap();
    assert_eq!(roots.binding.appended_tokens, reserved.len());
    assert_eq!(roots.binding.changed_roots, 0);
    let token = format!("t/{}", tokens::INCUBATOR_TOKEN_ID);
    let transform = format!("ta/{}/0", tokens::INCUBATOR_TOKEN_ID);
    let row = vec![refs(&[&token, &transform])];
    assert_eq!(pack(&row, 1, &roots).unwrap(), (1, vec![0, 0], 2));

    let updated = bound(exported(&[]), &current, CatalogPolicy4::Exact).unwrap();
    let (width, packed, left_out) = pack(&row, 1, &updated).unwrap();
    assert_eq!((width, left_out), (2, 0));
    assert_eq!(packed[2], i64::from(current.roots[&transform]));
}

#[test]
fn an_added_card_is_left_out_and_known_cards_keep_the_models_nodes() {
    let [negate, leak, soul] = three();
    let model = exported(&[leak, soul]);
    let model_roots = model.roots.clone();
    let current = catalog(&[leak, negate, soul]).unwrap();
    assert!(
        bound(exported(&[leak, soul]), &current, CatalogPolicy4::Exact).is_err(),
        "a different catalog needs an explicit policy"
    );
    let roots = bound(model, &current, CatalogPolicy4::Superset).unwrap();
    assert!(!roots.binding.identical);
    assert!(roots.binding.new_roots > 0 && roots.binding.withdrawn.is_empty());
    assert_eq!(
        (
            roots.binding.appended_cards,
            roots.binding.appended_tokens,
            roots.binding.changed_roots
        ),
        (1, 0, 0)
    );

    let soul_key = format!("c/{soul}/0");
    let rows = vec![
        refs(&[&soul_key, &format!("i/{soul}/0")]),
        refs(&[&format!("c/{negate}/0"), &format!("i/{negate}/0")]),
        refs(&[&format!("c/{leak}/0"), &format!("c/{negate}/0")]),
    ];
    let (width, values, left_out) = pack(&rows, 4, &roots).unwrap();
    assert_eq!((width, left_out), (2, 3));
    // A known key reads the model's own node, wherever this build put it.
    assert_eq!(values[0], i64::from(model_roots[&soul_key]));
    assert_ne!(current.roots[&soul_key], model_roots[&soul_key]);
    // The added card's row is empty, like an unknown card's.
    assert!(values[width * 2..width * 4].iter().all(|&v| v == 0));
    assert_eq!(
        values[width * 4],
        i64::from(model_roots[&format!("c/{leak}/0")])
    );
    assert_eq!(
        values[width * 4 + 2],
        0,
        "the added reference leaves no gap"
    );

    let stray = vec![refs(&["c/4000000000/0"])];
    assert!(
        pack(&stray, 1, &roots).is_err(),
        "a key neither catalog has is still an error"
    );
    let error = pack(&stray, 1, &roots).unwrap_err();
    assert_eq!(
        error.downcast_ref::<super::UnrepresentedRule>(),
        Some(&super::UnrepresentedRule("c/4000000000/0".into())),
        "the error is typed, so a run can recover from it"
    );
    assert_eq!(error.to_string(), "unrepresented rule: c/4000000000/0");
    let context = error.context("packing a step");
    assert!(
        context.downcast_ref::<super::UnrepresentedRule>().is_some(),
        "context does not hide the type"
    );
}

#[test]
fn a_changed_card_is_refused_or_withdrawn_whole() {
    let [negate, leak, soul] = three();
    // The model learned Negate with Remove Soul's rules.
    let model = || exported_with_changed(&[leak, soul], soul, negate);
    let current = catalog(&[leak, negate]).unwrap();
    let error = bound(model(), &current, CatalogPolicy4::Superset).unwrap_err();
    assert!(error.to_string().contains("changed"), "{error}");

    let roots = bound(model(), &current, CatalogPolicy4::Drift).unwrap();
    let withdrawn = &roots.binding.withdrawn;
    assert_eq!(withdrawn.len(), 1);
    assert_eq!(withdrawn[0].owner, format!("card/{negate}"));
    let name = baylee_cards::by_index(baylee_core::ids::CardIndex::new(negate))
        .map(baylee_cards_dsl::CardDef::name);
    assert_eq!(withdrawn[0].name.as_deref(), name);
    assert!(name.is_some());
    assert!(roots.binding.changed_roots > 0);
    let rows = vec![
        refs(&[&format!("c/{negate}/0"), &format!("i/{negate}/0")]),
        refs(&[&format!("c/{leak}/0")]),
    ];
    let (_, values, left_out) = pack(&rows, 2, &roots).unwrap();
    assert_eq!(
        left_out, 2,
        "every key of the changed card, identity included"
    );
    assert!(values[..2].iter().all(|&v| v == 0));
}

#[test]
fn the_comparison_matches_trees_not_node_numbers() {
    let [negate, leak, soul] = three();
    let report = compat::superset(
        &exported(&[leak, soul]),
        &catalog(&[negate, soul, leak]).unwrap(),
    );
    assert!(report.holds(), "{report:?}");
    assert!(
        report
            .new_roots
            .iter()
            .all(|key| compat::owner(key) == format!("card/{negate}"))
    );
    let report = compat::superset(
        &exported_with_changed(&[leak, soul], soul, negate),
        &catalog(&[leak, negate]).unwrap(),
    );
    assert!(!report.holds());
    assert!(
        report
            .changed
            .iter()
            .all(|key| compat::owner(key) == format!("card/{negate}"))
    );
}

/// `eval4 --leave-out-identity`: every `i/` root is left out as an unknown
/// rule's, under every policy; a card's rules still read the model's node.
#[test]
fn leaving_out_identity_drops_every_identity_reference_and_nothing_else() {
    let cards = [index("Mana Leak"), index("Negate")];
    let model = exported(&cards);
    let model_roots = model.roots.clone();
    let read = CatalogRead4 {
        policy: CatalogPolicy4::Exact,
        leave_out_identity: true,
        ablated_table: false,
    };
    let roots = read_as(
        bound(model, &catalog(&cards).unwrap(), read.policy).unwrap(),
        read,
        None,
    )
    .unwrap();
    assert!(roots.binding.identity_left_out);
    let identity = model_roots.keys().filter(|k| k.starts_with("i/")).count();
    assert_eq!(identity, 2, "one face each");
    assert_eq!(roots.unknown.len(), identity);
    assert!(roots.roots.keys().all(|k| !k.starts_with("i/")));
    assert_eq!(roots.roots.len(), model_roots.len() - identity);

    let [leak, _] = cards;
    let card = crate::cardstructure::refs::card_refs(leak, 0, 0);
    assert_eq!(card.len(), 2, "rules and identity");
    let (width, values, left_out) = pack(&[card], 1, &roots).unwrap();
    assert_eq!((width, left_out), (1, 1));
    assert_eq!(
        values,
        vec![i64::from(model_roots[&format!("c/{leak}/0")]), 1],
        "the card's rules read the model's own node"
    );
    let json = serde_json::to_value(&roots.binding).unwrap();
    assert_eq!(json["identity_left_out"], true);

    let plain = read_as(
        bound(exported(&cards), &catalog(&cards).unwrap(), read.policy).unwrap(),
        CatalogPolicy4::Exact.into(),
        None,
    )
    .unwrap();
    assert!(plain.unknown.is_empty());
    let json = serde_json::to_value(&plain.binding).unwrap();
    assert!(
        json.get("identity_left_out").is_none() && json.get("rule_table_ablation").is_none(),
        "a plain binding records what it always did"
    );
}

/// An export whose rule table was ablated loads only for a measurement
/// that asks for it, and the binding names the ablation.
#[test]
fn an_ablated_rule_table_loads_only_when_asked_for() {
    let cards = [index("Mana Leak")];
    let ablation = serde_json::json!({"card_names": "empty"});
    let fresh = || {
        bound(
            exported(&cards),
            &catalog(&cards).unwrap(),
            CatalogPolicy4::Exact,
        )
    };
    let refused = read_as(
        fresh().unwrap(),
        CatalogPolicy4::Exact.into(),
        Some(ablation.clone()),
    );
    assert!(refused.is_err());
    let read = CatalogRead4 {
        ablated_table: true,
        ..CatalogRead4::default()
    };
    let roots = read_as(fresh().unwrap(), read, Some(ablation.clone())).unwrap();
    assert_eq!(roots.binding.rule_table_ablation, Some(ablation));
    assert!(roots.unknown.is_empty() && !roots.binding.identity_left_out);
    let plain = read_as(fresh().unwrap(), read, None).unwrap();
    assert_eq!(plain.binding.rule_table_ablation, None);
}

/// A missing or unreadable `card_structure.json` is named by its path.
#[test]
fn a_missing_card_structure_is_named_by_its_path() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("card_structure.json");
    let reading = format!("reading the card structure {}: ", path.display());
    let why = format!(
        "{:#}",
        load(&path, "", CatalogRead4::default(), None).unwrap_err()
    );
    assert!(why.contains(&reading), "{why}");
    std::fs::write(&path, b"{").unwrap();
    let why = format!(
        "{:#}",
        load(&path, "", CatalogRead4::default(), None).unwrap_err()
    );
    assert!(why.contains(&reading), "{why}");
}
