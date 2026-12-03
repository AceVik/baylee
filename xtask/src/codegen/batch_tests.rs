use super::{batch_cards, front_face_slug, layout, ledger, scryfall, write_index_tree};
use std::{fs, path::Path};

fn write(path: &Path, contents: impl AsRef<[u8]>) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

fn copy_tree(from: &Path, to: &Path) {
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let dest = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &dest);
        } else {
            write(&dest, fs::read(entry.path()).unwrap());
        }
    }
}

#[test]
fn batch_admits_and_checks_only_the_selected_card() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let cache = root.join("cache");
    let scripts = root.join("scripts");
    let ledger = ledger::IndexLedger::from_rows(&baylee_cards_index::ROWS).unwrap();
    let card_path = |name| {
        let row = ledger.entry_named(name).unwrap();
        root.join(layout::SETS_DIR)
            .join(layout::path_for(name, &row.set, &front_face_slug(name)).unwrap())
    };
    let old_name = "Dodecapod";
    let new_name = "Forest";
    let old_path = card_path(old_name);
    let new_path = card_path(new_name);
    let old_source = "// GENERATED STUB — unrelated card with a pinned printing\n";
    let names = [old_name.to_owned(), new_name.to_owned()];
    let selection = [new_name.to_owned()];
    let run = |check| batch_cards(root, check, &scripts, &cache, &names, &selection);

    write(&old_path, old_source);
    write(&cache.join("dodecapod.json"), "not a usable named printing");
    write(&root.join("data/card-test-holds.tsv"), "");
    fs::create_dir_all(root.join(layout::CARD_TESTS_DIR)).unwrap();
    fs::create_dir_all(root.join("crates/baylee-engine/src/engine")).unwrap();
    fs::create_dir_all(&scripts).unwrap();
    let mut printing = serde_json::json!({
        "id": "019a0000-0000-7000-8000-000000000003",
        "oracle_id": ledger.entry_named(new_name).unwrap().oracle_id,
        "name": new_name,
        "type_line": "Basic Land — Forest",
        "color_identity": ["G"],
        "collector_number": "8",
        "set": "tst",
        "set_name": "Batch fixture",
        "layout": "normal",
    });
    let named_cache = cache.join("forest.json");
    let registry = root.join("crates/cards/pool/src/generated.rs");
    write(&named_cache, printing.to_string());
    let error = run(false).unwrap_err().to_string();
    assert!(error.contains("missing the Oracle text"), "{error}");
    assert!(!new_path.exists());
    assert!(!registry.exists());
    assert_eq!(fs::read_to_string(&old_path).unwrap(), old_source);

    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates/cards/src");
    let dest = root.join("crates/cards/src");
    write(
        &dest.join("tokens.rs"),
        fs::read(sources.join("tokens.rs")).unwrap(),
    );
    copy_tree(&sources.join("tokens"), &dest.join("tokens"));
    write_index_tree(root, false, &ledger, &mut Vec::new()).unwrap();
    printing["oracle_text"] = serde_json::json!("({T}: Add {G}.)");
    write(&named_cache, printing.to_string());
    run(false).unwrap();

    let generated = fs::read(&new_path).unwrap();
    let registry_contents = fs::read(&registry).unwrap();
    assert!(String::from_utf8_lossy(&generated).contains("Coverage::Generated"));
    assert_eq!(fs::read_to_string(&old_path).unwrap(), old_source);
    run(true).unwrap();
    assert_eq!(fs::read(&new_path).unwrap(), generated);
    assert_eq!(fs::read(&registry).unwrap(), registry_contents);

    let original_printing = printing["id"].as_str().unwrap();
    write(
        &scryfall::printing_cache_path(&cache, original_printing),
        printing.to_string(),
    );
    printing["id"] = serde_json::json!("019a0000-0000-7000-8000-000000000004");
    write(&named_cache, printing.to_string());
    run(false).unwrap();
    run(true).unwrap();
    assert_eq!(fs::read(&new_path).unwrap(), generated);
    assert_eq!(fs::read(&registry).unwrap(), registry_contents);
    assert_eq!(fs::read_to_string(&old_path).unwrap(), old_source);
}
