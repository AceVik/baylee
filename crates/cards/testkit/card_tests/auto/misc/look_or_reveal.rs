//! "Look at the top … cards of your library", played: the table is shown what
//! the player reveals, and nothing else.
//!
//! Below rules revision 6 these cards revealed every card they only look at.
//! What the other seats' views and logs hold is tested beside the host's
//! other promises about hidden cards (`view/tests/revealed.rs`).

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::event::GameEvent;
use lk::P0;

/// Plays `card` with `top` on the library, takes the first `taken` of them, and
/// returns the cards looked at, those taken and each reveal the table saw.
#[track_caller]
fn plays(
    revision: u16,
    card: CardIndex,
    top: &[CardIndex],
    taken: usize,
) -> (Engine<RegistryLookup>, Vec<ObjectId>, Vec<Vec<ObjectId>>) {
    let hand: Vec<CardIndex> = std::iter::once(card).chain(top.iter().copied()).collect();
    // A legendary sorcery needs a legendary creature.
    let mut e = lk::game_at(
        revision,
        SEED,
        &[index::KAMAHL_FIST_OF_KROSA],
        &[],
        &hand,
        &[],
    );
    lk::float(&mut e, P0, &ManaColor::ALL.map(|color| (color, 5)));
    let top: Vec<ObjectId> = top.iter().map(|&c| lk::put_on_top(&mut e, P0, c)).collect();
    let since = e.state().journal.last_seq();
    lk::announce(&mut e, P0, card, 0, 4, &[], &[]);
    let (player, options) = lk::card_choice(&mut e);
    assert_eq!(player, P0);
    assert!(
        top[..2].iter().all(|id| options.contains(id)),
        "{options:?}"
    );
    assert!(!options.contains(&top[2]), "the third is of no such kind");
    lk::choose(&mut e, &top[..taken]);
    lk::settle(&mut e);
    let shown = e
        .state()
        .journal
        .entries()
        .iter()
        .filter(|entry| entry.seq > since)
        .filter_map(|entry| match &entry.event {
            GameEvent::Revealed { cards, .. } => Some(cards.clone()),
            _ => None,
        })
        .collect();
    (e, top, shown)
}

/// The card, what lies on the library (the third is no choice), how many cards
/// it looks at, how many are taken, and where the taken and the others go.
type Look = (CardIndex, [CardIndex; 3], usize, usize, Zone, Zone);

const LOOKS: [Look; 3] = [
    // "… look at the top seven cards of your library. You may reveal an
    // Equipment or Vehicle card from among them and put it into your hand."
    (
        index::ASTOR_BEARER_OF_BLADES,
        [
            index::SMUGGLER_S_COPTER,
            index::BONESPLITTER,
            index::LIGHTNING_BOLT,
        ],
        7,
        1,
        Zone::Hand,
        Zone::Library,
    ),
    // "Look at the top five cards of your library. You may reveal any number
    // of artifact cards from among them and put the revealed cards into your
    // hand."
    (
        index::FORGING_THE_ANCHOR,
        [
            index::ORNITHOPTER,
            index::BONESPLITTER,
            index::LIGHTNING_BOLT,
        ],
        5,
        2,
        Zone::Hand,
        Zone::Library,
    ),
    // "Look at the top X cards of your library. You may put any number of land
    // and/or legendary permanent cards with mana value X or less from among
    // them onto the battlefield. Put the rest into your graveyard."
    (
        index::KAMAHL_S_DRUIDIC_VOW,
        [
            index::ISAMARU_HOUND_OF_KONDA,
            index::ISLAND,
            index::LIGHTNING_BOLT,
        ],
        4,
        2,
        Zone::Battlefield,
        Zone::Graveyard,
    ),
];

#[test]
fn a_look_at_the_library_reveals_only_what_its_player_takes() {
    for (card, library, looked, taken, to, rest) in LOOKS {
        for revision in [5, 6] {
            let (e, top, shown) = plays(revision, card, &library, taken);
            for (at, &id) in top.iter().enumerate() {
                let zone = if at < taken { to } else { rest };
                assert_eq!(lk::zone_of(&e, id), zone, "{card:?} at {revision}");
            }
            if revision == 6 {
                assert_eq!(shown, [top[..taken].to_vec()], "{card:?}");
            } else {
                assert_eq!(shown.len(), 1, "a game from before the fix: {card:?}");
                assert_eq!(shown[0].len(), looked, "{card:?}");
                assert!(top.iter().all(|id| shown[0].contains(id)), "{card:?}");
            }
        }
    }
}

#[test]
fn a_player_who_takes_nothing_reveals_nothing() {
    for (card, library, _, _, _, rest) in LOOKS {
        let (e, top, shown) = plays(6, card, &library, 0);
        assert!(shown.is_empty(), "{card:?}: {shown:?}");
        assert!(
            top.iter().all(|&id| lk::zone_of(&e, id) == rest),
            "{card:?}"
        );
    }
}
