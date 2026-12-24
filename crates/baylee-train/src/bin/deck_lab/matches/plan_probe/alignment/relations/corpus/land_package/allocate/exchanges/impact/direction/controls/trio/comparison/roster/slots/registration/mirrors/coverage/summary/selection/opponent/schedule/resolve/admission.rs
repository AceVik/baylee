//! One reference-print registration per original library, including the
//! reverse-row check. `ranked::registration` does not consult the ban list.
use super::super::super::super::super::super::super::super::super::super::super::super::super::super::super::super::{Count, partition};
use super::super::super::super::super::super::super::super::super::super::usage::highlander_choices;
use super::super::super::super::super::super::super::super::{Counts, Submission, reference};
use super::{BTreeMap, HIGHLANDER, LISTS, Result, ensure};
use baylee_cards::{decks, formats::SINGLETON_SIZE, print_rules};
use baylee_core::card_metadata::DeckChoices;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Category {
    Accepted,
    Size,
    Unknown,
    Choices,
    Printing,
    OtherRejection,
    Below,
    Above,
    Order,
    RoundTrip,
    OtherCheck,
}

fn rejection(main: &Counts, reason: &str) -> Category {
    match reason {
        "unknown ranked card" => Category::Unknown,
        "deck too large"
        | "invalid ranked deck size"
        | "invalid ranked card count"
        | "ranked decks hold at most 250 cards including sideboard and commanders" => {
            Category::Size
        }
        "missing Oracle identity" | "invalid printing UUID" => Category::Printing,
        _ if main.keys().any(|&id| {
            print_rules::validate_choices(id, DeckChoices::default())
                .err()
                .as_deref()
                == Some(reason)
        }) =>
        {
            Category::Choices
        }
        _ => Category::OtherRejection,
    }
}

fn classify(main: &Counts) -> Category {
    let failure = match reference(main) {
        Ok(Submission::Accepted(_)) => return Category::Accepted,
        Ok(Submission::Rejected(reason)) => return rejection(main, &reason),
        Err(error) => error.to_string(),
    };
    // Keep local verification faults distinct from matching rejections
    // of both submissions. Never surface an error containing card data.
    match failure.as_str() {
        "unknown ranked card" => return Category::Unknown,
        "deck too large" => return Category::Size,
        "inconsistent registration after reversing rows" => return Category::Order,
        _ => {}
    }
    let copies: u64 = main.values().map(|&n| u64::from(n)).sum();
    if copies < SINGLETON_SIZE as u64 {
        return Category::Below;
    }
    if copies > SINGLETON_SIZE as u64 {
        return Category::Above;
    }
    for &id in main.keys() {
        let name = decks::whole_name(id).or_else(|| {
            baylee_cards::by_index(id)?
                .faces
                .first()
                .map(|face| face.name)
        });
        if name.and_then(decks::by_name) != Some(id) {
            return Category::RoundTrip;
        }
    }
    Category::OtherCheck
}

#[test]
#[ignore = "one aggregate reference-print admission check of the original Highlander learning mains"]
fn learning_highlander_opponent_admission() -> Result<()> {
    use Category::*;
    let learn = partition::pinned()
        .map_err(|_| anyhow::anyhow!("partition unavailable"))?
        .learn;
    let decks: Vec<_> = learn.iter().map(|(deck, _)| deck).collect();
    let choices =
        highlander_choices(&decks).map_err(|_| anyhow::anyhow!("learning admission changed"))?;
    let mut population = Count::default();
    let mut sources: BTreeMap<_, _> = decks.iter().map(|d| (d.deck_hash.as_str(), *d)).collect();
    ensure!(sources.len() == decks.len());
    let mut mains = Vec::new();
    for (id, family, _, places) in choices {
        let deck = sources
            .remove(id)
            .ok_or_else(|| anyhow::anyhow!("missing source"))?;
        ensure!(deck.family == family && deck.format == HIGHLANDER && deck.leaders.is_empty());
        population.add(family, places);
        mains.push(&deck.main);
    }
    ensure!(population.totals() == (1111, LISTS, LISTS));
    let mut counts = [0usize; 11];
    for main in mains {
        counts[classify(main) as usize] += 1;
    }
    ensure!(counts.iter().sum::<usize>() == LISTS);
    let n = |category: Category| counts[category as usize];
    println!(
        concat!(
            "\nlearning_highlander_opponent_admission lists={} accepted={} blocked={} banlist_checked=0 ",
            "size={} unknown_card={} deck_choices={} print_or_oracle={} other_rejection={} ",
            "lab_below_100={} lab_above_100={} inconsistent_order={} name_roundtrip={} other_check={}"
        ),
        LISTS,
        n(Accepted),
        LISTS - n(Accepted),
        n(Size),
        n(Unknown),
        n(Choices),
        n(Printing),
        n(OtherRejection),
        n(Below),
        n(Above),
        n(Order),
        n(RoundTrip),
        n(OtherCheck),
    );
    Ok(())
}

#[test]
fn categories_only_use_known_failures_and_separate_the_lab_size_check() {
    use Category::*;
    use baylee_core::generated::index::{CRYPTIC_SPIRES, FOREST};
    let main = Counts::from([(FOREST, 100)]);
    assert!(classify(&main) == Accepted);
    assert!(classify(&Counts::from([(FOREST, 99)])) == Below);
    assert!(classify(&Counts::from([(FOREST, 101)])) == Above);
    assert!(rejection(&main, "invalid ranked card count") == Size);
    assert!(rejection(&main, "unknown ranked card") == Unknown);
    assert!(rejection(&main, "missing Oracle identity") == Printing);
    assert!(rejection(&main, "banned: private") == OtherRejection);
    let choices = Counts::from([(CRYPTIC_SPIRES, 1)]);
    let error = print_rules::validate_choices(CRYPTIC_SPIRES, DeckChoices::default()).unwrap_err();
    assert!(rejection(&choices, &error) == Choices);
    assert!(rejection(&main, &error) == OtherRejection);
}
