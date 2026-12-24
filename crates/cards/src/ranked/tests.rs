use super::*;
use baylee_cardtext::{CardLine, PoolFactsBody};
use std::fmt::Write as _;

fn rows(rows: &[&str]) -> Vec<String> {
    rows.iter().map(|s| (*s).to_owned()).collect()
}

fn register(format: &str, cards: &[&str], side: &[&str], leaders: &[&str]) -> Registration {
    registration(format, &rows(cards), &rows(side), &rows(leaders)).unwrap()
}

fn facts(format: &str, verdicts: &[(&str, &str)]) -> PoolFacts {
    let lines = verdicts
        .iter()
        .map(|(name, status)| CardLine {
            index: crate::decks::by_name(name).unwrap().get(),
            legalities: [(format.to_owned(), (*status).to_owned())].into(),
            printed: Vec::new(),
        })
        .collect();
    PoolFactsBody::assemble(Vec::new(), lines).into()
}

#[test]
fn registration_binds_physical_choices_and_zones_but_elo_ignores_sideboarding() {
    let a = register("standard", &["59 Island", "1 Forest"], &["1 Swamp"], &[]);
    let b = register(
        "standard",
        &["1 Forest", "37 Island # ignored", "22 Island"],
        &["1 Swamp"],
        &[],
    );
    let swapped = register("standard", &["59 Island", "1 Swamp"], &["1 Forest"], &[]);
    assert_eq!(a.digest, b.digest);
    assert_eq!(a.deck.main, b.deck.main);
    let pool = rating_pool(&a);
    // The v1 rating identity for an ordinary (non-commander)
    // Forest stays readable after registry, worker or client upgrades.
    let forest = [
        0x01, 0xba, 0xc6, 0xa8, 0xc3, 0x54, 0x54, 0x8a, 0x12, 0x6a, 0x9e, 0xe0, 0xdc, 0x73, 0xf0,
        0x3c, 0xbf, 0xa8, 0xa9, 0x5a, 0x3a, 0xb8, 0x14, 0x98, 0xc1, 0x0c, 0x13, 0x16, 0x9c, 0xc2,
        0x78, 0x8b,
    ];
    assert!(pool.contains(&(forest, 1)));
    assert!(pool.windows(2).all(|pair| pair[0].0 < pair[1].0));
    assert_eq!(pool.iter().map(|entry| entry.1).sum::<u16>(), 61);
    assert_eq!(pool, rating_pool(&swapped));
    assert_ne!(a.digest, swapped.digest);
    let alt = register(
        "standard",
        &[
            "59 Island",
            "1 Forest scryfall=00000000-0000-0000-0000-000000000001",
        ],
        &["1 Swamp"],
        &[],
    );
    assert_eq!(pool, rating_pool(&alt));
    assert_ne!(a.digest, alt.digest);
    let wu = register("highlander", &["1 Cryptic Spires circles=WU"], &[], &[]);
    let wr = register("highlander", &["1 Cryptic Spires circles=WR"], &[], &[]);
    assert_ne!(wu.digest, wr.digest);
    assert_eq!(rating_pool(&wu), rating_pool(&wr));
}

#[test]
fn format_catalog_is_authoritative_for_every_zone() {
    let deck = register("standard", &["60 Forest"], &["1 Island"], &[]).deck;
    let good = facts("standard", &[("Forest", "legal"), ("Island", "legal")]);
    assert!(admit("standard", &deck, &good).is_ok());
    for catalog in [
        facts("modern", &[("Forest", "legal"), ("Island", "legal")]),
        facts("standard", &[("Forest", "legal")]),
        facts("standard", &[("Forest", "legal"), ("Island", "not_legal")]),
        facts("standard", &[("Forest", "legal"), ("Island", "banned")]),
    ] {
        assert!(admit("standard", &deck, &catalog).is_err());
    }
    let short = register("standard", &["59 Forest"], &[], &[]);
    assert!(admit("standard", &short.deck, &good).is_err());
}

#[test]
fn named_bans_match_the_report_in_every_ranked_format() {
    // Sample the paper lists across all three zones. Keep the verdicts
    // in the catalog fixture so a future unban needs no validator change.
    let leader = "Rofellos, Llanowar Emissary";
    for (format, key, deck, banned) in [
        (
            "standard",
            "standard",
            register("standard", &["60 Forest"], &["1 Badgermole Cub"], &[]).deck,
            "Badgermole Cub",
        ),
        (
            "highlander",
            "vintage",
            register("highlander", &["99 Forest", "1 Crusade"], &[], &[]).deck,
            "Crusade",
        ),
        (
            "commander",
            "commander",
            register("commander", &["99 Forest"], &[], &[leader]).deck,
            leader,
        ),
    ] {
        let catalog = facts(key, &[("Forest", "legal"), (banned, "banned")]);
        let report = formats::validate_loaded(
            &deck,
            formats::Rules {
                format,
                facts: Some(&catalog),
                list: None,
            },
        );
        assert_eq!(
            report.problems,
            [formats::Problem::Banned {
                card: crate::decks::by_name(banned).unwrap().get(),
            }],
            "{format}"
        );
        assert!(admit(format, &deck, &catalog).is_err());
        assert!(admit(format, &deck, &facts(key, &[("Forest", "legal")])).is_err());
    }
}

#[test]
fn circled_colours_explain_the_same_commander_rejection_as_ranked() {
    let leader = "Thalia, Guardian of Thraben";
    let deck = register(
        "commander",
        &["98 Plains", "1 Cryptic Spires circles=WU"],
        &[],
        &[leader],
    )
    .deck;
    let catalog = facts(
        "commander",
        &[
            ("Plains", "legal"),
            ("Cryptic Spires", "legal"),
            (leader, "legal"),
        ],
    );
    let report = formats::validate_loaded(
        &deck,
        formats::Rules {
            format: "commander",
            facts: Some(&catalog),
            list: None,
        },
    );
    assert_eq!(
        report.problems,
        [formats::Problem::OutsideIdentity {
            card: baylee_core::generated::index::CRYPTIC_SPIRES.get(),
        }]
    );
    assert!(admit("commander", &deck, &catalog).is_err());
}

#[test]
fn ranked_host_rows_hide_personal_notes_and_retain_the_playable_commitment() {
    let registered = register(
        "highlander",
        &[
            "1 Forest (UNH) 140 [de] *F* # Alice's private list",
            "1 Cryptic Spires circles=WU",
        ],
        &["1 Swamp # secret"],
        &["Forest"],
    );
    let [main, side, commanders] = playable_rows(&registered.deck).unwrap();
    assert!(
        main.iter()
            .chain(&side)
            .all(|line| !line.contains('#') && !line.contains("UNH") && !line.contains("[de]"))
    );
    let restored = registration("highlander", &main, &side, &commanders).unwrap();
    assert_eq!(restored.digest, registered.digest);
    assert_eq!(rating_pool(&restored), rating_pool(&registered));
    assert_eq!(commanders, ["Forest"]);
    assert_eq!(
        restored.deck.commanders[0].print.finish,
        baylee_core::preset::Finish::Foil
    );
}

#[test]
fn ranked_finishes_survive_both_host_projections_without_changing_elo() {
    let rows = [
        "1 Forest *H*",
        "1 Forest",
        "1 Forest *E*",
        "1 Forest *F*",
        "1 Forest *G*",
        "1 Forest *S*",
        "1 Forest *H*",
    ];
    let original = register("standard", &rows, &["1 Island *S*"], &[]);
    let plain = register("standard", &["7 Forest"], &["1 Island"], &[]);
    let mut reversed = rows;
    reversed.reverse();
    assert_eq!(
        original.deck.main,
        register("standard", &reversed, &["1 Island *S*"], &[])
            .deck
            .main
    );
    let project = |deck: &LoadedDeck| {
        let [main, side, leaders] = playable_rows(deck).unwrap();
        assert_eq!(main.len(), 6);
        registration("standard", &main, &side, &leaders).unwrap()
    };
    let submitted = project(&original.deck);
    let replicated = project(&submitted.deck);
    for next in [submitted, replicated] {
        assert_eq!(next.deck.main, original.deck.main);
        assert_eq!(next.deck.sideboard, original.deck.sideboard);
        assert_eq!(next.digest, plain.digest);
        assert_eq!(rating_pool(&next), rating_pool(&plain));
    }
}

#[test]
fn highlander_keeps_the_councils_rules_whatever_vintage_says() {
    let catalog = facts(
        "vintage",
        &[
            ("Forest", "legal"),
            ("Mind Stone", "legal"),
            ("Sol Ring", "restricted"),
            ("Skullclamp", "legal"),
        ],
    );
    let refused = |cards: &[&str], side: &[&str], leaders: &[&str]| {
        let deck = register("highlander", cards, side, leaders).deck;
        admit("highlander", &deck, &catalog).err()
    };
    assert_eq!(refused(&["99 Forest", "1 Mind Stone"], &[], &[]), None);
    assert_eq!(
        refused(&["100 Forest", "1 Skullclamp"], &[], &[]),
        None,
        "more than a hundred is a deck, and a card on trial is allowed"
    );
    assert_eq!(
        refused(&["99 Forest"], &[], &[]).as_deref(),
        Some("the deck does not fit European Highlander: it holds 99 cards and needs at least 100")
    );
    assert_eq!(
        refused(&["99 Forest", "1 Sol Ring"], &[], &[]).as_deref(),
        Some("the deck does not fit European Highlander: Sol Ring is banned")
    );
    assert_eq!(
        refused(&["99 Forest", "1 Mind Stone"], &["1 Skullclamp"], &[]).as_deref(),
        Some(
            "the deck does not fit European Highlander: the sideboard holds 1 card and may hold 0"
        )
    );
    assert_eq!(
        refused(
            &["98 Forest", "1 Mind Stone", "1 Sol Ring"],
            &["1 Mind Stone"],
            &[]
        )
        .as_deref(),
        Some(
            "the deck does not fit European Highlander: \
             Mind Stone is in it 2 times and may be 1, \
             the sideboard holds 1 card and may hold 0, \
             Sol Ring is banned"
        )
    );
    assert!(refused(&["100 Forest"], &[], &["Mind Stone"]).is_some());
}

/// The digest names a registration at Central and in a stored match. New
/// deck rules must not move it, or a deck registered before them would no
/// longer be the deck it was.
#[test]
fn a_highlander_registration_keeps_its_digest() {
    // The printing is named, because a card's reference printing moves.
    let print = "scryfall=00000000-0000-0000-0000-000000000001";
    let rows = [
        format!("99 Forest {print}"),
        format!("1 Mind Stone {print}"),
    ];
    let deck = register("highlander", &[&rows[0], &rows[1]], &[], &[]);
    let hex = deck.digest.iter().fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    });
    assert_eq!(
        hex,
        "12378a5e46a106555c4fc867ee52f1c1c9ab7319f365d3f13c88b88a584c46eb"
    );
}

#[test]
fn designated_commanders_have_a_distinct_role_and_are_taken_once() {
    let name = crate::all()
        .find(|def| {
            matches!(
                def.coverage,
                crate::dsl::Coverage::Generated | crate::dsl::Coverage::Implemented
            ) && crate::decks::leader_of(def.index).is_some_and(|l| l.eligible_alone)
                && def
                    .color_identity
                    .contains(baylee_core::color::Color::Green)
        })
        .unwrap()
        .faces[0]
        .name;
    let marked = format!("1 {name}");
    let a = register("commander", &["99 Forest", &marked], &[], &[name]);
    let b = register("commander", &["99 Forest"], &[], &[name]);
    let plain = register("commander", &["99 Forest", &marked], &[], &[]);
    assert_eq!(a.digest, b.digest);
    assert_eq!(a.deck.main.len(), 99);
    assert_ne!(rating_pool(&a), rating_pool(&plain));
    let catalog = facts("commander", &[("Forest", "legal"), (name, "legal")]);
    assert!(admit("commander", &a.deck, &catalog).is_ok());
    assert!(admit("commander", &plain.deck, &catalog).is_err());
    assert!(
        registration(
            "commander",
            &rows(&["99 Forest"]),
            &[],
            &rows(&[name, name])
        )
        .is_err()
    );
}

#[test]
fn malformed_rows_and_huge_counts_are_rejected_before_expansion() {
    for row in [
        "4294967295 Forest",
        "0 Forest",
        "1 Not A Card",
        "1 Forest scryfall=no",
        "1 Forest circles=WU",
    ] {
        assert!(
            registration("standard", &rows(&[row]), &[], &[]).is_err(),
            "{row}"
        );
    }
    assert!(
        registration(
            "standard",
            &rows(&["60 Forest"]),
            &rows(&["16 Island"]),
            &[]
        )
        .is_err()
    );
    assert!(registration("unknown", &rows(&["60 Forest"]), &[], &[]).is_err());
}
