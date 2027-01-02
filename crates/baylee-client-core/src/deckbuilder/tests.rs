//! The builder's tests: every decision it makes, without a renderer.

#[allow(clippy::wildcard_imports)]
use super::*;

fn card(index: u32, name: &str, cost: &str, cmc: u32, kinds: &[&str]) -> PoolCard {
    let colors: String = cost.chars().filter(|c| "WUBRG".contains(*c)).collect();
    PoolCard {
        index,
        name: name.to_string(),
        english_name: name.to_string(),
        mana_cost: cost.to_string(),
        cmc,
        colors: colors.clone(),
        identity: colors,
        type_line: kinds.join(" "),
        kinds: kinds.iter().map(|k| (*k).to_string()).collect(),
        stats: None,
        oracle_text: String::new(),
        coverage: Coverage::Implemented,
        note: None,
        commander: false,
        basic_land: kinds.contains(&"Land") && name == "Forest",
        ..PoolCard::default()
    }
}

fn pool() -> Vec<PoolCard> {
    vec![
        card(1, "Forest", "", 0, &["Land"]),
        card(2, "Grizzly Bears", "{1}{G}", 2, &["Creature"]),
        card(3, "Lightning Bolt", "{R}", 1, &["Instant"]),
        card(4, "Wrath of God", "{2}{W}{W}", 4, &["Sorcery"]),
        card(5, "Sol Ring", "{1}", 1, &["Artifact"]),
    ]
}

fn builder() -> DeckBuilder {
    let mut b = DeckBuilder::new();
    b.set_pool(pool(), true);
    b.set_name("Test");
    b
}

/// Every real card is found: what a game takes first, whatever the order, and
/// what none takes after it. The filter asks for either half alone.
#[test]
fn a_card_no_game_takes_is_found_after_the_ones_to_play_with() {
    let mut b = DeckBuilder::new();
    let mut cards = pool();
    cards[1].coverage = Coverage::Unimplemented;
    cards[4].coverage = Coverage::Partial;
    b.set_pool(cards, true);
    let names = |b: &DeckBuilder| -> Vec<String> {
        b.results()
            .iter()
            .map(|slot| b.card(*slot).unwrap().name.clone())
            .collect()
    };
    assert_eq!(b.offer(), Offer::All, "nothing is hidden by default");
    assert_eq!(
        names(&b),
        [
            "Forest",
            "Lightning Bolt",
            "Wrath of God",
            "Grizzly Bears",
            "Sol Ring"
        ]
    );
    b.set_sort(Sort::Cost);
    b.cycle_sort_dir();
    assert_eq!(
        names(&b),
        [
            "Wrath of God",
            "Lightning Bolt",
            "Forest",
            "Grizzly Bears",
            "Sol Ring"
        ]
    );
    b.set_offer(Offer::Playable);
    assert_eq!(b.results().len(), 3);
    b.set_offer(Offer::Missing);
    assert_eq!(names(&b), ["Grizzly Bears", "Sol Ring"]);
    assert!(b.filtered(), "Clear has something to clear");
    b.clear_filters();
    assert_eq!(b.results().len(), 5);
}

/// Search reaches the name a player knows, whichever of the two it is,
/// and the rules text when the gateway had it.
#[test]
fn search_looks_where_a_player_would() {
    let mut b = builder();
    b.set_text("bears");
    assert_eq!(b.results().len(), 1);
    assert_eq!(
        b.card(b.results()[0]).unwrap().english_name,
        "Grizzly Bears"
    );
    b.set_text("instant");
    assert_eq!(b.results().len(), 1, "the type line is searched too");
    b.set_text("nothing at all");
    assert!(b.results().is_empty());
}

/// The box is a language, not a substring. Everything below is a sentence a
/// player can type into the one box the builder has.
#[test]
fn the_search_box_reads_a_query() {
    let mut b = builder();
    let names = |b: &DeckBuilder| -> Vec<String> {
        b.results()
            .iter()
            .map(|slot| b.card(*slot).unwrap().name.clone())
            .collect()
    };

    b.set_text("t:creature");
    assert_eq!(names(&b), ["Grizzly Bears"]);

    b.set_text("-t:land -t:creature");
    assert_eq!(names(&b), ["Lightning Bolt", "Sol Ring", "Wrath of God"]);

    b.set_text("mv<=1 -t:land");
    assert_eq!(names(&b), ["Lightning Bolt", "Sol Ring"]);

    b.set_text("t:instant or t:sorcery");
    assert_eq!(names(&b), ["Lightning Bolt", "Wrath of God"]);

    b.set_text("c:w");
    assert_eq!(names(&b), ["Wrath of God"], "at least white");

    b.set_text("m:{W}{W}");
    assert_eq!(names(&b), ["Wrath of God"], "two white symbols, not one");

    b.set_text("!\"sol ring\"");
    assert_eq!(names(&b), ["Sol Ring"]);
}

/// A key nothing knows narrows the list to nothing rather than being
/// quietly ignored, and the string keeps it so a player can see the typo.
#[test]
fn a_key_the_builder_does_not_know_hides_everything() {
    let mut b = builder();
    b.set_text("frobnicate:yes");
    assert!(b.results().is_empty());
    assert_eq!(crate::cardquery::render(b.query()), "frobnicate:yes");
}

/// Which cards are offered is a switch and never a term: the box stays empty,
/// so the placeholder shows. The same question can still be written out.
#[test]
fn what_is_offered_is_not_something_typed_in_the_box() {
    let mut b = DeckBuilder::new();
    let mut cards = pool();
    cards[4].coverage = Coverage::Unimplemented;
    b.set_pool(cards, true);
    b.set_offer(Offer::Playable);
    assert!(b.query().is_anything(), "nothing was typed");
    assert_eq!(b.results().len(), 4);
    b.set_offer(Offer::All);
    for query in ["is:stub", "-is:playable"] {
        b.set_text(query);
        let hits = b.results();
        assert_eq!(hits.len(), 1, "{query}");
        assert_eq!(b.card(hits[0]).unwrap().name, "Sol Ring");
    }
}

/// A color filter asks "what could a deck of these colors play", so a card
/// needing a colour that was not picked is out, and colorless is in.
#[test]
fn colors_filter_to_what_a_deck_could_play() {
    let mut b = builder();
    b.toggle_color('G');
    let names: Vec<&str> = b
        .results()
        .iter()
        .map(|s| b.card(*s).unwrap().english_name.as_str())
        .collect();
    assert!(names.contains(&"Grizzly Bears"));
    assert!(names.contains(&"Forest"), "a land is colorless");
    assert!(names.contains(&"Sol Ring"), "so is an artifact");
    assert!(!names.contains(&"Lightning Bolt"));
    b.toggle_color('R');
    assert!(
        b.results()
            .iter()
            .any(|s| b.card(*s).unwrap().english_name == "Lightning Bolt"),
        "adding red admits it"
    );
}

/// Clicking a bar of the curve filters to that mana value, and clicking it
/// again clears the filter — the same control both ways.
#[test]
fn a_curve_bar_filters_and_unfilters() {
    let mut b = builder();
    b.set_cmc(Some(1));
    let names: Vec<&str> = b
        .results()
        .iter()
        .map(|s| b.card(*s).unwrap().english_name.as_str())
        .collect();
    assert_eq!(names, vec!["Lightning Bolt", "Sol Ring"]);
    assert!(!names.contains(&"Forest"), "lands are not on the curve");
    b.set_cmc(Some(1));
    assert_eq!(b.results().len(), 5, "the same bar clears it");
}

/// Four of anything, any number of basics — the rule the gateway enforces,
/// enforced here too so the player is told before they try to save.
#[test]
fn copies_are_capped_except_for_basics() {
    let mut b = builder();
    let bears = b.slot_of("Grizzly Bears").unwrap();
    for _ in 0..4 {
        assert!(b.add(bears, Zone::Main));
    }
    assert!(!b.add(bears, Zone::Main), "the fifth is refused");
    assert_eq!(b.count_of(bears, Zone::Main), 4);

    let forest = b.slot_of("Forest").unwrap();
    for _ in 0..20 {
        assert!(b.add(forest, Zone::Main));
    }
    assert_eq!(b.count_of(forest, Zone::Main), 20);
}

/// The deck and the sideboard are separate lists holding the same cards.
#[test]
fn the_two_zones_count_separately() {
    let mut b = builder();
    let bolt = b.slot_of("Lightning Bolt").unwrap();
    b.add(bolt, Zone::Main);
    b.add(bolt, Zone::Side);
    b.add(bolt, Zone::Side);
    assert_eq!(b.count_of(bolt, Zone::Main), 1);
    assert_eq!(b.count_of(bolt, Zone::Side), 2);
    let counts = b.counts();
    assert_eq!(counts.main, 1);
    assert_eq!(counts.side, 2);
}

/// Removing the last copy takes the row away rather than leaving a zero.
#[test]
fn the_last_copy_takes_its_row_with_it() {
    let mut b = builder();
    let bolt = b.slot_of("Lightning Bolt").unwrap();
    b.add(bolt, Zone::Main);
    assert_eq!(b.entries(Zone::Main).len(), 1);
    b.remove(bolt, Zone::Main);
    assert!(b.entries(Zone::Main).is_empty());
    assert!(
        !b.remove(bolt, Zone::Main),
        "and removing again does nothing"
    );
}

/// A deck list prints creatures first and lands last, whatever order the
/// cards were added in.
#[test]
fn a_deck_list_is_in_deck_list_order() {
    let mut b = builder();
    for name in ["Forest", "Wrath of God", "Grizzly Bears", "Sol Ring"] {
        let slot = b.slot_of(name).unwrap();
        b.add(slot, Zone::Main);
    }
    let order: Vec<&str> = b
        .entries(Zone::Main)
        .iter()
        .map(|e| b.card(e.slot).unwrap().english_name.as_str())
        .collect();
    assert_eq!(
        order,
        vec!["Grizzly Bears", "Wrath of God", "Sol Ring", "Forest"]
    );
}

/// The curve counts spells by mana value and leaves lands out — they are
/// what pays for the curve, not part of it.
#[test]
fn the_curve_counts_spells_and_not_lands() {
    let mut b = builder();
    let forest = b.slot_of("Forest").unwrap();
    for _ in 0..10 {
        b.add(forest, Zone::Main);
    }
    let bolt = b.slot_of("Lightning Bolt").unwrap();
    b.add(bolt, Zone::Main);
    b.add(bolt, Zone::Main);
    let bears = b.slot_of("Grizzly Bears").unwrap();
    b.add(bears, Zone::Main);
    let curve = b.curve();
    assert_eq!(curve[0], 0, "no lands on the curve");
    assert_eq!(curve[1], 2);
    assert_eq!(curve[2], 1);
    assert_eq!(b.counts().lands, 10);
}

/// Pips are what a mana base is built against, so hybrid and generic
/// symbols must not be counted as coloured requirements.
#[test]
fn pips_count_coloured_symbols_only() {
    let mut b = builder();
    let wrath = b.slot_of("Wrath of God").unwrap();
    b.add(wrath, Zone::Main);
    // {2}{W}{W} — two white pips, and the {2} is not one of them.
    assert_eq!(b.pips(), [2, 0, 0, 0, 0]);
}

/// The save button may only be live when the save will succeed, so the
/// blocking problems have to be the gateway's refusals exactly.
#[test]
fn a_deck_that_cannot_save_says_why() {
    let mut b = DeckBuilder::new();
    b.set_pool(pool(), true);
    assert!(!b.saveable(), "no name, no cards");
    let problems = b.problems(Lang::En);
    let blocking: Vec<&str> = problems
        .iter()
        .filter(|p| p.blocking)
        .map(|p| p.message.as_str())
        .collect();
    assert_eq!(blocking.len(), 2, "{blocking:?}");
    b.set_name("Mono Green");
    let forest = b.slot_of("Forest").unwrap();
    b.add(forest, Zone::Main);
    assert!(b.saveable());
    assert!(b.save().is_some());
}

/// Advice is not a refusal. A half-built deck is a normal thing to keep,
/// and the builder has to let it be kept.
#[test]
fn advice_never_blocks_a_save() {
    let mut b = builder();
    let forest = b.slot_of("Forest").unwrap();
    b.add(forest, Zone::Main);
    assert!(b.saveable(), "one card is savable");
    let problems = b.problems(Lang::En);
    let advice: Vec<&Problem> = problems.iter().filter(|p| !p.blocking).collect();
    assert!(
        advice.iter().any(|p| p.message.contains("at least 60")),
        "the short deck is mentioned: {advice:?}"
    );
}

/// A deck is stored under English names whatever language it was built in,
/// or the gateway would not resolve it against the registry.
#[test]
fn rows_are_written_in_english() {
    let mut b = DeckBuilder::new();
    let mut cards = pool();
    cards[1].name = "Grislibären".to_string();
    b.set_pool(cards, true);
    b.set_name("Deutsch");
    let bears = b.slot_of("Grizzly Bears").expect("found by English name");
    b.add(bears, Zone::Main);
    b.add(bears, Zone::Main);
    assert_eq!(b.rows(Zone::Main), vec!["2 Grizzly Bears"]);
}

/// Loading a stored deck reproduces it exactly, and a save afterwards
/// updates that deck rather than creating a second one.
#[test]
fn a_loaded_deck_round_trips() {
    let mut b = builder();
    b.load(
        "deck-1",
        "Burn",
        &["4 Lightning Bolt".to_string(), "20 Forest".to_string()],
        &["2 Wrath of God".to_string()],
        &[],
    );
    assert_eq!(b.name(), "Burn");
    assert_eq!(b.editing(), Some("deck-1"));
    assert!(!b.dirty(), "loading is not an edit");
    assert_eq!(b.counts().main, 24);
    assert_eq!(b.counts().side, 2);
    assert_eq!(
        b.rows(Zone::Main),
        vec!["4 Lightning Bolt".to_string(), "20 Forest".to_string()]
    );
    let Some(LobbyRequest::SaveDeck { deck_id, .. }) = b.save() else {
        panic!("a save request");
    };
    assert_eq!(deck_id.as_deref(), Some("deck-1"), "it updates the deck");
}

/// A note on a row survives being reopened and saved again.
///
/// The builder has no field for one yet, which is exactly why this test
/// exists: a builder that read the row and forgot the note would delete
/// every note in the deck on the next save, for rows the player never
/// touched — the same failure the printing had before it travelled with the
/// row, and just as silent.
#[test]
fn a_note_on_a_row_is_not_lost_by_reopening_the_deck() {
    let mut b = builder();
    b.load(
        "deck-1",
        "Burn",
        &[
            "4 Lightning Bolt # der Grund fürs ganze Deck".to_string(),
            "20 Forest".to_string(),
        ],
        &[],
        &[],
    );
    assert_eq!(
        b.rows(Zone::Main),
        vec![
            "4 Lightning Bolt # der Grund fürs ganze Deck".to_string(),
            "20 Forest".to_string(),
        ],
        "the note came back out with the row it belongs to"
    );
}

/// A card the pool no longer has is named, not dropped. Silently losing a
/// card on the next save is the one outcome a deck builder must not have.
#[test]
fn a_card_the_pool_lost_is_reported_not_dropped() {
    let mut b = builder();
    b.load("d", "Old", &["1 Black Lotus".to_string()], &[], &[]);
    assert_eq!(b.missing(), ["Black Lotus"]);
    assert!(!b.saveable(), "and it refuses to save over the loss");
    assert!(
        b.problems(Lang::En)
            .iter()
            .any(|p| p.blocking && p.message.contains("Black Lotus"))
    );
}

/// A deck cannot grow past what the gateway will store, and the builder
/// stops it at the click rather than at the save.
#[test]
fn each_lists_cap_holds_on_its_own() {
    let mut b = builder();
    let forest = b.slot_of("Forest").unwrap();
    for _ in 0..MAX_DECK_CARDS {
        b.add(forest, Zone::Main);
    }
    assert_eq!(b.counts().main, MAX_DECK_CARDS);
    assert!(!b.add(forest, Zone::Main), "and no further");
    assert!(b.saveable(), "at the cap it still saves");
    // The gateway caps each list separately, so a full main deck is not
    // what stops a sideboard being built.
    assert!(b.add(forest, Zone::Side), "the sideboard has its own room");
}

/// Starting a new deck forgets the one being edited, or the next save
/// would quietly overwrite it.
#[test]
fn a_new_deck_is_not_the_old_one() {
    let mut b = builder();
    b.load("deck-1", "Burn", &["1 Forest".to_string()], &[], &[]);
    b.start_new();
    assert_eq!(b.editing(), None);
    assert!(b.name().is_empty());
    assert!(b.entries(Zone::Main).is_empty());
}

#[test]
fn a_card_can_be_read_without_being_added() {
    let mut b = builder();
    b.inspect(0);
    assert_eq!(b.inspecting(), Some(0));
    assert!(
        b.entries(Zone::Main).is_empty(),
        "reading a card is not taking it"
    );
    b.stop_inspecting();
    assert_eq!(b.inspecting(), None);
    // A slot the pool does not have would draw a panel with nothing in it.
    b.inspect(9_999);
    assert_eq!(b.inspecting(), None);
    // And a new deck starts with nothing open.
    b.inspect(0);
    b.start_new();
    assert_eq!(b.inspecting(), None);
}
/// A player searches for the card they own, which is the card in their
/// hand, which is not necessarily printed in English.
#[test]
fn a_card_is_found_under_any_name_it_was_printed_with() {
    let mut builder = DeckBuilder::default();
    builder.set_pool(
        vec![
            PoolCard {
                index: 1,
                name: "Lightning Bolt".to_string(),
                english_name: "Lightning Bolt".to_string(),
                alt_names: vec!["Blitzschlag".to_string(), "稲妻".to_string()],
                kinds: vec!["Instant".to_string()],
                ..PoolCard::default()
            },
            PoolCard {
                index: 2,
                name: "Counterspell".to_string(),
                english_name: "Counterspell".to_string(),
                alt_names: vec!["Gegenzauber".to_string()],
                kinds: vec!["Instant".to_string()],
                ..PoolCard::default()
            },
        ],
        false,
    );

    for needle in ["blitz", "稲妻", "Lightning"] {
        builder.set_text(needle);
        let hits = builder.results();
        assert_eq!(hits.len(), 1, "{needle} matched {} cards", hits.len());
        assert_eq!(hits[0], 0, "{needle} found the wrong card");
    }

    // One row per card, never one per name. "l" is in this card's English
    // name *and* in its German one; a builder that searched printings
    // would list it twice.
    builder.set_text("l");
    let hits = builder.results();
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert_eq!(hits.iter().filter(|slot| **slot == 0).count(), 1);
}

/// A two-faced card is found by **either** face and by the whole spelling,
/// through the search a player actually types into.
///
/// The row carries one extra string, `A // B`, and the search is a substring
/// match, so the back face needs no entry of its own — which is the whole
/// argument for spending one string rather than a field. Before it, a player
/// who knew Agadeem's Awakening as the land it becomes could type that land's
/// name and find nothing.
///
/// A search may do this where a deck row may not. A deck row has to
/// **resolve** to exactly one card, so an ambiguous spelling is fatal there
/// and `Demonic Tutor` stays Demonic Tutor; a search **offers**, and showing
/// every card that prints a name is what a search is for.
#[test]
fn a_two_faced_card_is_found_by_either_of_its_faces() {
    let mut builder = DeckBuilder::default();
    builder.set_pool(
        vec![PoolCard {
            index: 1,
            name: "Agadeem's Awakening".to_string(),
            english_name: "Agadeem's Awakening".to_string(),
            alt_names: vec!["Agadeem's Awakening // Agadeem, the Undercrypt".to_string()],
            kinds: vec!["Sorcery".to_string()],
            has_back_image: true,
            double_faced: true,
            ..PoolCard::default()
        }],
        false,
    );

    for needle in [
        "Agadeem's Awakening",
        "Agadeem, the Undercrypt",
        "the Undercrypt",
        "Agadeem's Awakening // Agadeem, the Undercrypt",
    ] {
        builder.set_text(needle);
        assert_eq!(builder.results().len(), 1, "{needle} found nothing");
    }

    // Still one row per card, not one per spelling.
    builder.set_text("Agadeem");
    assert_eq!(builder.results().len(), 1, "the card was listed twice");

    // And a face nobody prints is still not a card.
    builder.set_text("Agadeem, the Overcrypt");
    assert!(builder.results().is_empty(), "an invented face matched");
}
/// `is:dfc` is a claim about the printed card, not about our asset store.
///
/// The filter is drawn to the player as "double-faced" and is reached by the
/// alias `transform`, so it means CR 712.1 — and CR 716.1 makes an adventurer
/// card a two-part *frame* while CR 709.1 says the back of a split card is
/// the normal Magic card back. Neither is one.
///
/// Both directions are asked, because one field answered both questions
/// until #115 and every assertion in one direction passed the whole time. A
/// meld card is double-faced with no second picture; a printing with a second
/// picture that the rules do not call double-faced is the mirror. If this
/// filter ever read `has_back_image` again, exactly one of these two lines
/// goes red.
#[test]
fn the_double_faced_filter_follows_the_rules_and_not_the_pictures() {
    let mut builder = DeckBuilder::default();
    builder.set_pool(
        vec![
            PoolCard {
                index: 1,
                name: "Hanweir Battlements".to_string(),
                english_name: "Hanweir Battlements".to_string(),
                kinds: vec!["Land".to_string()],
                has_back_image: false,
                double_faced: true,
                ..PoolCard::default()
            },
            PoolCard {
                index: 2,
                name: "Murderous Rider".to_string(),
                english_name: "Murderous Rider".to_string(),
                kinds: vec!["Creature".to_string()],
                has_back_image: false,
                double_faced: false,
                ..PoolCard::default()
            },
            PoolCard {
                index: 3,
                name: "Only A Picture".to_string(),
                english_name: "Only A Picture".to_string(),
                kinds: vec!["Creature".to_string()],
                has_back_image: true,
                double_faced: false,
                ..PoolCard::default()
            },
        ],
        false,
    );

    // `results` answers positions in the pool it was given, so the meld card
    // is row 0 and the other two are the counter-examples on either side.
    builder.set_text("is:dfc");
    assert_eq!(
        builder.results(),
        [0],
        "the filter should find the meld card and neither of the others"
    );
}

/// A printing, as the picker's tests need one.
fn printing(set: &str, number: &str, lang: &str, finishes: &[&str]) -> Printing {
    Printing {
        scryfall_id: format!("{set}-{number}-{lang}"),
        oracle_id: "bolt".to_string(),
        lang: lang.to_string(),
        set: set.to_string(),
        set_name: format!("Set {set}"),
        collector_number: number.to_string(),
        finishes: finishes.iter().map(|f| (*f).to_string()).collect(),
        name: "Lightning Bolt".to_string(),
        ..Printing::default()
    }
}

/// A builder holding one card, with the picker open on it.
fn picking() -> DeckBuilder {
    let mut builder = DeckBuilder::new();
    builder.set_pool(
        vec![PoolCard {
            index: 7,
            name: "Lightning Bolt".to_string(),
            english_name: "Lightning Bolt".to_string(),
            oracle_id: "bolt".to_string(),
            scryfall_id: "reference".to_string(),
            kinds: vec!["Instant".to_string()],
            type_line: "Instant".to_string(),
            coverage: Coverage::Implemented,
            ..PoolCard::default()
        }],
        false,
    );
    let asked = builder.open_picker(0, Zone::Main);
    assert_eq!(asked, Some(LobbyRequest::LoadPrintings { card: 7 }));
    builder
}

/// The dialog opens before the answer arrives, or a tap would feel
/// dropped. What it shows meanwhile is the printing the row already
/// names.
#[test]
fn the_picker_has_something_to_show_while_it_waits() {
    let builder = picking();
    let picker = builder.picker().expect("the picker is open");
    assert!(picker.loading());
    assert!(!picker.from_catalog());
    assert_eq!(picker.len(), 1);
    assert_eq!(
        picker.current().map(|p| p.scryfall_id.as_str()),
        Some("reference")
    );
    assert_eq!(picker.finish(), Finish::Normal);
}

/// An answer for a card the player has already moved on from must not
/// replace the printings of the one they are looking at.
#[test]
fn a_late_answer_for_another_card_is_dropped() {
    let mut builder = picking();
    builder.set_printings(999, vec![printing("m11", "149", "de", &["foil"])], true);
    let picker = builder.picker().expect("still open");
    assert!(
        picker.loading(),
        "the answer it is waiting for has not come"
    );
    assert_eq!(picker.current().map(|p| p.set.as_str()), Some(""));
}

/// The carousel is a ring: twelve printings have no beginning, and a
/// player flicking through them should not have to notice which one the
/// list happened to start at.
#[test]
fn the_carousel_wraps_at_both_ends() {
    let mut builder = picking();
    builder.set_printings(
        7,
        vec![
            printing("m11", "149", "en", &["nonfoil", "foil"]),
            printing("a25", "141", "en", &["nonfoil"]),
            printing("sta", "42", "ja", &["nonfoil", "etched"]),
        ],
        true,
    );
    let at = |b: &DeckBuilder| b.picker().and_then(Picker::current).map(|p| p.set.clone());

    assert_eq!(at(&builder).as_deref(), Some("m11"));
    builder.picker_step(-1);
    assert_eq!(at(&builder).as_deref(), Some("sta"), "back from the first");
    builder.picker_step(1);
    assert_eq!(at(&builder).as_deref(), Some("m11"), "and forward again");
    builder.picker_step(2);
    assert_eq!(at(&builder).as_deref(), Some("sta"));
}

/// A finish that was never printed must not survive a move to a printing
/// that does not have it, or the row would name cardboard that does not
/// exist.
#[test]
fn a_finish_does_not_outlive_the_printing_that_offered_it() {
    let mut builder = picking();
    builder.set_printings(
        7,
        vec![
            printing("m11", "149", "en", &["nonfoil", "foil"]),
            printing("a25", "141", "en", &["nonfoil"]),
        ],
        true,
    );
    builder.picker_set_finish(Finish::Foil);
    assert_eq!(builder.picker().map(Picker::finish), Some(Finish::Foil));

    builder.picker_step(1);
    assert_eq!(
        builder.picker().map(Picker::finish),
        Some(Finish::Normal),
        "this one was only ever sold plain"
    );
    // And it cannot be chosen while that printing is showing.
    builder.picker_set_finish(Finish::Foil);
    assert_eq!(builder.picker().map(Picker::finish), Some(Finish::Normal));
}

/// Filtering by language narrows the carousel and never leaves it
/// pointing past the end.
#[test]
fn a_language_filter_narrows_the_carousel() {
    let mut builder = picking();
    builder.set_printings(
        7,
        vec![
            printing("m11", "149", "en", &["nonfoil"]),
            printing("a25", "141", "en", &["nonfoil"]),
            printing("sta", "42", "ja", &["nonfoil"]),
        ],
        true,
    );
    assert_eq!(
        builder.picker().map(Picker::langs),
        Some(&["en".to_string(), "ja".to_string()][..])
    );

    builder.picker_step(2);
    builder.picker_set_lang(Some("ja"));
    let picker = builder.picker().expect("open");
    assert_eq!(picker.len(), 1);
    assert_eq!(picker.at(), 0, "a shorter list starts over");
    assert_eq!(picker.current().map(|p| p.set.as_str()), Some("sta"));

    builder.picker_set_lang(None);
    assert_eq!(builder.picker().map(Picker::len), Some(3));
}

/// A choice that changes nothing writes nothing: picking the default
/// printing leaves the row exactly as a deck built before any of this
/// existed would have written it.
#[test]
fn picking_the_default_printing_writes_a_plain_row() {
    let mut builder = picking();
    builder.set_printings(7, Vec::new(), false);
    assert!(builder.picker_confirm());
    assert_eq!(builder.rows(Zone::Main), vec!["1 Lightning Bolt"]);
}

/// And a real pick writes every part of itself, in a form
/// `baylee_core::deckrow::parse` reads back.
#[test]
fn a_picked_printing_reaches_the_deck_row() {
    let mut builder = picking();
    builder.set_printings(
        7,
        vec![printing("m11", "149", "de", &["nonfoil", "foil"])],
        true,
    );
    builder.picker_set_finish(Finish::Foil);
    assert!(builder.picker_confirm());
    assert!(builder.picker().is_none(), "confirming closes it");

    let rows = builder.rows(Zone::Main);
    assert_eq!(
        rows,
        vec!["1 Lightning Bolt (M11) 149 [de] *F* scryfall=m11-149-de"]
    );
    // The row the builder writes is the row the parser reads.
    let parsed = baylee_core::deckrow::parse(&rows[0]).expect("round-trips");
    assert_eq!(parsed.name, "Lightning Bolt");
    assert_eq!(parsed.print.finish, Some(Finish::Foil));
    assert_eq!(parsed.print.lang.as_deref(), Some("de"));
}

/// Two printings of one card are two rows and still four copies: the
/// limit is on the card, which is the rule the gateway enforces.
#[test]
fn a_second_printing_is_a_second_row_and_not_a_fifth_copy() {
    let mut builder = picking();
    for _ in 0..2 {
        builder.add(0, Zone::Main);
    }
    builder.set_printings(
        7,
        vec![printing("m11", "149", "en", &["nonfoil", "foil"])],
        true,
    );
    builder.picker_set_finish(Finish::Foil);
    assert!(builder.picker_confirm());

    assert_eq!(builder.count_of(0, Zone::Main), 3);
    assert_eq!(builder.entries(Zone::Main).len(), 2, "two rows");

    // Up to four, and no further.
    assert!(builder.add(0, Zone::Main));
    assert!(!builder.add(0, Zone::Main), "the fifth copy is refused");
    assert_eq!(builder.count_of(0, Zone::Main), 4);
}

/// A deck reopened and saved again has to come back out the way it went
/// in — editing one line must not strip every other line's printing.
#[test]
fn a_loaded_deck_keeps_the_printings_it_was_saved_with() {
    let mut builder = picking();
    builder.close_picker();
    builder.load(
        "id",
        "Shiny",
        &[
            "2 Lightning Bolt (M11) 149 [de] *F*".to_string(),
            "1 Lightning Bolt".to_string(),
        ],
        &[],
        &[],
    );
    assert!(builder.missing().is_empty(), "{:?}", builder.missing());
    assert_eq!(
        builder.entries(Zone::Main).len(),
        2,
        "two printings, two rows"
    );
    assert_eq!(builder.count_of(0, Zone::Main), 3);
    assert_eq!(
        builder.rows(Zone::Main),
        vec!["1 Lightning Bolt", "2 Lightning Bolt (M11) 149 [de] *F*"],
        "plain before foil, and stable between saves"
    );
}

/// Undoing an add takes back what was just added, not one of the copies
/// that were already there.
#[test]
fn removing_takes_the_most_recent_printing_first() {
    let mut builder = picking();
    builder.close_picker();
    builder.load(
        "id",
        "Shiny",
        &[
            "1 Lightning Bolt".to_string(),
            "1 Lightning Bolt (M11) 149 *F*".to_string(),
        ],
        &[],
        &[],
    );
    assert!(builder.remove(0, Zone::Main));
    assert_eq!(builder.rows(Zone::Main), vec!["1 Lightning Bolt"]);
}

/// A pool where one card may lead a deck and the rest may not.
fn commander_pool() -> DeckBuilder {
    let mut cards = pool();
    let mut general = card(
        6,
        "Nissa, Who Shakes the World",
        "{3}{G}{G}",
        5,
        &["Legendary", "Planeswalker"],
    );
    general.commander = true;
    cards.push(general);
    let mut b = DeckBuilder::new();
    b.set_pool(cards, true);
    b.set_name("Test");
    b
}

/// The pool says which cards the rules can seat as a commander, and the
/// gateway rejects the rest on save. Offering the choice on a card that
/// would be refused is worse than not offering it at all.
#[test]
fn a_card_that_cannot_lead_a_deck_is_refused_as_its_commander() {
    let mut b = commander_pool();
    let bears = b.slot_of("Grizzly Bears").unwrap();
    assert!(!b.set_commander(bears));
    assert!(b.commanders().is_empty());
}

/// A commander is one of the cards in the deck, so naming one that is not
/// in it yet puts it there — a leader outside the list is a deck nobody
/// meant to build.
#[test]
fn naming_a_commander_seats_it_in_the_deck() {
    let mut b = commander_pool();
    let nissa = b.slot_of("Nissa, Who Shakes the World").unwrap();
    assert!(b.set_commander(nissa));
    assert_eq!(b.commanders(), [nissa]);
    assert_eq!(b.count_of(nissa, Zone::Main), 1);
    assert_eq!(b.commander_names(), ["Nissa, Who Shakes the World"]);
}

/// The commander box shows the printing the deck holds, so it asks for the
/// commander's own row in the main list: found by card, not by position,
/// with the other rows around it, and gone once the card has left the list.
#[test]
fn a_commander_is_found_in_its_own_deck_row() {
    let mut b = commander_pool();
    let nissa = b.slot_of("Nissa, Who Shakes the World").unwrap();
    let bears = b.slot_of("Grizzly Bears").unwrap();
    assert!(b.add(bears, Zone::Main));
    let foil = PrintChoice {
        scryfall_id: Some("nissa-foil".into()),
        finish: Some(Finish::Foil),
        ..PrintChoice::default()
    };
    assert!(b.add_print(nissa, Zone::Main, foil.clone()));
    assert!(b.set_commander(nissa));

    let at = b
        .commander_row(nissa)
        .expect("the commander is in the deck");
    let row = &b.entries(Zone::Main)[at];
    assert_eq!(row.slot, nissa);
    assert_eq!(row.print, foil, "the row the player chose a printing for");
    assert_ne!(
        b.entries(Zone::Main)[b.commander_row(bears).unwrap()].slot,
        nissa
    );

    assert!(b.move_entry(at, Zone::Main, Zone::Side));
    assert_eq!(b.commanders(), [nissa], "still named as the commander");
    assert_eq!(b.commander_row(nissa), None, "but no longer in the deck");
}

/// Clearing the mark leaves the card where it is: a player demoting their
/// commander is not asking to lose the card.
#[test]
fn clearing_the_commander_keeps_the_card() {
    let mut b = commander_pool();
    let nissa = b.slot_of("Nissa, Who Shakes the World").unwrap();
    b.set_commander(nissa);
    b.clear_commander();
    assert!(b.commanders().is_empty());
    assert_eq!(b.count_of(nissa, Zone::Main), 1);
}

/// The commander rides the save request and comes back on load — and it
/// is a *name* on the wire, so it races the pool exactly as the rows do.
#[test]
fn a_commander_survives_a_save_and_a_reload() {
    let mut b = commander_pool();
    let nissa = b.slot_of("Nissa, Who Shakes the World").unwrap();
    b.set_commander(nissa);
    let Some(crate::lobby::LobbyRequest::SaveDeck { commanders, .. }) = b.save() else {
        panic!("a named deck with cards saves");
    };
    assert_eq!(commanders, ["Nissa, Who Shakes the World"]);

    // Loaded into a builder whose pool has not arrived yet.
    let mut fresh = DeckBuilder::new();
    fresh.load(
        "d",
        "Superfriends",
        &["1 Nissa, Who Shakes the World".to_string()],
        &[],
        &["Nissa, Who Shakes the World".to_string()],
    );
    assert!(
        fresh.commanders().is_empty(),
        "no pool, nothing to resolve against"
    );
    let mut cards = pool();
    let mut general = card(
        6,
        "Nissa, Who Shakes the World",
        "{3}{G}{G}",
        5,
        &["Legendary", "Planeswalker"],
    );
    general.commander = true;
    cards.push(general);
    fresh.set_pool(cards, true);
    assert_eq!(fresh.commander_names(), ["Nissa, Who Shakes the World"]);
}

/// Moving a card between the lists must not quietly reprint it: the
/// sideboard copy is the same piece of cardboard the deck held.
#[test]
fn a_card_moved_to_the_sideboard_keeps_its_printing() {
    let mut builder = picking();
    builder.picker_set_finish(Finish::Foil);
    assert!(builder.picker_confirm());
    let before = builder.rows(Zone::Main);
    assert_eq!(before.len(), 1);
    assert!(builder.move_entry(0, Zone::Main, Zone::Side));
    assert!(builder.rows(Zone::Main).is_empty());
    assert_eq!(builder.rows(Zone::Side), before);
}

/// A move to the zone the card is already in is not a move, and must not
/// silently duplicate or drop it.
#[test]
fn moving_a_card_to_the_zone_it_is_in_does_nothing() {
    let mut b = builder();
    let forest = b.slot_of("Forest").unwrap();
    b.add(forest, Zone::Main);
    assert!(!b.move_entry(0, Zone::Main, Zone::Main));
    assert_eq!(b.count_of(forest, Zone::Main), 1);
}

/// A stored deck names its commander by name, and a name resolves through
/// the pool — which is where the eligibility answer lives, and which can
/// change under a saved deck.
///
/// `set_commander` has asked that question since it existed; the load path
/// did not, and set the mark on whatever the name resolved to. So a deck
/// saved when a card could lead one came back marked with a commander the
/// gateway would refuse on the next save.
#[test]
fn a_stored_commander_the_rules_no_longer_seat_is_not_marked() {
    let mut b = commander_pool();
    b.load(
        "d1",
        "Old deck",
        &["1 Grizzly Bears".to_string()],
        &[],
        &["Grizzly Bears".to_string()],
    );
    assert!(b.commanders().is_empty(), "the mark is refused");
    assert!(b.commander_names().is_empty(), "and never reaches the wire");
    let problems = b.problems(Lang::En);
    assert!(
        problems
            .iter()
            .any(|p| !p.blocking && p.message.contains("Grizzly Bears")),
        "the player is told which card lost its seat: {problems:?}"
    );
}

/// The same, with the pool arriving after the deck — the race `load`
/// exists to survive. The answer has to be the same one.
#[test]
fn a_stale_commander_is_caught_when_the_pool_arrives_late() {
    let mut b = DeckBuilder::new();
    b.load(
        "d1",
        "Old deck",
        &["1 Grizzly Bears".to_string()],
        &[],
        &["Grizzly Bears".to_string()],
    );
    let mut cards = pool();
    let mut general = card(
        6,
        "Nissa, Who Shakes the World",
        "{3}{G}{G}",
        5,
        &["Legendary", "Planeswalker"],
    );
    general.commander = true;
    cards.push(general);
    b.set_pool(cards, true);
    assert!(b.commanders().is_empty());
    assert!(
        b.problems(Lang::En)
            .iter()
            .any(|p| p.message.contains("Grizzly Bears"))
    );
}

/// Naming a commander the rules do seat answers the warning: it is about
/// the deck's leader, not about a card that is still in the ninety-nine.
#[test]
fn naming_a_new_commander_answers_the_stale_one() {
    let mut b = commander_pool();
    b.load(
        "d1",
        "Old deck",
        &["1 Grizzly Bears".to_string()],
        &[],
        &["Grizzly Bears".to_string()],
    );
    let nissa = b.slot_of("Nissa, Who Shakes the World").unwrap();
    assert!(b.set_commander(nissa));
    assert!(
        !b.problems(Lang::En)
            .iter()
            .any(|p| p.message.contains("Grizzly Bears")),
        "the deck has a leader again"
    );
}

/// A pool as `GET /pool?lang=de` sends it: `name` translated, the English
/// one kept beside it because that is what a saved deck line is written
/// with. Exactly the shape the byte-order wart shows up in.
fn german_pool() -> DeckBuilder {
    let names = [
        (1, "Zombie", "Zombie"),
        (2, "Ätherfluss", "Aetherflux Reservoir"),
        (3, "Straße der Ahnen", "Ancestral Highway"),
        (4, "Blitzschlag", "Lightning Bolt"),
    ];
    let cards: Vec<PoolCard> = names
        .iter()
        .map(|(index, german, english)| PoolCard {
            name: (*german).to_string(),
            english_name: (*english).to_string(),
            ..card(*index, english, "{1}", 1, &["Artifact"])
        })
        .collect();
    let mut b = DeckBuilder::new();
    b.set_pool(cards, true);
    b
}

/// What the pool shows a German player has to be filed in a German
/// alphabet, and `str::cmp` is byte order: every accent sits above `z`.
#[test]
fn the_pool_alphabetises_in_the_readers_own_letters() {
    let b = german_pool();
    let shown: Vec<&str> = b
        .results()
        .iter()
        .map(|slot| b.card(*slot).unwrap().name.as_str())
        .collect();
    assert_eq!(
        shown,
        ["Ätherfluss", "Blitzschlag", "Straße der Ahnen", "Zombie"]
    );
    // The counter-test: this is the order the raw names sort into, and it
    // is the one the builder drew before the fold.
    let mut raw = vec!["Zombie", "Ätherfluss", "Straße der Ahnen", "Blitzschlag"];
    raw.sort_unstable();
    assert_eq!(
        raw,
        ["Blitzschlag", "Straße der Ahnen", "Zombie", "Ätherfluss"]
    );
}

/// The pool is kept sorted between two looks at it. How it was sorted before
/// never shows, two cards of one name and one cost included, and neither does
/// what was filtered out meanwhile.
#[test]
fn a_sort_is_the_same_whatever_came_before_it() {
    let mut cards = german_pool().pool().to_vec();
    for (index, cmc) in [(9001, 3), (9002, 1), (9003, 3), (9004, 2)] {
        let mut twin = cards[0].clone();
        twin.index = index;
        twin.cmc = cmc;
        cards.push(twin);
    }
    let sorts = [
        Sort::Name,
        Sort::Cost,
        Sort::Type,
        Sort::Color,
        Sort::Rarity,
        Sort::Power,
    ];
    for wanted in sorts {
        for dir in [SortDir::Asc, SortDir::Desc] {
            let sorted = |before: Option<Sort>| {
                let mut b = DeckBuilder::new();
                b.set_pool(cards.clone(), true);
                if let Some(before) = before {
                    b.set_sort(before);
                    b.cycle_sort_dir();
                    b.set_text("Zombie");
                    b.set_text("");
                }
                b.set_sort(wanted);
                while b.sort_dir() != dir {
                    b.cycle_sort_dir();
                }
                b.results().to_vec()
            };
            let fresh = sorted(None);
            assert_eq!(fresh.len(), cards.len());
            for before in sorts {
                assert_eq!(sorted(Some(before)), fresh, "{before:?} then {wanted:?}");
            }
        }
    }
}

/// The keyboard a player has does not always carry the letter the card
/// does, which is the half of the fold a sort alone never exercises.
#[test]
fn the_pool_is_searched_in_the_letters_a_player_can_type() {
    let mut b = german_pool();
    let found = |b: &DeckBuilder| -> Vec<String> {
        b.results()
            .iter()
            .map(|slot| b.card(*slot).unwrap().name.clone())
            .collect()
    };
    b.set_text("strasse");
    assert_eq!(found(&b), ["Straße der Ahnen"], "ss for ß");
    b.set_text("Straße");
    assert_eq!(found(&b), ["Straße der Ahnen"], "and the letter itself");
    b.set_text("atherfluss");
    assert_eq!(found(&b), ["Ätherfluss"], "a for ä");
    b.set_text("aetherflux");
    assert_eq!(found(&b), ["Ätherfluss"], "the name it was learned under");
    b.set_text("gebirge");
    assert!(found(&b).is_empty(), "and it still says no");
}

/// The key list is read by slot beside the pool, so the two lengths are
/// the invariant that makes that safe — a short list would silently sort
/// the tail of the pool as if every name were empty.
#[test]
fn every_pool_card_has_a_key() {
    let mut b = german_pool();
    assert_eq!(b.keys.len(), b.pool().len());
    b.set_pool(pool(), true);
    assert_eq!(b.keys.len(), b.pool().len(), "and again after a reload");
}

/// The gear opens the builder on what is in the box, and looking changes
/// nothing.
///
/// The same sharp edge the zone browser has: `Key::render` picks one spelling
/// out of the several Scryfall accepts, so a panel that wrote its own reading
/// back on opening would turn `color:red cmc:3` into `c:r mv:3` — the same
/// search, and a box rewritten by nothing but being looked at.
#[test]
fn opening_the_filter_panel_leaves_the_typed_string_alone() {
    let mut b = builder();
    b.set_text("color:red cmc:3");
    b.toggle_panel();
    assert_eq!(b.panel().expect("it is open").parts().len(), 2);
    assert_eq!(b.text(), "color:red cmc:3");
    b.toggle_panel();
    assert!(b.panel().is_none());
    assert_eq!(b.text(), "color:red cmc:3");
}

/// A button in the panel writes the box, and the results follow.
///
/// Through `set_text`, which is what re-reads the query beside the string —
/// a panel that wrote the field directly would leave the results answering
/// the search from before the click.
#[test]
fn a_button_in_the_filter_panel_writes_the_box_and_the_results_follow() {
    let mut b = builder();
    b.toggle_panel();
    let at = crate::filterdialog::OFFERED
        .iter()
        .position(|key| *key == crate::cardquery::Key::Type)
        .expect("the menu offers a type");
    b.filter_act(crate::filterdialog::Act::Add(at));
    b.filter_act(crate::filterdialog::Act::Edit(0));
    b.type_into_panel("land");
    assert_eq!(b.text(), "t:land");
    assert_eq!(
        b.results()
            .iter()
            .map(|slot| b.card(*slot).expect("a slot names a card").name.as_str())
            .collect::<Vec<_>>(),
        ["Forest"],
        "the results answer the string that was built, not the one before it"
    );
}

/// Every chip that is narrowing the pool is reported, and nothing else is.
///
/// The list is what the filter panel says in its one line, so it has to be
/// right in **both** directions: a chip that filters and is not reported is
/// the invisible second truth the line exists to abolish, and a chip reported
/// while it filters nothing is a line that teaches the player to ignore it.
///
/// By default there is none: every real card is offered.
#[test]
fn the_panel_is_told_about_every_chip_that_is_filtering() {
    let mut b = builder();

    assert!(
        b.chips_in_force().is_empty(),
        "nothing picked hides nothing"
    );
    assert!(!b.filtered());

    // One at a time, each in its own place in the order.
    b.toggle_color('G');
    b.toggle_color('R');
    b.set_kind(Some("Creature"));
    b.set_cmc(Some(1));
    b.set_offer(Offer::Playable);
    assert_eq!(
        b.chips_in_force(),
        vec![
            Chip::Colors(&['G', 'R']),
            Chip::Kind("Creature"),
            Chip::Cmc(1),
            Chip::PlayableOnly,
        ],
        "two colours are one chip's worth of meaning, and the rest follow in \
         the order they are drawn in"
    );

    // And each one leaving takes its own entry with it.
    b.set_cmc(Some(1));
    b.set_kind(None);
    assert_eq!(
        b.chips_in_force(),
        vec![Chip::Colors(&['G', 'R']), Chip::PlayableOnly],
        "the bar and the type cleared, the colours did not"
    );
    b.set_offer(Offer::Missing);
    assert!(b.chips_in_force().contains(&Chip::MissingOnly));
}

/// A deck with cards no game takes: kept and saved like any other, said out
/// loud with every list counted, and its lists can show those cards alone. An
/// older gateway refuses such a deck, so there the save waits instead of
/// failing.
#[test]
fn a_deck_with_missing_cards_is_saved_and_says_which() {
    let mut b = builder();
    let mut cards = pool();
    cards[1].coverage = Coverage::Unimplemented;
    cards[4].coverage = Coverage::Partial;
    b.set_pool(cards, true);
    for (name, zone, copies) in [
        ("Lightning Bolt", Zone::Main, 4),
        ("Sol Ring", Zone::Main, 2),
        ("Grizzly Bears", Zone::Side, 3),
        ("Sol Ring", Zone::Side, 1),
    ] {
        let slot = b.slot_of(name).unwrap();
        for _ in 0..copies {
            assert!(b.add(slot, zone), "{name} may be in a deck");
        }
    }
    assert!(b.saveable());
    assert_eq!(b.counts().waiting, 6, "the sideboard counts");
    assert_eq!(b.waiting_names(), ["Sol Ring", "Grizzly Bears"]);
    let said = b.problems(Lang::En);
    let line = said
        .iter()
        .find(|p| p.message.contains("Sol Ring, Grizzly Bears"))
        .expect("the deck names them");
    assert!(!line.blocking);
    assert!(line.message.starts_with("6 cards cannot be played yet"));

    let rows = |b: &DeckBuilder, zone| -> usize {
        b.sections(zone, Grouping::Type)
            .iter()
            .map(|section| section.rows.len())
            .sum()
    };
    b.show_only_waiting(true);
    assert_eq!((rows(&b, Zone::Main), rows(&b, Zone::Side)), (1, 2));
    b.show_only_waiting(false);
    assert_eq!((rows(&b, Zone::Main), rows(&b, Zone::Side)), (2, 2));

    b.set_refuses_waiting(true);
    assert!(!b.saveable(), "the save would be refused");
    assert!(
        b.problems(Lang::En)
            .iter()
            .any(|p| p.blocking && p.message.contains("Sol Ring, Grizzly Bears"))
    );

    // Nothing left to show alone: the whole deck is there again.
    b.show_only_waiting(true);
    let mut cards = pool();
    for card in &mut cards {
        card.coverage = Coverage::Implemented;
    }
    b.set_pool(cards, true);
    assert!(!b.only_waiting());
    assert!(b.saveable());
    assert_eq!(rows(&b, Zone::Main), 2);
}

/// A gateway from before 0.6.1 sends a stub without `never`, and a newer one
/// may give a reason this client has no words for.
#[test]
fn what_a_red_sign_says_comes_from_the_row() {
    let row = |extra: &str| -> PoolCard {
        serde_json::from_str(&format!(
            r#"{{"index":1,"name":"A","english_name":"A","mana_cost":"","cmc":0,"colors":"",
                "identity":"","type_line":"Artifact","kinds":["Artifact"],"stats":null{extra}}}"#
        ))
        .expect("a pool row")
    };
    assert_eq!(row("").waiting(), Some(Waiting::Yet));
    assert_eq!(
        row(r#","coverage":"partial","note":"half""#).waiting(),
        Some(Waiting::InPart)
    );
    assert_eq!(row(r#","coverage":"generated""#).waiting(), None);
    assert_eq!(
        row(r#","coverage":"unimplemented","never":"dexterity""#).waiting(),
        Some(Waiting::Never(Never::Dexterity))
    );
    assert_eq!(
        row(r#","coverage":"unimplemented","never":"weather""#).waiting(),
        Some(Waiting::Never(Never::Other))
    );
    // What stays out is not said to come.
    let soon = |why: Waiting| why.soon();
    assert_eq!(soon(Waiting::Yet), Some(crate::i18n::Phrase::CardSoon));
    assert_eq!(soon(Waiting::InPart), Some(crate::i18n::Phrase::CardSoon));
    assert_eq!(soon(Waiting::Never(Never::Dexterity)), None);
}

#[test]
fn issue_192_selection_replacement_and_caret_motion_preserve_query_results() {
    use crate::textbuf::{Dir, Step as Reach};
    let mut b = builder();
    b.set_text("bears");
    let hits = b.results().to_vec();
    b.edit_buffer(BuildField::Search, |text| {
        text.move_caret(Reach::Word, Dir::Left, true);
    });
    assert_eq!(b.results(), hits);
    b.edit_buffer(BuildField::Search, |text| text.insert("Forest"));
    assert_eq!(b.text(), "Forest");
    assert_eq!(b.results(), &[0]);
}

#[test]
fn issue_189_editing_a_printing_preserves_sideboard_quantity_and_notes() {
    let mut b = picking();
    b.set_printings(
        7,
        vec![
            printing("a", "1", "en", &["nonfoil", "foil"]),
            printing("b", "2", "en", &["etched"]),
        ],
        true,
    );
    b.close_picker();
    b.load(
        "deck",
        "Test",
        &[],
        &["4 Lightning Bolt # keep together".into()],
        &[],
    );
    assert!(
        b.open_row_picker(0, Zone::Side).is_none(),
        "catalog is cached"
    );
    b.picker_go(1);
    assert_eq!(
        b.picker().unwrap().finish(),
        Finish::Etched,
        "foil-only/etched-only prints select a supported finish"
    );
    assert!(b.picker_confirm());
    let entry = &b.entries(Zone::Side)[0];
    assert_eq!(entry.count, 4);
    assert_eq!(entry.note.as_deref(), Some("keep together"));
    assert_eq!(entry.print.finish, Some(Finish::Etched));
    assert!(b.entries(Zone::Main).is_empty());
    b.open_row_picker(0, Zone::Side);
    assert_eq!(b.picker().unwrap().current().unwrap().set, "b");
    assert_eq!(b.picker().unwrap().finish(), Finish::Etched);
    b.close_picker();
    assert_eq!(b.entries(Zone::Side)[0].count, 4);
}

#[test]
fn issue_189_public_catalog_keeps_image_identity_and_finish_metadata() {
    let print: Printing = serde_json::from_str(r#"{"id":"22e933c8-8c82-40d1-9087-8bdc6722de74","finishes":["foil","etched"],"set":"tst","collector_number":"1"}"#).unwrap();
    assert_eq!(print.scryfall_id, "22e933c8-8c82-40d1-9087-8bdc6722de74");
    assert!(print.has(Finish::Etched));
    assert!(!print.has(Finish::Normal));
}

#[test]
fn issue_194_partner_roles_can_be_added_removed_saved_and_reloaded() {
    let mut cards = pool();
    cards[1].commander = true;
    cards[1].partners = vec![3];
    cards[2].commander = true;
    cards[2].partners = vec![2];
    cards[4].commander = true;
    let mut b = DeckBuilder::new();
    b.set_pool(cards.clone(), true);
    b.set_name("Partners");
    assert!(b.set_commander(1));
    assert!(!b.add_partner(1), "one card cannot occupy both roles");
    assert!(
        !b.add_partner(4),
        "ordinary eligible legends are not automatically partners"
    );
    assert!(b.add_partner(2));
    assert!(!b.add_partner(4), "at most two commanders");
    let rows = b.rows(Zone::Main);
    let leaders = b.commander_names();
    let mut loaded = DeckBuilder::new();
    loaded.set_pool(cards, true);
    loaded.load("test", "Partners", &rows, &[], &leaders);
    assert_eq!(loaded.commanders(), &[1, 2]);
    loaded.remove_commander(1);
    assert_eq!(loaded.commanders(), &[2]);
    assert_eq!(
        loaded.count_of(1, Zone::Main),
        1,
        "removing a role keeps the card"
    );
    assert!(loaded.set_commander(4));
    assert_eq!(loaded.commanders(), &[4]);
    loaded.clear_deck();
    assert!(loaded.commanders().is_empty());
    assert!(loaded.entries(Zone::Main).is_empty());
}

#[test]
fn a_background_can_be_selected_as_partner_and_reload_in_either_position() {
    let mut cards = pool();
    cards[1].commander = true;
    cards[1].partners = vec![cards[2].index];
    cards[2].partners = vec![cards[1].index];
    let mut builder = DeckBuilder::new();
    builder.set_pool(cards.clone(), true);
    assert!(!builder.set_commander(2));
    assert!(builder.set_commander(1));
    assert!(builder.add_partner(2));
    let mut names = builder.commander_names();
    let rows = builder.rows(Zone::Main);
    for slots in [[1, 2], [2, 1]] {
        let mut loaded = DeckBuilder::new();
        loaded.load("d", "Background", &rows, &[], &names);
        loaded.set_pool(cards.clone(), true);
        assert_eq!(loaded.commanders(), slots);
        assert_eq!(loaded.rows(Zone::Main), rows);
        names.reverse();
    }
}

#[test]
fn localized_names_and_types_do_not_change_saved_card_identity() {
    use crate::card_face::{CardTextEntry, FaceText};
    let mut b = DeckBuilder::new();
    let mut cards = pool();
    cards[0].scryfall_id = "test-print".into();
    let english = cards[0].english_name.clone();
    b.set_pool(cards, true);
    b.add(0, Zone::Main);
    b.add(0, Zone::Side);
    let main = b.rows(Zone::Main);
    let side = b.rows(Zone::Side);
    let entries = [CardTextEntry {
        oracle_id: String::new(),
        layout: String::new(),
        scryfall_id: "test-print".into(),
        lang: "de".into(),
        faces: vec![FaceText {
            printed: None,
            name: "Deutscher Kartenname".into(),
            type_line: "Kreatur — Mensch, Zauberer".into(),
            ..Default::default()
        }],
        candidates: Vec::new(),
    }];
    assert!(b.localize(&entries));
    let revision = b.pool_revision();
    assert!(!b.localize(&entries), "cached text is idempotent");
    assert_eq!(b.pool_revision(), revision);
    assert_eq!(b.rows(Zone::Main), main);
    assert_eq!(b.rows(Zone::Side), side);
    assert_eq!(b.card(0).unwrap().english_name, english);
    assert_eq!(b.card(0).unwrap().type_line, "Kreatur — Mensch, Zauberer");
    b.set_text("Deutscher");
    assert!(
        !b.results().contains(&0),
        "default hide_in_deck and hide_in_sideboard hide cards already in both zones"
    );
    b.set_hide_in_deck(false);
    assert!(
        !b.results().contains(&0),
        "still in sideboard while hide_in_sideboard is on"
    );
    b.set_hide_in_sideboard(false);
    assert!(b.results().contains(&0));
}

#[test]
fn cosmetic_finish_override_survives_navigation_and_deck_round_trip() {
    let mut b = picking();
    b.set_printings(
        7,
        vec![
            printing("a", "1", "en", &["nonfoil"]),
            printing("b", "2", "de", &["nonfoil"]),
        ],
        true,
    );
    b.picker_force_finish();
    b.picker_set_finish(Finish::Etched);
    b.picker_step(1);
    assert_eq!(b.picker().unwrap().finish(), Finish::Etched);
    assert!(b.picker_confirm());
    b.open_row_picker(0, Zone::Main);
    assert_eq!(b.picker().unwrap().finish(), Finish::Etched);
    assert!(b.picker().unwrap().force_finish());
    b.picker_force_finish();
    assert_eq!(b.picker().unwrap().finish(), Finish::Normal);
}

#[test]
fn printing_refresh_invalidates_cache_and_does_not_duplicate_inflight_requests() {
    let mut b = picking();
    assert_eq!(b.refresh_printings(), None);
    b.set_printings(7, vec![printing("a", "1", "en", &["nonfoil"])], true);
    assert_eq!(
        b.refresh_printings(),
        Some(LobbyRequest::LoadPrintings { card: 7 })
    );
    assert_eq!(b.refresh_printings(), None);
    assert_eq!(b.picker().unwrap().len(), 1);
    b.set_printings(7, vec![printing("b", "2", "de", &["foil"])], true);
    b.close_picker();
    assert_eq!(b.open_picker(0, Zone::Main), None);
    assert_eq!(b.picker().unwrap().current().unwrap().set, "b");
}

#[test]
fn set_and_language_filters_compose_and_language_change_clears_set() {
    let mut b = picking();
    b.set_printings(
        7,
        vec![
            printing("a", "1", "en", &["nonfoil"]),
            printing("a", "1", "de", &["nonfoil"]),
            printing("b", "2", "en", &["nonfoil"]),
        ],
        true,
    );
    assert_eq!(b.picker().unwrap().sets().len(), 2);
    b.picker_set_set(Some(0));
    assert_eq!(b.picker().unwrap().len(), 2);
    b.picker_set_lang(Some("de"));
    assert_eq!(b.picker().unwrap().len(), 1);
    assert_eq!(b.picker().unwrap().set(), None);
    assert_eq!(b.picker().unwrap().sets().len(), 2);
}

#[test]
fn editing_a_default_print_selects_the_reference_instead_of_the_newest_promo() {
    let mut b = picking();
    b.close_picker();
    assert!(b.add_print(0, Zone::Main, PrintChoice::default()));
    b.open_row_picker(0, Zone::Main);
    let mut reference = printing("old", "1", "en", &["nonfoil"]);
    reference.scryfall_id = "reference".into();
    b.set_printings(
        7,
        vec![printing("promo", "1", "en", &["foil"]), reference],
        true,
    );
    let p = b.picker().unwrap();
    assert_eq!(p.at(), 1);
    assert_eq!(p.finish(), Finish::Normal);
    assert!(!p.force_finish());
}

#[test]
fn refreshing_metadata_preserves_the_selected_art_and_cosmetic_finish() {
    let mut b = picking();
    let prints = vec![
        printing("a", "1", "en", &["nonfoil"]),
        printing("b", "2", "de", &["nonfoil"]),
    ];
    b.set_printings(7, prints.clone(), true);
    b.picker_go(1);
    b.picker_force_finish();
    b.picker_set_finish(Finish::Etched);
    b.refresh_printings();
    b.set_printings(7, prints.into_iter().rev().collect(), true);
    let p = b.picker().unwrap();
    assert_eq!(p.current().unwrap().set, "b");
    assert_eq!(p.finish(), Finish::Etched);
    assert!(p.force_finish());
}

#[test]
fn set_autocomplete_searches_codes_and_names_across_languages() {
    let mut b = picking();
    let mut en = printing("abc", "1", "en", &["nonfoil"]);
    en.set_name = "English title".into();
    let mut de = printing("abc", "1", "de", &["nonfoil"]);
    de.set_name = "Deutscher Titel".into();
    b.set_printings(
        7,
        vec![en, de, printing("xyz", "2", "en", &["nonfoil"])],
        true,
    );
    b.picker_set_lang(Some("de"));
    b.focus_on(BuildField::PickerSet);
    assert_eq!(b.picker().unwrap().matching_sets(), vec![0, 1]);
    for query in ["ABC", "English", "DEUTSCHER"] {
        b.set_focused(query);
        assert_eq!(b.picker().unwrap().matching_sets(), vec![0]);
    }
    b.set_focused("xyz");
    b.picker_choose_set();
    assert_eq!(b.picker().unwrap().set(), Some("xyz"));
    assert_eq!(b.picker().unwrap().lang(), None);
    assert!(!b.picker().unwrap().set_open());
    b.focus_on(BuildField::PickerSet);
    assert_eq!(b.picker().unwrap().matching_sets(), vec![0, 1]);
}

#[test]
fn cosmetic_finishes_roundtrip_through_the_deck_picker() {
    for finish in [Finish::Holographic, Finish::Glitter, Finish::Galaxy] {
        let mut b = picking();
        b.set_printings(7, vec![printing("a", "1", "en", &["nonfoil"])], true);
        b.picker_force_finish();
        b.picker_set_finish(finish);
        assert_eq!(b.picker().unwrap().finish(), finish);
        b.picker_confirm();
        b.open_row_picker(0, Zone::Main);
        assert_eq!(b.picker().unwrap().finish(), finish);
        assert!(b.picker().unwrap().force_finish());
    }
}

#[test]
fn refreshing_printings_repairs_a_disappeared_language_set_combination() {
    let mut b = picking();
    b.set_printings(
        7,
        vec![
            printing("a", "1", "de", &["nonfoil"]),
            printing("b", "1", "de", &["nonfoil"]),
        ],
        true,
    );
    b.picker_set_lang(Some("de"));
    b.picker_set_set(Some(0));
    b.refresh_printings();
    b.set_printings(
        7,
        vec![
            printing("a", "1", "en", &["nonfoil"]),
            printing("b", "1", "de", &["nonfoil"]),
        ],
        true,
    );
    let p = b.picker().unwrap();
    assert_eq!(p.lang(), Some("de"));
    assert_eq!(p.set(), None);
    assert_eq!(p.current().unwrap().set, "b");
}

#[test]
fn opening_artwork_invalidates_pending_paste_but_closing_does_not_raise_keyboard() {
    let mut b = picking();
    b.close_picker();
    b.focus_on(BuildField::Search);
    let before = b.focus_epoch();
    b.open_picker(0, Zone::Main);
    assert_ne!(before, b.focus_epoch());
    b.focus_on(BuildField::PickerSet);
    let epoch = b.focus_epoch();
    b.close_picker();
    assert_eq!(b.focus(), BuildField::Search);
    assert_eq!(b.focus_epoch(), epoch);
}

/// The card window (windows-b6 §A.3) has two doors and one state: the row
/// opens it on the card with the primary in reach, the picture on the
/// printings; both are the same window.
#[test]
fn the_card_window_remembers_its_door() {
    let mut b = picking();
    assert_eq!(b.picker().map(Picker::door), Some(Door::Picture));
    assert_eq!(
        b.inspecting(),
        Some(0),
        "the picture's door is the window too"
    );
    b.stop_inspecting();
    assert!(b.picker().is_none());
    let _ = b.inspect(0);
    assert_eq!(b.picker().map(Picker::door), Some(Door::Row));
    assert_eq!(
        b.picker().and_then(Picker::list),
        None,
        "a pool card walks the results"
    );
}

/// Opened on a deck row, the window walks that zone's rows, whichever
/// door; the door is kept as it moves.
#[test]
fn the_card_window_walks_the_list_it_came_from() {
    let mut b = builder();
    assert!(b.add(0, Zone::Main));
    assert!(b.add(1, Zone::Main));
    let _ = b.inspect_row(0, Zone::Main);
    let picker = b.picker().expect("open");
    assert_eq!(picker.door(), Door::Row);
    assert_eq!(picker.list(), Some(Zone::Main));
    let first = b.inspecting();
    let (moved, _) = b.window_neighbour(1);
    assert!(moved);
    assert_ne!(b.inspecting(), first);
    assert_eq!(
        b.picker().map(Picker::door),
        Some(Door::Row),
        "the door is kept"
    );
    let (moved, _) = b.window_neighbour(1);
    assert!(!moved, "nothing past the last row");
}

/// The steppers write the deck at once and respect the copy limit; a
/// choice that changes nothing writes a row byte for byte as before.
#[test]
fn the_card_window_steppers_respect_the_copy_limit() {
    let mut b = picking();
    for _ in 0..4 {
        assert!(b.window_step(Zone::Main, true));
    }
    assert!(!b.window_step(Zone::Main, true), "a fifth copy is refused");
    assert_eq!(b.count_of(0, Zone::Main), 4);
    assert_eq!(b.rows(Zone::Main), vec!["4 Lightning Bolt".to_string()]);
    assert!(b.window_step(Zone::Main, false));
    assert_eq!(b.count_of(0, Zone::Main), 3);
    assert!(b.picker().is_some(), "the steppers never close the window");
}

/// Opened on a deck row, − and + move that row, and the row the window
/// holds follows, so Apply printing still finds it.
#[test]
fn the_card_window_follows_its_row_through_the_steppers() {
    let mut b = picking();
    b.close_picker();
    assert!(b.add(0, Zone::Main));
    assert!(b.add(0, Zone::Main));
    let _ = b.open_row_picker(0, Zone::Main);
    assert!(b.window_step(Zone::Main, true));
    assert_eq!(b.count_of(0, Zone::Main), 3);
    b.set_printings(
        7,
        vec![printing("m11", "149", "en", &["nonfoil", "foil"])],
        true,
    );
    b.picker_set_finish(Finish::Foil);
    assert!(b.picker_confirm(), "Apply printing finds the row it holds");
    assert_eq!(b.count_of(0, Zone::Main), 3);
    let rows = b.rows(Zone::Main);
    assert!(rows[0].starts_with("3 Lightning Bolt"), "{rows:?}");
    assert!(rows[0].contains("*F*"), "{rows:?}");
}

/// The registry's reference printing knows nothing but its id, and says so
/// in no words of its own: the picker names it in the player's language
/// (`Phrase::ReferencePrinting`), where it once wrote English on every
/// table (the beta.6 review, offline).
#[test]
fn a_printing_that_knows_only_its_id_has_no_label_of_its_own() {
    assert_eq!(Printing::default().label(), None);
    assert_eq!(
        printing("lea", "161", "en", &["nonfoil"])
            .label()
            .as_deref(),
        Some("LEA · #161")
    );
}

/// A gateway without a catalog answers the reference printing alone. A row
/// that names another printing is still shown as itself — the window once
/// showed the reference, and Apply would have rewritten the row to it.
#[test]
fn a_rows_own_printing_stands_when_the_gateway_knows_only_the_reference() {
    let mut b = picking();
    b.close_picker();
    let own = PrintChoice {
        set: Some("M11".into()),
        collector_number: Some("149".into()),
        finish: Some(Finish::Foil),
        ..PrintChoice::default()
    };
    assert!(b.add_print(0, Zone::Main, own));
    let before = b.rows(Zone::Main);
    b.open_row_picker(0, Zone::Main);
    let shown = |b: &DeckBuilder| {
        let p = b.picker().unwrap();
        let c = p.current().unwrap();
        (c.set.clone(), c.collector_number.clone(), p.finish())
    };
    let m11 = ("M11".to_string(), "149".to_string(), Finish::Foil);
    assert_eq!(shown(&b), m11, "before the answer");
    let mut reference = printing("", "", "en", &["nonfoil"]);
    reference.scryfall_id = "reference".into();
    b.set_printings(7, vec![reference], false);
    let p = b.picker().unwrap();
    assert!(!p.loading() && !p.from_catalog());
    assert_eq!(p.len(), 2, "the row's own printing and the reference");
    assert_eq!(shown(&b), m11, "after it");
    assert!(b.picker_confirm());
    assert_eq!(
        b.rows(Zone::Main),
        before,
        "Apply on the row's own printing changes nothing"
    );
}

/// While the client asks Scryfall for more than the gateway's one printing,
/// the window is not loading — it shows what it has — and says it is looking;
/// the next answer, whatever it is, ends the looking.
#[test]
fn looking_for_more_printings_ends_with_the_next_answer() {
    let mut b = picking();
    let reference = printing("", "", "en", &["nonfoil"]);
    b.set_printings(7, vec![reference.clone()], false);
    b.widen_printings(8);
    assert!(!b.picker().unwrap().widening(), "another card's door");
    b.widen_printings(7);
    let p = b.picker().unwrap();
    assert!(p.widening() && !p.loading());
    b.set_printings(7, vec![reference], false);
    assert!(!b.picker().unwrap().widening(), "the door gave up");
    b.widen_printings(7);
    b.set_printings(
        7,
        vec![
            printing("a", "1", "en", &["nonfoil"]),
            printing("b", "2", "en", &["nonfoil"]),
        ],
        true,
    );
    let p = b.picker().unwrap();
    assert!(!p.widening() && p.from_catalog());
    b.widen_printings(7);
    assert!(
        !b.picker().unwrap().widening(),
        "a catalog's answer is not widened"
    );
}

#[test]
fn spires_picker_retains_each_of_the_ten_per_copy_color_pairs() {
    use baylee_core::color::{Color, ColorPair};
    for (at, first) in Color::ALL.iter().enumerate() {
        for second in &Color::ALL[at + 1..] {
            let mut b = DeckBuilder::new();
            b.set_pool(
                vec![card(
                    baylee_core::generated::index::CRYPTIC_SPIRES.get(),
                    "Cryptic Spires",
                    "",
                    0,
                    &["Land"],
                )],
                true,
            );
            b.set_name("Circles");
            b.open_picker(0, Zone::Main);
            assert!(!b.picker_choices_valid());
            assert!(!b.picker_confirm());
            let pair = ColorPair::new(*first, *second);
            b.picker_set_circles(pair);
            assert!(b.picker_confirm());
            assert_eq!(
                b.entries(Zone::Main)[0].print.choices.circled_colors,
                Some(pair)
            );
            b.open_row_picker(0, Zone::Main);
            assert_eq!(b.picker().unwrap().circles(), Some(pair));
            assert_eq!(b.picked_choice().choices.circled_colors, Some(pair));
        }
    }
}

#[test]
fn spires_picker_rejects_circles_outside_the_commanders_identity() {
    use baylee_core::color::{Color, ColorPair};
    let mut commander = card(1, "Blue Commander", "{U}", 1, &["Legendary", "Creature"]);
    commander.commander = true;
    let mut b = DeckBuilder::new();
    b.set_pool(
        vec![
            card(
                baylee_core::generated::index::CRYPTIC_SPIRES.get(),
                "Cryptic Spires",
                "",
                0,
                &["Land"],
            ),
            commander,
        ],
        true,
    );
    assert!(b.set_commander(1));
    b.open_picker(0, Zone::Main);
    b.picker_set_circles(ColorPair::new(Color::Blue, Color::Green));
    assert_eq!(b.picker().unwrap().circles(), None);
    assert!(!b.picker_choices_valid());
}

fn spires_review_builder() -> DeckBuilder {
    let mut b = DeckBuilder::new();
    let mut leader = card(1, "Blue Commander", "{U}", 1, &["Legendary", "Creature"]);
    leader.commander = true;
    b.set_pool(
        vec![
            card(
                baylee_core::generated::index::CRYPTIC_SPIRES.get(),
                "Cryptic Spires",
                "",
                0,
                &["Land"],
            ),
            leader,
            card(2, "Forest", "", 0, &["Land"]),
        ],
        true,
    );
    b.set_name("Circles");
    b
}

#[test]
fn imported_spires_choices_round_trip_and_commander_changes_block_saving() {
    let mut b = spires_review_builder();
    b.load(
        "spires",
        "Circles",
        &["1 Cryptic Spires circles=GU".into()],
        &[],
        &[],
    );
    assert_eq!(b.rows(Zone::Main), vec!["1 Cryptic Spires circles=GU"]);
    assert!(!b.problems(crate::i18n::Lang::En).iter().any(|p| p.blocking));
    assert!(b.set_commander(1));
    assert!(b.problems(crate::i18n::Lang::En).iter().any(|p| p.blocking));
    let row = b
        .entries(Zone::Main)
        .iter()
        .position(|entry| entry.slot == 0)
        .unwrap();
    b.open_row_picker(row, Zone::Main);
    assert!(!b.picker_choices_valid());
    assert!(!b.picker_confirm());
    assert_eq!(b.count_of(0, Zone::Main), 1);
}

#[test]
fn spires_choices_are_required_at_every_direct_add_boundary() {
    use baylee_core::color::{Color, ColorPair};
    let mut b = spires_review_builder();
    assert!(!b.add(0, Zone::Main));
    b.open_picker(0, Zone::Main);
    assert!(!b.window_add(Zone::Side));
    assert!(!b.window_step(Zone::Main, true));
    b.picker_set_circles(ColorPair::new(Color::Blue, Color::Green));
    assert!(b.window_add(Zone::Side));
    assert!(b.window_step(Zone::Main, true));
    let choices = b.entries(Zone::Main)[0].print.clone();
    assert!(!b.add_print(2, Zone::Main, choices));
    assert_eq!(b.count_of(2, Zone::Main), 0);
}

#[test]
fn imported_missing_or_unexpected_circles_block_save_without_dropping_rows() {
    let mut b = spires_review_builder();
    for row in ["1 Cryptic Spires", "1 Forest circles=GU"] {
        b.load("invalid", "Circles", &[row.into()], &[], &[]);
        assert_eq!(b.rows(Zone::Main), vec![row]);
        assert!(b.problems(crate::i18n::Lang::En).iter().any(|p| p.blocking));
        b.open_row_picker(0, Zone::Main);
        assert!(!b.picker_choices_valid());
        assert!(!b.picker_confirm());
    }
}

fn blocked(index: u32, name: &str) -> crate::lobby::BlockedCard {
    crate::lobby::BlockedCard {
        index,
        name: name.to_string(),
        reason: "misprinted".to_string(),
        until: None,
    }
}

#[test]
fn blocked_cards_are_marked_by_index_and_replaced_as_a_whole() {
    let mut b = builder();
    assert!(b.blocked(3).is_none(), "a fresh builder knows no block");
    b.set_blocked(vec![blocked(3, "Lightning Bolt"), blocked(5, "Sol Ring")]);
    assert_eq!(
        b.blocked(3).map(|c| c.name.as_str()),
        Some("Lightning Bolt")
    );
    assert_eq!(b.blocked(5).map(|c| c.name.as_str()), Some("Sol Ring"));
    assert!(b.blocked(1).is_none());
    b.set_blocked(vec![blocked(5, "Sol Ring")]);
    assert!(b.blocked(3).is_none(), "replaced, not merged");
    assert!(b.blocked(5).is_some());
}

/// A block is marked, never acted on here: the pool and the results stand.
#[test]
fn a_blocked_card_stays_in_the_pool() {
    let mut b = builder();
    let before = b.results().len();
    b.set_blocked(vec![blocked(3, "Lightning Bolt")]);
    assert_eq!(b.results().len(), before);
}

#[test]
fn forgetting_the_pool_forgets_the_blocked_cards() {
    let mut b = builder();
    b.set_blocked(vec![blocked(3, "Lightning Bolt")]);
    b.forget_pool();
    assert!(b.blocked(3).is_none());
}

/// A table about `pool()`: the Bolt is rare in `m21` and legal in Modern, the
/// Ring banned in Commander, and the rest it was never told about.
fn pool_facts() -> std::sync::Arc<crate::cardquery::PoolFacts> {
    use baylee_cardtext::{CardLine, PoolFactsBody, PoolSet};
    let table = PoolFactsBody::assemble(
        vec![PoolSet {
            code: "m21".to_string(),
            name: "Core Set 2021".to_string(),
        }],
        vec![
            CardLine {
                index: 3,
                legalities: [("modern".to_string(), "legal".to_string())].into(),
                printed: vec![("m21".to_string(), "rare".to_string())],
            },
            CardLine {
                index: 5,
                legalities: [("commander".to_string(), "banned".to_string())].into(),
                printed: vec![("m21".to_string(), "uncommon".to_string())],
            },
        ],
    );
    std::sync::Arc::new(table.into())
}

fn names_of(b: &DeckBuilder) -> Vec<String> {
    b.results()
        .iter()
        .map(|slot| b.pool()[*slot].name.clone())
        .collect()
}

/// A search written before the table arrived is answered when it does, and
/// until then the builder knows why its list is empty.
#[test]
fn a_filter_on_the_table_waits_for_it_and_says_so() {
    let mut b = builder();
    b.set_text("r:rare");
    assert!(b.results().is_empty());
    assert!(b.search_lacks_pool_facts());

    b.set_pool_facts(pool_facts());
    assert_eq!(names_of(&b), ["Lightning Bolt"]);
    assert!(!b.search_lacks_pool_facts());

    b.set_text("banned:commander");
    assert_eq!(names_of(&b), ["Sol Ring"]);
    b.set_text("s:m21 -f:modern");
    assert!(b.results().is_empty(), "the Ring has no verdict in Modern");
    b.set_text("t:creature");
    assert!(!b.search_lacks_pool_facts());
}

/// A table with nothing in it, as a gateway with no catalog sends, is no
/// table: the builder must not read it as "no card here is rare".
#[test]
fn an_empty_table_is_no_table() {
    let mut b = builder();
    b.set_pool_facts(std::sync::Arc::default());
    b.set_text("-r:rare");
    assert!(b.results().is_empty());
    assert!(b.search_lacks_pool_facts());
}

#[test]
fn the_table_is_asked_for_once_and_forgotten_with_the_pool() {
    let mut b = builder();
    assert!(b.ask_pool_facts());
    assert!(b.pool_facts_pending());
    assert!(!b.ask_pool_facts(), "once a session");
    b.set_pool_facts(pool_facts());
    assert!(!b.pool_facts_pending());
    b.forget_pool();
    assert!(b.pool_facts().is_none());
    assert!(b.ask_pool_facts(), "and again in the next one");
    b.pool_facts_unavailable();
    assert!(!b.pool_facts_pending());
    assert!(b.pool_facts().is_none());
    b.retry_pool_facts();
    assert!(b.ask_pool_facts());
    b.retry_pool_facts();
    assert!(
        !b.ask_pool_facts(),
        "a retry never overlaps an in-flight read"
    );
    b.set_pool_facts(pool_facts());
    b.retry_pool_facts();
    assert!(
        b.pool_facts().is_none(),
        "a failed refresh cannot reuse stale verdicts"
    );
    assert!(b.ask_pool_facts());
}

#[test]
fn cards_in_deck_and_sideboard_are_hidden_by_default_and_shown_when_toggled_off() {
    let lobby = crate::lobby::Lobby::default();
    assert!(lobby.builder().hide_in_deck());
    assert!(lobby.builder().hide_in_sideboard());

    let mut b = builder();
    assert!(b.hide_in_deck());
    assert!(b.hide_in_sideboard());
    assert!(!b.filtered(), "default switches do not mark filters dirty");
    assert!(
        b.chips_in_force().is_empty(),
        "empty zones hide nothing yet"
    );

    let bolt = b.slot_of("Lightning Bolt").unwrap();
    let wrath = b.slot_of("Wrath of God").unwrap();
    assert!(b.add(bolt, Zone::Main));
    assert!(!b.results().contains(&bolt), "main-deck card hidden");
    assert!(b.chips_in_force().contains(&Chip::HideInDeck));
    assert!(!b.chips_in_force().contains(&Chip::HideInSideboard));

    assert!(b.add(wrath, Zone::Side));
    assert!(!b.results().contains(&wrath), "sideboard card hidden");
    assert!(b.chips_in_force().contains(&Chip::HideInSideboard));

    // Toggling off `hide_in_deck` shows main-deck cards so 2nd–4th copies can
    // be added directly from the pool in 60-card formats, while keeping
    // sideboard cards hidden.
    b.toggle_hide_in_deck();
    assert!(!b.hide_in_deck());
    assert!(b.filtered());
    assert!(b.results().contains(&bolt));
    assert!(!b.results().contains(&wrath));
    assert!(b.add(bolt, Zone::Main));
    assert!(b.add(bolt, Zone::Main));
    assert!(b.add(bolt, Zone::Main));
    assert_eq!(b.count_of(bolt, Zone::Main), 4);

    // Toggling off `hide_in_sideboard` reveals sideboard cards as well.
    b.toggle_hide_in_sideboard();
    assert!(!b.hide_in_sideboard());
    assert!(b.results().contains(&wrath));

    // Resetting filters restores both switches to their default ON state.
    b.clear_filters();
    assert!(b.hide_in_deck());
    assert!(b.hide_in_sideboard());
    assert!(!b.filtered());
    assert!(!b.results().contains(&bolt));
    assert!(!b.results().contains(&wrath));

    // Removing the last copy from a zone immediately returns it to the pool.
    assert!(b.remove(wrath, Zone::Side));
    assert!(b.results().contains(&wrath));
}

#[test]
fn window_neighbour_steps_past_pool_card_hidden_after_window_add() {
    let mut b = builder();
    // Alphabetical order: Forest, Grizzly Bears, Lightning Bolt, Sol Ring, Wrath of God.
    let bears = b.slot_of("Grizzly Bears").unwrap();
    let bolt = b.slot_of("Lightning Bolt").unwrap();
    let sol_ring = b.slot_of("Sol Ring").unwrap();
    let _ = b.inspect(bolt);
    assert!(b.window_add(Zone::Main));
    assert!(!b.results().contains(&bolt));

    let (moved_right, _) = b.window_neighbour(1);
    assert!(moved_right);
    assert_eq!(b.inspecting(), Some(sol_ring));

    let _ = b.inspect(sol_ring);
    assert!(b.window_add(Zone::Main));
    let (moved_left, _) = b.window_neighbour(-1);
    assert!(moved_left);
    assert_eq!(b.inspecting(), Some(bears));
}
