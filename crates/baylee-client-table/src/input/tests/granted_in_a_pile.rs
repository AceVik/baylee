//! A card in a pile with an ability it was given: Encore in a graveyard, and in
//! exile the ability Q, Stacking the Deck gives to the card it exiled ("Exile a
//! card from your hand: Create a copy of this card."). Either is the row its
//! own ability would be, within reach of the pointer and of the keyboard.

use super::*;
use crate::input::seen_in_a_pile;
use baylee_client_core::BrowseZone;
use baylee_client_core::Lang;
use baylee_client_core::test_support::{ViewBuilder, printed};
use baylee_engine::choice::granted_ability;
use baylee_view::{GrantSource, RulesFace, StackText};

/// The card that was given the ability, and the one that may lie on it.
const GIVEN: u32 = 7;
const COVER: u32 = 8;

/// An ability with a price besides the tap, so that a press asks first.
fn given() -> GrantSource {
    let card = baylee_cards::decks::by_name("Deconstruction Hammer").expect("a pool card");
    GrantSource {
        source: Some(obj(90)),
        rules: Some(RulesFace { card, face: 0 }),
        text: baylee_cards::lines::ability_line(card, 0, 1).map(|line| StackText {
            face: 0,
            line: line.line,
            of: line.of,
        }),
        ..GrantSource::default()
    }
}

/// My priority over a pile that holds the card, `covered` by another or not.
fn table(zone: BrowseZone, covered: bool) -> crate::Duel {
    table_under(zone, u32::from(covered), &[])
}

/// The same under `covers` cards, the last of them on top. Those of `also`
/// were given the ability too.
fn table_under(zone: BrowseZone, covers: u32, also: &[u32]) -> crate::Duel {
    let mut pile: Vec<_> = (0..=covers)
        .map(|n| match n {
            0 => printed(GIVEN, 0, "Storm Crow", 2),
            _ => printed(COVER + n - 1, 0, "Plains", 0),
        })
        .collect();
    let offers: Vec<_> = std::iter::once(GIVEN).chain(also.iter().copied()).collect();
    for card in &mut pile {
        if offers.iter().any(|slot| obj(*slot) == card.id) {
            card.grants = vec![given()];
        }
    }
    let view = ViewBuilder::new(2).with_hand(vec![("Ornithopter", 0, 30)]);
    let view = match zone {
        BrowseZone::Exile(_) => view.with_exile(0, pile),
        _ => view.with_graveyard(0, pile),
    };
    let mut duel = crate::Duel::default();
    duel.receive_view(view.build());
    duel.receive_choice(Pending::Priority {
        player: PlayerId::new(0),
        legal: Box::new(LegalActions {
            can_pass: true,
            abilities: offers
                .iter()
                .map(|slot| (obj(*slot), granted_ability(0)))
                .collect(),
            ..LegalActions::default()
        }),
    });
    crate::rebuild_board(&mut duel);
    duel
}

const PILES: [BrowseZone; 2] = [
    BrowseZone::Graveyard(PlayerId::new(0)),
    BrowseZone::Exile(PlayerId::new(0)),
];

#[test]
fn an_ability_given_to_a_card_in_exile_is_the_row_it_is_in_a_graveyard() {
    let rows = PILES.map(|zone| {
        let duel = table(zone, false);
        let (Some(view), Some(asked)) = (duel.view.as_ref(), duel.interaction.as_ref()) else {
            panic!("a view and a question")
        };
        crate::abilities::options_for(Lang::En, view, asked, obj(GIVEN), None)
    });
    assert_eq!(rows[0], rows[1]);
    let [row] = &rows[1][..] else {
        panic!("one row, got {:?}", rows[1])
    };
    assert_eq!(
        row.action,
        PlayerAction::ActivateAbility {
            source: obj(GIVEN),
            ability_index: granted_ability(0),
        }
    );
    assert_eq!(row.label, "Deconstruction Hammer", "named by its giver");
}

#[test]
fn a_press_opens_that_row_on_the_pile_and_in_the_browser() {
    for zone in PILES {
        let mut duel = table(zone, false);
        assert_eq!(duel.reach_of(obj(GIVEN)), Some(crate::Reach::Offered));
        activate_card(&mut duel, obj(GIVEN));
        assert_eq!(duel.ability_menu, Some(obj(GIVEN)), "{zone:?}");
        assert!(!duel.browser.is_open(), "{zone:?}: the card is lit");

        // Another card lies on it: the pile opens, and its tile is the press.
        let mut duel = table(zone, true);
        activate_card(&mut duel, obj(COVER));
        assert_eq!(duel.ability_menu, None, "{zone:?}");
        assert!(duel.browser.is_open() && duel.browser.is_ticked(zone));
        activate_card(&mut duel, obj(GIVEN));
        assert_eq!(duel.ability_menu, Some(obj(GIVEN)), "{zone:?}");
    }
}

#[test]
fn the_card_cursor_reaches_what_a_pile_offers_and_nothing_else_in_it() {
    for zone in PILES {
        let mut duel = table(zone, true);
        assert_eq!(cursor_grid(&duel), [vec![obj(30)], vec![obj(GIVEN)]]);
        duel.hovered = Some(obj(30));
        move_cursor(&mut duel, 1, 0);
        assert_eq!(duel.hovered, Some(obj(GIVEN)), "{zone:?}");
        activate_card(&mut duel, obj(GIVEN));
        assert_eq!(duel.ability_menu, Some(obj(GIVEN)), "{zone:?}");

        duel.receive_choice(Pending::Priority {
            player: PlayerId::new(0),
            legal: Box::new(LegalActions::default()),
        });
        crate::rebuild_board(&mut duel);
        assert_eq!(cursor_grid(&duel), [vec![obj(30)]], "{zone:?}: no offer");
    }
}

/// The table draws a pile's top four cards and the one under them. A card
/// below those is no stop of the cursor: nobody would see where it is, and the
/// rows a press opened would hide while their keys still worked. The cursor
/// stops where a press opens the browser, which lists the card.
#[test]
fn a_covered_card_is_reached_through_the_browser() {
    for zone in PILES {
        let mut duel = table_under(zone, 5, &[]);
        let top = obj(COVER + 4);
        assert_eq!(cursor_grid(&duel), [vec![obj(30)], vec![top]], "{zone:?}");
        assert!(!seen_in_a_pile(&duel, obj(GIVEN)), "{zone:?}");
        activate_card(&mut duel, top);
        assert_eq!(duel.ability_menu, None, "{zone:?}");
        assert!(duel.browser.is_open() && duel.browser.is_ticked(zone));

        assert_eq!(cursor_grid(&duel), [vec![obj(30)], vec![obj(GIVEN)]]);
        assert!(seen_in_a_pile(&duel, obj(GIVEN)), "{zone:?}");
        move_cursor(&mut duel, 0, 0);
        move_cursor(&mut duel, 1, 0);
        assert_eq!(duel.hovered, Some(obj(GIVEN)), "{zone:?}");
        activate_card(&mut duel, obj(GIVEN));
        assert_eq!(duel.ability_menu, Some(obj(GIVEN)), "{zone:?}");

        duel.browser.close();
        assert!(!seen_in_a_pile(&duel, obj(GIVEN)), "{zone:?}: put away");
    }
}

/// Where the top card is offered itself, a press on it is its own, and the
/// card left lying under the hand opens the pile.
#[test]
fn the_card_left_under_the_hand_opens_the_pile_when_the_top_one_is_offered() {
    for zone in PILES {
        let mut duel = table_under(zone, 6, &[COVER + 5]);
        let (top, rest) = (obj(COVER + 5), obj(COVER + 1));
        assert_eq!(
            cursor_grid(&duel),
            [vec![obj(30)], vec![top, rest]],
            "{zone:?}"
        );
        activate_card(&mut duel, top);
        assert_eq!(duel.ability_menu, Some(top), "{zone:?}");
        activate_card(&mut duel, rest);
        assert_eq!(duel.ability_menu, None, "{zone:?}");
        assert!(duel.browser.is_open() && duel.browser.is_ticked(zone));
    }
}
