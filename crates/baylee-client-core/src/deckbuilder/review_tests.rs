//! The import's review, as a player drives it: read a deck, answer the names
//! the pool does not know, change the list, name it, take it.

use super::transfer::{Asking, Review, Shown, Stage, Transfer};
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_deckio::Zone as In;

fn card(index: u32, name: &str, kinds: &[&str]) -> PoolCard {
    PoolCard {
        index,
        name: name.to_string(),
        english_name: name.to_string(),
        kinds: kinds.iter().map(|k| (*k).to_string()).collect(),
        type_line: kinds.join(" "),
        coverage: Coverage::Implemented,
        basic_land: name == "Forest",
        ..PoolCard::default()
    }
}

/// Slots, in order: Forest 0, Lightning Bolt 1, Lightning Helix 2, Atraxa 3,
/// Tymna 4, Thrasios 5, Shahrazad 6 (a card the engine does not play),
/// Chain Lightning 7.
fn pool() -> Vec<PoolCard> {
    let mut atraxa = card(13, "Atraxa, Grand Unifier", &["Creature"]);
    atraxa.commander = true;
    let mut tymna = card(14, "Tymna the Weaver", &["Creature"]);
    tymna.commander = true;
    tymna.partners = vec![15];
    let mut thrasios = card(15, "Thrasios, Triton Hero", &["Creature"]);
    thrasios.commander = true;
    thrasios.partners = vec![14];
    let mut shahrazad = card(16, "Shahrazad", &["Sorcery"]);
    shahrazad.coverage = Coverage::Unimplemented;
    vec![
        card(10, "Forest", &["Land"]),
        card(11, "Lightning Bolt", &["Instant"]),
        card(12, "Lightning Helix", &["Instant"]),
        atraxa,
        tymna,
        thrasios,
        shahrazad,
        card(17, "Chain Lightning", &["Sorcery"]),
    ]
}

fn reading(text: &str) -> DeckBuilder {
    let mut b = DeckBuilder::new();
    b.set_pool(pool(), true);
    b.open_import();
    b.import_paste(text);
    b
}

fn review(b: &DeckBuilder) -> &Review {
    b.import_review().expect("a deck was read")
}

/// The review's rows as `(list, count, name)`.
fn rows(b: &DeckBuilder) -> Vec<(In, u32, String)> {
    review(b)
        .rows()
        .iter()
        .map(|row| (row.card.zone, row.card.count, row.card.name.clone()))
        .collect()
}

fn names(b: &DeckBuilder, zone: Zone) -> Vec<(String, u16)> {
    b.entries(zone)
        .iter()
        .map(|e| (b.card(e.slot).unwrap().english_name.clone(), e.count))
        .collect()
}

fn typed(b: &mut DeckBuilder, field: BuildField, text: &str) {
    b.focus_on(field);
    b.edit_buffer(field, |buffer| buffer.insert(text));
}

#[test]
fn a_misspelled_name_is_offered_the_card_that_was_meant() {
    let mut b = reading("4 Lightnig Bolt\n2 Forrest\n1 Nowhere Card\n1 Forest\n");
    let read = review(&b);
    assert_eq!(read.rows()[0].slot, None);
    assert_eq!(read.rows()[0].guess, Some(1), "a letter missing");
    assert_eq!(read.rows()[1].guess, Some(0), "a letter too many");
    assert_eq!(read.rows()[2].guess, None, "nothing is spelled like it");
    assert_eq!(read.rows()[3].slot, Some(0), "and a known name needs none");
    let totals = read.totals(&b);
    assert_eq!((totals.unknown, totals.taking), (3, 1));
    assert!(!read.edited());

    b.import_row_guess(0);
    assert_eq!(rows(&b)[0], (In::Main, 4, "Lightning Bolt".to_string()));
    assert_eq!(review(&b).rows()[0].slot, Some(1));
    assert!(review(&b).edited());
    let totals = review(&b).totals(&b);
    assert_eq!((totals.unknown, totals.taking), (2, 5));

    // A row with nothing offered stays as it is.
    b.import_row_guess(2);
    assert_eq!(rows(&b)[2].2, "Nowhere Card");
}

#[test]
fn reading_an_import_preserves_print_finish_and_a_pending_name_replacement() {
    let mut b = reading("2 Lightning Bolt (M11) 149 *F*\n1 Lightning Blast\n");
    let before = review(&b).clone();
    b.import_read(2, Some(0));
    assert!(review(&b).reading().is_none(), "stale slot");
    b.import_read(1, Some(0));
    assert_eq!(review(&b).reading().unwrap().row, Some(0));
    assert!(!b.import_confirm(Lang::En));
    assert!(!b.import_take(Lang::En));
    b.import_stop_reading();
    assert_eq!(review(&b), &before);
    b.import_row_replace(1);
    typed(&mut b, BuildField::ImportSearch, "heli");
    let searching = review(&b).clone();
    b.import_read(1, None);
    assert!(review(&b).reading().is_none(), "stale search");
    b.import_read(2, None);
    assert_eq!(review(&b).reading().unwrap().slot, 2);
    b.import_stop_reading();
    assert_eq!(review(&b), &searching);
    assert!(names(&b, Zone::Main).is_empty());
}

#[test]
fn an_unknown_name_is_replaced_through_the_search() {
    let mut b = reading("3 Lightning Blast (M11) 149 *F* # burn\n");
    assert_eq!(review(&b).rows()[0].guess, None, "three letters apart");
    b.import_row_replace(0);
    assert_eq!(review(&b).replacing(), Some(0));
    assert_eq!(b.focus(), BuildField::ImportSearch);
    assert!(b.import_typing());
    assert!(
        review(&b).searching(),
        "the search stands in the list's place"
    );
    assert_eq!(
        review(&b).results(),
        [1, 2],
        "the nearest spellings, nearest first, before a word is typed"
    );

    typed(&mut b, BuildField::ImportSearch, "heli");
    assert_eq!(review(&b).results(), [2]);
    b.import_pick(2, false);
    let row = &review(&b).rows()[0];
    assert_eq!(row.card.name, "Lightning Helix");
    assert_eq!(row.card.count, 3, "the count is the row's");
    assert_eq!(row.slot, Some(2));
    assert_eq!(
        (row.card.set.as_deref(), row.card.finish),
        (None, None),
        "another card than the file named has none of its printings"
    );
    assert_eq!(
        row.card.note.as_deref(),
        Some("burn"),
        "the note is the player's"
    );
    assert_eq!(review(&b).replacing(), None);
    assert!(!review(&b).searching(), "and the list is back");
    assert!(!b.import_typing());
}

#[test]
fn the_search_adds_cards_and_puts_names_that_begin_with_the_words_first() {
    let mut b = reading("1 Forest\n");
    typed(&mut b, BuildField::ImportSearch, "li");
    assert_eq!(
        review(&b).results(),
        [1, 2, 7],
        "Lightning… before Chain Lightning, which only has the word"
    );
    b.import_pick(1, false);
    b.import_pick(1, false);
    b.import_pick(1, true);
    b.import_pick(0, false);
    assert_eq!(
        rows(&b),
        [
            (In::Main, 2, "Forest".to_string()),
            (In::Main, 2, "Lightning Bolt".to_string()),
            (In::Side, 1, "Lightning Bolt".to_string()),
        ]
    );
    assert_eq!(b.import_held(1), 3);
    assert!(review(&b).searching(), "adding leaves the search open");
    b.import_search_close();
    assert!(!review(&b).searching());
    assert_eq!(review(&b).search().text(), "");
    assert!(!b.import_typing());
}

#[test]
fn rows_are_counted_moved_and_removed() {
    let mut b = reading("2 Forest\n1 Lightning Bolt\nSB: 1 Lightning Helix\nMB: 1 Shahrazad\n");
    assert!(b.import_row_step(0, true));
    assert!(!b.import_row_step(1, false), "never under one");
    assert_eq!(rows(&b)[0].1, 3);
    assert_eq!(rows(&b)[1].1, 1);

    b.import_row_move(1, In::Side);
    b.import_row_move(3, In::Main);
    b.import_row_move(0, In::Commander);
    assert_eq!(
        rows(&b),
        [
            (In::Main, 3, "Forest".to_string()),
            (In::Side, 1, "Lightning Bolt".to_string()),
            (In::Side, 1, "Lightning Helix".to_string()),
            (In::Main, 1, "Shahrazad".to_string()),
        ],
        "a commander is made by the crown, not by moving"
    );
    let totals = review(&b).totals(&b);
    assert_eq!(
        (totals.main, totals.side, totals.maybe, totals.stubs),
        (4, 2, 0, 1)
    );

    b.import_row_remove(2);
    assert_eq!(rows(&b).len(), 3);
    b.import_row_remove(9);
    assert_eq!(rows(&b).len(), 3, "a row that is not there");
}

#[test]
fn the_filter_shows_the_rows_to_look_at() {
    let mut b = reading(
        "CMD: 1 Atraxa, Grand Unifier\n2 Forest\n1 Nowhere Card\n1 Shahrazad\nSB: 1 Other Game\n",
    );
    let all = review(&b).sections(&b);
    assert_eq!(
        all.iter()
            .map(|s| (s.zone, s.copies, s.rows.clone()))
            .collect::<Vec<_>>(),
        [
            (In::Commander, 1, vec![0]),
            (In::Main, 4, vec![1, 2, 3]),
            (In::Side, 1, vec![4]),
        ]
    );
    b.import_show(Shown::Unknown);
    let unknown = review(&b).sections(&b);
    assert_eq!(
        unknown
            .iter()
            .map(|s| (s.zone, s.copies, s.rows.clone()))
            .collect::<Vec<_>>(),
        [(In::Main, 4, vec![2]), (In::Side, 1, vec![4])],
        "a list's count is the whole list's"
    );
    b.import_show(Shown::Stubs);
    let stubs = review(&b).sections(&b);
    assert_eq!(stubs.len(), 1);
    assert_eq!(stubs[0].rows, [3]);
}

#[test]
fn a_commander_is_crowned_and_a_pair_may_lead_together() {
    let mut b =
        reading("2 Tymna the Weaver\n1 Thrasios, Triton Hero\n1 Atraxa, Grand Unifier\n1 Forest\n");
    assert!(b.import_row_can_lead(0));
    assert!(!b.import_row_can_lead(3), "a Forest leads nothing");
    b.import_row_lead(3);
    assert_eq!(rows(&b)[3].0, In::Main);

    // One copy leads; the other stays in the deck.
    b.import_row_lead(0);
    assert_eq!(
        rows(&b)[..2],
        [
            (In::Commander, 1, "Tymna the Weaver".to_string()),
            (In::Main, 1, "Tymna the Weaver".to_string()),
        ]
    );
    assert!(!b.import_row_step(0, true), "a commander is one card");

    // Its partner joins it …
    b.import_row_lead(2);
    assert_eq!(rows(&b)[0].0, In::Commander);
    assert_eq!(
        rows(&b)[2],
        (In::Commander, 1, "Thrasios, Triton Hero".to_string())
    );
    // … and a card that pairs with neither takes the deck alone.
    b.import_row_lead(3);
    assert_eq!(
        rows(&b)
            .iter()
            .filter(|row| row.0 == In::Commander)
            .map(|row| row.2.as_str())
            .collect::<Vec<_>>(),
        ["Atraxa, Grand Unifier"]
    );
    // The crown comes off again.
    b.import_row_lead(3);
    assert!(rows(&b).iter().all(|row| row.0 != In::Commander));

    b.import_row_lead(3);
    assert!(b.import_confirm(Lang::En));
    assert_eq!(b.commander_names(), ["Atraxa, Grand Unifier"]);
    assert_eq!(b.entries(Zone::Main).len(), 4);
}

#[test]
fn the_deck_is_named_in_the_review() {
    let mut b = reading("# baylee deck export v1\n# name: Aus der Datei\n1 Forest\n");
    assert_eq!(review(&b).name().text(), "Aus der Datei");
    b.focus_on(BuildField::ImportName);
    b.edit_buffer(BuildField::ImportName, |buffer| {
        buffer.clear();
        buffer.insert("Wald\nund\tWiese");
    });
    assert_eq!(review(&b).name().text(), "WaldundWiese", "one line");
    assert_eq!(b.buffer(BuildField::ImportName).text(), "WaldundWiese");
    b.edit_buffer(BuildField::ImportName, |buffer| {
        buffer.insert(&"ä".repeat(400));
    });
    assert_eq!(
        review(&b).name().text().chars().count(),
        baylee_deckio::MAX_NAME,
        "no longer than a file may say"
    );
    b.set_focused("Wald und Wiese");
    assert!(b.import_confirm(Lang::En));
    assert_eq!(b.name(), "Wald und Wiese");
    assert_eq!(b.focus(), BuildField::Search, "the caret left the dialog");
}

#[test]
fn a_reset_puts_the_review_back_to_what_was_read() {
    let mut b = reading("# name: Gelesen\n2 Forest\n1 Lightnig Bolt\n");
    let read = review(&b).clone();
    b.import_row_step(0, true);
    b.import_row_guess(1);
    b.import_row_remove(0);
    typed(&mut b, BuildField::ImportName, "!");
    b.import_show(Shown::Unknown);
    assert!(review(&b).edited());

    b.import_reset();
    assert!(!review(&b).edited());
    assert_eq!(review(&b).rows(), read.rows());
    assert_eq!(review(&b).name().text(), "Gelesen");
    assert_eq!(
        review(&b).shown(),
        Shown::Unknown,
        "the view is not a change"
    );
    assert!(!b.import_typing());
}

#[test]
fn unknown_names_are_asked_about_then_left_out_by_name() {
    let mut b = reading("2 Forest\n1 Nowhere Card\nMB: 1 Other Game\n");
    assert!(!b.import_confirm(Lang::En), "asked first");
    assert_eq!(
        review(&b).asking(),
        Some(Asking {
            unknown: 1,
            unsaved: false
        }),
        "the maybeboard is not taken anyway, so it is not asked about"
    );
    b.import_ask_dismiss();
    assert_eq!(review(&b).asking(), None);
    assert!(!b.import_confirm(Lang::En), "and asked again the next time");
    assert!(b.import_confirm(Lang::En), "the second press is the yes");

    assert_eq!(names(&b, Zone::Main), [("Forest".to_string(), 2)]);
    assert!(b.missing().is_empty(), "nothing stands in the save's way");
    assert!(b.import_review().is_none(), "the review is over");
    let Some(Transfer::Import(importing)) = b.transfer() else {
        panic!("the report is open");
    };
    let Stage::Done(report) = importing.stage() else {
        panic!("taken: {:?}", importing.stage());
    };
    assert_eq!(report.left_out, ["Nowhere Card"]);
    assert_eq!((report.rows, report.copies, report.maybe), (1, 2, 1));
    let said: Vec<String> = b
        .import_lines(Lang::De)
        .into_iter()
        .map(|line| line.text)
        .collect();
    assert!(
        said.iter()
            .any(|line| line == "Ausgelassen, da nicht im Kartenpool dieses Gateways: 1"),
        "{said:?}"
    );
    assert!(said.iter().any(|line| line == "  Nowhere Card"), "{said:?}");
}

#[test]
fn a_review_with_nothing_to_take_takes_nothing() {
    let mut b = reading("1 Nowhere Card\nMB: 1 Forest\n");
    assert_eq!(review(&b).totals(&b).taking, 0);
    assert!(!b.import_take(Lang::En));
    assert!(b.import_review().is_some(), "the review stays open");
    b.import_row_remove(0);
    b.import_row_remove(0);
    assert!(review(&b).rows().is_empty());
    assert!(!b.import_take(Lang::En));
}

#[test]
fn unsaved_changes_are_asked_about_unless_the_rows_are_added() {
    let mut b = DeckBuilder::new();
    b.set_pool(pool(), true);
    b.set_name("Mein Deck");
    assert!(b.add(0, Zone::Main));
    assert!(b.add(0, Zone::Main));
    assert!(b.dirty() && b.import_has_deck());
    b.open_import();
    b.import_paste("# name: Fremd\n1 Forest\n2 Lightning Bolt\nSB: 1 Lightning Helix\n");

    assert!(!b.import_confirm(Lang::En));
    assert_eq!(
        review(&b).asking(),
        Some(Asking {
            unknown: 0,
            unsaved: true
        })
    );
    b.import_ask_dismiss();

    // Added to the deck in hand, nothing is replaced and nothing asked.
    b.import_merge(true);
    assert!(b.import_confirm(Lang::En));
    assert_eq!(b.name(), "Mein Deck", "the deck keeps its name");
    assert_eq!(
        names(&b, Zone::Main),
        [("Lightning Bolt".to_string(), 2), ("Forest".to_string(), 3),]
    );
    assert_eq!(names(&b, Zone::Side), [("Lightning Helix".to_string(), 1)]);
    let said: Vec<String> = b
        .import_lines(Lang::En)
        .into_iter()
        .map(|line| line.text)
        .collect();
    assert_eq!(said[0], "Added to “Mein Deck”. Rows: 3 · Cards: 4");
    assert!(
        !said.iter().any(|line| line.contains("names no deck")),
        "{said:?}"
    );
}

#[test]
fn a_review_read_before_the_pool_learns_its_cards_when_it_arrives() {
    let mut b = DeckBuilder::new();
    b.open_import();
    b.import_paste("2 Forest\n1 Lightnig Bolt\n");
    let totals = review(&b).totals(&b);
    assert_eq!(
        (totals.unknown, totals.taking),
        (0, 3),
        "nothing is unknown before the pool says so"
    );
    b.set_pool(pool(), true);
    let read = review(&b);
    assert_eq!(read.rows()[0].slot, Some(0));
    assert_eq!(read.rows()[1].guess, Some(1));
    assert_eq!(read.totals(&b).unknown, 1);
}

#[test]
fn a_new_paste_starts_a_new_review_and_closing_takes_the_caret_back() {
    let mut b = reading("2 Forest\n");
    b.import_row_step(0, true);
    b.focus_on(BuildField::ImportName);
    b.import_paste("1 Lightning Bolt\n");
    assert_eq!(rows(&b), [(In::Main, 1, "Lightning Bolt".to_string())]);
    assert!(!review(&b).edited());
    assert!(!b.import_typing(), "a paste is not typing");

    b.focus_on(BuildField::ImportSearch);
    b.import_paste("https://moxfield.com/decks/Xq3ExampleDeck0000000a");
    assert!(b.import_review().is_none(), "a link is no deck to review");
    assert_eq!(b.focus(), BuildField::Search);

    b.import_paste("2 Forest\n");
    b.focus_on(BuildField::ImportSearch);
    b.close_transfer();
    assert_eq!(b.focus(), BuildField::Search);
    assert_eq!(
        b.buffer(BuildField::ImportSearch).text(),
        b.buffer(BuildField::Search).text()
    );
}

/// QA 07.12.2026: the import said "Every card here is playable" and the
/// deck check then counted eight cards that are not fully implemented, and
/// neither named them. Both read the same status now — anything short of
/// `Implemented` — and name the same cards.
#[test]
fn the_review_and_the_deck_check_name_the_same_cards_short_of_implemented() {
    let mut partial_pool = pool();
    partial_pool[2].coverage = Coverage::Partial; // Lightning Helix
    partial_pool[7].coverage = Coverage::Partial; // Chain Lightning
    let mut b = DeckBuilder::new();
    b.set_pool(partial_pool, true);
    b.open_import();
    b.import_paste("4 Lightning Helix\n4 Chain Lightning\n4 Lightning Bolt\n24 Forest\n");
    let (names, copies) = review(&b).shaky(&b);
    assert_eq!(names, ["Lightning Helix", "Chain Lightning"]);
    assert_eq!(copies, 8);
    b.import_show(Shown::Stubs);
    assert!(
        review(&b).sections(&b).is_empty(),
        "no placeholder: the filter's own rows stay empty"
    );
    assert!(b.import_take(Lang::En));
    assert_eq!(b.shaky_names(), ["Lightning Helix", "Chain Lightning"]);
    let said: Vec<String> = b
        .problems(Lang::En)
        .into_iter()
        .map(|p| p.message)
        .collect();
    assert!(
        said.iter()
            .any(|m| m.contains("8 cards are not fully implemented")
                && m.contains("Lightning Helix, Chain Lightning")),
        "{said:?}"
    );
}

/// Report 01a2638f: a legal Standard list of `Generated` cards was told
/// "24 cards are not fully implemented". `Generated` is rules-complete and
/// admitted to Ranked, so it is not counted; only incomplete cards are.
#[test]
fn generated_cards_are_not_called_unimplemented() {
    let mut generated_pool = pool();
    generated_pool[2].coverage = Coverage::Generated; // Lightning Helix
    generated_pool[7].coverage = Coverage::Partial; // Chain Lightning
    let mut b = DeckBuilder::new();
    b.set_pool(generated_pool, true);
    b.open_import();
    b.import_paste("4 Lightning Helix\n4 Chain Lightning\n4 Lightning Bolt\n24 Forest\n");
    let (names, copies) = review(&b).shaky(&b);
    assert_eq!(names, ["Chain Lightning"]);
    assert_eq!(copies, 4);
    assert!(b.import_take(Lang::En));
    assert_eq!(b.shaky_names(), ["Chain Lightning"]);
    assert_eq!(b.counts().shaky, 4);
}
