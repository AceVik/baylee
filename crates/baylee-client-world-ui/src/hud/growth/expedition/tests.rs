use super::*;
use crate::{
    projection::notice,
    tests::{
        app, control,
        layout::{bounds, layout},
        press, show, snapshot,
    },
};
use baylee_client_table::settings::ClientSettings;
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{
    Event as UpdateEvent, Item, Notice,
    rpg::{Progress, Talent, TalentEdit, xp_for},
};

fn hero(level: u8, slot: u8, total: u8) -> Box<Snapshot> {
    let mut view = snapshot();
    view.me.rpg.xp = xp_for(level);
    view.me.starter = slot;
    for (n, deck) in (0u8..).zip(&mut view.me.decks) {
        *deck = ex::starter(n, if n == slot { total } else { 40 })
            .unwrap()
            .to_vec();
    }
    view
}

fn visible(app: &mut App, label: &str) -> bool {
    let world = app.world_mut();
    world.query::<&Text>().iter(world).any(|t| t.0 == label)
}

fn open(app: &mut App, view: Box<Snapshot>) {
    show(app, UpdateEvent::View(view));
    press(app, "inventory", 0);
    press(app, "growth", 0);
}

#[test]
fn legacy_slots_do_not_offer_an_expedition_upgrade_or_echo() {
    let mut game = app();
    let mut view = snapshot();
    view.me.rpg.xp = xp_for(10);
    assert!(Progress::Talent(TalentEdit::Learn(Talent::Foresight)).apply(&mut view.me));
    assert!(summary(&view.me, 0, Lang::En).is_none());
    open(&mut game, view);
    assert!(control(&mut game, "expedition-expand", 0).is_none());
    assert!(control(&mut game, "growth-learn", Talent::Echo as u8).is_none());
}

#[test]
fn a_preview_is_bound_to_the_active_confirmed_slot_and_starting_size() {
    let mut game = app();
    game.world_mut().resource_mut::<ClientSettings>().lang = "de".into();
    let mut view = hero(9, 1, 40);
    for slot in 0..3 {
        let hint = hint(&view.me, slot, Lang::De).unwrap();
        let index = ex::commander(slot).unwrap();
        assert!(hint.contains(ex::CARDS[usize::from(index)]));
        assert!(hint.contains("40 Karten") && hint.contains("60 Karten ab Stufe 10"));
    }
    open(&mut game, view.clone());
    assert!(control(&mut game, "expedition-expand", 0).is_none());
    view.me.rpg.xp = xp_for(25);
    show(&mut game, UpdateEvent::View(view.clone()));
    press(&mut game, "expedition-expand", 0);
    assert!(visible(&mut game, "Deck 2 auf 60 Karten erweitern?"));
    assert!(control(&mut game, "expedition-size", 100).is_none());
    press(&mut game, "expedition-size", 80);
    assert!(visible(&mut game, "Deck 2 auf 80 Karten erweitern?"));
    let intent = Intent::ExpandDeck { slot: 1, size: 80 };
    assert!(!Page::default().accepts_intent(&view, &intent));
    let mut stale = view.clone();
    stale.me.starter = 2;
    show(&mut game, UpdateEvent::View(stale));
    assert!(control(&mut game, "expedition-confirm", 0).is_none());
    press(&mut game, "expedition-cancel", 0);
    show(&mut game, UpdateEvent::View(view.clone()));
    press(&mut game, "expedition-expand", 0);
    press(&mut game, "expedition-size", 80);
    assert!(game.world().resource::<WorldClient>().outbox.is_empty());
    press(&mut game, "expedition-confirm", 0);
    let mut client = game.world_mut().resource_mut::<WorldClient>();
    assert_eq!(client.outbox.pop_front(), Some(intent));
    assert_eq!(client.view.as_ref().unwrap().me.decks, view.me.decks);
    view.me.decks[1] = ex::expand(&view.me, 1, 80).unwrap().to_vec();
    show(&mut game, UpdateEvent::View(view));
    assert!(visible(&mut game, "100 Karten ab Stufe 40"));
    assert!(control(&mut game, "expedition-expand", 0).is_none());
}

#[test]
fn echo_and_worn_gear_update_the_selected_decks_copy_limit() {
    let mut game = app();
    game.world_mut().resource_mut::<ClientSettings>().lang = "de".into();
    let mut view = hero(25, 0, 80);
    assert!(Progress::Talent(TalentEdit::Learn(Talent::Foresight)).apply(&mut view.me));
    open(&mut game, view.clone());
    assert!(visible(&mut game, "Zusätzliche Exemplare · 0 / 0"));
    press(&mut game, "growth-node", Talent::Echo as u8);
    press(&mut game, "growth-learn", Talent::Echo as u8);
    let change = Progress::Talent(TalentEdit::Learn(Talent::Echo));
    assert_eq!(
        game.world_mut()
            .resource_mut::<WorldClient>()
            .outbox
            .pop_front(),
        Some(Intent::Progress { slot: 0, change })
    );
    assert!(change.apply(&mut view.me));
    show(&mut game, UpdateEvent::View(view.clone()));
    assert!(visible(&mut game, "Zusätzliche Exemplare · 0 / 1"));
    assert!(!visible(&mut game, "Drei Exemplare erlaubt"));
    view.me.decks[0][0] -= 1;
    view.me.decks[0][2] += 1;
    assert!(decks::usable(&view.me, 0));
    show(&mut game, UpdateEvent::View(view.clone()));
    assert!(control(&mut game, "growth-reset-talents", 0).is_none());
    assert!(visible(
        &mut game,
        Phrase::ExpeditionConflict.text(Lang::De)
    ));
    view.me.equipped.push(Item::SunSeal);
    view.me.inventory.push(Item::SunSeal);
    show(&mut game, UpdateEvent::View(view));
    assert!(visible(&mut game, "Zusätzliche Exemplare · 1 / 2"));
    assert!(control(&mut game, "growth-reset-talents", 0).is_some());
    assert!(visible(&mut game, "Drei Exemplare erlaubt"));
    assert_eq!(notice(Notice::DeckConflict), Phrase::ExpeditionConflict);
}

#[test]
fn the_largest_preview_keeps_confirmation_and_cancel_visible() {
    let viewport = UVec2::new(1280, 720);
    let mut game = layout(viewport);
    open(&mut game, hero(40, 2, 40));
    press(&mut game, "expedition-expand", 0);
    press(&mut game, "expedition-size", 100);
    game.update();
    for stop in ["expedition-confirm", "expedition-cancel"] {
        let target = control(&mut game, stop, 0).expect(stop);
        let rect = bounds(game.world(), target);
        assert!(
            rect.min.cmpge(Vec2::ZERO).all() && rect.max.cmple(viewport.as_vec2()).all(),
            "{stop} {rect:?}"
        );
    }
}
