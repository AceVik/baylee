//! The sheet that holds up another seat's reveal: it stands for the reveal
//! and with every card in it, says whose it is, stands under a dialog that
//! answers a question, stands where the decision sheet does, and goes only
//! when the player puts it away: never by itself.

use super::*;
use baylee_client_core::images::ImageKey;
use baylee_client_core::test_support::{hear_live, revealed_line, statics};
use std::time::Duration;

fn fonts() -> UiFonts {
    UiFonts {
        text: default(),
        medium: default(),
        bold: default(),
        italic: default(),
        medium_italic: default(),
        serif: default(),
        serif_italic: default(),
        icons: default(),
        signs: default(),
        mana: default(),
    }
}

/// The overlay's root, the clock and the sheet's two systems, over a duel
/// with a print table.
fn table() -> App {
    bevy::tasks::IoTaskPool::get_or_init(Default::default);
    let mut app = App::new();
    app.add_plugins(bevy::asset::AssetPlugin::default())
        .init_asset::<Image>();
    let textures = {
        let mut images = app.world_mut().resource_mut::<Assets<Image>>();
        CardTextures::new(&mut images, 1 << 20)
    };
    let duel = Duel {
        statics: Some(statics(16)),
        ..Default::default()
    };
    app.insert_resource(textures)
        .insert_resource(duel)
        .insert_resource(fonts())
        .init_resource::<crate::settings::ClientSettings>()
        .init_resource::<RevealRevision>()
        .init_resource::<Time>()
        .add_systems(Update, sync);
    app.world_mut().spawn((HudRoot, Node::default()));
    app
}

fn reveal(app: &mut App, lines: Vec<baylee_view::LogEntry>) {
    let mut duel = app.world_mut().resource_mut::<Duel>();
    let duel = &mut *duel;
    hear_live(&mut duel.log, &mut duel.reveals, lines);
}

fn sheets(app: &mut App) -> Vec<Entity> {
    let mut q = app
        .world_mut()
        .query_filtered::<Entity, With<RevealSheet>>();
    q.iter(app.world()).collect()
}

fn cards(app: &mut App) -> usize {
    let mut q = app.world_mut().query_filtered::<(), With<RevealCard>>();
    q.iter(app.world()).count()
}

fn words(app: &mut App) -> Vec<String> {
    let mut q = app.world_mut().query::<&Text>();
    q.iter(app.world()).map(|t| t.0.clone()).collect()
}

#[test]
fn the_sheet_stands_for_another_seat_s_reveal_with_every_card_and_its_name() {
    let mut app = table();
    app.update();
    assert!(sheets(&mut app).is_empty(), "no reveal, no sheet");

    let mut line = revealed_line(1, 40, 7);
    if let baylee_view::LogEvent::Revealed { cards, .. } = &mut line.event {
        cards.extend(revealed_line(1, 41, 8).event.objects().cloned());
    }
    reveal(&mut app, vec![line]);
    app.update();
    let standing = sheets(&mut app);
    assert_eq!(standing.len(), 1, "the reveal stood a sheet up");
    assert_eq!(cards(&mut app), 2, "every card the line named is on it");
    assert!(
        words(&mut app).iter().any(|w| w == "reveals 2 cards"),
        "the head says whose reveal it is: {:?}",
        words(&mut app)
    );
    let root = app
        .world_mut()
        .query_filtered::<Entity, With<HudRoot>>()
        .single(app.world())
        .unwrap();
    assert_eq!(
        app.world().get::<ChildOf>(standing[0]).map(ChildOf::parent),
        Some(root),
        "it hangs off the overlay's root, so it leaves with the table"
    );

    // Frames that change nothing leave the sheet that is standing alone.
    app.update();
    assert_eq!(
        sheets(&mut app),
        standing,
        "a quiet frame rebuilt the sheet"
    );
}

#[test]
fn the_sheet_stands_under_a_dialog_answering_a_question_and_under_the_preview() {
    let mut app = table();
    reveal(&mut app, vec![revealed_line(1, 40, 7)]);
    app.update();
    let sheet = sheets(&mut app)[0];
    let rung = app.world().get::<ZIndex>(sheet).map(|z| z.0);
    assert_eq!(rung, Some(Z_LOG), "a sheet only showing the game");
    assert!(
        app.world().get::<Pickable>(sheet) == Some(&Pickable::IGNORE),
        "the band across the window lets the pointer through to the table"
    );
    // QA 06.12.2026, #23: and so does the paper the cards lie on, which
    // stood over three lands and took the click meant for Arid Mesa.
    let papers: Vec<Entity> = app
        .world()
        .get::<Children>(sheet)
        .map_or_else(Vec::new, |children| children.iter().collect());
    assert!(!papers.is_empty(), "the paper hangs off the band");
    for paper in papers {
        assert!(
            app.world().get::<Pickable>(paper) == Some(&Pickable::IGNORE),
            "the paper lets the pointer through to the table"
        );
    }
}

#[test]
fn an_answer_takes_the_space_and_hands_back_the_same_folded_page() {
    use baylee_client_core::interaction::Interaction;
    use baylee_engine::choice::{Pending, YesNoPrompt};
    let mut app = table();
    reveal(
        &mut app,
        vec![revealed_line(1, 40, 7), revealed_line(1, 41, 8)],
    );
    {
        let mut duel = app.world_mut().resource_mut::<Duel>();
        duel.reveals.step(true);
        let number = duel.reveals.current().unwrap().number;
        duel.reveal_fold.toggle(Some(number));
    }
    app.update();
    assert_eq!(count::<RevealPill>(&mut app), 1);
    let player = PlayerId::new(0);
    app.world_mut().resource_mut::<Duel>().interaction = Some(Interaction::new(
        Pending::YesNo {
            player,
            prompt: YesNoPrompt::Generic,
            source: None,
        },
        player,
    ));
    app.update();
    assert!(sheets(&mut app).is_empty());
    app.world_mut().resource_mut::<Duel>().interaction = None;
    app.update();
    assert_eq!(count::<RevealPill>(&mut app), 1);
    assert_eq!(app.world().resource::<Duel>().reveals.position(), (2, 2));
}

#[test]
fn the_sheet_goes_when_the_reveal_is_put_away_and_the_next_one_takes_its_place() {
    let mut app = table();
    reveal(
        &mut app,
        vec![revealed_line(1, 40, 7), revealed_line(1, 41, 8)],
    );
    app.update();
    let first = sheets(&mut app);
    assert_eq!(first.len(), 1);
    assert!(
        words(&mut app).iter().any(|w| w == "1 of 2"),
        "the head says one more waits: {:?}",
        words(&mut app)
    );
    app.world_mut().resource_mut::<Duel>().reveals.dismiss();
    app.update();
    let second = sheets(&mut app);
    assert_eq!(second.len(), 1, "the waiting reveal stood up");
    assert_ne!(second, first, "and it is a sheet of its own");
    app.world_mut().resource_mut::<Duel>().reveals.dismiss();
    app.update();
    assert!(sheets(&mut app).is_empty(), "the sheet outlived its reveal");
}

#[test]
fn the_sheet_never_goes_by_itself_however_long_it_stands() {
    let mut app = table();
    reveal(&mut app, vec![revealed_line(1, 40, 7)]);
    app.update();
    let standing = sheets(&mut app);
    assert_eq!(standing.len(), 1);
    // A minute of game time and many frames: the old clock let it go at 7 s.
    for _ in 0..60 {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs(1));
        app.update();
    }
    assert_eq!(
        sheets(&mut app),
        standing,
        "the reveal closed or was rebuilt without the player's answer"
    );
    // The player's answer is what takes it away.
    app.world_mut().resource_mut::<Duel>().reveals.dismiss();
    app.update();
    assert!(sheets(&mut app).is_empty(), "the answer did not close it");
}

#[test]
fn the_dialog_is_a_bordered_panel_inside_the_table_band() {
    let mut app = table();
    reveal(&mut app, vec![revealed_line(1, 40, 7)]);
    app.update();
    let band = sheets(&mut app)[0];
    let page = app.world().get::<Children>(band).unwrap()[0];
    let panel = app.world().get::<Node>(page).unwrap();
    assert_eq!(panel.flex_direction, FlexDirection::Column);
    assert_eq!(panel.border, UiRect::all(px(1)));
    assert_eq!(
        app.world().get::<BackgroundColor>(page).unwrap().0,
        palette::DIALOG
    );
    let Val::Px(h) = panel.height else {
        panic!("bounded paper")
    };
    let Val::Px(y) = panel.top else {
        panic!("placed paper")
    };
    assert!(y + h <= 720. - crate::hud::HAND_ZONE_H);
}

#[test]
fn nothing_is_held_up_over_the_end_screen() {
    let mut app = table();
    reveal(&mut app, vec![revealed_line(1, 40, 7)]);
    app.update();
    assert_eq!(sheets(&mut app).len(), 1);
    app.world_mut().resource_mut::<Duel>().interaction =
        Some(baylee_client_core::Interaction::new(
            baylee_engine::choice::Pending::GameOver(baylee_engine::win::GameResult {
                winner: None,
                reason: baylee_engine::win::EndReason::LastPlayerStanding,
            }),
            baylee_core::ids::PlayerId::new(0),
        ));
    app.update();
    assert!(
        sheets(&mut app).is_empty(),
        "the end screen shows the whole log, this reveal's line too"
    );
    app.world_mut()
        .resource_mut::<Duel>()
        .reveals
        .notebook
        .open(PlayerId::new(1), false);
    app.update();
    let panel = sheets(&mut app)[0];
    assert_eq!(
        app.world().get::<GlobalZIndex>(panel).unwrap().0,
        crate::hud::G_FINISH
    );
    assert!(words(&mut app).iter().any(|s| s == "Seen"));
    app.world_mut().resource_mut::<Duel>().reveals.dismiss();
    app.update();
    assert!(sheets(&mut app).is_empty());
}

#[test]
fn the_cards_fit_any_window_the_client_supports() {
    for window in [
        Vec2::new(1920.0, 1080.0),
        Vec2::new(1280.0, 720.0),
        Vec2::new(844.0, 390.0),
    ] {
        let rev = RevealRevision {
            window,
            ..default()
        };
        let room = place::desk(
            &rev,
            baylee_core::ids::PlayerId::new(1),
            Vec2::new(820., 500.),
        );
        let (width, _) =
            baylee_client_core::reveals::fit(3, (room.width(), room.height()), GAP, WIDEST);
        assert!(width > 0.0 && width <= WIDEST, "{window}: {width}");
    }
}

fn count<C: Component>(app: &mut App) -> usize {
    let mut q = app.world_mut().query_filtered::<(), With<C>>();
    q.iter(app.world()).count()
}

fn actions(app: &mut App) -> Vec<MenuAction> {
    let mut q = app.world_mut().query::<&super::super::MenuButton>();
    q.iter(app.world()).map(|b| b.action).collect()
}

/// The decision sheet's parts (the owner, 08.10.2026): a head with the fold
/// and the close cross, a foot with the close answer, and on every card
/// the log's own link, which is what opens the table's preview of it.
#[test]
fn a_reveal_is_the_sheet_with_its_fold_its_close_and_a_preview_on_every_card() {
    let mut app = table();
    let mut line = revealed_line(1, 40, 7);
    if let baylee_view::LogEvent::Revealed { cards, .. } = &mut line.event {
        cards.extend(revealed_line(1, 41, 8).event.objects().cloned());
    }
    reveal(&mut app, vec![line]);
    app.update();
    let said = actions(&mut app);
    assert_eq!(
        said.iter()
            .filter(|a| **a == MenuAction::FoldReveal)
            .count(),
        1,
        "one fold: {said:?}"
    );
    assert_eq!(
        said.iter()
            .filter(|a| **a == MenuAction::DismissReveal)
            .count(),
        2,
        "the head's cross and the foot's answer: {said:?}"
    );
    let links: Vec<Entity> = {
        let mut q = app
            .world_mut()
            .query_filtered::<Entity, (With<LogLink>, With<Node>)>();
        q.iter(app.world()).collect()
    };
    assert_eq!(links.len(), 2, "a link on each card");
    for link in links {
        let parent = app.world().get::<ChildOf>(link).map(ChildOf::parent);
        assert!(
            parent.is_some_and(|p| app.world().get::<RevealCard>(p).is_some()),
            "the link lies on its card"
        );
        assert_ne!(
            app.world().get::<Pickable>(link),
            Some(&Pickable::IGNORE),
            "and takes the pointer, so the preview opens"
        );
    }
}

/// Folded, the reveal is a pill and nothing else of it stands; the pill
/// opens it again; the next reveal stands up open. Its time runs either way.
#[test]
fn a_folded_reveal_is_a_pill_and_the_next_one_opens() {
    let mut app = table();
    reveal(
        &mut app,
        vec![revealed_line(1, 40, 7), revealed_line(1, 41, 8)],
    );
    app.update();
    assert_eq!(count::<RevealCard>(&mut app), 1);
    let fold = |app: &mut App| {
        let mut duel = app.world_mut().resource_mut::<Duel>();
        let number = duel.reveals.current().map(|r| r.number);
        duel.reveal_fold.toggle(number);
    };
    fold(&mut app);
    app.update();
    assert_eq!(count::<RevealPill>(&mut app), 1, "folded to its pill");
    assert_eq!(count::<RevealCard>(&mut app), 0, "and no card stands");
    fold(&mut app);
    app.update();
    assert_eq!(count::<RevealPill>(&mut app), 0, "opened again");
    assert_eq!(count::<RevealCard>(&mut app), 1);

    fold(&mut app);
    app.update();
    app.world_mut().resource_mut::<Duel>().reveals.dismiss();
    app.update();
    assert_eq!(count::<RevealPill>(&mut app), 0, "the next reveal is open");
    assert_eq!(count::<RevealCard>(&mut app), 1);

    fold(&mut app);
    app.update();
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs(60));
    app.update();
    assert_eq!(
        count::<RevealPill>(&mut app),
        1,
        "a folded reveal never times out"
    );
}

/// A reveal of two cards (prints 7 and 8) standing in a `table()`.
fn two_cards_standing() -> App {
    let mut app = table();
    let mut line = revealed_line(1, 40, 7);
    if let baylee_view::LogEvent::Revealed { cards, .. } = &mut line.event {
        cards.extend(revealed_line(1, 41, 8).event.objects().cloned());
    }
    reveal(&mut app, vec![line]);
    app.update();
    app
}

/// The normal-size picture key of one of the standing reveal's cards.
fn art_of_card(app: &App, which: usize) -> ImageKey {
    let duel = app.world().resource::<Duel>();
    let shown = &duel.reveals.current().expect("a reveal stands").cards[which];
    LogLink {
        card: shown.card,
        token: shown.token,
    }
    .art(ArtSize::Normal)
    .expect("a card has a picture")
}

/// A picture landing for some other card, anywhere in the client, must not
/// stand the sheet up again: the card under a resting pointer would be a new
/// entity, the hover would be let go and the preview with it, which is the
/// reveal's flicker (owner, 12.10.2026). One of the sheet's own pictures
/// landing must, or the card would keep its placeholder.
///
/// The second half keeps the first from passing on a sheet that never
/// redraws for anything.
#[test]
fn only_the_arrival_of_the_sheet_s_own_pictures_stands_it_up_again() {
    let mut app = two_cards_standing();
    app.update();
    let standing = sheets(&mut app);
    assert_eq!(standing.len(), 1, "the reveal stands");

    let stranger = ImageKey::new(baylee_core::ids::PrintRef::new(99), 0, ArtSize::Normal);
    app.world_mut()
        .resource_mut::<CardTextures>()
        .mark_arrived(stranger);
    app.update();
    assert_eq!(
        sheets(&mut app),
        standing,
        "a picture nobody on the sheet showed rebuilt the sheet"
    );

    let own = art_of_card(&app, 0);
    app.world_mut()
        .resource_mut::<CardTextures>()
        .mark_arrived(own);
    app.update();
    let after = sheets(&mut app);
    assert_eq!(after.len(), 1, "one sheet after its own picture landed");
    assert_ne!(
        after, standing,
        "the sheet's own picture landed and the sheet was not drawn again"
    );
}

/// With nothing waiting the head tells how to enlarge a card and the foot's
/// answer is *Done*; "Close" read as shutting a window on the game.
#[test]
fn the_last_reveal_says_done_and_opens_the_notebook() {
    let mut app = table();
    reveal(&mut app, vec![revealed_line(1, 40, 7)]);
    app.update();
    let text = words(&mut app);
    assert!(text.iter().any(|w| w == "Done"));
    let mut hints = app.world_mut().query::<&crate::hud::Hint>();
    assert!(hints.iter(app.world()).any(|h| h.0 == "Seen"));
    assert!(!text.iter().any(|w| w == "Seen"));
    assert!(!text.iter().any(|w| w == "Done with all"));
}

#[test]
fn header_actions_are_equal_round_buttons_and_the_counter_has_no_ground() {
    use super::super::{Hint, MenuButton};
    let mut app = table();
    reveal(
        &mut app,
        vec![revealed_line(1, 40, 7), revealed_line(1, 41, 8)],
    );
    app.update();
    let mut buttons = app.world_mut().query::<(&MenuButton, &Node, &Hint)>();
    let mut total = 0;
    for (button, node, hint) in buttons.iter(app.world()) {
        if matches!(
            button.action,
            MenuAction::Reveal(Action::Page(_) | Action::Options)
                | MenuAction::FoldReveal
                | MenuAction::DismissReveal
        ) {
            assert!(!hint.0.is_empty());
            assert_eq!(node.width, px(tray::paper::button_side(false)));
            assert_eq!(node.height, node.width);
            assert_eq!(node.border_radius, BorderRadius::MAX);
            assert_eq!(node.justify_content, JustifyContent::Center);
            total += 1;
        }
    }
    assert_eq!(total, 5);
    let mut counter = app.world_mut().query::<(&Text, Option<&BackgroundColor>)>();
    assert!(
        counter
            .iter(app.world())
            .any(|(t, bg)| t.0 == "1 of 2" && bg.is_none_or(|b| b.0.alpha() == 0.))
    );
}

#[test]
fn the_type_legend_filters_rows_and_pictures_without_losing_the_other_types() {
    use baylee_client_core::test_support::ViewBuilder;
    use baylee_view::{LogEvent, LogObject};
    let mut app = table();
    app.init_resource::<crate::cardtext::CardTexts>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, read_filter.before(sync));
    app.world_mut().resource_mut::<Duel>().view = Some(ViewBuilder::new(2).build());
    let mut line = revealed_line(1, 40, 1);
    let LogEvent::Revealed { cards: shown, .. } = &mut line.event else {
        unreachable!()
    };
    shown.clear();
    for print in 1..=8 {
        let item = revealed_line(1, u32::from(print), print);
        let mut object = item.event.objects().next().unwrap().clone();
        let LogObject::Known {
            card: Some(ref mut card),
            ..
        } = object
        else {
            unreachable!()
        };
        card.index =
            crate::cardtext::fixture::card(if print <= 6 { "Preordain" } else { "Forest" });
        shown.push(object);
    }
    reveal(&mut app, vec![line]);
    app.update();
    assert_eq!(cards(&mut app), 8);
    let filter = MenuAction::Reveal(Action::Kind(Group::Sorcery));
    let press = |app: &mut App, action| {
        assert!(actions(app).contains(&action));
        crate::input::menu_click(&mut app.world_mut().resource_mut::<Duel>(), action, false);
        app.update();
    };
    press(&mut app, filter);
    assert_eq!(cards(&mut app), 6);
    assert!(!words(&mut app).iter().any(|w| w == "Forest"));
    assert!(actions(&mut app).contains(&MenuAction::Reveal(Action::Kind(Group::Land))));
    press(&mut app, MenuAction::Reveal(Action::Tiles(true)));
    assert_eq!(cards(&mut app), 6);
    press(&mut app, filter);
    assert_eq!(cards(&mut app), 8);
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.press(KeyCode::AltLeft);
    keys.press(KeyCode::KeyF);
    app.update();
    assert_eq!(cards(&mut app), 6);
    assert_eq!(
        app.world().resource::<RevealRevision>().kind,
        Some(Group::Sorcery)
    );
}

#[test]
fn the_pin_has_a_tooltip_and_the_land_count_has_the_printed_pips() {
    let mut app = elves_standing();
    let mut labels = app.world_mut().query::<&crate::hud::Hint>();
    assert!(labels.iter(app.world()).any(|h| h.0 == "Pin"));
    assert!(
        !words(&mut app)
            .iter()
            .any(|w| w == "Pin" || w.contains("Cost "))
    );
    let mut signs = app
        .world_mut()
        .query_filtered::<Entity, With<crate::manaui::ManaInk>>();
    let print = under_the_cards(&mut app);
    assert!(
        signs
            .iter(app.world())
            .filter(|e| !print.contains(e))
            .count()
            >= 2
    );
}

#[test]
fn the_queue_is_numbered_and_has_two_directions_and_a_way_out() {
    let mut app = table();
    reveal(
        &mut app,
        vec![revealed_line(1, 40, 7), revealed_line(1, 41, 8)],
    );
    app.update();
    assert!(words(&mut app).iter().any(|w| w == "1 of 2"));
    for action in [Action::Page(true), Action::Page(false), Action::Finish] {
        assert!(actions(&mut app).contains(&MenuAction::Reveal(action)));
    }
}

fn lenses(app: &mut App) -> Vec<(Entity, Entity)> {
    let mut q = app
        .world_mut()
        .query_filtered::<(Entity, &ChildOf), With<CardLens>>();
    let mut found: Vec<(Entity, Entity)> = q
        .iter(app.world())
        .map(|(lens, parent)| (lens, parent.parent()))
        .collect();
    found.sort_unstable();
    found
}

#[test]
fn local_keys_follow_the_visible_page() {
    use KeyCode::*;
    let mut app = table();
    reveal(
        &mut app,
        vec![revealed_line(1, 40, 7), revealed_line(1, 41, 8)],
    );
    let mut duel = app.world_mut().resource_mut::<Duel>();
    duel.view = Some(baylee_client_core::test_support::ViewBuilder::new(8).build());
    let action = |key, duel: &Duel| {
        let mut input = ButtonInput::default();
        input.press(AltLeft);
        input.press(key);
        keys(&input, duel)
    };
    let player = PlayerId::new(1);
    let first = duel.reveals.current().unwrap().cards[0].card.unwrap();
    for (key, want) in [
        (KeyG, Action::Book(player, false)),
        (KeyL, Action::Tiles(true)),
        (KeyA, Action::Finish),
        (KeyO, Action::Options),
        (KeyP, Action::Pin(player, first)),
        (Digit1, Action::Pin(player, first)),
        (ArrowLeft, Action::Page(false)),
        (ArrowRight, Action::Page(true)),
    ] {
        assert_eq!(action(key, &duel), Some(MenuAction::Reveal(want)));
    }
    assert_eq!(action(KeyM, &duel), Some(MenuAction::FoldReveal));
    assert_eq!(action(KeyT, &duel), None);
    duel.reveals.act(Action::Options);
    for (key, team) in [(KeyT, true), (KeyR, false)] {
        assert_eq!(
            action(key, &duel),
            Some(MenuAction::Reveal(Action::Cycle(team)))
        );
    }
    duel.reveals.notebook.open(player, false);
    assert_eq!(
        action(KeyG, &duel),
        Some(MenuAction::Reveal(Action::Book(player, true)))
    );
    assert_eq!(
        action(Digit8, &duel),
        Some(MenuAction::Reveal(Action::Book(PlayerId::new(7), false)))
    );
    assert_eq!(action(ArrowLeft, &duel), None);
    assert_eq!(action(KeyA, &duel), None);
    duel.log_open = true;
    assert_eq!(action(KeyG, &duel), None);
}

#[test]
fn keyboard_visits_the_last_notebook_row_and_can_unpin_it_again() {
    let mut app = table();
    app.init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, read_row.before(sync));
    reveal(
        &mut app,
        (1..=8).map(|p| revealed_line(1, u32::from(p), p)).collect(),
    );
    {
        let mut duel = app.world_mut().resource_mut::<Duel>();
        duel.view = Some(baylee_client_core::test_support::ViewBuilder::new(2).build());
        duel.reveals.notebook.open(PlayerId::new(1), false);
    }
    app.update();
    let press = |app: &mut App, key| {
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(KeyCode::AltLeft);
            keys.press(key);
        }
        app.update();
    };
    press(&mut app, KeyCode::ArrowUp);
    press(&mut app, KeyCode::KeyP);
    let pins = &app.world().resource::<Duel>().reveals.notebook.pins;
    assert_eq!(pins.len(), 1);
    assert_eq!(pins[0].1.print, baylee_core::ids::PrintRef::new(8));
    press(&mut app, KeyCode::KeyP);
    assert!(
        app.world()
            .resource::<Duel>()
            .reveals
            .notebook
            .pins
            .is_empty()
    );
}

#[test]
fn one_finger_starting_inside_can_read_both_ways_and_dismiss_only_one() {
    use TouchPhase::{Canceled, Ended, Started};
    use bevy::input::touch::{TouchInput, TouchPhase};
    let mut app = table();
    app.add_message::<TouchInput>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, swipe.before(sync));
    reveal(
        &mut app,
        vec![revealed_line(1, 40, 7), revealed_line(1, 41, 8)],
    );
    app.update();
    let swipe_from = |app: &mut App, points: &[(u64, TouchPhase, f32, f32)]| {
        for &(id, phase, x, y) in points {
            app.world_mut().write_message(TouchInput {
                phase,
                position: Vec2::new(x, y),
                window: Entity::PLACEHOLDER,
                force: None,
                id,
            });
        }
        app.update();
        app.world().resource::<Duel>().reveals.position()
    };
    assert_eq!(
        swipe_from(&mut app, &[(1, Started, 4., 4.), (1, Ended, 600., 180.)]),
        (1, 2)
    );
    assert_eq!(
        swipe_from(
            &mut app,
            &[(1, Started, 600., 180.), (1, Canceled, 420., 180.)]
        ),
        (1, 2)
    );
    assert_eq!(
        swipe_from(
            &mut app,
            &[
                (1, Started, 600., 180.),
                (2, Started, 580., 190.),
                (1, Ended, 400., 180.),
                (2, Ended, 440., 190.)
            ]
        ),
        (1, 2)
    );
    assert_eq!(
        swipe_from(
            &mut app,
            &[(1, Started, 600., 180.), (1, Ended, 420., 180.)]
        ),
        (2, 2)
    );
    assert_eq!(
        swipe_from(
            &mut app,
            &[(1, Started, 600., 180.), (1, Ended, 760., 180.)]
        ),
        (1, 2)
    );
    assert_eq!(
        swipe_from(
            &mut app,
            &[(1, Started, 600., 180.), (1, Ended, 600., 270.)]
        ),
        (2, 2)
    );
    assert!(app.world().resource::<Duel>().outbox.is_empty());
}

fn outlined(app: &mut App) -> Vec<Entity> {
    let mut q = app
        .world_mut()
        .query_filtered::<Entity, (With<RevealCard>, With<Outline>)>();
    let mut found: Vec<Entity> = q.iter(app.world()).collect();
    found.sort_unstable();
    found
}

/// The card the pointer is on wears the candle edge, so the player sees
/// which card the preview beside it is of; the other card does not; and the
/// edge goes when the pointer leaves.
#[test]
fn the_card_under_the_pointer_wears_the_candle_edge_until_it_leaves() {
    let mut app = two_cards_standing();
    app.add_systems(Update, light_the_hovered.after(sync));
    app.update();
    let lenses = lenses(&mut app);
    assert_eq!(lenses.len(), 2, "a lens on each card");
    assert!(
        outlined(&mut app).is_empty(),
        "no pointer on the sheet, no edge"
    );

    let (lens, card) = lenses[0];
    let link = *app.world().get::<LogLink>(lens).expect("a lens is a link");
    app.world_mut().resource_mut::<Duel>().hovered_log = Some(crate::hud::LogHover {
        span: lens,
        link,
        at: Vec2::new(10.0, 10.0),
        card: None,
    });
    app.update();
    assert_eq!(
        outlined(&mut app),
        vec![card],
        "exactly the card under the pointer is lit"
    );

    app.world_mut().resource_mut::<Duel>().hovered_log = None;
    app.update();
    assert!(
        outlined(&mut app).is_empty(),
        "the edge stayed on after the pointer left"
    );
}

// ---------------------------------------------------- the text face

/// A `table()` that has card texts, standing a reveal of Llanowar Elves
/// (print 7; the log line deliberately calls it something else, so a face
/// drawn from the line's words would not pass for the registry's).
fn elves_standing() -> App {
    let mut app = table();
    app.insert_resource(crate::cardtext::CardTexts::default());
    let mut line = revealed_line(1, 40, 7);
    if let baylee_view::LogEvent::Revealed { cards, .. } = &mut line.event
        && let Some(baylee_view::LogObject::Known { card, name, .. }) = cards.first_mut()
    {
        card.as_mut().expect("a known card").index =
            crate::cardtext::fixture::card("Llanowar Elves");
        *name = "Log Name".to_string();
    }
    reveal(&mut app, vec![line]);
    app.update();
    app
}

/// Everything under the cards of the standing reveal.
fn under_the_cards(app: &mut App) -> Vec<Entity> {
    let roots: Vec<Entity> = {
        let mut q = app.world_mut().query_filtered::<Entity, With<RevealCard>>();
        q.iter(app.world()).collect()
    };
    let mut out = Vec::new();
    let mut todo = roots;
    while let Some(next) = todo.pop() {
        out.push(next);
        if let Some(kids) = app.world().get::<Children>(next) {
            todo.extend(kids.iter());
        }
    }
    out
}

/// Whether the standing card is drawn as a text face (its name written in
/// `Text`) and whether as plain art (an `ImageNode`).
fn how_drawn(app: &mut App) -> (bool, bool) {
    let under = under_the_cards(app);
    let named = under.iter().any(|e| {
        app.world()
            .get::<Text>(*e)
            .is_some_and(|t| t.0 == "Llanowar Elves")
    });
    let art = under
        .iter()
        .any(|e| app.world().get::<ImageNode>(*e).is_some());
    (named, art)
}

/// Where the print has not arrived, a revealed card is its text face, not a
/// blank or a bare empty picture: its name is written on the card (the
/// registry's, whatever the log line called it) and no picture stands in it.
/// Guards the reveal sheet showing nothing while art is in flight or the
/// gateway serves none.
#[test]
fn a_reveal_whose_art_has_not_arrived_is_drawn_as_its_text_face() {
    let mut app = elves_standing();
    assert_eq!(cards(&mut app), 1);
    assert_eq!(
        how_drawn(&mut app),
        (true, false),
        "the face, not the art: {:?}",
        words(&mut app)
    );
}

/// Once the print is there the card is the print again, and a face is only
/// the fallback: no name is written over a picture. Keeps the face from
/// being drawn always.
#[test]
fn a_reveal_whose_art_has_arrived_is_the_art_and_not_the_face() {
    let mut app = elves_standing();
    let own = art_of_card(&app, 0);
    app.world_mut()
        .resource_mut::<CardTextures>()
        .mark_arrived(own);
    app.update();
    assert_eq!(
        how_drawn(&mut app),
        (false, true),
        "the picture alone: {:?}",
        words(&mut app)
    );
}

/// The text view setting wins over arrived art, also while the sheet
/// stands: switching it redraws the card (the sheet's revision holds it).
#[test]
fn the_text_view_setting_turns_a_standing_reveal_into_its_face_and_back() {
    let mut app = elves_standing();
    let own = art_of_card(&app, 0);
    app.world_mut()
        .resource_mut::<CardTextures>()
        .mark_arrived(own);
    app.update();
    assert_eq!(how_drawn(&mut app), (false, true), "art to begin with");

    app.world_mut()
        .resource_mut::<crate::settings::ClientSettings>()
        .prefer_text_view = true;
    app.update();
    assert_eq!(
        how_drawn(&mut app),
        (true, false),
        "the text view turned the standing card into its face"
    );

    app.world_mut()
        .resource_mut::<crate::settings::ClientSettings>()
        .prefer_text_view = false;
    app.update();
    assert_eq!(how_drawn(&mut app), (false, true), "and back to the art");
}

/// Holding the "show me the text" modifier draws the face over arrived art
/// (`FaceMode::held`), as it does at the table, and letting go brings the
/// art back.
#[test]
fn holding_the_text_modifier_draws_the_face_over_arrived_art() {
    let mut app = elves_standing();
    app.insert_resource(crate::face::FaceMode::default());
    let own = art_of_card(&app, 0);
    app.world_mut()
        .resource_mut::<CardTextures>()
        .mark_arrived(own);
    app.update();
    assert_eq!(how_drawn(&mut app), (false, true), "art, nothing held");

    app.world_mut().resource_mut::<crate::face::FaceMode>().held = true;
    app.update();
    assert_eq!(how_drawn(&mut app), (true, false), "held: the face");

    app.world_mut().resource_mut::<crate::face::FaceMode>().held = false;
    app.update();
    assert_eq!(how_drawn(&mut app), (false, true), "let go: the art");
}

/// A translation arriving while a text face stands redraws it in the
/// player's language (the card texts' generation is part of the sheet's
/// revision), so the face is not stuck in English until something else
/// moves the sheet.
#[test]
fn a_translation_arriving_redraws_a_standing_face() {
    let mut app = elves_standing();
    assert_eq!(how_drawn(&mut app), (true, false), "English to begin with");

    app.insert_resource(crate::cardtext::CardTexts::filed(
        crate::cardtext::fixture::german("Llanowar Elves", "Llanowar-Elfen", None),
    ));
    app.update();
    let under = under_the_cards(&mut app);
    let named = |name: &str| {
        under
            .iter()
            .any(|e| app.world().get::<Text>(*e).is_some_and(|t| t.0 == name))
    };
    assert!(named("Llanowar-Elfen"), "{:?}", words(&mut app));
    assert!(!named("Llanowar Elves"), "the English name stayed");
}
