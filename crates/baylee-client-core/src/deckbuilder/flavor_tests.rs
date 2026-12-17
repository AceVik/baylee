//! Flavor names as a way in: a pasted deck line or a search that names a
//! card by the in-world name a Universes Beyond or Secret Lair print carries
//! reaches the card, which stays itself.
//!
//! The 0.4.1 smoke test typed "Volcano of Roku's Island", Valakut, the
//! Molten Pinnacle's name on TLE 61, and found nothing. The rows below are
//! fixtures in the shape `/pool` sends them; no card list is copied.

use super::transfer::{Flavor, Review, Stage, Transfer};
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_deckio::FormatId;

const VOLCANO: &str = "Volcano of Roku's Island";
const VALAKUT: &str = "Valakut, the Molten Pinnacle";

fn card(index: u32, name: &str) -> PoolCard {
    PoolCard {
        index,
        name: name.to_string(),
        english_name: name.to_string(),
        kinds: vec!["Land".to_string()],
        type_line: "Land".to_string(),
        coverage: Coverage::Implemented,
        scryfall_id: format!("registry-print-{index}"),
        ..PoolCard::default()
    }
}

/// Slots, in order: Valakut 0 (printed as Volcano of Roku's Island), Lightning
/// Bolt 1, Jace's Erasure 2, Shadowed Land 3 (a flavor name that spells
/// Lightning Bolt, which a gateway would never send), Fixture Tower 4 (a
/// flavor name another card prints too), Fixture Beacon 5 and Fixture Hill 6
/// (one name the gateway did not call shared, on both), Fixture Spark 7 (a
/// flavor name that spells Lightning Bolt's German name, which the gateway
/// does not drop). Lightning Bolt is printed in German as Blitzschlag.
fn pool() -> Vec<PoolCard> {
    let mut valakut = card(10, VALAKUT);
    valakut.flavor_names = vec![VOLCANO.to_string()];
    let mut bolt = card(11, "Lightning Bolt");
    bolt.foreign_names = vec!["Blitzschlag".to_string()];
    let mut shadowed = card(13, "Shadowed Land");
    shadowed.flavor_names = vec!["Lightning Bolt".to_string()];
    let mut tower = card(14, "Fixture Tower");
    tower.shared_flavor_names = vec!["Cybertron".to_string()];
    let mut beacon = card(15, "Fixture Beacon");
    beacon.flavor_names = vec!["Autobot City".to_string()];
    let mut hill = card(16, "Fixture Hill");
    hill.flavor_names = vec!["Autobot City".to_string()];
    let mut spark = card(17, "Fixture Spark");
    spark.flavor_names = vec!["Blitzschlag".to_string()];
    vec![
        valakut,
        bolt,
        card(12, "Jace's Erasure"),
        shadowed,
        tower,
        beacon,
        hill,
        spark,
    ]
}

fn builder() -> DeckBuilder {
    let mut b = DeckBuilder::new();
    b.set_pool(pool(), true);
    b
}

fn reading(text: &str) -> DeckBuilder {
    let mut b = builder();
    b.open_import();
    b.import_paste(text);
    b
}

fn review(b: &DeckBuilder) -> &Review {
    b.import_review().expect("a deck was read")
}

fn said(b: &DeckBuilder) -> Vec<String> {
    b.import_lines(Lang::En)
        .into_iter()
        .map(|line| line.text)
        .collect()
}

/// The builder's own search finds the card by the name its print carries,
/// and lists it by its own.
#[test]
fn the_builders_search_finds_a_card_by_its_flavor_name() {
    let mut b = builder();
    b.set_text(VOLCANO);
    assert_eq!(b.results(), [0]);
    assert_eq!(b.card(0).map(|c| c.name.as_str()), Some(VALAKUT));
    b.set_text("roku");
    assert_eq!(b.results(), [0]);
    b.set_text("cybertron");
    assert_eq!(b.results(), [4], "a search offers a shared name's card");
}

/// A pasted line named by a flavor name is read as its card: the card's
/// own name, the pool's own printing (the set, number and id the line gave
/// are the flavor print's), the finish it asked for, and one line in the
/// report saying how it was read. The deck that arrives, and its export,
/// say Valakut.
#[test]
fn a_flavor_name_in_a_pasted_deck_is_read_as_its_card() {
    let mut b = reading(&format!("4 {VOLCANO} (TLE) 61 *F*\n"));
    let row = &review(&b).rows()[0];
    assert_eq!(row.slot, Some(0));
    assert_eq!(row.card.name, VALAKUT);
    assert_eq!(row.flavor, Flavor::Read(VOLCANO.to_string()));
    assert_eq!(
        (
            row.card.set.as_deref(),
            row.card.collector_number.as_deref(),
            row.card.scryfall_id.as_deref(),
        ),
        (None, None, None),
        "none of the flavor printing"
    );
    assert_eq!(row.card.finish, Some(baylee_core::preset::Finish::Foil));

    assert!(b.import_confirm(Lang::En), "nothing to ask about");
    let main = b.entries(Zone::Main);
    assert_eq!((main.len(), main[0].slot, main[0].count), (1, 0, 4));
    assert_eq!(main[0].print.set, None);
    assert_eq!(main[0].print.scryfall_id, None);
    let Some(Transfer::Import(importing)) = b.transfer() else {
        panic!("the report is open");
    };
    let Stage::Done(report) = importing.stage() else {
        panic!("taken: {:?}", importing.stage());
    };
    assert_eq!(
        report.flavor_read,
        [(VOLCANO.to_string(), VALAKUT.to_string())]
    );
    assert!(report.left_out.is_empty() && report.shared.is_empty());
    let lines = said(&b);
    assert!(
        lines
            .iter()
            .any(|line| line == &format!("Read as a flavor name: {VOLCANO} → {VALAKUT}")),
        "{lines:?}"
    );

    let text = b.export(FormatId::Baylee).text;
    assert!(text.contains(VALAKUT), "{text}");
    assert!(!text.contains("Volcano"), "{text}");
}

/// A deck taken before the pool arrived holds its rows by name; the flavor
/// name is read when the pool comes, and its printing dropped there too.
#[test]
fn a_held_flavor_name_is_read_when_the_pool_arrives() {
    let mut b = DeckBuilder::new();
    b.open_import();
    b.import_paste(&format!("2 {VOLCANO} (TLE) 61\n"));
    assert!(b.import_confirm(Lang::En));
    assert!(b.entries(Zone::Main).is_empty(), "nothing is known yet");
    b.set_pool(pool(), true);
    let main = b.entries(Zone::Main);
    assert_eq!((main.len(), main[0].slot, main[0].count), (1, 0, 2));
    assert!(main[0].print.is_empty(), "{:?}", main[0].print);
    assert!(b.missing().is_empty());
}

/// A real name always wins: an alias that spells one (which the gateway
/// never sends, and which this pool holds on purpose) is asked last, after
/// the name in every spelling a real name answers to.
#[test]
fn a_real_name_wins_over_a_flavor_name() {
    let b = builder();
    for typed in ["Lightning Bolt", "lightning bolt", "LIGHTNING BOLT"] {
        assert_eq!(b.named(typed), Named::Card(1), "{typed}");
    }
    assert_eq!(b.named(VALAKUT), Named::Card(0));
    assert_eq!(b.named(VOLCANO), Named::Flavor(0));
    assert_eq!(b.named("Nowhere Card"), Named::Unknown);
}

/// A translated name matches only as printed, and a flavor name ignoring
/// case: so a translated name typed in another case must not fall through
/// to a flavor name that spells it. It stays what it was before flavor
/// names existed, a name nobody resolves.
#[test]
fn a_translated_name_in_another_case_is_never_read_as_a_flavor_name() {
    let b = builder();
    assert_eq!(b.named("Blitzschlag"), Named::Card(1));
    for typed in ["blitzschlag", "BLITZSCHLAG"] {
        assert_eq!(b.named(typed), Named::Unknown, "{typed}");
    }
}

/// One flavor name on more than one card names neither, whether the gateway
/// said so or two rows carry it; the row gets no guess, which could only
/// pick one, and the review and the report say why it is left out.
#[test]
fn a_flavor_name_more_than_one_card_prints_names_neither() {
    let b = builder();
    assert_eq!(b.named("Cybertron"), Named::Shared);
    assert_eq!(b.named("cybertron"), Named::Shared);
    assert_eq!(b.named("Autobot City"), Named::Shared);
    assert_eq!(b.slot_of("Cybertron"), None);

    let mut b = reading("1 Cybertron\n1 Autobot City\n1 Lightning Bolt\n");
    for row in &review(&b).rows()[..2] {
        assert_eq!((row.slot, row.guess), (None, None), "{row:?}");
        assert_eq!(row.flavor, Flavor::Shared);
    }
    assert_eq!(review(&b).totals(&b).unknown, 2);
    assert!(!b.import_confirm(Lang::En), "asked first");
    assert!(b.import_confirm(Lang::En));
    let Some(Transfer::Import(importing)) = b.transfer() else {
        panic!("the report is open");
    };
    let Stage::Done(report) = importing.stage() else {
        panic!("taken: {:?}", importing.stage());
    };
    assert_eq!(report.shared, ["Cybertron", "Autobot City"]);
    assert!(report.left_out.is_empty(), "{:?}", report.left_out);
    let lines = said(&b);
    assert!(
        lines
            .iter()
            .any(|line| line == "Left out, a flavor name of more than one card: 2"),
        "{lines:?}"
    );
    assert!(lines.iter().any(|line| line == "  Cybertron"), "{lines:?}");
}

/// A flavor name's case and apostrophe variants are read exactly as a real
/// name's are: another case resolves, and a curly apostrophe is offered as
/// a near spelling, one press away. Taking that offer for a flavor name
/// reads it as the name itself would have been, without its printing.
#[test]
fn a_flavor_names_variants_are_read_as_a_real_names_are() {
    let variants = [
        (VOLCANO.to_string(), "Jace's Erasure".to_string()),
        (VOLCANO.to_lowercase(), "jace's erasure".to_string()),
        (VOLCANO.to_uppercase(), "JACE'S ERASURE".to_string()),
        (
            VOLCANO.replace('\'', "\u{2019}"),
            "Jace\u{2019}s Erasure".to_string(),
        ),
    ];
    for (alias, own) in &variants {
        let b = reading(&format!("1 {alias} (TLE) 61\n1 {own}\n"));
        let rows = review(&b).rows();
        assert_eq!(
            (rows[0].slot.is_some(), rows[0].guess.is_some()),
            (rows[1].slot.is_some(), rows[1].guess.is_some()),
            "{alias} against {own}"
        );
        assert_eq!(rows[0].slot.or(rows[0].guess), Some(0), "{alias}");
        assert_eq!(rows[1].slot.or(rows[1].guess), Some(2), "{own}");
    }

    let curly = &variants[3].0;
    let mut b = reading(&format!("1 {curly} (TLE) 61\n"));
    assert_eq!(review(&b).rows()[0].flavor, Flavor::Guessed);
    b.import_row_guess(0);
    let row = &review(&b).rows()[0];
    assert_eq!((row.slot, row.card.name.as_str()), (Some(0), VALAKUT));
    assert_eq!(row.flavor, Flavor::Read(curly.clone()));
    assert_eq!(row.card.set, None, "none of the flavor printing");
}
