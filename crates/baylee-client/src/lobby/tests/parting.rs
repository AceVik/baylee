//! The page one leaves goes (`shell::parting`): its last picture lies over
//! the next page, and nothing of it stays behind.

use super::way_back::{At, Page, go, lobby};
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::lobby::header::HeaderPress;
use crate::lobby::home::light::Heat;
use crate::lobby::home::scene::Pictures;
use crate::lobby::shell::parting::{
    AtOnce, Ink, Moves, Parting, Picture, entry, go_away, last::Wanted,
};
use crate::prefs::Prefs;

/// A lobby that could show a picture: a test has no graphics card, so what is
/// looked at is where the picture lies and how much of it is there.
fn with_pictures(size: (f32, f32)) -> App {
    let mut app = lobby(At::Chair, size);
    app.init_resource::<Assets<Image>>()
        .init_resource::<Wanted>();
    app
}

fn lying(app: &mut App) -> usize {
    app.world_mut()
        .query_filtered::<(), With<Picture>>()
        .iter(app.world())
        .count()
}

/// How much of the picture is there, and how large it is.
fn seen(app: &mut App) -> Option<(f32, f32)> {
    let world = app.world_mut();
    let mut inks = world.query_filtered::<&ImageNode, With<Ink>>();
    let mut moving = world.query_filtered::<&UiTransform, With<Moves>>();
    let shown = inks.iter(world).next()?.color.alpha();
    Some((shown, moving.iter(world).next()?.scale.x))
}

/// Goes there and looks at the frame the new page is first drawn in.
fn turn(app: &mut App, to: impl FnOnce(&mut LobbyState)) {
    to(&mut app.world_mut().resource_mut::<LobbyState>());
    app.update();
}

const HOME: fn(&mut LobbyState) = |state| {
    state.shut_the_book();
    state.settings = SettingsPane::Closed;
    state.hub = Hub::Play;
};

#[test]
fn a_page_goes_over_the_one_it_leads_back_to() {
    for size in [(1280.0, 720.0), (844.0, 390.0)] {
        for page in [Page::Decks, Page::Step, Page::Ranked, Page::Settings] {
            let mut app = with_pictures(size);
            go(&mut app, page);
            for _ in 0..40 {
                app.update();
            }
            assert_eq!(lying(&mut app), 0, "{page:?} stands");
            turn(&mut app, HOME);
            // All of it, as it was seen last: the frame that builds the next
            // page is not to be seen.
            assert_eq!(seen(&mut app), Some((1.0, 1.0)), "{page:?} at {size:?}");
            let (mut much, mut large) = (1.0, 1.0);
            let mut frames = 0;
            while let Some((shown, scale)) = {
                app.update();
                seen(&mut app)
            } {
                assert!(shown < much && scale < large, "{page:?}: it goes");
                assert!(much - shown < 0.2, "{page:?}: never all at once");
                (much, large) = (shown, scale);
                frames += 1;
                assert!(frames < 30, "{page:?}: it is gone in the end");
            }
            assert!(frames > 8, "{page:?}: {frames} frames");
            assert_eq!(lying(&mut app), 0);
            assert!(!app.world().resource::<Wanted>().holds(), "nor is it kept");
        }
    }
}

/// A frame that took long, because the next page was built in it, swallows
/// nothing.
#[test]
fn a_long_frame_does_not_swallow_it() {
    let mut app = with_pictures((1280.0, 720.0));
    go(&mut app, Page::Decks);
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(180),
    ));
    app.update();
    turn(&mut app, HOME);
    app.update();
    let (shown, _) = seen(&mut app).expect("the page still goes");
    assert!(shown > 0.8, "{shown}");
}

/// A table one comes back from is a page too, all of the window: it lies over
/// the lobby until the painting behind the page can be shown.
#[test]
fn a_table_goes_over_the_lobby_it_leads_back_to() {
    let mut app = with_pictures((1280.0, 720.0));
    go(&mut app, Page::Step);
    for _ in 0..40 {
        app.update();
    }
    app.world_mut().run_system_cached(go_away).unwrap();
    app.init_resource::<Pictures>();
    for frame in 0..20 {
        app.update();
        assert_eq!(
            seen(&mut app),
            Some((1.0, 1.0)),
            "frame {frame}: bare black"
        );
        assert_eq!(lying(&mut app), 1);
    }
    app.world_mut().remove_resource::<Pictures>();
    let mut frames = 0;
    while lying(&mut app) > 0 {
        app.update();
        frames += 1;
        assert!(frames < 40, "it is gone in the end");
    }
    assert!(frames > 8, "{frames}");
    for _ in 0..10 {
        app.update();
        assert_eq!(lying(&mut app), 0, "and once is enough");
    }
}

/// After a verdict the way home is flown, and nothing lies under it.
#[test]
fn no_table_lies_under_the_way_home() {
    let mut app = with_pictures((1280.0, 720.0));
    app.insert_resource(crate::arrival::return_trip::Trip::arriving());
    app.world_mut().run_system_cached(go_away).unwrap();
    for _ in 0..5 {
        app.update();
        assert_eq!(lying(&mut app), 0);
    }
}

/// The lobby passes into the arrival of a table, and nothing of it is left on
/// the table. A cover that stays lays none again.
#[test]
fn the_lobby_goes_over_the_table_it_leads_to() {
    use crate::arrival::{Cover, Destination, Journey};
    for (to, pictures) in [(Destination::Table, 1), (Destination::Login, 0)] {
        let mut app = with_pictures((1280.0, 720.0));
        app.insert_resource(Journey::default());
        let cover = app.world_mut().spawn((Cover, Visibility::Hidden)).id();
        app.add_systems(PostUpdate, (entry::pass, entry::enter).chain());
        let over = |app: &mut App| {
            let mut entries = app.world_mut().query::<&entry::Entry>();
            entries.iter(app.world()).count()
        };
        app.update();
        assert_eq!(over(&mut app), 0, "nothing covers the lobby");
        app.world_mut().resource_mut::<Journey>().destination = to;
        app.world_mut()
            .entity_mut(cover)
            .insert(Visibility::Visible);
        app.update();
        assert_eq!(over(&mut app), pictures, "{to:?}");
        assert_eq!(lying(&mut app), 0, "it is none of the lobby's own");
        let mut frames = 0;
        while over(&mut app) > 0 {
            app.update();
            frames += 1;
            assert!(frames < 60, "it is gone in the end");
        }
        assert!(pictures == 0 || frames > 8, "{frames}");
        app.update();
        assert_eq!(over(&mut app), 0);
        app.insert_resource(AtOnce);
        app.world_mut().entity_mut(cover).insert(Visibility::Hidden);
        app.update();
        app.world_mut()
            .entity_mut(cover)
            .insert(Visibility::Visible);
        app.update();
        assert_eq!(over(&mut app), 0, "nor is any where none is wanted");
    }
}

/// Whatever becomes of the painting, nobody waits for it for long.
#[test]
fn a_table_does_not_wait_for_ever() {
    let mut app = with_pictures((1280.0, 720.0));
    app.world_mut().run_system_cached(go_away).unwrap();
    app.init_resource::<Pictures>();
    let mut frames = 0;
    while {
        app.update();
        lying(&mut app) > 0
    } {
        frames += 1;
        assert!(frames < 240, "{frames}");
    }
    assert!(frames > 60, "{frames}");
}

/// A sheet comes and goes where it lies: nothing else is seen to move.
#[test]
fn a_sheet_goes_where_it_lies() {
    let mut app = with_pictures((1280.0, 720.0));
    for page in [Page::Memorial, Page::Bans, Page::About] {
        go(&mut app, page);
        let (shown, scale) = seen(&mut app).expect("it comes up");
        assert!(
            shown < 1.0 && (scale - 1.0).abs() < f32::EPSILON,
            "{page:?}: {shown} {scale}"
        );
        for _ in 0..20 {
            app.update();
        }
        assert_eq!(lying(&mut app), 0, "{page:?} stands");
    }
}

/// What a page reads again as it opens is answered while it still comes up,
/// and to build it anew for that was a jerk in the middle of its way.
#[test]
fn a_page_on_its_way_is_not_built_twice() {
    let mut app = with_pictures((1280.0, 720.0));
    go(&mut app, Page::Decks);
    for _ in 0..40 {
        app.update();
    }
    let built = |app: &App| app.world().resource::<UiRebuilds>().total;
    let before = built(&app);
    turn(&mut app, HOME);
    assert_eq!(built(&app), before + 1, "the next page, at once");
    app.world_mut().resource_mut::<LobbyState>().set_changed();
    while {
        app.update();
        lying(&mut app) > 0
    } {
        assert_eq!(built(&app), before + 1, "while it moves");
    }
    app.update();
    assert_eq!(built(&app), before + 2, "and what has changed is not lost");
    app.update();
    assert_eq!(built(&app), before + 2, "nor drawn again and again");
}

/// Nor is one that comes up out of the painted home.
#[test]
fn nor_is_a_page_out_of_the_home() {
    let mut app = with_pictures((1280.0, 720.0));
    let built = |app: &App| app.world().resource::<UiRebuilds>().total;
    let before = built(&app);
    turn(&mut app, |state| state.hub = Hub::Ranked);
    assert_eq!(built(&app), before + 1, "it is built at once");
    // The very next frame has the answer already where the lists are at hand.
    app.world_mut().resource_mut::<LobbyState>().set_changed();
    app.update();
    let mut frames = 0;
    while app.world().resource::<Heat>().over_the_page().is_some() {
        assert_eq!(built(&app), before + 1, "while it comes up");
        app.update();
        frames += 1;
    }
    assert!(frames > 3, "{frames}");
    app.update();
    assert_eq!(built(&app), before + 2, "and what has changed is not lost");
}

/// What the player asks for on a page that still comes up is there at once.
#[test]
fn what_a_press_changes_does_not_wait() {
    let mut app = with_pictures((1280.0, 720.0));
    go(&mut app, Page::Decks);
    for _ in 0..40 {
        app.update();
    }
    turn(&mut app, HOME);
    let before = app.world().resource::<UiRebuilds>().total;
    press(&mut app, Press::Header(HeaderPress::Bell));
    app.update();
    assert_eq!(lying(&mut app), 1, "the decks are still going");
    assert!(app.world().resource::<UiRebuilds>().total > before);
}

/// Nobody waits for another page, though.
#[test]
fn another_page_is_built_at_once() {
    let mut app = with_pictures((1280.0, 720.0));
    go(&mut app, Page::Decks);
    let before = app.world().resource::<UiRebuilds>().total;
    turn(&mut app, |state| state.settings = SettingsPane::Open);
    assert_eq!(app.world().resource::<UiRebuilds>().total, before + 1);
}

/// One page passes into the next: the book was seen empty between the deck in
/// it and the editor.
#[test]
fn no_empty_table_is_seen_between_two_pages() {
    let mut app = with_pictures((1280.0, 720.0));
    go(&mut app, Page::Decks);
    for _ in 0..40 {
        app.update();
    }
    let bare = |app: &App| app.world().resource::<Heat>().over_the_page();
    assert_eq!(bare(&app), None, "the decks stand");
    go(&mut app, Page::Builder);
    assert_eq!(lying(&mut app), 1);
    for frame in 0..40 {
        assert_eq!(bare(&app), None, "frame {frame}");
        app.update();
    }
    assert_eq!(lying(&mut app), 0);
}

/// A menu that hangs on a page is no way anywhere, nor does the painted home
/// leave a picture for a page: its own camera moves in.
#[test]
fn a_menu_and_the_painted_home_leave_none() {
    let mut app = with_pictures((1280.0, 720.0));
    go(&mut app, Page::MenuBell);
    assert_eq!(lying(&mut app), 0, "a menu");
    let mut app = with_pictures((1280.0, 720.0));
    turn(&mut app, |state| state.hub = Hub::Tables);
    assert_eq!(lying(&mut app), 0, "out of the painted home");
}

#[test]
fn the_next_way_begins_from_what_is_seen_then() {
    let mut app = with_pictures((1280.0, 720.0));
    go(&mut app, Page::Decks);
    turn(&mut app, |state| state.settings = SettingsPane::Open);
    app.update();
    app.update();
    let (shown, _) = seen(&mut app).expect("the first is on its way");
    assert!(shown < 1.0);
    turn(&mut app, |state| state.settings = SettingsPane::Closed);
    assert_eq!(seen(&mut app), Some((1.0, 1.0)), "all of what was seen");
    assert_eq!(lying(&mut app), 1, "and one picture of it");
}

#[test]
fn without_motion_a_page_is_there_at_once() {
    let mut app = with_pictures((1280.0, 720.0));
    app.world_mut().resource_mut::<Prefs>().edit().reduce_motion = true;
    go(&mut app, Page::Decks);
    turn(&mut app, HOME);
    assert_eq!(lying(&mut app), 0);
    assert!(!app.world().resource::<Parting>().lies());
}
