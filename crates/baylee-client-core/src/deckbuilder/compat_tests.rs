//! A client from before 0.6.1 at a gateway of now: its pool holds the cards no
//! game takes too, and a deck with them loads.

use serde::Deserialize;

/// A pool row as 0.6.0 reads it. Written off once; it must not follow the real
/// one.
#[derive(Deserialize)]
#[allow(dead_code)] // what is never looked at still has to be read
#[allow(clippy::struct_excessive_bools)] // as it was
struct OldCard {
    index: u32,
    name: String,
    english_name: String,
    mana_cost: String,
    cmc: u32,
    colors: String,
    identity: String,
    type_line: String,
    kinds: Vec<String>,
    stats: Option<String>,
    #[serde(default)]
    oracle_text: String,
    #[serde(default)]
    coverage: OldCoverage,
    #[serde(default)]
    note: Option<String>,
    #[serde(default)]
    commander: bool,
    #[serde(default)]
    partners: Vec<u32>,
    #[serde(default)]
    basic_land: bool,
    #[serde(default)]
    has_back_image: bool,
    #[serde(default)]
    double_faced: bool,
    #[serde(default)]
    scryfall_id: String,
    #[serde(default)]
    oracle_id: String,
    #[serde(default)]
    alt_names: Vec<String>,
    #[serde(default)]
    foreign_names: Vec<String>,
    #[serde(default)]
    flavor_names: Vec<String>,
    #[serde(default)]
    shared_flavor_names: Vec<String>,
}

#[derive(Deserialize, Default, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
enum OldCoverage {
    Implemented,
    Generated,
    Partial,
    #[default]
    Unimplemented,
}

#[test]
fn a_client_from_before_reads_every_row_and_takes_a_missing_card_for_a_stub() {
    let rows = baylee_cards::pool::every_row();
    let mut missing = 0;
    for row in rows {
        let text = serde_json::to_string(row).unwrap();
        let old: OldCard = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{text}: {e}"));
        assert_eq!(
            (old.index, &old.english_name),
            (row.index, &row.english_name)
        );
        // By default it hides what it reads as a stub, and no more than that.
        let hidden = old.coverage == OldCoverage::Unimplemented;
        assert!(!hidden || !row.plays(), "{} is hidden", row.english_name);
        missing += usize::from(hidden);
    }
    assert!(
        missing > 100,
        "the cards without a definition are among them"
    );
}
