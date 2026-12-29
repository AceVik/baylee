//! Naming a card: the rows the deck builder's search leaves, the question's
//! own restriction beside it, and what a row answers.

use super::*;
use baylee_core::ids::PlayerId;
use baylee_core::types::{SupertypeSet, TypeSet};

const NOTHING: TypeSet = TypeSet::EMPTY;

fn card_name_rows<'a>(
    search: impl Into<Search<'a>>,
    types: TypeSet,
    excluded_types: TypeSet,
) -> Vec<ChoiceOption> {
    super::card_name_rows(search, types, excluded_types, SupertypeSet::EMPTY)
}

fn name_restriction(types: TypeSet, excluded_types: TypeSet, lang: Lang) -> Option<String> {
    super::name_restriction(types, excluded_types, SupertypeSet::EMPTY, lang)
}

fn labels(rows: &[ChoiceOption]) -> Vec<&str> {
    rows.iter().map(|row| row.label.as_str()).collect()
}

/// The pool as a client in `name`'s language is served it: Lightning Bolt by
/// that name, and a name in a third language filed where no search reads.
fn served(name: &str, foreign: &str) -> Vec<PoolCard> {
    let index = baylee_cards::decks::by_name("Lightning Bolt")
        .expect("in the pool")
        .get();
    let mut bolt = registry_pool()
        .get(&index)
        .expect("in the registry's rows")
        .clone();
    bolt.name = name.to_string();
    bolt.foreign_names = vec![foreign.to_string()];
    vec![bolt]
}

/// The deck builder's own language, so every criterion it has is here.
#[test]
fn the_search_is_the_deck_builders_with_every_criterion_it_has() {
    let rows = card_name_rows("t:land name:wasteland", NOTHING, NOTHING);
    assert_eq!(labels(&rows), ["Wasteland"]);
    let rows = card_name_rows("name:bolt mv=1 c:r", NOTHING, NOTHING);
    assert!(labels(&rows).contains(&"Lightning Bolt"), "{rows:?}");
    assert!(card_name_rows("name:bolt mv=9", NOTHING, NOTHING).is_empty());
}

/// A row answers what it says: the search moves the rows, and a row's index
/// stays its place in the one fixed order, through `pick`.
#[test]
fn a_row_answers_the_card_it_names_however_the_list_is_narrowed() {
    let bolt = baylee_cards::decks::by_name("Lightning Bolt").expect("in the pool");
    for search in ["lightning bolt", "name:bolt mv=1 c:r"] {
        let rows = card_name_rows(search, NOTHING, NOTHING);
        let row = rows
            .iter()
            .find(|row| row.label == "Lightning Bolt")
            .expect("the row");
        assert_eq!(card_name_at(row.index), Some((bolt, 0)));
        assert_eq!(row.card.map(|card| card.index), Some(bolt), "its preview");
    }
}

/// The question's restriction stands apart from the search: "nonland" holds
/// whatever is typed, and no filter can take it away.
#[test]
fn the_questions_restriction_holds_under_any_search() {
    let rows = card_name_rows("wasteland", NOTHING, TypeSet::LAND);
    assert!(!labels(&rows).contains(&"Wasteland"), "{rows:?}");
    // The question reads the face a row names: a land on one face of a card
    // leaves its other face a name this question takes.
    let rows = card_name_rows("t:land", NOTHING, TypeSet::LAND);
    assert!(
        rows.iter()
            .all(|row| !card_names()[row.index].types.intersects(TypeSet::LAND)),
        "{rows:?}"
    );
    assert!(!card_name_rows("t:land", NOTHING, NOTHING).is_empty());
    assert!(card_name_rows("sol ring", TypeSet::LAND, NOTHING).is_empty());
}

#[test]
fn a_nonbasic_name_question_leaves_out_basic_lands_but_keeps_wasteland() {
    let rows = super::card_name_rows("forest", NOTHING, NOTHING, SupertypeSet::BASIC);
    assert!(!labels(&rows).contains(&"Forest"), "{rows:?}");
    let rows = super::card_name_rows("wasteland", NOTHING, NOTHING, SupertypeSet::BASIC);
    assert!(labels(&rows).contains(&"Wasteland"), "{rows:?}");
}

#[test]
fn the_restriction_is_said_in_words_and_none_is_said_when_there_is_none() {
    assert_eq!(name_restriction(NOTHING, NOTHING, Lang::En), None);
    assert_eq!(
        name_restriction(NOTHING, TypeSet::LAND, Lang::En).as_deref(),
        Some("This question leaves out: Land")
    );
    assert_eq!(
        name_restriction(TypeSet::LAND, NOTHING, Lang::De).as_deref(),
        Some("Diese Frage nimmt nur: Land")
    );
    assert_eq!(
        super::name_restriction(NOTHING, NOTHING, SupertypeSet::BASIC, Lang::En).as_deref(),
        Some("This question leaves out: Basic")
    );
    assert_eq!(
        super::name_restriction(NOTHING, NOTHING, SupertypeSet::BASIC, Lang::De).as_deref(),
        Some("Diese Frage lässt aus: Basis")
    );
}

/// The rule of every search: the client's language and English, and no other.
/// A Spanish client finds the card as Relampago and as Lightning Bolt, and its
/// German name is a third language there.
#[test]
fn a_name_is_found_in_the_clients_language_and_english_and_no_other() {
    let pool = served("Relampago", "Blitzschlag");
    let search = |text| Search {
        text,
        pool: Some(&pool),
        facts: None,
        lists: None,
        asks: None,
    };
    let rows = card_name_rows(search("relampago"), NOTHING, NOTHING);
    let row = rows.first().expect("its own language finds it");
    assert_eq!(
        row.label, "Relampago (Lightning Bolt)",
        "both names are shown"
    );
    assert!(!card_name_rows(search("lightning bolt"), NOTHING, NOTHING).is_empty());
    assert!(card_name_rows(search("blitzschlag"), NOTHING, NOTHING).is_empty());
    // A German client the other way about: Spanish is the third language.
    let pool = served("Blitzschlag", "Relampago");
    let search = |text| Search {
        text,
        pool: Some(&pool),
        facts: None,
        lists: None,
        asks: None,
    };
    assert!(!card_name_rows(search("blitzschlag"), NOTHING, NOTHING).is_empty());
    assert!(card_name_rows(search("relampago"), NOTHING, NOTHING).is_empty());
}

/// A controlled player's question reads and answers the same rows: a row is
/// a place in the pool, and the seat is the interaction's.
#[test]
fn a_controlled_players_question_is_answered_the_same_way() {
    let them = PlayerId::new(1);
    let pending = baylee_engine::choice::Pending::ChooseCardName {
        types: NOTHING,
        excluded_types: TypeSet::LAND,
        excluded_supertypes: SupertypeSet::EMPTY,
        player: them,
    };
    let mut interaction = Interaction::new(pending, them);
    let rows = options(
        &interaction.prompt(),
        Lang::En,
        None,
        "lightning bolt",
        FaceNames::default(),
    )
    .expect("a chooser");
    let row = rows
        .iter()
        .find(|row| row.label == "Lightning Bolt")
        .expect("the row");
    assert!(pick(&mut interaction, row.index));
    assert!(matches!(
        interaction.confirm(),
        Some(baylee_engine::choice::PlayerAction::ChooseCardName { .. })
    ));
}

/// The walk is kept: the frames that ask again ask nothing of the pool.
#[test]
fn asking_again_answers_the_same_rows_and_a_new_search_new_ones() {
    let first = card_name_rows("name:needle", NOTHING, NOTHING);
    assert_eq!(first, card_name_rows("name:needle", NOTHING, NOTHING));
    assert_ne!(first, card_name_rows("name:wasteland", NOTHING, NOTHING));
}

/// The chooser is a pool list, so the table's keys reach it as they reach the
/// deck builder, and without the table it offers no card rather than a wrong
/// one.
#[test]
fn the_table_narrows_the_names_and_without_it_nothing_is_guessed() {
    use baylee_client_core::cardquery::{PoolFacts, PoolFactsBody, PoolSet};
    let index = baylee_cards::decks::by_name("Lightning Bolt")
        .expect("in the pool")
        .get();
    let facts: PoolFacts = PoolFactsBody::assemble(
        vec![PoolSet {
            code: "m21".to_string(),
            name: "Core Set 2021".to_string(),
        }],
        vec![baylee_cardtext::CardLine {
            index,
            legalities: [("modern".to_string(), "legal".to_string())].into(),
            printed: vec![("m21".to_string(), "uncommon".to_string())],
        }],
    )
    .into();
    let pool = served("Relampago", "Blitzschlag");
    let informed = |text| Search {
        text,
        pool: Some(&pool),
        facts: Some(&facts),
        lists: None,
        asks: None,
    };
    assert!(!card_name_rows(informed("s:m21 relampago"), NOTHING, NOTHING).is_empty());
    assert!(!card_name_rows(informed("f:modern relampago"), NOTHING, NOTHING).is_empty());
    assert!(card_name_rows(informed("r:mythic relampago"), NOTHING, NOTHING).is_empty());
    let bare = |text| Search {
        text,
        pool: Some(&pool),
        facts: None,
        lists: None,
        asks: None,
    };
    for line in ["s:m21 relampago", "-s:m21 relampago", "f:modern relampago"] {
        assert!(
            card_name_rows(bare(line), NOTHING, NOTHING).is_empty(),
            "{line}"
        );
    }

    // `list:` comes through the same search, read against what the lobby lent.
    let shelf = baylee_client_core::cardquery::ListShelf::of(
        &[baylee_cardtext::ListRow {
            name: "Kitchen table".to_string(),
            format: "freeform".to_string(),
            indices: vec![index],
            ..baylee_cardtext::ListRow::default()
        }],
        baylee_client_core::i18n::Lang::En,
    );
    let listed = |text| Search {
        text,
        pool: Some(&pool),
        facts: None,
        lists: Some(&shelf),
        asks: None,
    };
    assert!(
        !card_name_rows(listed("list:\"kitchen table\" relampago"), NOTHING, NOTHING).is_empty()
    );
    assert!(
        card_name_rows(
            listed("-list:\"kitchen table\" relampago"),
            NOTHING,
            NOTHING
        )
        .is_empty()
    );
    assert!(card_name_rows(listed("list:frobnicate relampago"), NOTHING, NOTHING).is_empty());
    assert!(card_name_rows(bare("list:\"kitchen table\" relampago"), NOTHING, NOTHING).is_empty());
}

/// QA 06.12.2026, #16: Demonic Consultation, "Forest" typed and its row
/// clicked. The box says how a name is sent before one is chosen and which
/// one is chosen after, and a press on the row names it at once — the
/// chooser has no second OK.
#[test]
fn the_name_chooser_says_what_is_chosen_and_a_press_names_it() {
    let me = PlayerId::new(0);
    let pending = baylee_engine::choice::Pending::ChooseCardName {
        types: NOTHING,
        excluded_types: NOTHING,
        excluded_supertypes: SupertypeSet::EMPTY,
        player: me,
    };
    let mut duel = crate::Duel {
        interaction: Some(Interaction::new(pending, me)),
        ..crate::Duel::default()
    };
    let i = duel.interaction.as_ref().expect("the question");
    assert_eq!(
        naming_hint(i, Lang::En),
        "Type a name, then click it or press Enter."
    );
    let rows =
        options(&i.prompt(), Lang::En, None, "forest", FaceNames::default()).expect("a chooser");
    let forest = rows
        .iter()
        .find(|row| row.label == "Forest")
        .expect("the Forest row")
        .index;
    let mut chosen = Interaction::new(i.pending().clone(), me);
    assert!(pick(&mut chosen, forest));
    assert_eq!(
        naming_hint(&chosen, Lang::En),
        "“Forest” is chosen: press Enter, or click it, to name it."
    );
    assert_eq!(
        naming_hint(&chosen, Lang::De),
        "„Forest“ ist gewählt: Enter oder ein Klick darauf nennt ihn."
    );

    duel.naming.search.field.insert("forest");
    crate::input::pick_choice(&mut duel, forest);
    assert!(
        matches!(
            duel.outbox(),
            [baylee_engine::choice::PlayerAction::ChooseCardName { .. }]
        ),
        "a press on the row names it: {:?}",
        duel.outbox()
    );
}

/// Some names have a sign that a controller's board has not got: an
/// exclamation mark, a slash, brackets. Written without it, each still is among the
/// rows. A name the board has every sign of comes first when it is written out,
/// since the names are in the order of the alphabet.
#[test]
fn a_controllers_board_finds_every_name() {
    use crate::pad::letters::{LETTERS, SIGNS};
    let has = |sign: char| LETTERS.contains(sign) || SIGNS.contains(sign);
    // What many names have is on the board, so that a name is written as it is
    // read.
    let mut left_out = std::collections::BTreeMap::new();
    for row in card_names() {
        let plain = baylee_client_core::prose::sort_key(row.name);
        let signs: std::collections::BTreeSet<char> = plain.chars().filter(|c| !has(*c)).collect();
        for sign in signs {
            *left_out.entry(sign).or_insert(0) += 1;
        }
    }
    assert!(left_out.values().all(|names| *names < 50), "{left_out:?}");
    let (mut looked, mut lost) = (0, Vec::new());
    for (at, row) in card_names().iter().enumerate() {
        let plain = baylee_client_core::prose::sort_key(row.name);
        if plain == row.lower && plain.chars().all(has) {
            continue;
        }
        let written: String = plain
            .chars()
            .map(|sign| if has(sign) { sign } else { ' ' })
            .collect();
        looked += 1;
        let rows = card_name_rows(written.as_str(), NOTHING, NOTHING);
        if !rows.iter().any(|row| row.index == at) {
            lost.push(row.name);
        }
    }
    assert!(looked > 100, "{looked}");
    assert!(lost.is_empty(), "{lost:?}");
    // No sign of the board is there for nothing, and digits are in names.
    let words = |sign: char| {
        card_names()
            .iter()
            .filter(|row| row.name.contains(sign))
            .count()
    };
    let (digits, signs): (Vec<char>, Vec<char>) = SIGNS.chars().partition(char::is_ascii_digit);
    assert!(signs.iter().all(|sign| words(*sign) > 0), "{signs:?}");
    assert!(digits.iter().any(|digit| words(*digit) > 0), "{digits:?}");
}
