//! What a tester is told to look for, one test each: the sets, the pick, the
//! way of the packs, the deck's count and the standings.
use super::*;
use baylee_cards::draft::{DraftSet, DraftSets};
use baylee_client_core::lobby::Field;

/// The gateway's own list, with the first sets marked as the test wants them.
fn shelf_of(mark: impl Fn(usize, &mut DraftSet)) -> (App, Vec<DraftSet>) {
    let mut app = desk();
    let mut list: DraftSets = baylee_draft::draft_sets(|_| true);
    for (at, set) in list.sets.iter_mut().enumerate() {
        mark(at, set);
    }
    let bytes = serde_json::to_vec(&list).unwrap();
    assert!(lobby_mut(&mut app).draft.shelf.answered(&bytes));
    app.update();
    (app, list.sets)
}

#[test]
fn a_complete_set_and_an_unfinished_one_never_share_a_tab() {
    let (mut app, sets) = shelf_of(|at, set| match at {
        0 => {
            set.missing = 0;
            set.missing_names.clear();
            set.replaced = vec!["Contract from Below".into()];
        }
        _ => set.missing = 12,
    });
    let whole = &sets[0];
    press(&mut app, Press::Draft(Action::Tab(Tab::Sets)));
    let shown = said(&mut app);
    assert!(shown.contains(&whole.name) && shown.contains(&whole.code));
    assert!(!shown.contains("12 missing"), "{shown}");

    // The search narrows by a piece of the name and by the code.
    for query in [whole.name.to_lowercase(), whole.code.to_lowercase()] {
        lobby_mut(&mut app)
            .lobby
            .set_field(Field::DraftSearch, &query);
        app.update();
        let state = lobby(&app);
        let found = state.draft.sets(state);
        assert!(found.iter().any(|set| set.code == whole.code), "{query}");
    }
    lobby_mut(&mut app)
        .lobby
        .set_field(Field::DraftSearch, "no set is called that");
    app.update();
    assert!(said(&mut app).contains("No set matches"));
    assert!(presses(&mut app).contains(&Press::Draft(Action::ClearSearch)));
    press(&mut app, Press::Draft(Action::ClearSearch));

    // A card that cannot be played as printed is named on the set's page.
    let code = SetCode::of(&whole.code).unwrap();
    press(&mut app, Press::Draft(Action::Set(code)));
    let shown = said(&mut app);
    assert!(shown.contains("Contract from Below"), "{shown}");

    press(&mut app, Press::Draft(Action::Tab(Tab::Baylee)));
    let shown = said(&mut app);
    let state = lobby(&app);
    let short = state.draft.sets(state)[0];
    assert_ne!(short.code, whole.code);
    assert!(
        shown.contains(&short.name) && shown.contains("12 missing"),
        "{shown}"
    );
}

pub(super) fn picking() -> (App, Pod) {
    let pod = Pod::default();
    let mut app = desk_at(Some(&pod));
    for _ in 0..4 {
        app.update();
    }
    press(&mut app, Press::Draft(Action::Tab(Tab::Baylee)));
    press(&mut app, Press::Draft(Action::AllSets));
    press(&mut app, Press::Draft(Action::Create));
    app.update();
    press(&mut app, Press::Draft(Action::Start));
    app.update();
    (app, pod)
}

#[test]
fn a_drop_confirms_the_given_card_once_and_never_takes_the_next_pack() {
    use crate::lobby::{
        carry::Target,
        tests::{carrying, in_a_window},
    };
    use bevy::picking::pointer::PointerId;
    let (mut app, pod) = picking();
    in_a_window(&mut app);
    app.update();
    let slot = slot(1, 1, 3);
    let actions = crate::lobby::drafting::pick(lobby(&app), slot).unwrap();
    assert_eq!(
        actions,
        [
            Press::Draft(Action::Take(slot)),
            Press::Draft(Action::Confirm)
        ]
    );
    let card = app
        .world_mut()
        .query::<(Entity, &Press)>()
        .iter(app.world())
        .find_map(|(e, p)| (*p == Press::Draft(Action::Choose(slot))).then_some(e))
        .unwrap();
    carrying::start(&mut app, card, PointerId::Mouse);
    let pool = app
        .world_mut()
        .query::<(Entity, &Target)>()
        .iter(app.world())
        .find_map(|(e, t)| (*t == Target::Pick).then_some(e))
        .unwrap();
    let centre = Vec2::new(340., 300.);
    app.world_mut()
        .entity_mut(pool)
        .insert((
            ComputedNode {
                size: Vec2::splat(100.),
                inverse_scale_factor: 1.,
                ..default()
            },
            bevy::ui::UiGlobalTransform::from_translation(centre),
        ))
        .remove::<bevy::ui::CalculatedClip>();
    carrying::step(&mut app, PointerId::Mouse, centre, false);
    carrying::step(&mut app, PointerId::Mouse, centre, true);
    app.update();
    assert!(matches!(
        acts(&pod)[..],
        [DraftAction::Pick {
            round: 1,
            pick: 1,
            index: 3
        }]
    ));
    assert!(crate::lobby::drafting::offered(lobby(&app), slot).is_none());
}

#[test]
fn a_drafted_card_returns_to_the_pool_and_comes_back_as_one_copy() {
    use crate::lobby::{
        Zone,
        tests::{carrying, in_a_window, sized},
    };
    use bevy::picking::pointer::PointerId;
    let (mut app, _) = building(300);
    in_a_window(&mut app);
    sized(&mut app, 1440.);
    app.update();
    let deck = lobby(&app).lobby.builder();
    let (at, row) = deck
        .entries(Zone::Main)
        .iter()
        .enumerate()
        .find(|(_, row)| !deck.station(row.slot))
        .unwrap();
    let slot = row.slot;
    let before = deck.count_of(slot, Zone::Main);
    let target = carrying::middle(&mut app);
    for (from, expected) in [
        (BuildPress::InspectRow(at), before - 1),
        (BuildPress::Inspect(slot), before),
    ] {
        let row = app.world_mut().spawn(Press::Build(from)).id();
        carrying::start(&mut app, row, PointerId::Mouse);
        carrying::step(&mut app, PointerId::Mouse, target, false);
        carrying::step(&mut app, PointerId::Mouse, target, true);
        let deck = lobby(&app).lobby.builder();
        assert_eq!(deck.count_of(slot, Zone::Main), expected);
        assert!(deck.entries(Zone::Side).is_empty());
    }
}

/// One click never picks. Escape takes the choice back, and a click on
/// another card moves it.
#[test]
fn one_click_only_chooses_and_escape_takes_it_back() {
    let (mut app, pod) = picking();
    press(&mut app, Press::Draft(Action::Choose(slot(1, 1, 3))));
    assert_eq!(lobby(&app).draft.card, Some(3));
    press(&mut app, Press::Draft(Action::Choose(slot(1, 1, 5))));
    assert_eq!(lobby(&app).draft.card, Some(5));
    crate::lobby::tests::front_keys::press_key(
        &mut app,
        KeyCode::Escape,
        bevy::input::keyboard::Key::Escape,
        &[],
    );
    assert_eq!(lobby(&app).draft.card, None);
    assert!(lobby(&app).draft.open, "Escape cleared the choice alone");
    assert!(acts(&pod).is_empty());
    // A press that was meant for another pack does nothing, even on the card
    // that is chosen in this one.
    press(&mut app, Press::Draft(Action::Choose(slot(1, 1, 0))));
    let stale = Press::Draft(Action::Take(slot(1, 2, 0)));
    app.world_mut().spawn(stale);
    press(&mut app, stale);
    app.update();
    assert!(acts(&pod).is_empty());
    // Nor does a slow second click of a mouse take anything.
    lobby_mut(&mut app).draft.since = 10.;
    press(&mut app, Press::Draft(Action::Choose(slot(1, 1, 0))));
    app.update();
    assert!(acts(&pod).is_empty());
    press(&mut app, Press::Draft(Action::Confirm));
    app.update();
    assert_eq!(acts(&pod).len(), 1);
}

/// The time for a pick ran out while the player sat at a table. Back on the
/// page the pack they had looked at stands there until the next reading, and
/// a press on it took the card at that place of the pack that came after.
#[test]
fn a_pick_goes_out_for_the_pack_that_is_shown() {
    let (mut app, pod) = picking();
    press(&mut app, Press::Draft(Action::Choose(slot(1, 1, 3))));
    phase(&mut app, DuelPhase::Playing);
    pod.time_out();
    answer(&mut app, What::Read, pod.answer(None));
    // The next reading is on its way when the player is back.
    lobby_mut(&mut app).draft.request = Some(InFlight {
        reply: Reply::default(),
        what: What::Read,
        age: 0.,
    });
    phase(&mut app, DuelPhase::Closed);
    app.update();
    let shown = lobby(&app).draft.picking().unwrap();
    assert_eq!((shown.round, shown.pick), (1, 1), "still the old pack");
    press(&mut app, Press::Draft(Action::Confirm));
    let sent = acts(&pod);
    assert!(
        matches!(
            sent[..],
            [DraftAction::Pick {
                round: 1,
                pick: 1,
                index: 3
            }]
        ),
        "{sent:?}"
    );
    app.update();
    assert!(lobby(&app).draft.moved, "and the page says it was too late");
}

/// The packs go to the left, and back to the right with the second one.
#[test]
fn the_page_says_which_way_the_packs_go() {
    let (mut app, _) = picking();
    let left = said(&mut app);
    while lobby(&app).draft.picking().unwrap().round == 1 {
        let (round, pick) = lobby(&app)
            .draft
            .picking()
            .map(|view| (view.round, view.pick))
            .unwrap();
        press(&mut app, Press::Draft(Action::Choose(slot(round, pick, 0))));
        press(&mut app, Press::Draft(Action::Confirm));
        app.update();
    }
    let right = said(&mut app);
    assert!(left.contains("passing left to"), "{left}");
    assert!(right.contains("passing right to"), "{right}");
}

/// Forty cards and not one fewer: the lands fill up to it, one card less
/// says what is missing and leaves nothing to press.
#[test]
fn the_lands_fill_up_to_forty_and_one_card_less_is_not_ready() {
    let (mut app, _) = building(300);
    let spells: Vec<_> = {
        let basics = &lobby(&app).draft.view().unwrap().basics;
        lobby(&app)
            .draft
            .edit
            .main()
            .iter()
            .copied()
            .filter(|card| !basics.contains(card))
            .collect()
    };
    lobby_mut(&mut app).lobby.builder_mut().lay_out(&spells);
    app.update();
    let ready = |app: &mut App| presses(app).contains(&Press::Build(BuildPress::SaveDeck));
    assert!(!ready(&mut app), "a deck without lands is not ready");
    press(&mut app, Press::Draft(Action::SuggestLands));
    assert_eq!(mine(&app).len(), 40);
    assert!(ready(&mut app));
    let mut less = mine(&app);
    less.pop();
    lobby_mut(&mut app).lobby.builder_mut().lay_out(&less);
    app.update();
    assert_eq!(mine(&app).len(), 39);
    assert!(!ready(&mut app));
    assert!(
        said(&mut app).contains("Add 1 more card"),
        "{}",
        said(&mut app)
    );
}

/// The table of the rounds stands from the first one on; a gateway that has
/// none still offers the match.
#[test]
fn a_gateway_without_standings_still_offers_the_match() {
    for older in [false, true] {
        let (mut app, pod) = picking();
        if older {
            pod.older();
        }
        while lobby(&app).draft.picking().is_some() {
            pod.time_out();
            lobby_mut(&mut app).draft.interval = f32::MAX;
            app.update();
            app.update();
        }
        press(&mut app, Press::Build(BuildPress::SaveDeck));
        press(&mut app, Press::Shared(SharedPress::ConfirmDestructive));
        for _ in 0..4 {
            app.update();
        }
        assert!(
            presses(&mut app)
                .iter()
                .any(|press| matches!(press, Press::Draft(Action::Play(_)))),
            "older: {older}"
        );
        assert_eq!(said(&mut app).contains("Rank"), !older, "older: {older}");
    }
}

/// Every release up to 0.4.4 answers 404 to the draft itself. The page says
/// so, offers nothing and asks no more; opened again, it asks again.
#[test]
fn a_gateway_without_drafts_is_said_to_have_none() {
    let pod = Pod::default();
    pod.none();
    let mut app = desk_at(Some(&pod));
    lobby_mut(&mut app).draft.interval = f32::MAX;
    for _ in 0..3 {
        app.update();
    }
    assert!(said(&mut app).contains("This server has no drafts yet."));
    assert_eq!(
        actions(&mut app),
        [Action::Close],
        "nothing to press but back"
    );
    assert!(lobby(&app).draft.error.is_empty());
    lobby_mut(&mut app).draft.interval = 1000.;
    app.update();
    assert!(lobby(&app).draft.request.is_none(), "nobody asks on");

    lobby_mut(&mut app).draft_fixture = Some(Pod::default());
    press(&mut app, Press::Draft(Action::Close));
    press(&mut app, Press::Draft(Action::Open));
    for _ in 0..4 {
        app.update();
    }
    assert!(!lobby(&app).draft.absent, "the server learned it meanwhile");
    assert!(actions(&mut app).len() > 3);
}

/// Someone else's pod stands on the list; a guest waits in it and has
/// nothing to start.
#[test]
fn a_guest_joins_an_open_pod_and_waits() {
    let pod = Pod::default();
    pod.invite("Dominaria");
    let mut app = desk_at(Some(&pod));
    crate::lobby::tests::sized(&mut app, 1280.);
    lobby_mut(&mut app).draft.interval = f32::MAX;
    for _ in 0..4 {
        app.update();
    }
    assert!(said(&mut app).contains("Dominaria"));
    let join = actions(&mut app)
        .into_iter()
        .find(|action| matches!(action, Action::Join(..)))
        .expect("the pod can be joined");
    press(&mut app, Press::Draft(join));
    app.update();
    let shown = said(&mut app);
    assert!(shown.contains("Ben") && shown.contains("Tomas"), "{shown}");
    let offered = actions(&mut app);
    assert!(!offered.contains(&Action::Start), "{offered:?}");
}

/// The seconds come from the server and stand on the page as it says them.
#[test]
fn the_page_shows_the_time_the_server_gives() {
    let (mut app, pod) = picking();
    pod.seconds(Some(9));
    lobby_mut(&mut app).draft.interval = f32::MAX;
    for _ in 0..3 {
        app.update();
    }
    assert!(said(&mut app).contains("0:0"), "{}", said(&mut app));
    let clock = lobby(&app).draft.clock.expect("the clock runs");
    assert!((8. ..=9.).contains(&clock), "{clock}");
}

/// Whoever leaves knows why the draft is gone; whoever finds it gone is told.
#[test]
fn a_draft_that_is_gone_says_why_unless_the_player_left() {
    let gone = "The server was restarted or its time ran out";
    let (mut app, _) = picking();
    answer(&mut app, What::Read, Ok(DraftLobby::default()));
    assert!(said(&mut app).contains(gone), "{}", said(&mut app));

    let (mut app, _) = picking();
    press(&mut app, Press::Draft(Action::Ask(Ask::Leave)));
    press(&mut app, Press::Shared(SharedPress::ConfirmDestructive));
    app.update();
    assert!(lobby(&app).draft.data.current.is_none());
    assert!(!said(&mut app).contains(gone), "{}", said(&mut app));
}

/// The page that opens a table shows a tile for the packs this gateway opens
/// and for no others, and such a tile opens this desk with them chosen.
#[test]
fn the_table_s_page_offers_the_packs_a_gateway_opens() {
    use crate::lobby::play::PlayPress;
    use baylee_cards::draft::ProductKind;
    use baylee_client_core::lobby::play::Kind;

    let mut app = desk();
    press(&mut app, Press::Draft(Action::Close));
    let mut list: DraftSets = baylee_draft::draft_sets(|_| true);
    list.products = vec![ProductKind::Sealed];
    let bytes = serde_json::to_vec(&list).unwrap();
    let tiles = |app: &mut App| {
        let presses = presses(app).into_iter();
        let kinds = presses.filter_map(|press| match press {
            Press::Play(PlayPress::Kind(kind)) if kind.row().packs.is_some() => Some(kind),
            _ => None,
        });
        kinds.collect::<Vec<_>>()
    };
    press(&mut app, Press::Play(PlayPress::CreateTable));
    assert_eq!(tiles(&mut app), [Kind::Draft], "the list is not here yet");
    assert!(lobby_mut(&mut app).draft.shelf.answered(&bytes));
    app.update();
    assert_eq!(tiles(&mut app), [Kind::Draft, Kind::Sealed]);

    press(&mut app, Press::Play(PlayPress::Kind(Kind::Sealed)));
    app.update();
    let state = lobby(&app);
    assert!(state.draft.opened_page() && state.play.sheet.is_none());
    assert_eq!(state.draft.door.product, Some(ProductKind::Sealed));
}
