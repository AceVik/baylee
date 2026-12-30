use super::*;

#[test]
fn a_single_armed_ability_keeps_its_printed_sentence_on_the_sheet() {
    use baylee_client_core::test_support::{ViewBuilder, printed};
    use baylee_engine::choice::{LegalActions, Pending, PlayerAction};
    let card = baylee_cards::decks::by_name("Maskwood Nexus").unwrap();
    let mut object = printed(1, 0, "Maskwood Nexus", 1);
    object.card.as_mut().unwrap().index = card;
    object.rules = Some(baylee_view::RulesFace { card, face: 0 });
    let id = object.id;
    let mut duel = Duel::default();
    duel.receive_view(ViewBuilder::new(2).with_battlefield(0, [object]).build());
    duel.receive_choice(Pending::Priority {
        player: baylee_core::ids::PlayerId::new(0),
        legal: Box::new(LegalActions {
            abilities: vec![(id, 1)],
            ..Default::default()
        }),
    });
    duel.ability_menu = Some(id);
    duel.armed = Some(crate::Armed {
        object: id,
        deed: crate::Deed::Ability(PlayerAction::ActivateAbility {
            source: id,
            ability_index: 1,
        }),
    });
    let opening = ability_opening(&duel, Lang::En, &crate::cardtext::CardTexts::default())
        .expect("one costly ability still has a sheet");
    assert_eq!(opening.rows.len(), 1);
    assert_eq!(opening.armed, Some(0));
    assert!(
        opening.rows[0]
            .blocks
            .as_ref()
            .is_some_and(|b| !b.is_empty())
    );
}

#[test]
fn personal_incarnation_keeps_full_oracle_in_its_dialog_and_a_short_confirmation() {
    use baylee_client_core::test_support::ViewBuilder;
    use baylee_engine::choice::{LegalActions, Pending, PlayerAction};
    let mut object = crate::registry_printed(1, 1, "Personal Incarnation");
    object.owner = baylee_core::ids::PlayerId::new(0);
    let id = object.id;
    let card = object.rules.unwrap().card;
    let historical = "Der Besitzer der Eigenen Inkarnation kann Teile oder den ganzen Schaden, den der Inkarnation zugefügt wird, auf sich selber umleiten.\nWenn die Eigene Inkarnation aus dem Spiel auf einem Friedhof landet, verliert ihr Besitzer die (aufgerundete) Hälfte seiner Lebenspunkte.";
    let texts = crate::cardtext::CardTexts::filed(crate::cardtext::fixture::german(
        "Personal Incarnation",
        "Eigene Inkarnation",
        Some(historical),
    ));
    let mut duel = Duel::default();
    duel.receive_view(ViewBuilder::new(2).with_battlefield(1, [object]).build());
    duel.receive_choice(Pending::Priority {
        player: baylee_core::ids::PlayerId::new(0),
        legal: Box::new(LegalActions {
            abilities: vec![(id, 0)],
            ..LegalActions::default()
        }),
    });
    duel.ability_menu = Some(id);
    duel.armed = Some(crate::Armed {
        object: id,
        deed: crate::Deed::Ability(PlayerAction::ActivateAbility {
            source: id,
            ability_index: 0,
        }),
    });
    let opening = ability_opening(&duel, Lang::De, &texts).expect("the dialog remains open");
    assert_eq!(opening.rows.len(), 1);
    let sentence = opening.rows[0]
        .blocks
        .as_ref()
        .unwrap()
        .iter()
        .map(baylee_client_core::card_face::TextBlock::text)
        .collect::<Vec<_>>()
        .join(" ");
    // The printed `{0}` is the row's cost column, so the words follow it.
    let oracle = baylee_cards::oracle::sentence(card, 0, 0).unwrap();
    assert_eq!(Some(sentence.as_str()), oracle.strip_prefix("{0}: "));
    let words =
        crate::hud::overlay::armed_label(&duel, Lang::De, duel.armed.as_ref().unwrap()).unwrap();
    assert_eq!(words.text, "Fähigkeit aktivieren");
    assert_eq!(words.cost, None);
    assert_eq!(duel.ability_menu, Some(id));
    let at = baylee_view::StackText {
        face: 0,
        line: 0,
        of: 2,
    };
    assert_eq!(
        crate::cardtext::said(Some(&texts), card, at).unwrap().1,
        crate::cardtext::Said::Oracle
    );
}

/// A duel's window, measured off the running client.
const WINDOW: Vec2 = Vec2::new(1728.0, 1052.0);
/// A permanent on a duel's battlefield is about this many logical pixels
/// wide, and the box keeps the 63:88 card aspect.
const CARD: Vec2 = Vec2::new(47.0, 65.6);
/// A sheet of about five rows, at the width a middling sentence asks for.
const SHEET: Vec2 = Vec2::new(300.0, 210.0);

#[test]
fn the_sheet_sits_over_the_card_it_belongs_to() {
    let mid = Vec2::new(864.0, 600.0);
    let at = corner_for(mid, CARD, SHEET, WINDOW);
    assert!(
        (at.x + SHEET.x / 2.0 - mid.x).abs() < 0.5,
        "centred on the card: {at} against {mid}"
    );
    assert!(
        at.y + SHEET.y <= mid.y - CARD.y / 2.0,
        "and clear of its top edge: the sheet ends at {} and the card \
             starts at {}",
        at.y + SHEET.y,
        mid.y - CARD.y / 2.0
    );
}

/// The sheet is as wide as its own text now, so every width has to land
/// on the same card. A constant here would put a narrow sheet off-centre
/// by half the difference and nothing but the eye would catch it.
#[test]
fn a_sheet_of_any_width_is_centred_on_its_card() {
    let mid = Vec2::new(864.0, 600.0);
    for w in [SHEET_MIN, 260.0, 300.0, SHEET_MAX] {
        let at = corner_for(mid, CARD, Vec2::new(w, 210.0), WINDOW);
        assert!(
            (at.x + w / 2.0 - mid.x).abs() < 0.5,
            "a {w}-wide sheet sits at {at}, off the card's {}",
            mid.x
        );
    }
}

/// A permanent near the top of the window — an opponent's board — has no
/// room above it, and the sheet goes under the card rather than off the
/// screen.
#[test]
fn a_sheet_with_no_room_above_the_card_goes_below_it() {
    let mid = Vec2::new(864.0, 90.0);
    let at = corner_for(mid, CARD, SHEET, WINDOW);
    assert!(
        at.y >= mid.y + CARD.y / 2.0,
        "below the card: {} against {}",
        at.y,
        mid.y + CARD.y / 2.0
    );
    assert!(at.y + SHEET.y <= WINDOW.y, "and still inside the window");
}

/// Neither edge of the window may cut a row off. A card in the corner is
/// the ordinary case, not a contrived one: a seat's lands sit at the end
/// of a lane.
#[test]
fn a_sheet_beside_a_card_at_the_edge_stays_inside_the_window() {
    for x in [0.0, 20.0, 1700.0, WINDOW.x] {
        for w in [SHEET_MIN, SHEET_MAX] {
            let sheet = Vec2::new(w, 210.0);
            let at = corner_for(Vec2::new(x, 600.0), CARD, sheet, WINDOW);
            assert!(
                at.x >= SHEET_MARGIN && at.x + w <= WINDOW.x - SHEET_MARGIN,
                "at x={x} a {w}-wide sheet's corner is {at}"
            );
        }
    }
}

/// A phone on its side has no room for a sheet over a card of the middle row,
/// and under it the sheet lay on the button that sends the ability (a Pixel 6
/// Pro, Viscera Seer, 30.12.2026).
#[test]
fn a_phones_sheet_stands_beside_its_card_and_off_the_bar() {
    let window = Vec2::new(1048.0, 484.0);
    let (card, sheet, bar) = (Vec2::new(50.0, 66.0), Vec2::new(435.0, 172.0), 372.0);
    for x in [240.0, 524.0, 733.0, 800.0] {
        let mid = Vec2::new(x, 204.0);
        let at = beside(mid, card, sheet, window, bar).expect("no room elsewhere");
        let paper = Rect::from_corners(at, at + sheet);
        assert!(paper.max.y <= bar, "{paper:?} lies on the bar");
        let doors = window.x - crate::hud::PHONE_DOORS;
        assert!(paper.min.x >= SHEET_MARGIN, "{paper:?} leaves the window");
        assert!(paper.max.x <= doors, "{paper:?} lies on the doors at {x}");
        assert!(
            paper
                .intersect(Rect::from_center_size(mid, card))
                .is_empty(),
            "{paper:?} hides its card at {x}"
        );
    }
    let narrow = Vec2::new(920.0, 443.0);
    let at = beside(Vec2::new(450.0, 190.0), card, sheet, narrow, 331.0).expect("no room");
    assert!(at.x >= SHEET_MARGIN && at.x + sheet.x <= narrow.x - crate::hud::PHONE_DOORS);
    assert!(
        at.y + sheet.y <= 331.0,
        "a narrower phone's bar is free too"
    );
    let low = Vec2::new(524.0, 320.0);
    assert_eq!(beside(low, card, sheet, window, bar), None, "over it");
    let short = Vec2::new(200.0, 60.0);
    let high = Vec2::new(524.0, 60.0);
    assert_eq!(beside(high, card, short, window, bar), None, "under it");
    let hand = Vec2::new(524.0, 430.0);
    assert_eq!(beside(hand, card, sheet, window, bar), None, "in the hand");
}

/// A sheet taller than the window it is drawn in still starts inside it.
/// Nine rows of wrapped rules text on a short window is the shape, and
/// the alternative is a header scrolled off the top edge.
#[test]
fn a_sheet_taller_than_the_window_still_starts_inside_it() {
    let at = corner_for(
        Vec2::new(400.0, 300.0),
        CARD,
        Vec2::new(300.0, 900.0),
        Vec2::new(900.0, 500.0),
    );
    assert!(at.y >= SHEET_MARGIN, "the top is on screen: {at}");
    assert!(at.x >= SHEET_MARGIN, "and so is the left edge");
}

/// A sheet opened from a card at the top-right of the window stands
/// clear of the report button (#309), which is over everything there: a
/// sheet under it would lose its head, which names the card.
#[test]
fn a_sheet_never_opens_under_the_report_button() {
    let corner = report_corner(WINDOW);
    for x in [WINDOW.x - 20.0, WINDOW.x - 120.0, WINDOW.x - 200.0] {
        for y in [20.0, 60.0, 120.0, 280.0, 290.0, 300.0] {
            let at = corner_for(Vec2::new(x, y), CARD, SHEET, WINDOW);
            let sheet = Rect::from_corners(at, at + SHEET);
            assert!(
                sheet.intersect(corner).is_empty(),
                "a card at ({x}, {y}) opens its sheet at {at}, under the button {corner:?}"
            );
        }
    }
}

/// A bubble is a sheet two lines high and goes where a sheet goes. It
/// spent one commit opening *below* the card, which is where the seat's
/// own phase rail is drawn for a card in the land lane.
#[test]
fn a_mana_bubble_opens_over_the_card_like_any_other_sheet() {
    let mid = Vec2::new(864.0, 600.0);
    let bubble = Vec2::new(150.0, 42.0);
    let at = corner_for(mid, CARD, bubble, WINDOW);
    assert!(
        at.y + bubble.y <= mid.y - CARD.y / 2.0,
        "above the card's top edge: the bubble ends at {} and the card \
             starts at {}",
        at.y + bubble.y,
        mid.y - CARD.y / 2.0
    );
}

#[test]
fn tower_item_ability_sheet_separates_rarity_from_name_and_shows_portrait() {
    use baylee_client_core::echoes::domain::v2::{
        catalog::{Definition, Family, Rarity},
        shop::Goods,
    };
    use baylee_client_core::test_support::{ViewBuilder, printed};

    let def = Definition {
        family: Family::SpringChalice,
        rarity: Rarity::Rare,
    };
    let token_def = baylee_cards::tokens::tower::run::definition(def.id()).expect("chalice token");
    let token_id = baylee_cards::tokens::token_id(token_def);

    let mut relic = printed(42, 0, "Spring Chalice · Rare", 1);
    relic.card = None;
    relic.rules = None;
    relic.status = baylee_view::ObjectStatus::TOKEN;
    relic.token = Some(token_id);
    let id = relic.id;

    let view = ViewBuilder::new(2).with_command(0, vec![relic]).build();
    let mut duel = Duel::default();
    duel.receive_view(view);

    let (title, subtitle, goods) =
        spawn::sheet_heading(&duel, id, &crate::cardtext::CardTexts::default(), Lang::De);
    assert_eq!(
        title,
        crate::towerui::words::name(Goods::Relic(def), Lang::De)
    );
    assert!(!title.contains('·'), "title must not contain '·': {title}");
    assert!(!title.contains("Rare"));
    assert_eq!(
        subtitle.as_deref(),
        Some("Selten"),
        "the rarity speaks German"
    );
    assert_eq!(goods, Some(Goods::Relic(def)));

    let mut world = World::new();
    let fonts = UiFonts::default();
    let sheets = UiSheets {
        parchment: Handle::default(),
    };
    let faces = crate::cardtext::CardTexts::default();
    let rows = [SheetRow {
        answer: 0,
        cost: Some("{T}".to_string()),
        blocks: Some(vec![TextBlock::Rules(
            "Erhalte 2 Lebenspunkte.".to_string(),
        )]),
        line: None,
        mark: RowMark::Key,
    }];
    let sheet = spawn::spawn_sheet(
        &mut world.commands(),
        &fonts,
        &sheets,
        &faces,
        Lang::De,
        &duel,
        id,
        Source::Ability,
        &[],
        &rows,
        crate::abilities::Split { pips: 0, rows: 1 },
        0,
        0,
        None,
        true,
        true,
        None,
        crate::pad::Marks::Keys,
    );
    world.flush();
    assert!(world.get_entity(sheet).is_ok());

    let texts: Vec<(String, Color)> = world
        .query::<(&Text, &TextColor)>()
        .iter(&world)
        .map(|(t, c)| (t.0.clone(), c.0))
        .collect();
    assert!(
        texts
            .iter()
            .any(|(t, c)| t == &title && *c == palette::CANDLE),
        "primary item name rendered as CANDLE headline: {texts:?}"
    );
    assert!(
        texts
            .iter()
            .any(|(t, c)| t == "Selten" && *c == palette::MUTED),
        "rarity rendered on a separate muted subtext line: {texts:?}"
    );
    assert!(
        !texts.iter().any(|(t, _)| t.contains(" · Rare")),
        "never render 'Name · Rare' as one string: {texts:?}"
    );
    assert_eq!(
        world
            .query::<&crate::itemart::Portrait>()
            .iter(&world)
            .count(),
        1,
        "header renders the item's Portrait"
    );
}

/// With a controller in hand the ring goes to a row and Accept takes it: no
/// row has a digit, and the way out is named by the controller's own button.
#[test]
fn a_controller_and_a_finger_are_told_no_digit() {
    use crate::pad::Marks;
    use baylee_client_core::padfamily::PadFamily;
    let rows = [0, 1].map(|answer| SheetRow {
        answer,
        cost: None,
        blocks: None,
        line: Some("Draw a card.".to_string()),
        mark: RowMark::Key,
    });
    let texts = |marks| {
        let mut world = World::new();
        spawn::spawn_sheet(
            &mut world.commands(),
            &UiFonts::default(),
            &UiSheets {
                parchment: Handle::default(),
            },
            &crate::cardtext::CardTexts::default(),
            Lang::En,
            &Duel::default(),
            baylee_core::ids::ObjectId::new(1, 0),
            Source::Ability,
            &[],
            &rows,
            crate::abilities::Split { pips: 0, rows: 2 },
            0,
            0,
            None,
            true,
            true,
            None,
            marks,
        );
        world.flush();
        let mut texts = world.query::<&Text>();
        texts
            .iter(&world)
            .map(|text| text.0.clone())
            .collect::<Vec<_>>()
    };
    let keys = texts(Marks::Keys);
    assert!(keys.iter().any(|text| text == "2"), "{keys:?}");
    let pad = (PadFamily::Letters, crate::pad::PadChoice::default());
    let signs = texts(Marks::Pad(pad));
    let back = crate::pad::sign(pad, baylee_client_core::prefs::Action::Cancel);
    assert!(signs.iter().any(|text| Some(text) == back.as_ref()));
    let digits = |text: &String| text == "1" || text == "2" || text == "Esc";
    assert!(!signs.iter().any(digits), "{signs:?}");
    let picks = Phrase::SheetDigitPicks.text(Lang::En);
    assert!(!signs.iter().any(|text| text == picks), "{signs:?}");
    // A finger presses the row, and the table beside the sheet to be rid of it.
    let bare = texts(Marks::Bare);
    assert!(bare.iter().any(|text| text == "Draw a card."), "{bare:?}");
    let closes = Phrase::SheetCloses.text(Lang::En);
    assert!(
        !bare
            .iter()
            .any(|text| digits(text) || text == picks || text == closes),
        "{bare:?}"
    );
}
