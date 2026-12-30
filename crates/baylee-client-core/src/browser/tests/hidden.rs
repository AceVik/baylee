use super::*;
use baylee_core::color::ColorSet;
use baylee_core::ids::{CardIndex, PrintRef};
use baylee_view::{AdministratorView, CardIdentity, HiddenCard, HiddenSeat};
use std::sync::Arc;

const BO: PlayerId = PlayerId::new(1);

fn card(slot: u32, name: &str) -> HiddenCard {
    HiddenCard {
        id: obj(slot),
        card: Some(CardIdentity {
            index: CardIndex::new(slot),
            face: 0,
            print: PrintRef::new(1),
        }),
        token: None,
        name: name.into(),
        mana_value: slot,
        colors: ColorSet::default(),
        types: TypeSet::default(),
        commander: false,
    }
}

/// A table of two, where Bo holds a card, has three more to draw, brought one
/// to swap in, and one of the permanents lies face down.
fn followed() -> (PlayerView, Arc<AdministratorView>) {
    let mut blank = printed(90, 1, "", 1);
    (blank.card, blank.rules) = (None, None);
    let view = ViewBuilder::new(2).with_exile(1, vec![blank]).build();
    let hidden = AdministratorView {
        seats: vec![HiddenSeat {
            role: None,
            player: BO,
            hand: vec![card(70, "Held Bear")],
            library: vec![card(83, "Zed"), card(81, "Bear"), card(82, "Able")],
            sideboard: vec![card(75, "Swap")],
        }],
        face_down: vec![card(90, "Turned Down")],
        ..AdministratorView::default()
    };
    (view, Arc::new(hidden))
}

fn names(browser: &Browser, view: &PlayerView) -> Vec<String> {
    let rows = browser.rows(view, None, Names::projected());
    rows.into_iter().map(|row| row.name).collect()
}

/// A library is read from its top, whatever order the panel was last in, and
/// the search leaves each card its place.
#[test]
fn an_administrator_reads_a_library_in_its_order() {
    let (view, hidden) = followed();
    let library = BrowseZone::Library(BO);
    let mut browser = Browser::new();
    assert!(!browser.open_hidden(library), "nobody lent it");
    assert!(!browser.is_open());

    browser.show_hidden(Some(&hidden));
    browser.sort_by(SortKey::Name);
    assert!(browser.open_hidden(library));
    assert_eq!(names(&browser, &view), ["Zed", "Bear", "Able"]);
    assert_eq!(browser.tab_count(library, &view), 3);

    browser.set_filter("able");
    let rows = browser.rows(&view, None, Names::projected());
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].secret.expect("a hidden card").depth, Some(3));
    assert!(!browser.open_hidden(BrowseZone::Library(me())), "no cards");
}

/// With nothing ticked the panel lists what a player's does, the hands and
/// what lies face down; a library is a hundred cards nobody asked for.
#[test]
fn a_library_is_listed_only_when_it_is_asked_for() {
    let (view, hidden) = followed();
    let mut browser = Browser::new();
    browser.show_hidden(Some(&hidden));
    browser.open();
    let zones = browser.zones(&view);
    for zone in [
        BrowseZone::ShownHand(BO),
        BrowseZone::Library(BO),
        BrowseZone::Sideboard(BO),
    ] {
        assert!(zones.contains(&zone), "{zone:?}");
    }
    let rows = browser.rows(&view, None, Names::projected());
    let listed: Vec<&str> = rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(listed.len(), 2, "{listed:?}");
    assert!(listed.contains(&"Held Bear") && listed.contains(&"Turned Down"));
    let turned = rows.iter().find(|row| row.name == "Turned Down").unwrap();
    assert!(turned.secret.expect("a hidden card").face_down);
    assert!(!browser.offers_compare(&view, None, rows.iter().map(|row| row.id)));
    browser.toggle_compare();
    for row in rows {
        browser.compare_card(&view, row.id);
    }
    assert!(browser.compared().is_empty());
}

/// The switch takes them all back, and a panel that showed nothing else.
#[test]
fn the_switch_shuts_a_library_and_leaves_no_name_behind() {
    let (view, hidden) = followed();
    let mut browser = Browser::new();
    browser.show_hidden(Some(&hidden));
    assert!(browser.open_hidden(BrowseZone::Library(BO)));
    browser.show_hidden(None);
    assert!(!browser.is_open());
    browser.open();
    assert!(
        names(&browser, &view)
            .iter()
            .all(|name| !name.contains("Turned"))
    );
    assert!(!browser.zones(&view).contains(&BrowseZone::Library(BO)));
    assert!(!browser.zones(&view).contains(&BrowseZone::ShownHand(BO)));
}
