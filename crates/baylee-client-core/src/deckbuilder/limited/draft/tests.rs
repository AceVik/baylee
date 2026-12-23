use super::{MIN_MAIN, Zone};
use crate::{deckbuilder::DeckBuilder, i18n::Lang};
use baylee_cards::draft::{DraftPhase, DraftSource, DraftView};
use baylee_core::ids::CardIndex;
use baylee_draft::Draft;

fn view() -> DraftView {
    let mut draft = Draft::new(&DraftSource::Baylee { set: None }, vec![false, true], 7).unwrap();
    while draft.phase() == DraftPhase::Picking {
        draft.timeout();
    }
    draft.view(0).unwrap()
}

fn editor(view: &DraftView) -> DeckBuilder {
    DeckBuilder::for_draft("Draft", &view.pool, view.basics, &view.main).unwrap()
}

fn sorted(mut cards: Vec<CardIndex>) -> Vec<CardIndex> {
    cards.sort_unstable();
    cards
}

#[test]
fn the_suggested_deck_opens_as_it_is_and_what_is_left_is_the_sideboard() {
    let view = view();
    let deck = editor(&view);
    assert!(deck.drafted() && deck.adventure() && !deck.dirty() && deck.saveable());
    assert_eq!(sorted(deck.drafted_main()), sorted(view.main.clone()));
    let station = view.main.iter().filter(|c| view.basics.contains(c)).count();
    let drafted = view
        .pool
        .iter()
        .filter(|c| !view.basics.contains(c))
        .count();
    assert_eq!(deck.left_over(), drafted + station - view.main.len());
    // The basics head the pool side in their own order, and no card whose
    // copies are all in the deck stands on it.
    let shown = deck.results();
    assert_eq!(shown[..5], [0, 1, 2, 3, 4]);
    let copies = |slot: usize| {
        let card = deck.card(slot).unwrap().index;
        view.pool.iter().filter(|c| c.get() == card).count()
    };
    for &slot in &shown[5..] {
        assert!(usize::from(deck.count_of(slot, Zone::Main)) < copies(slot));
    }
    assert_eq!(
        shown[5..]
            .iter()
            .map(|&s| copies(s) - usize::from(deck.count_of(s, Zone::Main)))
            .sum::<usize>(),
        deck.left_over()
    );
    assert!(deck.save().is_none(), "a draft deck is no library deck");
}

#[test]
fn one_copy_moves_at_a_time_and_thirty_nine_are_too_few() {
    let view = view();
    let mut deck = editor(&view);
    assert_eq!(deck.drafted_main().len(), MIN_MAIN);
    let (slot, left) = (deck.entries(Zone::Main)[0].slot, deck.left_over());
    assert!(!deck.station(slot));
    assert!(deck.remove(slot, Zone::Main));
    assert_eq!(deck.left_over(), left + 1);
    assert!(deck.results().contains(&slot), "it is in the sideboard now");
    assert!(!deck.saveable());
    assert!(deck.overview(Lang::En).count.contains("39"));
    assert!(deck.add(slot, Zone::Main));
    assert!(deck.saveable());
    // Basics never run out, and a deck over forty is allowed.
    for _ in 0..30 {
        assert!(deck.add(1, Zone::Main));
    }
    assert!(deck.saveable());
    let card = deck.card(slot).unwrap().index;
    let drafted = view.pool.iter().filter(|c| c.get() == card).count();
    while usize::from(deck.count_of(slot, Zone::Main)) < drafted {
        assert!(deck.add(slot, Zone::Main));
    }
    assert!(!deck.add(slot, Zone::Main), "no copy that was not drafted");
    assert!(!deck.add(1, Zone::Side), "there is no third place");
}

#[test]
fn suggested_lands_keep_the_spells_and_land_on_forty() {
    let view = view();
    let mut deck = editor(&view);
    let spells = |deck: &DeckBuilder| {
        sorted(
            deck.drafted_main()
                .into_iter()
                .filter(|card| !view.basics.contains(card))
                .collect(),
        )
    };
    let before = spells(&deck);
    // Whatever stood there of basics, too many or none.
    for extra in [0, 25] {
        for _ in 0..extra {
            deck.add(0, Zone::Main);
        }
        let main = deck.with_lands();
        assert!(deck.lay_out(&main));
        assert_eq!(deck.drafted_main().len(), MIN_MAIN);
        assert_eq!(spells(&deck), before);
    }
    // Every colour of the spells can be made, and no other land is there.
    for (slot, letter) in "WUBRG".chars().enumerate() {
        let asked = before.iter().any(|&card| {
            let face = &baylee_cards::by_index(card).unwrap().faces[0];
            baylee_cards::pool::letters(face.mana_cost.colors()).contains(letter)
        });
        assert_eq!(deck.count_of(slot, Zone::Main) > 0, asked, "{letter}");
    }
    // Nothing coloured at all still makes a deck of forty.
    assert!(deck.lay_out(&[]));
    assert_eq!(deck.with_lands().len(), MIN_MAIN);
}

#[test]
fn a_copy_nobody_drafted_is_never_laid_out() {
    let view = view();
    let mut deck = editor(&view);
    let before = deck.drafted_main();
    let foreign = baylee_cards::decks::by_name("Black Lotus").unwrap();
    assert!(!view.pool.contains(&foreign));
    assert!(!deck.lay_out(&[foreign]));
    let own = view.pool.iter().find(|c| !view.basics.contains(c)).unwrap();
    assert!(!deck.lay_out(&vec![*own; 90]));
    assert_eq!(deck.drafted_main(), before);
    assert!(DeckBuilder::for_draft("Draft", &view.pool, view.basics, &[foreign]).is_none());
}
