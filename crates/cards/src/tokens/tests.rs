use super::*;
use crate::generated_tokens::{GENERATED, LEGACY_ALIASES};

/// How many tokens this file declared when the ledger was seeded. The
/// list only grows, so a reader of it that finds fewer has stopped
/// reading rather than found a shorter file.
const HAND_WRITTEN_FLOOR: usize = 14;

/// Whether a token in [`ALL`] is one a reader wrote rather than one a
/// person did. Hand-written tokens require either a picture or an explicit
/// procedural-face exception; generated tokens have no picture chosen yet.
fn is_generated(token: &TokenDef) -> bool {
    GENERATED.iter().any(|g| std::ptr::eq(*g, token))
}

/// The Snake has no matching printed token; Empower Jace has no supplied
/// image asset. Both use the existing text face, as recorded in
/// `docs/legal.md`, instead of borrowing another token's identity or art.
fn uses_documented_face_fallback(token: &TokenDef) -> bool {
    [
        &SNAKE_1_1_ARTIFACT_POISON,
        &JACE_PLANESWALKER_BLUE,
        &TETRAVITE_1_1_COLORLESS_ARTIFACT_FLYING,
        &WOLVES_OF_THE_HUNT_1_1_GREEN_WOLF,
        &TOWER_HEALING_POTION,
        &TOWER_MANA_POTION,
        &TOWER_SEEDLING,
        &TOWER_GROVE_COMMON,
        &TOWER_GROVE_UNCOMMON,
        &TOWER_GROVE_RARE,
        &TOWER_GROVE_MYTHIC,
    ]
    .into_iter()
    .chain(tower::LIFE_RELICS.into_iter().flatten())
    .chain(tower::GROWTH_RELICS.into_iter().flatten())
    // A run's relics are original items with no printed token to borrow:
    // the hand-written families and the runic catalog alike.
    .chain(tower::run::RUN_RELICS.into_iter().flatten())
    .chain(tower::run::RELICS.into_iter().flatten())
    .any(|fallback| std::ptr::eq(token, fallback))
}

/// Every token this file declares has to be in the ledger, or it has no
/// id: [`token_id`] answers `u16::MAX` for it and the token reaches the
/// table nameless as far as art is concerned. The ledger is written by
/// `cargo xtask codegen`, which does not run in CI — so a token written
/// by hand and never followed by a codegen run is exactly the mistake
/// this catches, and nothing else would.
#[test]
fn every_token_written_here_has_an_id_in_the_ledger() {
    let declared: Vec<&str> = include_str!("../tokens.rs")
        .lines()
        .chain(include_str!("tower.rs").lines())
        .chain(include_str!("tower/chalice.rs").lines())
        .chain(include_str!("tower/hearth.rs").lines())
        .chain(include_str!("tower/amber.rs").lines())
        .chain(include_str!("tower/coil.rs").lines())
        .chain(include_str!("tower/cradle.rs").lines())
        .chain(include_str!("tower/banner.rs").lines())
        .chain(include_str!("tower/harvest.rs").lines())
        .chain(include_str!("tower/roots.rs").lines())
        // The same files, in the same order, as the ledger's writer reads
        // (`xtask/src/tables.rs`): a file named there and not here is a
        // ledger row this test calls undeclared.
        .chain(include_str!("tower/run/opening.rs").lines())
        .chain(include_str!("tower/run/vitality.rs").lines())
        .chain(include_str!("tower/run/growth.rs").lines())
        .chain(include_str!("tower/run/arcane.rs").lines())
        .chain(include_str!("tower/run/runic/generated.rs").lines())
        .filter_map(|line| {
            line.trim()
                .strip_prefix("pub static ")?
                .strip_suffix(": TokenDef = TokenDef {")
        })
        .collect();
    assert!(
        declared.len() >= HAND_WRITTEN_FLOOR,
        "read {} tokens out of this file; the list only grows",
        declared.len()
    );
    // Against the ledger's own text, because what the ledger records is
    // a *constant* and a constant is a name: `ALL` holds the definitions
    // those names resolve to, and two tokens are allowed to be equal
    // there in a way two names never are.
    let ledger = include_str!("../generated_tokens.rs");
    let missing: Vec<&&str> = declared
        .iter()
        .filter(|name| !ledger.contains(&format!("&tokens::{name},")))
        .collect();
    assert!(
        missing.is_empty(),
        "these tokens have no id — run `cargo xtask codegen`: {missing:?}"
    );
    assert_eq!(
        declared.len() + GENERATED.len() + LEGACY_ALIASES.len(),
        ALL.len(),
        "the ledger holds rows this file does not declare"
    );
}

/// A rules definition has one canonical id. A legacy alias keeps the
/// old number readable by pointing to the canonical definition itself.
#[test]
fn no_two_rows_of_the_ledger_are_the_same_token() {
    let mut duplicates = Vec::new();
    for (i, a) in ALL.iter().enumerate() {
        for (j, b) in ALL.iter().enumerate().skip(i + 1) {
            if a == b && !std::ptr::eq(*a, *b) {
                duplicates.push((a.name, i, j));
            }
        }
    }
    assert!(
        duplicates.is_empty(),
        "two ids for one token: {duplicates:?}"
    );
}

/// The id is the art key, so it has to survive the round trip. A token
/// left out of [`ALL`] answers `u16::MAX` and reaches the client with no
/// identity at all — the failure this test exists to catch.
#[test]
fn every_token_answers_to_the_id_it_is_filed_under() {
    for (i, token) in ALL.iter().enumerate() {
        let id = token_id(token);
        let canonical = LEGACY_ALIASES
            .iter()
            .find(|&&(alias, _)| alias == i)
            .map_or(i, |&(_, canonical)| canonical);
        assert_eq!(id as usize, canonical, "{} is misfiled", token.name);
        assert!(std::ptr::eq(
            by_token_id(i as u16).expect("round trip"),
            *token
        ));
    }
    for &(alias, canonical) in LEGACY_ALIASES {
        assert!(canonical < alias && alias < ALL.len());
        assert!(std::ptr::eq(ALL[alias], ALL[canonical]));
    }
    assert!(by_token_id(u16::MAX).is_none());
}

/// Every card that creates a token must name one from this file. A
/// `TokenDef` literal in a card file compiles and works, but it has no
/// id, so the token loses its art the moment it reaches the table — the
/// bug Urza's Saga and Skyclave Apparition both carried.
///
/// Through [`crate::tests::every_card_file`], because this read `src/cards`
/// with a flat `read_dir` for as long as the taxonomy has existed — one
/// `mod.rs` and no cards, an empty worklist reported as a clean pool.
#[test]
fn no_card_file_defines_its_own_token() {
    let mut offenders = Vec::new();
    for (name, text) in crate::tests::every_card_file() {
        // The import line names the type without constructing one; a
        // literal is the `TokenDef {` that follows a `static` or `let`.
        if text.contains("TokenDef {") {
            offenders.push(name);
        }
    }
    offenders.sort();
    assert!(
        offenders.is_empty(),
        "these card files define tokens instead of using `crate::tokens`: {offenders:?}"
    );
}

/// Missing art requires an explicitly documented text-face fallback. A
/// malformed id is always an error: the client builds a URL out of it and
/// requests an image that cannot exist every time the token is drawn.
///
/// The shape checked here is the one `baylee_client_core::images` will
/// accept — a hyphenated 36-character UUID that is not the nil one.
///
/// Only the hand-written half. A generated token has no printing chosen
/// for it and carries an empty id deliberately, which `tokenart::of`
/// filters into "draw the face" — the one honest answer a reader that
/// never saw a picture can give. Choosing art for those is work this
/// test must not pretend has been done.
#[test]
fn every_hand_written_token_has_valid_art_or_a_documented_face_fallback() {
    let mut checked = 0;
    for token in ALL.iter().filter(|t| !is_generated(t)) {
        checked += 1;
        let id = token.scryfall_id;
        if uses_documented_face_fallback(token) {
            assert!(
                id.is_empty(),
                "{} uses its documented procedural face, not borrowed art",
                token.name
            );
            continue;
        }
        assert!(!id.is_empty(), "{} has no art", token.name);
        let parsed = uuid::Uuid::parse_str(id)
            .unwrap_or_else(|error| panic!("{}: invalid art UUID {id}: {error}", token.name));
        assert_eq!(
            parsed.hyphenated().to_string(),
            id,
            "{}: art must use a canonical hyphenated UUID",
            token.name
        );
        assert!(
            !parsed.is_nil(),
            "{}: the nil UUID is well-formed and always wrong",
            token.name
        );
    }
    assert!(
        checked >= HAND_WRITTEN_FLOOR,
        "checked {checked} hand-written tokens; the list only grows"
    );
}

/// Two tokens sharing a picture is not an error — a 1/1 and a 2/2
/// Shapeshifter could reasonably wear the same art — but it has never
/// been what was *meant* here, and a copied line is how it would happen.
/// Empty ids name no picture; the preceding test limits those to the exact
/// documented fallbacks.
#[test]
fn no_two_hand_written_tokens_were_given_the_same_picture_by_accident() {
    let mut ids: Vec<&str> = ALL
        .iter()
        .filter(|t| !is_generated(t))
        .map(|t| t.scryfall_id)
        .filter(|id| !id.is_empty())
        .collect();
    ids.sort_unstable();
    let before = ids.len();
    ids.dedup();
    assert_eq!(before, ids.len(), "two tokens share an art id");
}

/// Without art, the procedural face must still describe Empower's actual
/// blue Jace planeswalker, including its printed zero starting loyalty.
#[test]
fn jaces_procedural_face_keeps_its_planeswalker_identity() {
    const ABILITIES: &[AbilityDef] = &[
        baylee_cards_dsl::loyalty!(-1, &[Effect::surveil(1)]),
        baylee_cards_dsl::loyalty!(-3, &[Effect::draw(1)]),
    ];
    let token = &JACE_PLANESWALKER_BLUE;
    assert!(token.scryfall_id.is_empty());
    assert_eq!(token.name, "Jace");
    assert_eq!(token.colors, ColorSet::from_slice(&[Color::Blue]));
    assert_eq!(token.types, TypeSet::PLANESWALKER);
    assert_eq!(token.supertypes, baylee_core::types::SupertypeSet::EMPTY);
    assert_eq!(
        token.subtypes,
        &[baylee_core::generated::subtypes::planeswalker::JACE]
    );
    assert_eq!((token.power, token.toughness), (None, None));
    assert_eq!(token.loyalty, Some(0));
    assert_eq!(token.keywords, KeywordSet::EMPTY);
    assert_eq!(token.abilities, ABILITIES);
}

/// A token whose name promises a sacrifice outlet and delivers nothing is
/// worse than no token: the player sees a Treasure and cannot spend it.
#[test]
fn the_artifact_tokens_all_carry_their_printed_ability() {
    for token in [&TREASURE, &CLUE, &FOOD, &BLOOD] {
        assert!(
            !token.abilities.is_empty(),
            "{} has no ability to activate",
            token.name
        );
    }
}

/// A sentence row says each ability once, in order: a row one short leaves
/// the last ability unsaid, and one long says a sentence no ability has.
#[test]
fn every_sentence_row_says_each_ability_once() {
    let mut seen = Vec::new();
    for (token, sentences) in SENTENCES.iter().chain(generated_sentences::ROWS) {
        assert_eq!(
            sentences.len(),
            token.abilities.len(),
            "{} has {} abilities and {} sentences",
            token.name,
            token.abilities.len(),
            sentences.len()
        );
        assert!(
            !seen.iter().any(|previous| std::ptr::eq(*previous, *token)),
            "{} has two sentence rows",
            token.name
        );
        seen.push(*token);
    }
    for token in ALL.iter().filter(|token| !token.words.is_empty()) {
        assert_eq!(
            token.words.len(),
            token.abilities.len(),
            "{} says another number of sentences than it has abilities",
            token.name
        );
    }
}

/// The card tokens whose abilities a text face cannot say yet, by name. A
/// token leaving this list is good news; one joining it is a token whose
/// face shows a count where its rules should be — add its sentence from a
/// source (`SENTENCES`) instead of widening this list. Tower items are
/// excluded: their words are the run's own (`tower::ability_text`, and the
/// client's `towerui::words` for a run's relics).
#[test]
fn only_the_known_card_tokens_have_an_unwritten_ability() {
    let card_token_fallbacks = [
        &SNAKE_1_1_ARTIFACT_POISON,
        &JACE_PLANESWALKER_BLUE,
        &TETRAVITE_1_1_COLORLESS_ARTIFACT_FLYING,
        &WOLVES_OF_THE_HUNT_1_1_GREEN_WOLF,
    ];
    let tower = |t: &TokenDef| {
        uses_documented_face_fallback(t)
            && !card_token_fallbacks
                .into_iter()
                .any(|known| std::ptr::eq(t, known))
    };
    let mut unwritten: Vec<&str> = ALL
        .iter()
        .filter(|t| !tower(t))
        .filter(|t| {
            let id = token_id(t);
            (0..t.abilities.len())
                .any(|i| ability_text(id, u32::try_from(i).expect("few")).is_none())
        })
        .map(|t| t.name)
        .collect();
    unwritten.sort_unstable();
    assert_eq!(unwritten, ["Brisela, Voice of Nightmares", "Jace"]);
}
