//! What an administrator who follows a game unseen reaches with the pointer and
//! the keys: the library on the table, every hand under the cursor and the
//! switch. A spectator reaches none of it.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;
use crate::hud::administrator::tests::{followed, held, watched};
use baylee_client_core::{BrowseZone, PileKind};
use baylee_core::ids::PlayerId;

#[test]
fn a_press_on_a_library_opens_it_for_an_administrator_alone() {
    let player = PlayerId::new(2);
    for opens in [true, false] {
        let duel = if opens { followed(3, 2) } else { watched(3) };
        let mut app = pointer_app(duel);
        let slab = |kind| crate::table::PileVisual { player, kind };
        let library = app.world_mut().spawn(slab(PileKind::Library)).id();
        click(&mut app, library);
        let browser = &app.world().resource::<crate::Duel>().browser;
        assert_eq!(browser.is_open(), opens);
        assert_eq!(browser.shows(BrowseZone::Library(player)), opens);
    }
}

#[test]
fn the_cursor_walks_every_hand_an_administrator_is_shown() {
    let (theirs, spectators) = (followed(3, 2), watched(3));
    let under = |duel: &crate::Duel, object| {
        let grid = cursor_grid(duel);
        grid.iter().flatten().filter(|id| **id == object).count()
    };
    for seat in 0..3 {
        assert_eq!(under(&theirs, held(seat)), 1);
        assert_eq!(under(&spectators, held(seat)), 0);
    }
}

#[test]
fn the_hands_key_throws_the_switch_and_a_spectators_does_not() {
    use crate::keys::Fired;
    use baylee_client_core::prefs::Keymap;

    let keymap = Keymap::standard();
    let mut settings = crate::settings::ClientSettings::default();
    let mut prefs = crate::prefs::Prefs::default();
    let mut key = |duel: &mut crate::Duel| {
        let i = Fired::of(&press(bevy::prelude::KeyCode::KeyI), &keymap);
        crate::input::look_around(i, duel, &mut settings, &mut prefs);
    };
    let (mut theirs, mut spectators) = (followed(3, 2), watched(3));
    for shown in [false, true] {
        key(&mut theirs);
        assert_eq!(theirs.shows_every_hand(), shown);
        assert!(!theirs.hand_drawer_open(), "the drawer is not its business");
    }
    key(&mut spectators);
    assert!(spectators.administrator.is_none());
    assert!(spectators.hand_drawer_open(), "the drawer's own key");
}
