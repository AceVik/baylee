use super::*;
use crate::tests::{
    app, control,
    layout::{bounds, layout, one_line},
    press, show, snapshot,
};
use baylee_client_core::Lang;
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{
    Event as UpdateEvent, People, Zone,
    rpg::{Attribute, MAX_LEVEL, Rune, Tree, xp_for},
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
fn resting_is_available_in_both_districts_but_not_in_the_wilds() {
    for zone in Zone::ALL {
        let mut game = app();
        let mut view = snapshot();
        view.me.rpg.life = Some(2);
        view.me.zone = zone;
        show(&mut game, UpdateEvent::View(view));
        shortcut(&mut game);
        assert_eq!(
            control(&mut game, "growth-rest", 0).is_some(),
            zone.is_town()
        );
    }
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
    press(&mut game, "growth-stats", 0);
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
    press(&mut game, "growth-stats", 0);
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
    assert!(!Page::select(Talent::Lucky).accepts(&view, 2, equip));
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
    // At level five a single focused rank now leaves room for an upgrade.
    assert!(control(&mut game, "growth-learn", id).is_some());
    for node in [Talent::Preparation, Talent::ExpandedMind] {
        assert!(Progress::Talent(TalentEdit::Learn(node)).apply(&mut view.me));
        assert!(Progress::Talent(TalentEdit::Toggle(node)).apply(&mut view.me));
    }
    // One point remains, but upgrading Foresight would overfill slot two.
    assert_eq!(view.me.rpg.talents.spent(), 3);
    assert_eq!(view.me.rpg.talents.focused(2), FOCUS_LIMIT);
    assert!(!available(&view.me, Talent::Foresight));
    show(&mut game, UpdateEvent::View(view.clone()));
    assert!(control(&mut game, "growth-learn", id).is_none());
    press(&mut game, "growth-deck", 1);
    assert_eq!(take(&mut game), Some(Intent::UseDeck(1)));
    view.me.starter = 1;
    show(&mut game, UpdateEvent::View(view.clone()));
    // Switching decks cannot invalidate the previous loadout.
    assert_eq!(view.me.rpg.talents.focused(1), 0);
    assert!(control(&mut game, "growth-learn", id).is_none());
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
        let selected = if tree == 0 {
            Talent::Signature
        } else {
            Talent::Bond
        };
        press(&mut game, "growth-node", selected as u8);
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
        ("growth-build", 0),
        ("growth-stats", 0),
        ("growth-zoom", 2),
        ("growth-zoom", 3),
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
    press(&mut game, "growth-stats", 0);
    game.update();
    assert!(control(&mut game, "growth-attribute", 7).is_some());
    one_line(&mut game, "Konstitution");
    one_line(&mut game, "Traditionen");
    press(&mut game, "growth-build", 0);
    game.update();
    for label in ["Bilanz", "Lernbar", "Investierte Punkte", "Aktives Deck"] {
        one_line(&mut game, label);
    }
    for i in 0..5 {
        let filter = control(&mut game, "growth-filter", i).unwrap();
        let rect = bounds(game.world(), filter);
        assert!(
            rect.min.cmpge(Vec2::ZERO).all() && rect.max.cmple(size.as_vec2()).all(),
            "filter {i} {rect:?}"
        );
    }
}

#[test]
fn build_index_matches_the_hero_and_changes_only_the_selection() {
    let mut game = app();
    let mut view = snapshot();
    view.me.rpg.xp = xp_for(3);
    let learn = |node| Progress::Talent(TalentEdit::Learn(node));
    assert!(learn(Talent::Hardy).apply(&mut view.me));
    show(&mut game, UpdateEvent::View(view.clone()));
    shortcut(&mut game);
    press(&mut game, "growth-build", 0);
    assert!(control(&mut game, "growth-learn", Talent::Hardy as u8).is_none());
    press(&mut game, "growth-filter", 1);
    for (node, show) in [
        (Talent::Hardy, true),
        (Talent::Recovery, true),
        (Talent::SurvivalSocket, true),
        (Talent::InnerStrength, false),
        (Talent::Sanctuary, false),
    ] {
        assert_eq!(
            control(&mut game, "growth-jump", node as u8).is_some(),
            show,
            "{node:?}"
        );
    }
    press(&mut game, "growth-filter", 2);
    assert!(control(&mut game, "growth-jump", Talent::Hardy as u8).is_some());
    assert!(control(&mut game, "growth-jump", Talent::Recovery as u8).is_none());
    press(&mut game, "growth-filter", 3);
    assert!(control(&mut game, "growth-jump", Talent::Foresight as u8).is_some());
    assert!(control(&mut game, "growth-jump", Talent::Hardy as u8).is_none());
    press(&mut game, "growth-filter", 4);
    for tree in Tree::ALL {
        assert!(control(&mut game, "growth-jump", tree.socket() as u8).is_some());
    }
    let socket = Talent::SurvivalSocket as u8;
    press(&mut game, "growth-jump", socket);
    assert!(control(&mut game, "growth-learn", socket).is_some());
    press(&mut game, "growth-zoom", 3);
    assert_eq!(take(&mut game), None);
    let client = game.world().resource::<WorldClient>();
    assert_eq!(client.view.as_ref().unwrap().me.rpg, view.me.rpg);
}

#[test]
fn learning_index_includes_only_affordable_ranks_even_in_the_planner() {
    let mut me = snapshot().me;
    let filter = build::Filter::Available;
    me.rpg.xp = xp_for(1);
    assert!(
        Talent::ALL
            .into_iter()
            .all(|node| !filter.includes(&me, node))
    );
    let mut plan = None;
    Preview::Start.apply(&mut plan, &me, Page::default());
    let preview = plan.unwrap().project(&me);
    for node in Talent::ALL {
        let visible = node != Talent::Echo || expedition::size(&preview, preview.starter).is_some();
        let edit = Progress::Talent(TalentEdit::Learn(node));
        assert_eq!(
            filter.includes(&preview, node),
            visible && eligible(&preview, edit),
            "{node:?}"
        );
    }
    assert_eq!(me.rpg.talents.spent(), 0);
}

#[test]
fn plan_cannot_submit_character_edits_and_path_purchase_is_atomic() {
    let mut game = app();
    let view = snapshot();
    show(&mut game, UpdateEvent::View(view.clone()));
    shortcut(&mut game);
    press(&mut game, "growth-plan", 0);
    let draft = |game: &App| game.world().resource::<crate::input::Draft>().plan.unwrap();
    for mastery in [Talent::Archmage, Talent::Immortal] {
        press(&mut game, "growth-node", mastery as u8);
        press(&mut game, "growth-plan-path", mastery as u8);
    }
    let planned = draft(&game).project(&view.me);
    assert_eq!(planned.level(), MAX_LEVEL);
    assert_eq!(planned.rpg.talents.mastery_count(), 2);
    assert_eq!(planned.rpg.talents.spent(), 16);
    press(&mut game, "growth-node", Talent::Beastlord as u8);
    assert!(control(&mut game, "growth-plan-path", Talent::Beastlord as u8).is_none());
    assert!(super::plan::route(&planned, Talent::Beastlord).is_none());
    press(&mut game, "growth-node", Talent::SurvivalSocket as u8);
    press(&mut game, "growth-learn", Talent::SurvivalSocket as u8);
    press(&mut game, "growth-rune", Rune::Heart as u8);
    press(&mut game, "growth-deck", 1);
    let projection = draft(&game).project(&view.me);
    assert_eq!(projection.starter, 1);
    assert_eq!(projection.rpg.talents.rune_count(0), 1);
    assert_eq!(projection.rpg.talents.rune_count(1), 0);
    press(&mut game, "growth-stats", 0);
    press(&mut game, "growth-attribute", 0);
    press(&mut game, "growth-plan", 0);
    assert!(
        game.world()
            .resource::<crate::input::Draft>()
            .plan
            .is_none()
    );
    assert_eq!(
        game.world()
            .resource::<WorldClient>()
            .view
            .as_deref()
            .unwrap()
            .me,
        view.me
    );
    assert!(control(&mut game, "growth-attribute", 0).is_none());
    assert_eq!(take(&mut game), None);
}

#[test]
fn inspecting_paths_is_free_and_rune_changes_require_a_confirmed_socket() {
    let mut game = app();
    let mut view = snapshot();
    view.me.rpg.xp = xp_for(25);
    let slot = view.me.starter;
    let tree = Tree::Survival;
    let socket = tree.socket();
    let learn = |node| Progress::Talent(TalentEdit::Learn(node));
    let equip = Progress::Talent(TalentEdit::Socket(tree, Some(Rune::Heart)));
    assert!(learn(Talent::Hardy).apply(&mut view.me));
    show(&mut game, UpdateEvent::View(view.clone()));
    shortcut(&mut game);
    press(&mut game, "growth-node", Talent::Sanctuary as u8);
    for parent in [Talent::Clarity, Talent::Mending] {
        assert!(control(&mut game, "growth-parent", parent as u8).is_some());
    }
    press(&mut game, "growth-parent", Talent::Mending as u8);
    press(&mut game, "growth-node", socket as u8);
    assert_eq!(take(&mut game), None);
    assert!(control(&mut game, "growth-rune", Rune::Heart as u8).is_none());
    press(&mut game, "growth-learn", socket as u8);
    assert_eq!(
        take(&mut game),
        Some(Intent::Progress {
            slot,
            change: learn(socket)
        })
    );
    assert!(learn(socket).apply(&mut view.me));
    show(&mut game, UpdateEvent::View(view.clone()));
    assert!(!Page::default().accepts(&view, slot, equip));
    press(&mut game, "growth-rune", Rune::Heart as u8);
    assert_eq!(
        take(&mut game),
        Some(Intent::Progress {
            slot,
            change: equip
        })
    );
    assert!(equip.apply(&mut view.me));
    show(&mut game, UpdateEvent::View(view.clone()));
    assert!(control(&mut game, "growth-refund", 0).is_none());
    press(&mut game, "growth-rune-out", 0);
    let clear = Progress::Talent(TalentEdit::Socket(tree, None));
    assert_eq!(
        take(&mut game),
        Some(Intent::Progress {
            slot,
            change: clear
        })
    );
    assert!(clear.apply(&mut view.me));
    show(&mut game, UpdateEvent::View(view));
    press(&mut game, "growth-refund", 0);
    assert_eq!(take(&mut game), None);
    press(&mut game, "growth-confirm", 0);
    assert_eq!(
        take(&mut game),
        Some(Intent::Progress {
            slot,
            change: Progress::Talent(TalentEdit::Refund(socket))
        })
    );
}
