//! `--rules-revision`: the trainer reads each card as that rules revision
//! plays it (`baylee_train::card_revision`). One test in a binary of its
//! own, because the revision is set once for the whole process.

// Looks cards up, so this test holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;
use baylee_core::ids::CardIndex;
use baylee_train::card_revision;
use baylee_train::cardstructure::{catalog, digest};

/// Every card's own catalog, by digest.
fn digests(cards: &[u32]) -> Vec<String> {
    cards
        .iter()
        .map(|&card| digest(&catalog(&[card]).expect("a pool card")).expect("a digest"))
        .collect()
}

/// At revision 0 the cards a fix for a later revision changed read as the
/// copies that revision plays (`baylee_cards::legacy`): their catalogs,
/// their card tables and the definition itself; every other card reads as
/// it did. A second, other revision is refused.
#[test]
fn revision_zero_reads_exactly_the_cards_a_later_fix_changed_as_they_were() {
    let fixed: Vec<u32> = baylee_cards::all()
        .filter(|card| baylee_cards::legacy::before(card.index, 0).is_some())
        .map(|card| card.index.get())
        .collect();
    assert!(
        fixed.len() >= 5,
        "Pixie, Stature, Tetsuko, Thieves' Tools and Urza's Saga at least: {fixed:?}"
    );
    let others: Vec<u32> = baylee_cards::all()
        .map(|card| card.index.get())
        .filter(|card| !fixed.contains(card))
        .step_by(499)
        .collect();
    let fixed_now = digests(&fixed);
    let others_now = digests(&others);
    let table_now = baylee_cards::carddsl::card_summary_table(&fixed);
    assert_eq!(card_revision::revision(), None);

    card_revision::read_at(0).expect("the first revision is taken");
    assert_eq!(card_revision::revision(), Some(0));
    assert_eq!(
        digests(&others),
        others_now,
        "a card no fix changed reads as before"
    );
    let fixed_then = digests(&fixed);
    for (index, card) in fixed.iter().enumerate() {
        let read = card_revision::card(CardIndex::new(*card)).expect("a pool card");
        let old = baylee_cards::legacy::before(CardIndex::new(*card), 0).expect("its copy");
        assert!(
            std::ptr::eq(read, old),
            "{} reads its revision-0 copy",
            read.name()
        );
        assert_ne!(
            fixed_then[index],
            fixed_now[index],
            "{}: the copy's catalog is not the fixed card's",
            read.name()
        );
    }
    assert_ne!(
        baylee_cards::carddsl::card_summary_table_at(&fixed, card_revision::revision()),
        table_now,
        "the card table reads the copies"
    );

    card_revision::read_at(0).expect("the same revision again is no change");
    assert!(
        card_revision::read_at(1).is_err(),
        "a process reads its cards at one revision"
    );
}
