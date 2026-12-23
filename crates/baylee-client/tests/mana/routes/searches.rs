//! What a search of the own library teaches the client, on tables a real
//! engine dealt: which card searches is read off the stack, a fetch land after
//! it was sacrificed included, and a find counts once the game has taken it.

use super::*;
use baylee_client::searched::Searches;
use baylee_client_core::browser::{BrowseRow, Names};
use baylee_client_core::searched::{Memory, Often};
use baylee_core::generated::index;
use baylee_core::ids::CardIndex;

impl Table {
    fn counted(library: &str, hand: &[&str], mine: &[&str], theirs: &[&str]) -> Self {
        let mut table = Self::open(library, hand, mine, theirs);
        table.duel.searches = Searches::of("deck".into(), Memory::default());
        table
    }

    /// Hands the duel the view and the question the way the host does.
    fn meet(&mut self) {
        let view = self.duel.view.take().expect("synced");
        self.duel.receive_view(view);
        let pending = self.engine.pending().clone();
        self.duel.receive_choice(pending);
    }

    /// Answers the way there until this seat searches a library.
    fn reach_the_search(&mut self) {
        for _ in 0..60 {
            let pending = self.engine.pending().clone();
            if matches!(pending, Pending::ChooseCards { player, .. } if player == ME)
                && !self.view().looking_at.is_empty()
            {
                self.meet();
                return;
            }
            let answer = match pending {
                Pending::YesNo { .. } => PlayerAction::YesNo(true),
                _ => fallback(self.view(), &pending).expect("an answer"),
            };
            self.apply(answer);
        }
        panic!("nobody searched");
    }

    fn rows(&self) -> Vec<BrowseRow> {
        self.duel.browser.rows(
            self.view(),
            self.duel.interaction.as_ref(),
            Names::projected(),
        )
    }

    /// Takes the first card on the sheet and sends it.
    fn take(&mut self) -> PlayerAction {
        let first = self.rows()[0].id;
        let asked = self.duel.interaction.as_mut().expect("asked");
        asked.toggle(first);
        let answer = asked.confirm().expect("one card is enough");
        self.duel.submit(answer.clone());
        self.duel.take_outbox();
        answer
    }

    fn fetch(&mut self) {
        let strand = self.mine("Flooded Strand")[0];
        self.apply(PlayerAction::ActivateAbility {
            source: strand,
            ability_index: 0,
        });
        self.reach_the_search();
    }
}

fn once(card: CardIndex) -> Vec<Often> {
    vec![Often { card, times: 1 }]
}

/// The land is in the graveyard when it searches; it is named all the same.
/// What it found stands first the next time, once, and the other copies stay
/// in the list.
#[test]
fn a_fetch_land_lists_first_what_it_found_before() {
    let strands = ["Flooded Strand", "Flooded Strand"];
    let mut table = Table::counted("Island", &[], &strands, &[]);
    table.fetch();
    assert_eq!(table.mine("Flooded Strand").len(), 1, "one is sacrificed");
    assert_eq!(table.duel.searching(), Some(index::FLOODED_STRAND));
    assert!(table.rows().iter().all(|row| row.often.is_none()));

    let answer = table.take();
    let strand = index::FLOODED_STRAND;
    assert!(table.duel.searches.often(strand).is_empty(), "only sent");
    table.apply(answer);
    table.meet();
    assert_eq!(table.duel.searches.often(strand), once(index::ISLAND));
    assert_eq!(table.duel.searches.searchers(), [strand]);

    table.resolve(&mut nothing);
    table.fetch();
    let rows = table.rows();
    assert!(rows.len() > 2);
    assert_eq!(rows[0].often, Some(1));
    assert!(rows[1..].iter().all(|row| row.often.is_none()));

    // Forgotten, the sheet is what it was.
    table.duel.forget_searches_of(strand);
    assert!(table.rows().iter().all(|row| row.often.is_none()));
    assert!(table.duel.searches.searchers().is_empty());
}

/// A refused answer finds nothing, and neither does one that takes no card.
#[test]
fn a_refused_or_empty_search_is_not_counted() {
    let mut table = Table::counted("Island", &[], &["Flooded Strand"], &[]);
    table.fetch();
    table.take();
    // The view that comes with a refusal shows the library still.
    table.meet();
    table.duel.searches.refused();
    let nothing_found = PlayerAction::ChooseObjects { objects: vec![] };
    table.duel.submit(nothing_found.clone());
    table.duel.take_outbox();
    table.apply(nothing_found);
    table.meet();
    assert!(table.duel.searches.searchers().is_empty());
}

/// A spell and a creature's trigger are named as the card they are on.
#[test]
fn a_spell_and_a_trigger_search_too() {
    for (library, card, searcher, found) in [
        ("Swamp", "Demonic Tutor", index::DEMONIC_TUTOR, index::SWAMP),
        ("Forest", "Wood Elves", index::WOOD_ELVES, index::FOREST),
    ] {
        let lands = [library; 3];
        let mut table = Table::counted(library, &[card], &lands, &[]);
        let id = table.card(card);
        table.click_and_cast(id, &mut nothing);
        table.reach_the_search();
        assert_eq!(table.duel.searching(), Some(searcher), "{card}");
        let answer = table.take();
        table.apply(answer);
        table.meet();
        assert_eq!(table.duel.searches.often(searcher), once(found), "{card}");
    }
}

/// Bribery looks through the opponent's library: nothing of it is kept, and
/// nothing is said about it.
#[test]
fn another_players_library_teaches_nothing() {
    let mut deal = preset("Island", &["Bribery"], &["Island"; 5], &[]);
    let bear = named("Grizzly Bears");
    deal.seats[1].deck = (0..40).map(|_| bear).collect();
    let mut table = Table::dealt(&deal);
    table.duel.searches = Searches::of("deck".into(), Memory::default());
    let bribery = table.card("Bribery");
    let theirs = PlayerId::new(1);
    let mut aim = |_: &PlayerView, pending: &Pending| {
        matches!(pending, Pending::ChooseTargets { .. }).then(|| PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![theirs],
        })
    };
    table.click_and_cast(bribery, &mut aim);
    table.reach_the_search();
    assert_eq!(table.duel.searching(), None);
    let answer = table.take();
    table.apply(answer);
    table.meet();
    assert!(table.duel.searches.searchers().is_empty());
}

/// A table whose deck is not known counts nothing.
#[test]
fn an_unknown_deck_is_not_counted() {
    let mut table = Table::open("Island", &[], &["Flooded Strand"], &[]);
    table.fetch();
    let answer = table.take();
    table.apply(answer);
    table.meet();
    assert!(table.duel.searches.searchers().is_empty());
}
