use super::*;
use crate::ranked::tests::facts;

pub(in crate::ranked) fn list(
    id: u8,
    version: u32,
    name: &str,
    rows: &[(u16, &str, Section)],
) -> DeckList {
    DeckList {
        deck: SetupDeck {
            id: [id; 16],
            version,
            format: Format::Standard,
            name: name.into(),
            exchanges: 0,
        },
        reserve: Vec::new(),
        cards: rows
            .iter()
            .map(|(count, name, section)| DeckCard {
                count: *count,
                name: (*name).to_owned(),
                section: *section,
            })
            .collect(),
    }
}

fn forests(id: u8, version: u32, count: u16) -> DeckList {
    list(id, version, "Forests", &[(count, "Forest", Section::Main)])
}

/// Every deck in the draw that a host would seat is offered, one that it
/// would refuse is reported with its reasons, and nothing is said twice.
#[test]
fn only_checked_decks_of_the_draw_are_offered() {
    let mut rack = Rack::default();
    let facts = facts("l", Vec::new());
    let (good, short, other) = (forests(1, 3, 60), forests(2, 1, 40), forests(3, 1, 61));
    rack.draws(vec![
        good.deck.clone(),
        short.deck.clone(),
        other.deck.clone(),
    ]);
    assert_eq!(
        rack.wanted(),
        [([1; 16], 3), ([2; 16], 1), ([3; 16], 1)],
        "each version is fetched once"
    );
    for deck in [good, short, other] {
        rack.keep(deck);
    }
    assert!(rack.wanted().is_empty());
    assert!(
        rack.offers().is_empty(),
        "not before Central knows the check"
    );
    let checks = rack.check(&facts);
    assert!(checks.iter().all(DeckCheck::valid), "{checks:?}");
    let Verdict::Refused { problems } = &checks[1].verdict else {
        panic!("{checks:?}")
    };
    assert!(problems[0].contains("40"), "{problems:?}");
    rack.told(checks);
    assert!(rack.check(&facts).is_empty(), "nothing new to say");
    let offers = rack.offers();
    assert!(DeckOffer::all_valid(&offers));
    assert_eq!(offers[0].decks.len(), 2, "one of two is drawn at Central");

    // Taken out of the draw, it is offered no more and still played where a
    // match was made with it.
    let digest = rack.by_digest(&offers[0].decks[0]).unwrap().1.digest;
    rack.draws(vec![forests(2, 1, 40).deck]);
    assert!(rack.offers().is_empty());
    assert!(rack.by_digest(&digest).is_some());
}

/// A host's refusal at a match is told to Central and takes the deck out of
/// the offers; so does a card blocked since.
#[test]
fn a_refusal_and_a_new_block_reach_central() {
    let mut rack = Rack::default();
    let deck = forests(1, 1, 60);
    rack.draws(vec![deck.deck.clone()]);
    rack.keep(deck);
    let before = facts("l", Vec::new());
    let checks = rack.check(&before);
    rack.told(checks);
    let digest = rack.offers()[0].decks[0];
    rack.refuse(digest, "a host refused this deck at a match");
    assert!(rack.offers().is_empty(), "at once, before Central is told");
    let told = rack.check(&before);
    assert!(
        matches!(&told[..], [DeckCheck { verdict: Verdict::Refused { problems }, .. }]
            if problems[0].contains("at a match")),
        "{told:?}"
    );

    let mut rack = Rack::default();
    let deck = forests(1, 1, 60);
    rack.draws(vec![deck.deck.clone()]);
    rack.keep(deck);
    let checks = rack.check(&before);
    rack.told(checks);
    let forest = baylee_cards::decks::by_name("Forest").unwrap();
    let mut after = facts(
        "l",
        vec![baylee_client_core::lobby::BlockedCard {
            index: forest.get(),
            name: "Forest".into(),
            reason: "a fault".into(),
            until: None,
        }],
    );
    after.fetched = "2026-11-27T03:30:00Z".into();
    let told = rack.check(&after);
    assert!(
        matches!(
            &told[..],
            [DeckCheck {
                verdict: Verdict::Refused { .. },
                ..
            }]
        ),
        "{told:?}"
    );
    rack.told(told);
    assert!(rack.offers().is_empty());
}

/// A deck recalled for a running match is that match's deck or none.
#[test]
fn a_recalled_deck_is_the_matchs_own() {
    let mut rack = Rack::default();
    let digest = freeze(&forests(1, 1, 60)).unwrap().digest;
    assert!(rack.recalled(forests(1, 1, 61), &digest).is_none());
    assert!(rack.by_digest(&digest).is_none());
    let deck = rack.recalled(forests(1, 1, 60), &digest).unwrap();
    assert_eq!(deck.digest, digest);
    assert_eq!(rack.by_digest(&digest).unwrap().0, ([1; 16], 1));
}

/// The rows go to the check and back unchanged, the commanders apart.
#[test]
fn rows_go_both_ways() {
    let deck = list(
        1,
        1,
        "Bears",
        &[
            (1, "Kamahl, Fist of Krosa", Section::Commander),
            (40, "Forest", Section::Main),
            (2, "Grizzly Bears", Section::Side),
        ],
    );
    let read = rows(&deck);
    assert_eq!(read.commanders, ["Kamahl, Fist of Krosa"]);
    assert_eq!(read.main, ["40 Forest"]);
    assert_eq!(read.sideboard, ["2 Grizzly Bears"]);
    assert_eq!(cards(&read), Some(deck.cards));
}

/// Whatever a reason holds, Central takes the report.
#[test]
fn a_refusal_stays_within_centrals_bounds() {
    let many: Vec<String> = (0..20)
        .map(|n| format!("fault {n}\nwith\u{202E} {}", "x".repeat(400)))
        .collect();
    for why in [many, Vec::new(), vec![String::new()]] {
        let check = DeckCheck {
            deck: [1; 16],
            version: 1,
            verdict: refusal(&why),
        };
        assert!(check.valid(), "{check:?}");
    }
}
