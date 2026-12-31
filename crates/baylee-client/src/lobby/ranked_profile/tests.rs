use super::*;
use baylee_account::ranked::{Format, League, Rank, Record, Response, Season, Standing, Track};
fn season() -> Season {
    Season {
        id: [1; 16],
        name: "S1".into(),
        starts: 0,
        ends: None,
    }
}
fn rank(league: League, division: Option<u8>) -> Rank {
    Rank {
        league,
        division,
        champion_place: None,
    }
}
fn standing(track: Track, rank: Rank, elo: i32) -> Standing {
    Standing {
        format: Format::Standard,
        track,
        deck: (track == Track::Deck).then_some([2; 32]),
        elo,
        games: 0,
        wins: 0,
        losses: 0,
        draws: 0,
        placement_games: 10,
        career: Record {
            games: 12,
            wins: 9,
            losses: 2,
            draws: 1,
        },
        rank,
    }
}
fn profile() -> Profile {
    Profile {
        account: [1; 16],
        season: season(),
        formats: vec![],
        awards: vec![],
        ai: None,
    }
}

#[test]
fn full_public_handle_must_match_both_name_and_tag() {
    let public = Response::Profile {
        season: season(),
        account: [1; 16],
        name: Some("Sam".into()),
        tag: Some(0x12),
        formats: vec![],
        awards: vec![],
        ai: None,
    };
    assert!(model::valid_handle("Sam#0012"));
    assert!(!model::valid_handle("Sam"));
    assert!(!model::valid_handle("Sam#../x"));
    assert!(!model::valid_handle("Sam#0000"));
    assert!(!model::valid_handle("Sam#00007"));
    assert!(!model::valid_handle("S#m#0012"));
    assert!(Profile::accept("Sam#0012", public.clone()).is_some());
    assert!(Profile::accept("Other#0012", public.clone()).is_none());
    assert!(Profile::accept("Sam#0013", public).is_none());
}

#[test]
fn seat_details_pair_current_ratings_with_the_highest_earned_badge() {
    use crate::hud::{UiFonts, hint::seat::Ranks};
    use baylee_account::ranked::{Award, AwardKind, DeckPreview, PreviewSource};
    use baylee_core::ids::PlayerId;
    let mut profile = profile();
    let player = rank(League::Diamond, Some(2));
    let best = rank(League::Master, None);
    profile.formats = vec![
        standing(Track::Player, player, 2130),
        standing(Track::Deck, best, 1920),
    ];
    let podium = |place| Rank {
        league: League::Champion,
        division: None,
        champion_place: place,
    };
    profile.awards = [None, Some(3), Some(1), Some(2)]
        .map(|place| Award {
            kind: AwardKind::Peak,
            format: Format::Commander,
            season: [1; 16],
            track: Track::Player,
            rank: podium(place),
        })
        .to_vec();
    let record =
        |preview| table::Record::from_profile(Some(&profile), Some(Format::Standard), preview);
    let active = rank(League::Gold, Some(4));
    let recorded = DeckPreview {
        format: Format::Standard,
        source: PreviewSource::Recorded,
        elo: 1745,
        edit_loss: 0,
        rank: active,
        placement_games: 10,
        changed_copies: 0,
        compared_copies: 60,
    };
    let local = record(Some(recorded));
    assert_eq!(local.decoration().player, model::frame(player));
    assert_eq!(local.decoration().deck, model::deck_frame(active));
    assert_eq!(record(None).decoration().deck, None);
    assert_eq!(
        record(Some(DeckPreview {
            source: PreviewSource::Inherited,
            edit_loss: 5,
            changed_copies: 2,
            ..recorded
        }))
        .decoration()
        .deck,
        None
    );
    let mut records = table::Records::default();
    records.0[0] = local;
    records.1[0] = ("Ridge".into(), "standard".into());
    let mut app = App::new();
    app.init_resource::<UiFonts>()
        .init_resource::<crate::settings::ClientSettings>()
        .insert_resource(records)
        .add_systems(Update, table::mount);
    let row = app
        .world_mut()
        .spawn((Node::default(), Ranks(PlayerId::new(0))))
        .id();
    app.update();
    let mut badges = app.world_mut().query::<&RankArt>();
    let mut words = app.world_mut().query::<&Text>();
    assert_eq!(badges.iter(app.world()).count(), 3);
    assert!(
        badges
            .iter(app.world())
            .any(|art| Some(*art) == model::badge(podium(Some(1)), Track::Player))
    );
    let mut says = |app: &App, value: &str| words.iter(app.world()).any(|t| t.0.contains(value));
    assert!(says(&app, "2130") && says(&app, "1745") && !says(&app, "1920"));
    assert!(says(&app, "Standard") && says(&app, "Ridge"));
    app.world_mut().resource_mut::<table::Records>().0[0] = record(None);
    app.update();
    assert!(!says(&app, "1920") && !says(&app, "Best deck") && !says(&app, "1745"));
    let exact = seat_record_with_season(active);
    assert_eq!(exact.decoration().deck, model::deck_frame(active));
    app.world_mut().resource_mut::<table::Records>().0[0] = exact;
    app.update();
    assert!(says(&app, "1802") && says(&app, "9 W") && says(&app, "4 L") && says(&app, "1 D"));
    app.world_mut().resource_mut::<table::Records>().0[0] = table::Record::default();
    app.update();
    assert!(says(&app, "Ridge") && !says(&app, "1802"));
    app.world_mut().resource_mut::<table::Records>().1[0] = (String::new(), String::new());
    app.update();
    assert_eq!(app.world().get::<Node>(row).unwrap().display, Display::None);
    assert_eq!(badges.iter(app.world()).count(), 0);
}

fn seat_record_with_season(active: Rank) -> table::Record {
    let exact = Standing {
        games: 14,
        wins: 9,
        losses: 4,
        draws: 1,
        ..standing(Track::Deck, active, 1802)
    };
    let deck = MatchDeck {
        name: Some("Ridge"),
        standing: Some(&exact),
        preview: None,
    };
    table::Record::read(&Book::default(), None, "Seat#0412", 0, Some(&deck), None)
}

#[test]
fn published_account_id_resolves_an_unnamed_row_only_for_that_account() {
    let id = uuid::Uuid::now_v7().into_bytes();
    let key = OpenProfile::account(id).0;
    let public = Response::Profile {
        season: season(),
        account: id,
        name: None,
        tag: None,
        formats: vec![],
        awards: vec![],
        ai: None,
    };
    assert_eq!(
        model::target(&key),
        Some(baylee_account::ranked::ProfileTarget::Account(id))
    );
    assert!(Profile::accept(&key, public.clone()).is_some());
    assert!(Profile::accept(&model::account_key([0; 16]), public).is_none());
}

#[test]
fn an_owner_without_a_public_name_opens_by_the_authenticated_id() {
    let id = uuid::Uuid::now_v7().into_bytes();
    let mut state = LobbyState::new();
    central::enable(&mut state);
    let (mut owner, _jobs) = central::Handle::queued_for_test();
    owner.public_id = Some(id);
    state.central.as_mut().unwrap().handle = Some(owner);
    let (mut book, mut page) = (Book::default(), Page::default());
    session(&mut book, &state, &mut page);
    page.open_own(&state);
    assert_eq!(
        page.handle.as_deref(),
        Some(model::account_key(id).as_str())
    );
    assert_eq!(page.handle, book.mine);
    assert!(
        !book.own_loaded(),
        "the UI waits for Central's placement record"
    );
}

#[test]
fn frame_uses_the_best_confirmed_player_rank_across_formats() {
    let mut p = profile();
    assert_eq!(p.best(), None);
    p.formats = vec![
        standing(Track::Deck, rank(League::Champion, None), 2600),
        standing(Track::Player, rank(League::Gold, Some(1)), 1620),
        standing(Track::Player, rank(League::Platinum, Some(3)), 1760),
        standing(Track::Player, rank(League::Platinum, Some(2)), 1820),
    ];
    assert_eq!(p.best(), Some(rank(League::Platinum, Some(2))));
    assert_eq!(
        model::next(rank(League::Gold, Some(1))),
        Some(rank(League::Platinum, Some(4)))
    );
    assert_eq!(
        model::next(rank(League::Platinum, Some(2))),
        Some(rank(League::Platinum, Some(1)))
    );
}

#[test]
fn casual_table_uses_the_profile_division_and_ranked_uses_only_its_ladder() {
    let mut profile = profile();
    let standard = rank(League::Diamond, Some(3));
    let commander = rank(League::Diamond, Some(1));
    let mut better = standing(Track::Player, commander, 2090);
    better.format = Format::Commander;
    let deck = rank(League::Gold, Some(2));
    profile.formats = vec![
        standing(Track::Player, standard, 2110),
        better,
        standing(Track::Deck, deck, 1650),
    ];
    let decoration =
        |format| table::Record::from_profile(Some(&profile), format, None).decoration();
    assert_eq!(profile.best(), Some(commander));
    assert_eq!(
        decoration(None).player,
        profile.best().and_then(model::frame)
    );
    assert_eq!(decoration(None).deck, None);
    assert_eq!(
        decoration(Some(Format::Standard)).player,
        model::frame(standard)
    );
    assert_eq!(decoration(Some(Format::Highlander)).player, None);
}

#[test]
fn champion_place_wins_over_a_higher_elo_without_a_published_position() {
    let mut profile = profile();
    let champion = rank(League::Champion, None);
    let podium = Rank {
        champion_place: Some(2),
        ..champion
    };
    let mut second = standing(Track::Player, podium, 2480);
    second.format = Format::Commander;
    profile.formats = vec![standing(Track::Player, champion, 2500), second];
    assert_eq!(profile.best(), Some(podium));
    assert_eq!(profile.player_standing(None).unwrap().rank, podium);
}

#[test]
fn placements_remain_visible_without_a_career_total_or_a_completed_ladder() {
    let mut profile = profile();
    let mut fresh = standing(Track::Player, rank(League::Unranked, None), 1500);
    fresh.career = Record::default();
    fresh.placement_games = 0;
    profile.formats.push(fresh.clone());
    assert_eq!(profile.best(), None);
    assert_eq!(profile.player_standing(None), Some(&fresh));
    let mut active = fresh.clone();
    active.format = Format::Commander;
    active.placement_games = 4;
    active.elo = 1430;
    profile.formats.push(active.clone());
    assert_eq!(profile.best_standing(), Some(&active));
    assert_eq!(profile.player_standing(None), Some(&active));
    assert_eq!(
        profile.player_standing(Some(Format::Standard)),
        Some(&fresh)
    );
    assert_eq!(
        profile.player_standing(Some(Format::Commander)),
        Some(&active)
    );
    assert_eq!(profile.player_standing(Some(Format::Highlander)), None);
}

fn reply(book: &mut Book, result: ReadResult) {
    let (sender, receiver) = mpsc::sync_channel(1);
    sender.send(result).unwrap();
    book.reading = Some(("Sam#0012".to_owned(), Mutex::new(receiver)));
    receive(book, 2.0);
}

#[test]
fn first_table_reads_skip_the_avatar_poll_without_repeating_settled_reads() {
    let mut book = Book {
        next_poll: 2.5,
        ..Book::default()
    };
    let page = Page::default();
    let account = model::account_key([7; 16]);
    let seats = || {
        [
            "Guest",
            account.as_str(),
            "Sam#0012",
            "Sam#0012",
            "KI-Haiku-Hoch#0002",
        ]
        .into_iter()
    };
    assert!(book.arrival_pending("Sam#0012", false));
    assert!(!book.arrival_pending("Guest", false));
    assert_eq!(book.priority(&page, seats(), 2.0, false), Some("Sam#0012"));
    reply(&mut book, Ok(profile()));
    assert!(
        !book.arrival_pending("Sam#0012", false),
        "no placements is a complete answer"
    );
    assert_eq!(
        book.priority(&page, seats(), 2.1, false),
        Some("KI-Haiku-Hoch#0002")
    );
    reply(&mut book, Err(baylee_account::Error::Rejected));
    assert!(!book.arrival_pending("Sam#0012", false));
    assert_eq!(
        book.priority(&page, seats(), 2.2, false),
        Some("KI-Haiku-Hoch#0002")
    );
    book.seed_public("KI-Haiku-Hoch#0002".into(), profile());
    assert_eq!(book.priority(&page, seats(), 2.3, false), None);
    assert_eq!(book.priority(&page, seats(), 2.5, false), None);
    assert_eq!(
        book.priority(&page, seats(), 2.0 + RETRY, false),
        Some("Sam#0012")
    );
}

#[test]
fn an_arrival_seat_cannot_bypass_owner_terms_or_ask_twice() {
    let mut book = Book {
        mine: Some("Sam#0012".into()),
        owner_key: Some(model::account_key([7; 16])),
        next_poll: 2.5,
        ..Book::default()
    };
    let page = Page::default();
    let seats = || std::iter::once("Sam#0012");
    assert!(book.arrival_pending("You", true));
    assert_eq!(book.priority(&page, seats(), 2.1, false), None);
    assert_eq!(book.priority(&page, seats(), 2.5, true), None);
    assert_eq!(book.priority(&page, seats(), 2.5, false), Some("Sam#0012"));
    reply(&mut book, Ok(profile()));
    assert!(!book.arrival_pending("You", true));
    assert_eq!(book.priority(&page, seats(), 2.6, false), None);
}

#[test]
fn transport_failure_keeps_confirmed_data_but_a_withdrawn_identity_loses_its_frame() {
    let mut book = Book::default();
    reply(&mut book, Ok(profile()));
    let version = book.revision;
    reply(&mut book, Ok(profile()));
    assert_eq!(version, book.revision);
    reply(&mut book, Err(baylee_account::Error::Unavailable));
    assert_eq!(book.known["Sam#0012"].profile, Some(profile()));
    assert!(book.known["Sam#0012"].failed);
    reply(&mut book, Err(baylee_account::Error::Rejected));
    assert_eq!(book.known["Sam#0012"].profile, None);
}

/// What Central answers of somebody who keeps their profile to themselves:
/// their ranked page without awards and no games, or, without a rating, the
/// refusal that a player nobody has heard of gets. The book says so calmly,
/// and never waits, fails or has an empty page.
#[test]
fn a_profile_that_is_not_public_says_so_on_every_page() {
    use crate::lobby::profilebook::{Told, said_instead};
    use baylee_client_core::awards::Awards;
    use baylee_client_core::i18n::Phrase;
    use baylee_client_core::lobby::profilebook::Chapter;
    const WHO: &str = "Sam#0012";
    let state = LobbyState::default();
    let read = |book: &Book| {
        let told = Told {
            over: Some((tell::person(book, WHO), false)),
            visited: games::visited(book, WHO),
            ..Told::default()
        };
        said_instead(&state, &told)
    };
    let calm = |pages: &[(Chapter, Vec<Phrase>)]| {
        let bad = [
            Phrase::ProfileReadFailed,
            Phrase::AdventLoading,
            Phrase::BookGamesFailed,
        ];
        pages
            .iter()
            .all(|(_, says)| says.iter().all(|phrase| !bad.contains(phrase)))
    };
    let page = |pages: &[(Chapter, Vec<Phrase>)], which: Chapter| {
        let page = pages.iter().find(|(chapter, _)| *chapter == which);
        page.expect("the chapter").1.clone()
    };

    // The ranked page is there. An older Central refuses the awards.
    for awards in [Ok(Awards::default()), Err(baylee_account::Error::Rejected)] {
        let mut book = Book::default();
        reply(&mut book, Ok(profile()));
        book.visited = Some(awards::Visited::answered(WHO, awards));
        book.visited_games = games::Games::answered(WHO, Err(baylee_account::Error::Rejected));
        let pages = read(&book);
        assert!(calm(&pages), "{pages:?}");
        assert_eq!(page(&pages, Chapter::Awards), [Phrase::BookAwardsClosed]);
        assert_eq!(page(&pages, Chapter::Games), [Phrase::BookGamesClosed]);
    }

    // No rating: the profile itself is refused, whatever else was asked.
    let mut book = Book::default();
    reply(&mut book, Err(baylee_account::Error::Rejected));
    assert_eq!(read(&book), [(Chapter::Overview, vec![Phrase::BookClosed])]);
}

#[test]
fn a_stopped_worker_and_a_receipt_during_an_old_read_both_recover() {
    let (sender, rx) = mpsc::channel();
    let mut book = Book {
        reading: Some(("Sam#0012".into(), Mutex::new(rx))),
        ..Book::default()
    };
    drop(sender);
    receive(&mut book, 5.0);
    assert!(book.reading.is_none());
    assert!(book.known["Sam#0012"].failed);
    book.repeat_read = true;
    reply(&mut book, Ok(profile()));
    assert!(book.known["Sam#0012"].retry_at.abs() < f64::EPSILON);
}

#[test]
fn opening_receiving_and_closing_keep_the_same_sheet_and_scroll_position() {
    use crate::shellkit::surfaces::SheetScroller;
    let mut app = App::new();
    app.init_resource::<crate::hud::UiFonts>()
        .insert_resource(LobbyState::new())
        .init_resource::<Book>()
        .init_resource::<Page>()
        .add_systems(Update, draw::draw);
    app.world_mut().resource_mut::<Book>().mine = Some("Sam#0012".into());
    app.world_mut().resource_mut::<Page>().sheet = true;
    app.update();
    let world = app.world_mut();
    let root = world
        .query_filtered::<Entity, With<draw::Root>>()
        .single(world)
        .unwrap();
    let scroller = world
        .query_filtered::<Entity, With<SheetScroller>>()
        .single(world)
        .unwrap();
    world.get_mut::<ScrollPosition>(scroller).unwrap().y = 31.0;
    reply(&mut world.resource_mut::<Book>(), Ok(profile()));
    app.update();
    app.update();
    let world = app.world_mut();
    assert!(world.get::<draw::Root>(root).is_some());
    assert!((world.get::<ScrollPosition>(scroller).unwrap().y - 31.0).abs() < f32::EPSILON);
    world.resource_mut::<Page>().fold();
    app.update();
    assert!(app.world().get_entity(root).is_err());
}

/// The sheet goes first and the book under it stays; a book over a page is
/// put away by its own word.
#[test]
fn escape_folds_the_sheet_and_leaves_the_book() {
    use bevy::ecs::system::RunSystemOnce;
    let mut app = crate::ui_button::testing::app();
    app.init_resource::<Page>().add_message::<Activated>();
    let world = app.world_mut();
    world.resource_mut::<Page>().open("Sam#0012");
    world.resource_mut::<Page>().sheet = true;
    world
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    world.run_system_once(act).expect("the press is read");
    let page = world.resource::<Page>();
    assert!(!page.sheet && page.visible() && page.just_closed);
    world.run_system_once(act).expect("and once more");
    assert!(world.resource::<Page>().visible());
}

#[test]
fn an_ai_players_profile_keeps_its_badge() {
    let badge = baylee_account::ranked::ai::AiBadge {
        kind: baylee_account::ranked::ai::AiKind::Model,
        label: "Claude Haiku · Hoch".into(),
    };
    let public = Response::Profile {
        season: season(),
        account: [1; 16],
        name: Some("KI-Haiku-Hoch".into()),
        tag: Some(0x2),
        formats: vec![],
        awards: vec![],
        ai: Some(badge.clone()),
    };
    let read = Profile::accept("KI-Haiku-Hoch#0002", public).expect("the handle matches");
    assert_eq!(read.ai, Some(badge));
    assert_eq!(profile().ai, None, "a person's profile wears none");
}

#[test]
fn an_urgent_question_closes_the_book_without_sending_an_answer() {
    use baylee_client_core::test_support::ViewBuilder;
    let mut app = App::new();
    let mut page = Page::default();
    page.open(&model::account_key([7; 16]));
    page.refresh = false;
    let state = LobbyState {
        connected: true,
        ..default()
    };
    app.insert_resource(state)
        .insert_resource(page)
        .init_resource::<crate::Duel>()
        .insert_resource(Book {
            next_poll: 60.0,
            ..default()
        })
        .init_resource::<Time>()
        .init_resource::<table::Rest>()
        .add_systems(Update, read);
    {
        let mut duel = app.world_mut().resource_mut::<crate::Duel>();
        duel.view = Some(ViewBuilder::new(4).with_awaiting(Some(0)).build());
        // The clock runs on while the machine is busy. `visit::urgent` tests
        // the exact bound.
        duel.clock.sync(Some(60_000), true);
    }
    app.update();
    assert!(app.world().resource::<Page>().visible());
    app.world_mut()
        .resource_mut::<crate::Duel>()
        .clock
        .sync(Some(9_000), true);
    app.update();
    assert!(!app.world().resource::<Page>().visible());
    let duel = app.world().resource::<crate::Duel>();
    let view = duel.view.as_ref().unwrap();
    assert_eq!(view.awaiting, Some(view.seat));
    assert!(duel.outbox().is_empty());
}

#[test]
fn returning_from_a_public_recording_marks_only_that_visit() {
    use baylee_client_core::lobby::{ReplayHandover, ReplayRef, Screen};
    use baylee_client_core::replay::Perspective;
    let mut app = App::new();
    let mut state = LobbyState::default();
    let _ = state.lobby.enter_central();
    state.lobby.watch_replay(ReplayHandover {
        source: ReplayRef::Visitor {
            handle: "Juniper#1234".into(),
            leaf: 7,
        },
        perspective: Perspective::Public,
        verify: default(),
        from_end_screen: false,
        ai_seats: Vec::new(),
    });
    state.connected = true;
    state.replays.public_tape = Some(vec![1].into());
    app.insert_resource(state)
        .init_resource::<crate::lobby::Mailbox>()
        .init_resource::<Page>()
        .add_systems(Update, crate::lobby::systems::came_back);
    app.update();
    let state = app.world().resource::<LobbyState>();
    assert!(matches!(state.lobby.screen(), Screen::Table));
    assert!(!state.connected && state.replays.public_tape.is_none());
    let mut page = app.world_mut().resource_mut::<Page>();
    assert_eq!(page.handle.as_deref(), Some("Juniper#1234"));
    assert_eq!(page.bookmark, Some(7));
    assert!(page.preview);
    page.close();
    page.open("Laurel#1234");
    assert!(!page.preview);
    assert_eq!(page.bookmark, None);
}
