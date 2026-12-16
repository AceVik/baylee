use super::*;
use crate::tests::{
    app, control,
    layout::{bounds, layout, one_line},
    press, show, snapshot,
};
use baylee_client_core::Lang;
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{
    Event as UpdateEvent, People,
    rpg::{Attribute, MAX_LEVEL, xp_for},
};
use bevy::input::{
    ButtonState,
    keyboard::{Key, KeyboardInput},
};

fn shortcut(game: &mut App) {
    game.world_mut().write_message(KeyboardInput {
        key_code: KeyCode::KeyC,
        logical_key: Key::Character("c".into()),
        state: ButtonState::Pressed,
        text: Some("c".into()),
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
    game.update();
}

fn take(game: &mut App) -> Option<Intent> {
    game.world_mut()
        .resource_mut::<WorldClient>()
        .outbox
        .pop_front()
}

#[test]
fn all_ranks_and_origins_explain_their_benefits() {
    for lang in Lang::ALL {
        for node in Talent::ALL {
            let benefit = labels::benefit(node, lang);
            assert!(
                !benefit.is_empty() && !benefit.ends_with(" · ") && !benefit.contains('$'),
                "{node:?} {lang:?} {benefit:?}"
            );
        }
        for origin in People::PLAYABLE {
            let perk = labels::effects(origin.tradition_effects(), lang);
            assert!(!perk.is_empty(), "{origin:?} {lang:?}");
        }
        let carry = Phrase::GrowthCarry.fill(lang, &["0.3"]);
        assert!(
            carry.contains("0.3") && !carry.contains('$'),
            "{lang:?} {carry}"
        );
    }
}

#[test]
fn growth_shortcut_and_inventory_share_the_authoritative_character() {
    let mut game = app();
    let mut view = snapshot();
    show(&mut game, UpdateEvent::View(view.clone()));
    press(&mut game, "inventory", 0);
    press(&mut game, "growth", 0);
    assert!(control(&mut game, "growth-attribute", 0).is_none());
    assert!(control(&mut game, "growth-rest", 0).is_none());
    press(&mut game, "growth-tree", 1);
    shortcut(&mut game);
    assert!(control(&mut game, "growth-tree", 0).is_none());
    view.me.rpg.xp = xp_for(5);
    view.me.rpg.life = Some(2);
    show(&mut game, UpdateEvent::View(view.clone()));
    shortcut(&mut game);
    press(&mut game, "growth-rest", 0);
    assert_eq!(
        take(&mut game),
        Some(Intent::Progress {
            slot: 0,
            change: Progress::Rest
        })
    );
    press(&mut game, "growth-attribute", 0);
    let change = Progress::Allocate(Attribute::Vitality);
    assert_eq!(take(&mut game), Some(Intent::Progress { slot: 0, change }));
    let client = game.world().resource::<WorldClient>();
    assert_eq!(client.view.as_ref().unwrap().me.rpg, view.me.rpg);
    assert!(change.apply(&mut view.me));
    show(&mut game, UpdateEvent::View(view.clone()));
    assert!(control(&mut game, "growth-attribute", 0).is_none());
    press(&mut game, "growth-reset-points", 0);
    assert!(control(&mut game, "growth-rest", 0).is_none());
    press(&mut game, "growth-cancel", 0);
    assert_eq!(take(&mut game), None);
    press(&mut game, "growth-reset-points", 0);
    press(&mut game, "growth-confirm", 0);
    assert_eq!(
        take(&mut game),
        Some(Intent::Progress {
            slot: 0,
            change: Progress::ResetAttributes
        })
    );
    assert!(control(&mut game, "growth-confirm", 0).is_none());
    view.me.zone = Zone::Forest;
    show(&mut game, UpdateEvent::View(view));
    assert!(control(&mut game, "growth-reset-points", 0).is_none());
    assert!(control(&mut game, "growth-rest", 0).is_none());
}

#[test]
fn learning_and_activating_use_the_confirmed_slot_and_focus_budget() {
    let mut game = app();
    let mut view = snapshot();
    view.me.rpg.xp = xp_for(5);
    view.me.starter = 2;
    show(&mut game, UpdateEvent::View(view.clone()));
    shortcut(&mut game);
    press(&mut game, "growth-tree", 0);
    let id = Talent::Foresight as u8;
    assert!(control(&mut game, "growth-focus", id).is_none());
    let learn = Progress::Talent(TalentEdit::Learn(Talent::Foresight));
    press(&mut game, "growth-learn", id);
    assert_eq!(
        take(&mut game),
        Some(Intent::Progress {
            slot: 2,
            change: learn
        })
    );
    assert!(learn.apply(&mut view.me));
    show(&mut game, UpdateEvent::View(view.clone()));
    let equip = Progress::Talent(TalentEdit::Toggle(Talent::Foresight));
    assert!(!Page::default().accepts(&view, 1, equip));
    assert!(!Page::school(Tree::Fate).accepts(&view, 2, equip));
    assert!(!Page::default().accepts(&view, 2, Progress::Talent(TalentEdit::Reset)));
    press(&mut game, "growth-focus", id);
    assert_eq!(
        take(&mut game),
        Some(Intent::Progress {
            slot: 2,
            change: equip
        })
    );
    assert!(equip.apply(&mut view.me));
    show(&mut game, UpdateEvent::View(view.clone()));
    assert!(control(&mut game, "growth-learn", id).is_none());
    press(&mut game, "growth-deck", 1);
    assert_eq!(take(&mut game), Some(Intent::UseDeck(1)));
    view.me.starter = 1;
    show(&mut game, UpdateEvent::View(view.clone()));
    press(&mut game, "growth-focus", id);
    assert_eq!(
        take(&mut game),
        Some(Intent::Progress {
            slot: 1,
            change: equip
        })
    );
    press(&mut game, "growth-reset-talents", 0);
    assert_eq!(take(&mut game), None);
    press(&mut game, "growth-confirm", 0);
    assert_eq!(
        take(&mut game),
        Some(Intent::Progress {
            slot: 1,
            change: Progress::Talent(TalentEdit::Reset),
        })
    );
    view.battling = true;
    assert!(!Page::default().accepts(&view, 1, equip));
    show(&mut game, UpdateEvent::View(view));
    assert!(control(&mut game, "growth-focus", id).is_none());
}

#[test]
fn the_deck_controls_opening_card_choices_and_the_town_allows_traditions() {
    let mut game = app();
    let mut view = snapshot();
    view.me.rpg.xp = xp_for(MAX_LEVEL);
    for node in [
        Talent::Foresight,
        Talent::SecondChance,
        Talent::Signature,
        Talent::Provisions,
        Talent::Companion,
        Talent::Bond,
    ] {
        assert!(Progress::Talent(TalentEdit::Learn(node)).apply(&mut view.me));
    }
    show(&mut game, UpdateEvent::View(view.clone()));
    shortcut(&mut game);
    for (tree, action) in [(0, TalentEdit::Signature(2)), (2, TalentEdit::Permanent(2))] {
        press(&mut game, "growth-tree", tree);
        assert!(control(&mut game, "growth-card", 14).is_none());
        press(&mut game, "growth-card", 2);
        assert_eq!(
            take(&mut game),
            Some(Intent::Progress {
                slot: 0,
                change: Progress::Talent(action)
            })
        );
    }
    press(&mut game, "growth-traditions", 0);
    assert!(control(&mut game, "growth-tradition", 0).is_none());
    press(&mut game, "growth-tradition", 3);
    assert_eq!(
        take(&mut game),
        Some(Intent::Progress {
            slot: 0,
            change: Progress::Talent(TalentEdit::Tradition(People::Dwarf)),
        })
    );
    view.me.zone = Zone::Forest;
    show(&mut game, UpdateEvent::View(view));
    assert!(control(&mut game, "growth-tradition", 3).is_none());
}

#[test]
fn progression_tabs_and_controls_fit_at_desktop_floor() {
    let size = UVec2::new(1280, 720);
    let mut game = layout(size);
    let mut view = snapshot();
    view.me.rpg.xp = xp_for(10);
    show(&mut game, UpdateEvent::View(view));
    shortcut(&mut game);
    game.update();
    for (stop, index) in [
        ("growth-tree", 5),
        ("growth-attribute", 7),
        ("close", 0),
        ("growth-deck", 2),
        ("growth-traditions", 0),
    ] {
        let entity = control(&mut game, stop, index).expect(stop);
        let rect = bounds(game.world(), entity);
        assert!(
            rect.min.cmpge(Vec2::ZERO).all() && rect.max.cmple(size.as_vec2()).all(),
            "out of bounds {stop} {rect:?}"
        );
    }
    one_line(&mut game, "Konstitution");
    one_line(&mut game, "Traditionen");
}
