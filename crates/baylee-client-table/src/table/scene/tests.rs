//! Run the actual scene system: cached content must still follow new public views.

use super::*;
use baylee_client_core::test_support::{ViewBuilder, token};

fn app() -> App {
    bevy::tasks::IoTaskPool::get_or_init(Default::default);
    let mut app = App::new();
    app.add_plugins(bevy::asset::AssetPlugin::default())
        .init_asset::<Image>()
        .init_asset::<Font>()
        .init_resource::<Assets<CardMaterial>>()
        .init_resource::<Assets<MarksMaterial>>()
        .init_resource::<Assets<BadgeMaterial>>()
        .init_resource::<Assets<PlateMaterial>>()
        .init_resource::<Assets<FloorMaterial>>()
        .init_resource::<Assets<ShellMaterial>>()
        .init_resource::<Time>()
        .init_resource::<ZoneWatch>()
        .init_resource::<crate::prefs::Prefs>()
        .init_resource::<crate::settings::ClientSettings>()
        .init_resource::<crate::face::FaceMode>()
        .init_resource::<crate::cardtext::CardTexts>()
        .init_resource::<crate::sheen::Sheen>()
        .init_resource::<ShownRig>();
    let textures = CardTextures::new(
        &mut app.world_mut().resource_mut::<Assets<Image>>(),
        1 << 20,
    );
    let mut duel =
        crate::table::flying_tests::duel(vec![crate::table::flying_tests::creature(1, Vec::new())]);
    duel.statics = Some(baylee_view::GameStatic {
        view_version: baylee_view::VIEW_VERSION,
        game_id: "scene-cache-test".into(),
        your_seat: PlayerId::new(0),
        seats: Vec::new(),
        prints: Vec::new(),
        decision_secs: None,
        reconnect_secs: None,
        table_seed: 0,
    });
    duel.receive_view(
        ViewBuilder::new(2)
            .with_battlefield(0, [token(1, 0, "First face", 2, 2)])
            .build(),
    );
    app.insert_resource(duel)
        .insert_resource(textures)
        .insert_resource(SceneIndex {
            quad: Some(Handle::default()),
            ..default()
        })
        .add_systems(Update, sync_scene);
    app
}

fn words(app: &mut App) -> Vec<String> {
    app.world_mut()
        .query::<&Text2d>()
        .iter(app.world())
        .map(|text| text.0.clone())
        .collect()
}

/// Follow one stored row through the same ranked projection the host receives,
/// its per-seat print table and both material paths used by the live scene.
#[test]
fn ranked_finishes_reach_the_battlefield_before_and_after_art_arrives() {
    use baylee_cards::{decks, ranked};
    use baylee_client_core::images::ArtSize;

    for (marker, code) in [
        ("", 0),
        ("*F*", 1),
        ("*E*", 2),
        ("*H*", 3),
        ("*G*", 4),
        ("*S*", 5),
    ] {
        let rows = [format!("60 Forest {marker}")];
        let registered = ranked::registration("standard", &rows, &[], &[]).unwrap();
        let [main, side, leaders] = ranked::playable_rows(&registered.deck).unwrap();
        let host = ranked::registration("standard", &main, &side, &leaders).unwrap();
        let preset = decks::preset_for_all(1, &[&host.deck, &host.deck]);
        let statics = baylee_gamehost::view::game_static(
            "ranked-finish".into(),
            PlayerId::new(0),
            vec![],
            &preset.prints,
            &[true],
            &preset.house_rules,
        );
        let mut forest = crate::registry_printed(1, 0, "Forest");
        let print = preset.seats[0].deck[0].print;
        forest.card.as_mut().unwrap().print = print;
        let mut app = app();
        {
            let mut duel = app.world_mut().resource_mut::<Duel>();
            duel.statics = Some(statics);
            duel.receive_view(ViewBuilder::new(2).with_battlefield(0, [forest]).build());
            crate::rebuild_board(&mut duel);
        }
        for arrived in [false, true] {
            if arrived {
                app.world_mut()
                    .resource_mut::<CardTextures>()
                    .mark_arrived(ImageKey::new(print, 0, ArtSize::Small));
            }
            app.update();
            let world = app.world();
            let entity = world.resource::<SceneIndex>().cards[&ObjectId::new(1, 0)];
            let material = world.get::<MeshMaterial3d<CardMaterial>>(entity).unwrap();
            let params = world
                .resource::<Assets<CardMaterial>>()
                .get(&material.0)
                .unwrap()
                .params;
            assert_eq!(params.finish, code, "{marker}");
            assert_eq!(params.has_art > 0.0, arrived);
            assert!(params.strength > 0.0 && params.motion > 0.0);
        }
    }
}

#[test]
fn elimination_detaches_only_owned_cards_with_or_without_a_final_placement() {
    use crate::elimination::{Bursts, DURATION};

    for keep_on_board in [false, true] {
        let mut app = app();
        app.add_systems(Update, crate::table::scatter.after(sync_scene));
        let owner = PlayerId::new(1);
        let controller = PlayerId::new(0);
        let id = ObjectId::new(1, 0);
        let mut view = ViewBuilder::new(2)
            .with_battlefield(0, [token(1, 0, "Borrowed", 2, 2)])
            .build();
        view.battlefield[0].owner = owner;
        app.world_mut().resource_mut::<Duel>().receive_view(view);
        app.update();
        let card = app.world().resource::<SceneIndex>().cards[&id];
        let pose = *app.world().get::<Transform>(card).unwrap();
        app.insert_resource(Bursts::for_test(controller, 0.0));
        app.update();
        assert!(app.world().get::<CardVisual>(card).is_some());

        if !keep_on_board {
            let mut duel = app.world_mut().resource_mut::<Duel>();
            duel.receive_view(ViewBuilder::new(2).build());
            duel.board.as_mut().unwrap().pods[0].lanes[0].groups.clear();
        }
        app.insert_resource(Bursts::for_test(owner, 0.0));
        app.update();
        assert!(!app.world().resource::<SceneIndex>().cards.contains_key(&id));
        assert!(app.world().get::<CardVisual>(card).is_none());
        assert!(app.world().get::<Motion>(card).is_none());
        assert!(app.world().get::<Thrown>(card).is_some());
        assert_eq!(app.world().get::<Transform>(card), Some(&pose));

        app.insert_resource(Bursts::for_test(owner, DURATION));
        app.update();
        app.update();
        assert!(app.world().get_entity(card).is_err());
        assert!(!app.world().resource::<SceneIndex>().cards.contains_key(&id));
        app.world_mut().remove_resource::<Bursts>();
        app.update();
        assert_eq!(
            app.world().resource::<SceneIndex>().cards.contains_key(&id),
            keep_on_board
        );
    }
}

#[test]
fn replay_seek_removes_the_old_flight_even_when_the_card_returns() {
    let mut app = app();
    app.add_systems(Update, crate::table::scatter.after(sync_scene));
    app.update();
    let id = ObjectId::new(1, 0);
    let card = app.world().resource::<SceneIndex>().cards[&id];
    app.insert_resource(crate::elimination::Bursts::for_test(PlayerId::new(0), 0.0));
    app.update();
    assert!(app.world().get::<Thrown>(card).is_some());
    app.world_mut()
        .remove_resource::<crate::elimination::Bursts>();
    let mut placing = Placing::default();
    placing.arm();
    app.insert_resource(placing);
    app.update();
    assert!(app.world().get_entity(card).is_err());
    let replacement = app.world().resource::<SceneIndex>().cards[&id];
    assert!(app.world().get::<CardVisual>(replacement).is_some());
}

#[test]
fn reduced_motion_drops_eliminated_cards_without_launching() {
    let mut app = app();
    app.update();
    let card = app.world().resource::<SceneIndex>().cards[&ObjectId::new(1, 0)];
    app.world_mut()
        .resource_mut::<crate::prefs::Prefs>()
        .edit()
        .reduce_motion = true;
    app.insert_resource(crate::elimination::Bursts::for_test(PlayerId::new(0), 0.0));
    app.update();
    assert!(app.world().get_entity(card).is_err());
}

#[test]
fn a_face_arrives_with_fonts_then_refreshes_on_a_same_sequence_replay_view() {
    let mut app = app();
    app.update();
    assert!(words(&mut app).is_empty(), "fonts have not arrived yet");
    app.init_resource::<crate::hud::UiFonts>();
    app.update();
    assert!(words(&mut app).iter().any(|s| s.contains("First face")));
    let first_card = app.world().resource::<SceneIndex>().cards[&ObjectId::new(1, 0)];
    let first_text = app.world().resource::<SceneIndex>().faces[&ObjectId::new(1, 0)]
        .texts
        .clone();
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(
        app.world().resource::<SceneIndex>().faces[&ObjectId::new(1, 0)].texts,
        first_text,
        "an unchanged frame must preserve text entities"
    );

    // Same sequence and object handle, different authorized replay perspective.
    let seq = app.world().resource::<Duel>().view.as_ref().unwrap().seq;
    let mut view = ViewBuilder::new(2)
        .with_battlefield(0, [token(1, 0, "Other visible face", 3, 3)])
        .build();
    view.seq = seq;
    app.world_mut().resource_mut::<Duel>().receive_view(view);
    app.update();
    let drawn = words(&mut app);
    assert!(
        drawn.iter().any(|s| s.contains("Other visible face")),
        "{drawn:?}"
    );
    assert!(
        !drawn.iter().any(|s| s.contains("First face")),
        "stale text must leave with the old perspective"
    );
    assert_eq!(
        app.world().resource::<SceneIndex>().cards[&ObjectId::new(1, 0)],
        first_card
    );

    // Losing visibility of the object's identity must not retain its face.
    app.world_mut()
        .resource_mut::<Duel>()
        .receive_view(ViewBuilder::new(2).build());
    app.update();
    assert!(words(&mut app).is_empty());
}

/// A card's words lie over its own face and under the face of every card
/// laid over it: the creature a Sword is tucked under, and the next one in a
/// crowded row. On a first visit, before any print is there, the Sword's
/// type line was read across its creature.
#[test]
fn a_covered_card_s_words_do_not_show_through_the_card_over_it() {
    let sworn = {
        let mut sword = crate::registry_printed(2, 0, "Sword of Fire and Ice");
        sword.attached_to = Some(ObjectId::new(1, 0));
        vec![crate::registry_printed(1, 0, "Tolarian Terror"), sword]
    };
    let crowded = (1..=17)
        .map(|slot| token(slot, 0, &format!("Creature {slot}"), 2, 2))
        .collect();
    for (case, battlefield) in [("a tucked Sword", sworn), ("a crowded row", crowded)] {
        let cards = battlefield.len();
        let mut app = app();
        app.init_resource::<crate::hud::UiFonts>();
        let mut duel = app.world_mut().resource_mut::<Duel>();
        duel.receive_view(ViewBuilder::new(2).with_battlefield(0, battlefield).build());
        crate::rebuild_board(&mut duel);
        app.update();
        let world = app.world();
        let index = world.resource::<SceneIndex>();
        assert_eq!(
            index.cards.len(),
            cards,
            "{case}: every card is on the table"
        );
        let height = |pose: Transform, z: f32| pose.transform_point(Vec3::Z * z).y;
        let faces: Vec<(f32, Transform, &[Entity])> = index
            .cards
            .iter()
            .map(|(id, &card)| {
                let pose = world.get::<Motion>(card).expect("a place").target;
                let texts = index.faces[id].texts.as_slice();
                (height(pose, CARD_THICKNESS), pose, texts)
            })
            .collect();
        for (face, pose, texts) in &faces {
            assert!(!texts.is_empty(), "{case}: no card shows its words");
            for &text in *texts {
                let at = world.get::<Transform>(text).expect("a place").translation.z;
                let words = height(*pose, at);
                assert!(words > *face, "{case}: words under their own face");
                for (over, ..) in faces.iter().filter(|(over, ..)| over > face) {
                    assert!(
                        words < *over,
                        "{case}: words at {words} show through the face at {over}"
                    );
                }
            }
        }
    }
}

#[test]
fn hovering_a_cached_card_updates_its_target_without_rebuilding_its_words() {
    let mut app = app();
    app.init_resource::<crate::hud::UiFonts>();
    app.update();
    app.update();
    let id = ObjectId::new(1, 0);
    let entity = app.world().resource::<SceneIndex>().cards[&id];
    let text = app.world().resource::<SceneIndex>().faces[&id]
        .texts
        .clone();
    let resting = app.world().get::<Motion>(entity).unwrap().target;
    app.world_mut().resource_mut::<Duel>().hovered = Some(id);
    app.update();
    let hovered = app.world().get::<Motion>(entity).unwrap().target;
    assert!(hovered.translation.y > resting.translation.y);
    assert_eq!(app.world().resource::<SceneIndex>().faces[&id].texts, text);
    app.world_mut().resource_mut::<Duel>().hovered = None;
    app.update();
    assert_eq!(app.world().get::<Motion>(entity).unwrap().target, resting);
}

#[test]
fn a_late_keyword_mesh_fills_in_a_cached_card_without_a_new_view() {
    let mut app = app();
    app.init_resource::<crate::hud::UiFonts>();
    // This fixture supplies its board directly; give its visible creature a
    // nonempty strip while deliberately leaving the scene's mesh absent.
    app.world_mut()
        .resource_mut::<Duel>()
        .board
        .as_mut()
        .unwrap()
        .pods[0]
        .lanes[0]
        .groups[0]
        .badges
        .push(KeywordBadge::Flying);
    for _ in 0..3 {
        app.update();
    }
    let id = ObjectId::new(1, 0);
    let index = app.world().resource::<SceneIndex>();
    let card = index.cards[&id];
    let words = index.faces[&id].texts.clone();
    assert!(!index.marks.contains_key(&id));
    let seq = app.world().resource::<Duel>().view.as_ref().unwrap().seq;

    app.world_mut().resource_mut::<SceneIndex>().marks_quad = Some(Handle::default());
    app.update();
    let index = app.world().resource::<SceneIndex>();
    let strip = index
        .marks
        .get(&id)
        .expect("the late mesh must be retried")
        .2;
    assert!(app.world().get::<KeywordStrip>(strip).is_some());
    assert_eq!(app.world().get::<ChildOf>(strip).unwrap().parent(), card);
    assert_eq!(index.cards[&id], card);
    assert_eq!(index.faces[&id].texts, words);
    assert_eq!(
        app.world().resource::<Duel>().view.as_ref().unwrap().seq,
        seq
    );

    // Readiness becoming stable must not recreate the decoration each frame.
    app.update();
    assert_eq!(app.world().resource::<SceneIndex>().marks[&id].2, strip);
}

#[test]
fn scrolled_in_cards_glide_from_pre_scroll_offset_instead_of_popping() {
    let mut app = app();
    let creatures: Vec<_> = (1..=60)
        .map(|slot| token(slot, 0, &format!("Bear {slot}"), 2, 2))
        .collect();
    {
        let mut duel = app.world_mut().resource_mut::<Duel>();
        duel.receive_view(ViewBuilder::new(2).with_battlefield(0, creatures).build());
        crate::rebuild_board(&mut duel);
        duel.layout = Some(TableLayout::new(
            &[PlayerId::new(0), PlayerId::new(1)],
            16.0 / 9.0,
            None,
        ));
    }
    app.update();
    let initial_ids: std::collections::HashSet<ObjectId> = app
        .world()
        .resource::<SceneIndex>()
        .cards
        .keys()
        .copied()
        .collect();
    assert!(
        initial_ids.len() < 60,
        "row must overflow so scrolling brings in new cards (got {})",
        initial_ids.len()
    );

    // Scroll the creatures row forward so new cards enter on the right.
    {
        let mut duel = app.world_mut().resource_mut::<Duel>();
        let board = duel.board.clone().expect("board");
        let layout = duel.layout.clone().expect("layout");
        assert!(duel.rows.wheel(
            &board,
            &layout,
            (
                PlayerId::new(0),
                baylee_client_core::layout::LaneKind::Creatures
            ),
            baylee_client_core::rowscroll::ROW_STEP * 3.0,
        ));
    }
    app.update();

    let index = app.world().resource::<SceneIndex>();
    let newly_entered: Vec<(ObjectId, Entity)> = index
        .cards
        .iter()
        .filter(|(id, _)| !initial_ids.contains(id))
        .map(|(id, e)| (*id, *e))
        .collect();
    assert!(
        !newly_entered.is_empty(),
        "scrolling forward must spawn newly visible cards"
    );
    for (id, entity) in newly_entered {
        let tf = app.world().get::<Transform>(entity).expect("transform");
        let motion = app.world().get::<Motion>(entity).expect("motion");
        let offset = (tf.translation - motion.target.translation).length();
        assert!(
            offset > 0.05,
            "newly scrolled-in card {id:?} popped straight onto target instead of gliding (offset={offset})"
        );
    }
}
