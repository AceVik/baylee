//! How the dialog is cut into its bands, and what the rail and the head say.

use super::*;
use baylee_client_core::browser::frame::{Frame, Rail};

/// The dialog as it opens names its piles and has a list a row's three lines
/// are read in.
#[test]
fn a_whole_row_fits_beside_the_rail() {
    let frame = Frame::of(Placement::DEFAULT_W, None);
    assert_eq!(frame.rail, Rail::Named);
    assert!(frame.list >= 640.0, "a list of {}", frame.list);
}

/// At its least size the list still has two rows, and a row a name beside its
/// box and its picture.
#[test]
fn the_smallest_dialog_still_shows_two_rows_with_names() {
    let list = Placement::MIN_H - 2.0 - Frame::chrome(true);
    assert!(list >= 1.9 * TRAY_ROW_H, "{list} for two rows");
    let frame = Frame::of(Placement::MIN_W, None);
    let name = frame.list
        - 2.0 * TRAY_PLATE_SIDE
        - 12.0
        - looks::EDGE
        - 20.0
        - TRAY_BOX
        - TRAY_THUMB_W
        - 3.0 * TRAY_GAP;
    assert!(name >= TRAY_NAME_MIN, "{name} for a name");
}

/// On a phone a question's dialog has the bar's height and the hand's too:
/// neither has an answer to it. A look round the piles leaves both, because
/// the game goes on under it.
#[test]
fn a_question_has_a_phones_whole_height_and_a_look_leaves_the_bar() {
    use baylee_client_core::Interaction;
    use baylee_core::ids::PlayerId;
    use baylee_engine::choice::{ChoicePrompt, Pending};

    // A phone's 844 x 390 in the canvas's units, whose scale is under one.
    let window = Vec2::new(1055.0, 487.5);
    let (top, bottom) = crate::hud::sheet_edges(window);
    FINGER.set(Finger {
        side: 36.0,
        letters: 11.0,
        phone: true,
        whole: window.y - top - crate::shellkit::phone::EDGE,
    });
    let cards: Vec<_> = (1..9).map(|n| printed(n, 0, "Forest", 1)).collect();
    let view = ViewBuilder::new(2).with_graveyard(0, cards).build();
    let question = Interaction::new(
        Pending::ChooseCards {
            player: PlayerId::new(0),
            options: view.graveyards[0].iter().map(|card| card.id).collect(),
            min: 1,
            max: 1,
            prompt: ChoicePrompt::Generic,
            total: None,
        },
        PlayerId::new(0),
    );
    let low = |browser: &Browser, asked: Option<&Interaction>| {
        let band = band_in(window);
        let place = placed(None, browser, asked, &view, band, (0.0, None), None);
        assert!(place.left + place.width <= window.x - crate::hud::PHONE_DOORS);
        top + place.top + place.height
    };
    let mut asks = Browser::new();
    asks.follow(&view, Some(&question));
    assert!(asks.for_choice());
    let asked = low(&asks, Some(&question));
    assert!(asked > window.y - 8.0 && asked <= window.y, "{asked}");
    let mut looks = Browser::new();
    looks.open();
    assert!(low(&looks, None) <= window.y - bottom);
    FINGER.set(Finger::default());
}

/// Three piles of a few cards on a phone with the statistics beside them: a
/// card is never drawn smaller than in the ordinary grid, and the list
/// scrolls.
#[test]
fn a_few_cards_are_not_shrunk_past_reading() {
    use super::table::{PHONE, table};
    let view = ViewBuilder::new(2)
        .with_graveyard(
            0,
            vec![printed(1, 0, "Forest", 1), printed(2, 0, "Island", 2)],
        )
        .with_graveyard(1, vec![printed(3, 1, "Swamp", 3)])
        .with_exile(1, vec![printed(4, 1, "Plains", 4)])
        .build();
    let mut duel = crate::Duel {
        statics: Some(statics()),
        ..Default::default()
    };
    duel.board = Some(baylee_client_core::board::BoardModel::from_view(
        &view,
        baylee_client_core::board::Openings::none(),
        &[],
        crate::cardart::registry(),
    ));
    duel.receive_view(view);
    duel.browser.open();
    duel.browser.toggle_figures();
    let mut table = table(duel, PHONE, crate::shellkit::InputClass::Touch);
    table.wait(60);
    let wide: Vec<_> = table
        .seen::<TrayCard>(|_| true)
        .iter()
        .map(Rect::width)
        .collect();
    assert_eq!(wide.len(), 4, "{wide:?}");
    assert!(
        wide.iter().all(|wide| *wide >= TRAY_BIG_THUMB_W),
        "{wide:?}"
    );
}
