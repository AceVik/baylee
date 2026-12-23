use super::*;
use baylee_client_core::{
    Interaction, targeting,
    test_support::{ViewBuilder, printed, token},
};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_engine::choice::{PlayerAction, TargetPrompt};

fn choices() -> Duel {
    // Distinct public stats for the pagination and filtering cases.
    let objects: Vec<_> = (10..29)
        .map(|id| token(id, 1, "Bear", 2, i16::try_from(id).unwrap()))
        .collect();
    let view = ViewBuilder::new(3).with_battlefield(1, objects).build();
    let pending = Pending::ChooseTargets {
        player: view.seat,
        options: view.battlefield.iter().map(|o| o.id).collect(),
        player_options: vec![PlayerId::new(0), PlayerId::new(2)],
        min: 1,
        max: 1,
        reason: TargetPrompt::Targets,
    };
    Duel {
        interaction: Some(Interaction::new(pending, view.seat)),
        view: Some(view),
        ..Duel::default()
    }
}
#[test]
fn a_hundred_identical_targets_keep_their_summary_when_opened_and_filtered() {
    use baylee_client_core::interaction::piles::TOGGLE;
    let view = ViewBuilder::new(2)
        .with_battlefield(
            1,
            (1..=100)
                .map(|id| token(id, 1, "Soldier", 1, 1))
                .collect::<Vec<_>>(),
        )
        .build();
    let mut duel = Duel {
        interaction: Some(Interaction::new(
            Pending::ChooseTargets {
                player: view.seat,
                options: view.battlefield.iter().map(|o| o.id).collect(),
                player_options: vec![view.seat],
                min: 1,
                max: 100,
                reason: TargetPrompt::Targets,
            },
            view.seat,
        )),
        view: Some(view),
        ..Duel::default()
    };
    for copies in (98..=100).rev() {
        let (_, rows) = read(&duel);
        assert!(rows.len() <= 4);
        let available = &rows[1];
        assert_eq!(available.picture.as_ref().unwrap().copies, copies);
        crate::input::pick_choice(&mut duel, available.index);
    }
    let answer = duel.interaction.as_ref().unwrap().confirm();
    assert!(matches!(&answer, Some(PlayerAction::ChooseObjects { objects }) if objects.len() == 3));
    crate::input::pick_choice(&mut duel, TOGGLE);
    let (_, rows) = read(&duel);
    assert!(rows.iter().any(|r| r.index == targeting::NEXT));
    assert!(
        rows.iter()
            .filter_map(|r| r.picture.as_ref())
            .all(|p| p.copies == 1)
    );
    for index in [
        targeting::NEXT,
        targeting::filter_index(Some(PlayerId::new(0))),
        TOGGLE,
    ] {
        crate::input::pick_choice(&mut duel, index);
        let selected =
            selected_target_cards(&duel, Lang::En, &crate::cardtext::CardTexts::default());
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].copies, 3);
        assert_eq!(duel.interaction.as_ref().unwrap().confirm(), answer);
    }
    assert!(duel.outbox.is_empty());
}
fn read(duel: &Duel) -> (Vec<Line>, Vec<crate::choices::ChoiceOption>) {
    let mut lines = vec![];
    let mut rows = vec![];
    target_reading(
        duel,
        Lang::En,
        &crate::cardtext::CardTexts::default(),
        false,
        &mut lines,
        &mut rows,
    );
    (lines, rows)
}

/// "Any number of target players" has no card to point at: the drawer lists
/// every seat, a press on a row ticks it and another press takes it back.
#[test]
fn several_target_players_are_ticked_from_the_list() {
    let view = ViewBuilder::new(3).build();
    let seats: Vec<_> = (0..3).map(PlayerId::new).collect();
    let mut duel = Duel {
        interaction: Some(Interaction::new(
            Pending::ChooseTargets {
                player: view.seat,
                options: vec![],
                player_options: seats.clone(),
                min: 0,
                max: 3,
                reason: TargetPrompt::Targets,
            },
            view.seat,
        )),
        view: Some(view),
        ..Duel::default()
    };
    let press = |duel: &mut Duel, row: usize| {
        let (_, rows) = read(duel);
        assert_eq!(rows.len(), 3, "one row for each seat");
        crate::input::pick_choice(duel, rows[row].index);
        let ticked: Vec<bool> = read(duel).1.iter().map(|row| row.chosen).collect();
        let players: Vec<_> = duel
            .interaction
            .as_ref()
            .unwrap()
            .selected_players()
            .collect();
        (ticked, players)
    };
    press(&mut duel, 2);
    assert_eq!(
        press(&mut duel, 1),
        (vec![false, true, true], vec![seats[2], seats[1]])
    );
    assert_eq!(
        press(&mut duel, 2),
        (vec![false, true, false], vec![seats[1]])
    );
    assert!(
        duel.outbox.is_empty(),
        "nothing is sent before it is confirmed"
    );
}

/// QA 06.12.2026, #21: two Optimistic Scavengers, one attacking as a
/// 3/2 and one a 1/1 at home, read the same in the target list. Each now
/// says what tells it apart; a name that is not repeated stays bare.
#[test]
fn two_targets_of_one_name_say_what_tells_them_apart() {
    let mut big = token(10, 0, "Optimistic Scavenger", 3, 2);
    big.status = baylee_view::ObjectStatus::TAPPED;
    let small = token(11, 0, "Optimistic Scavenger", 1, 1);
    let other = token(12, 1, "Bear", 2, 2);
    let mut view = ViewBuilder::new(2)
        .with_battlefield(0, vec![big, small])
        .with_battlefield(1, vec![other])
        .build();
    view.combat.attackers.push(baylee_view::AttackerView {
        creature: ObjectId::new(10, 0),
        defending: baylee_core::ids::Defender::Player(PlayerId::new(1)),
        blocked: false,
    });
    let pending = Pending::ChooseTargets {
        player: view.seat,
        options: vec![
            ObjectId::new(10, 0),
            ObjectId::new(11, 0),
            ObjectId::new(12, 0),
        ],
        player_options: vec![],
        min: 1,
        max: 1,
        reason: TargetPrompt::Targets,
    };
    let duel = Duel {
        interaction: Some(Interaction::new(pending, view.seat)),
        view: Some(view),
        ..Duel::default()
    };
    let (_, rows) = read(&duel);
    let labels: Vec<&str> = rows.iter().map(|r| r.label.as_str()).collect();
    assert!(
        labels
            .iter()
            .any(|l| l.starts_with("Optimistic Scavenger (3/2, attacking, tapped) —")),
        "{labels:?}"
    );
    assert!(
        labels
            .iter()
            .any(|l| l.starts_with("Optimistic Scavenger (1/1) —")),
        "{labels:?}"
    );
    assert!(
        labels.iter().any(|l| l.starts_with("Bear —")),
        "a name said once stays as it was: {labels:?}"
    );
}
#[test]
fn three_tiles_use_the_lane_and_elide_only_the_overlong_names_and_subtitles() {
    use crate::shellkit::header::testing::{bounds, layout_app};
    use baylee_client_kit::elide::{ElideText, elide_cells};
    let duel = choices();
    let texts = crate::cardtext::CardTexts::default();
    let long = "Glutklauen-Räuber mit einem außerordentlich langen Namen";
    let mut faces = Vec::new();
    let mut rows = Vec::new();
    for (index, (name, detail)) in [
        ("Falke des Heilers", "Du"),
        ("Hügelriese", "Glutklauen-Räuber"),
        (long, long),
    ]
    .into_iter()
    .enumerate()
    {
        let id = duel.view.as_ref().unwrap().battlefield[index].id;
        let mut face =
            SelectedTarget::of(duel.view.as_ref().unwrap(), id, 1, &texts, Lang::De).unwrap();
        face.name = name.to_string();
        faces.push(face);
        rows.push(
            crate::choices::ChoiceOption::text(index, name.into()).pictured(id, 1, detail.into()),
        );
    }
    let (mut app, fonts) = layout_app();
    app.add_systems(
        PostUpdate,
        elide_cells.after(bevy::ui::UiSystems::PostLayout),
    );
    let mut commands = app.world_mut().commands();
    let window = commands
        .spawn(Node {
            width: px(640),
            height: px(360),
            ..default()
        })
        .id();
    let root = commands.spawn(root_node()).id();
    commands.entity(window).add_child(root);
    let panel = spawn_panel(&mut commands, root, None);
    commands.entity(panel).insert(UiTransform::default());
    let body = cards::bounded_body(
        &mut commands,
        panel,
        &DrawerRevision {
            room: Some(142.),
            ..default()
        },
        true,
    );
    let items = chooser(
        &mut commands,
        &fonts,
        &rows,
        None,
        &[],
        &faces,
        (None, Controls::PHONE),
    );
    commands.entity(body).add_child(items);
    app.world_mut().flush();
    for _ in 0..6 {
        app.update();
    }
    let world = app.world_mut();
    let sheet = bounds(world, panel);
    let mut buttons = world.query_filtered::<Entity, With<ChoiceButton>>();
    assert_eq!(buttons.iter(world).count(), 3);
    for entity in buttons.iter(world) {
        let rect = bounds(world, entity);
        assert!(rect.width() >= 184. && rect.width() <= 191., "{rect:?}");
        assert!(sheet.contains(rect.min) && sheet.contains(rect.max));
    }
    let mut labels = world.query::<(&Text, &ElideText, &bevy::text::TextLayoutInfo, &ChildOf)>();
    assert_eq!(labels.iter(world).count(), 6);
    for (shown, full, layout, parent) in labels.iter(world) {
        if full.full() == long {
            assert!(shown.0.ends_with('…'), "{}", shown.0);
        } else {
            assert_eq!(shown.0, full.full());
        }
        assert!(
            layout.size.x <= bounds(world, parent.parent()).width() + 0.5,
            "{}",
            shown.0
        );
    }
}

#[test]
fn mobile_cards_wrap_in_the_sheet_with_reachable_large_previews() {
    use crate::shellkit::header::testing::{bounds, layout_app};
    let duel = choices();
    let texts = crate::cardtext::CardTexts::default();
    let (_, rows) = read(&duel);
    let faces = rows
        .iter()
        .filter_map(|row| {
            let picture = row.picture.as_ref()?;
            SelectedTarget::of(
                duel.view.as_ref()?,
                picture.object,
                picture.copies,
                &texts,
                Lang::En,
            )
        })
        .collect::<Vec<_>>();
    let (mut app, fonts) = layout_app();
    let mut commands = app.world_mut().commands();
    let window = commands
        .spawn(Node {
            width: px(640),
            height: px(360),
            ..default()
        })
        .id();
    let root = commands.spawn(root_node()).id();
    commands.entity(window).add_child(root);
    let panel = spawn_panel(&mut commands, root, None);
    commands.entity(panel).insert(UiTransform::default());
    let body = cards::bounded_body(
        &mut commands,
        panel,
        &DrawerRevision {
            room: Some(142.),
            ..default()
        },
        true,
    );
    let items = chooser(
        &mut commands,
        &fonts,
        &rows,
        None,
        &[],
        &faces,
        (None, Controls::PHONE),
    );
    commands.entity(body).add_child(items);
    app.world_mut().flush();
    app.update();
    app.update();
    let world = app.world_mut();
    let sheet = bounds(world, panel);
    assert!(sheet.height() <= 143.);
    assert!(bounds(world, body).height() > sheet.height());
    assert!(
        world
            .get::<baylee_client_kit::scroll::WheelScrolls>(panel)
            .is_some()
    );
    let mut buttons = world.query::<(Entity, &ChoiceButton, &Pickable, Option<&ChoicePreview>)>();
    let mut previews = 0;
    let mut tile_lines = Vec::<f32>::new();
    for (entity, button, pickable, preview) in buttons.iter(world) {
        let rect = bounds(world, entity);
        assert!(pickable.is_hoverable && pickable.should_block_lower);
        assert!(rect.width() >= 44. && rect.height() >= 44.);
        assert!(rect.min.x >= sheet.min.x && rect.max.x <= sheet.max.x);
        if let Some(preview) = preview {
            if tile_lines.iter().all(|y| (rect.min.y - y).abs() > 0.5) {
                tile_lines.push(rect.min.y);
            }
            previews += 1;
            assert_eq!(
                crate::choices::preview_object(&duel, button.index),
                Some(preview.object)
            );
        }
    }
    assert_eq!(previews, faces.len());
    assert_eq!(previews, 6);
    assert_eq!(tile_lines.len(), 2);
}

#[test]
fn pages_reach_every_target_and_navigation_never_submits() {
    let mut duel = choices();
    let (_, rows) = read(&duel);
    assert_eq!(rows.len(), targeting::PAGE_SIZE + 1);
    assert_eq!(rows[0].index, 0);
    // The seats' filter and the list each stand under a caption, so the
    // seat chips are not read as the list's seat rows said twice.
    let caption =
        |row: &crate::choices::ChoiceOption| row.heading.as_ref().map(|h| h.label.clone());
    assert_eq!(caption(&rows[0]).as_deref(), Some("Targets"));
    assert_eq!(
        caption(&target_filters(&duel, Lang::En)[0]).as_deref(),
        Some("Show the targets of")
    );
    crate::input::pick_choice(&mut duel, targeting::NEXT);
    assert_eq!(duel.target_page, 1);
    assert!(duel.outbox.is_empty());
    let (_, rows) = read(&duel);
    assert_eq!(rows[0].index, 8);
    crate::input::pick_choice(&mut duel, 8);
    assert!(duel.outbox.is_empty(), "a row selects; confirmation sends");
    assert!(
        duel.interaction
            .as_ref()
            .unwrap()
            .is_selected(ObjectId::new(16, 0))
    );
    let (lines, rows) = read(&duel);
    assert!(lines.iter().any(|l| l.text.contains("Selected:")));
    assert!(
        rows[0].chosen && !rows[1].chosen,
        "the picked target is drawn taken"
    );
    assert!(!rows[0].label.contains("[x]"), "and not written so");
    // Its row says it on its own page; its name is written only on a
    // page that does not show it.
    let named = |lines: &[Line]| lines.iter().any(|l| l.text.starts_with("Selected: Bear"));
    assert!(!named(&lines), "the names repeat the row drawn taken");
    crate::input::pick_choice(&mut duel, targeting::NEXT);
    let (lines, rows) = read(&duel);
    assert_eq!(rows.last().unwrap().index, targeting::PREVIOUS);
    assert!(rows.iter().any(|r| r.index == 20));
    assert!(named(&lines), "a choice off the page is named");
    assert!(
        matches!(duel.interaction.as_ref().unwrap().confirm(), Some(PlayerAction::ChooseObjects { objects }) if objects == vec![ObjectId::new(16, 0)])
    );
}

#[test]
fn versioned_retarget_keeps_target_pagination_and_draft_selection() {
    let mut duel = choices();
    let mut pending = duel.interaction.as_ref().unwrap().pending().clone();
    if let Pending::ChooseTargets { reason, .. } = &mut pending {
        *reason = TargetPrompt::Retarget {
            current: baylee_client_core::test_support::target(ObjectId::new(10, 0)),
            index: 0,
            of: 1,
        };
    }
    duel.view.as_mut().unwrap().targeting = Some(baylee_view::TargetingContext {
        source: token(100, 0, "Stale Fork context", 0, 0),
        text: None,
        whole_spell: true,
        second: true,
        batch_count: 1,
        side: None,
    });
    duel.receive_choice(pending);
    let (lines, mut rows) = read(&duel);
    assert!(
        lines
            .iter()
            .any(|l| l.text.contains("Previous target 1 of 1: Bear"))
    );
    assert!(lines.iter().all(|l| !l.text.contains("Stale Fork context")));
    assert!(
        lines
            .iter()
            .all(|l| l.text != Phrase::TargetingSecond.text(Lang::En))
    );
    damage_paging(&duel, Lang::En, &mut rows);
    assert_eq!(rows.len(), targeting::PAGE_SIZE + 1);
    crate::input::pick_choice(&mut duel, targeting::NEXT);
    assert_eq!(duel.target_page, 1);
    crate::input::pick_choice(&mut duel, 8);
    assert!(
        duel.interaction
            .as_ref()
            .unwrap()
            .is_selected(ObjectId::new(16, 0))
    );
    assert!(duel.outbox.is_empty());
}

/// Report 01a16ccd: Sakashima's `CopyOf` question offered exactly object
/// 18. It needs the same rows, tally and selected-object foot as `Targets`.
#[test]
fn copy_of_object_18_gets_a_row_and_a_selected_preview_card() {
    let mut duel = choices();
    let mut pending = duel.interaction.as_ref().unwrap().pending().clone();
    if let Pending::ChooseTargets {
        options,
        player_options,
        min,
        max,
        reason,
        ..
    } = &mut pending
    {
        *options = vec![ObjectId::new(18, 0)];
        player_options.clear();
        *min = 0;
        *max = 1;
        *reason = TargetPrompt::CopyOf;
    }
    let object = duel
        .view
        .as_mut()
        .unwrap()
        .battlefield
        .iter_mut()
        .find(|object| object.id == ObjectId::new(18, 0))
        .unwrap();
    *object = printed(18, 1, "Bear", 17);
    duel.receive_choice(pending);
    let (lines, rows) = read(&duel);
    assert!(!lines.is_empty(), "CopyOf keeps its target reading");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].index, 0);
    assert!(rows[0].label.contains("Bear"));
    assert_eq!(
        crate::choices::preview_object(&duel, rows[0].index),
        Some(ObjectId::new(18, 0))
    );
    assert!(
        selected_target_cards(&duel, Lang::En, &crate::cardtext::CardTexts::default()).is_empty()
    );

    crate::input::pick_choice(&mut duel, 0);
    let selected = selected_target_cards(&duel, Lang::En, &crate::cardtext::CardTexts::default());
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0].object, ObjectId::new(18, 0));
    assert_eq!(selected[0].name, "Bear");
    assert!(selected[0].art.is_some(), "the foot has a picture to draw");
    assert!(read(&duel).1[0].chosen);
    assert!(duel.outbox.is_empty());
}

#[test]
fn small_target_offers_need_no_filter_but_an_active_filter_stays_reachable() {
    let mut duel = choices();
    let mut pending = duel.interaction.as_ref().unwrap().pending().clone();
    if let Pending::ChooseTargets { options, .. } = &mut pending {
        options.truncate(1);
    }
    duel.receive_choice(pending);
    assert!(target_filters(&duel, Lang::En).is_empty());
    assert_eq!(read(&duel).1.len(), 3);
    crate::input::pick_choice(&mut duel, targeting::filter_index(Some(PlayerId::new(1))));
    assert!(!target_filters(&duel, Lang::En).is_empty());
    crate::input::pick_choice(&mut duel, targeting::filter_index(None));
    assert_eq!(read(&duel).1.len(), 3);
}

#[test]
fn filtering_keeps_choices_and_original_indices_across_pages() {
    let mut duel = choices();
    crate::input::pick_choice(&mut duel, targeting::NEXT);
    crate::input::pick_choice(&mut duel, targeting::filter_index(Some(PlayerId::new(1))));
    assert_eq!(duel.target_page, 0);
    let (_, rows) = read(&duel);
    assert_eq!(rows[0].index, 2);
    assert_eq!(
        crate::choices::preview_object(&duel, rows[0].index),
        Some(ObjectId::new(10, 0))
    );
    crate::input::pick_choice(&mut duel, targeting::NEXT);
    assert_eq!(read(&duel).1[0].index, 10);
    crate::input::pick_choice(&mut duel, 10);
    crate::input::pick_choice(&mut duel, targeting::filter_index(Some(PlayerId::new(2))));
    assert_eq!(
        read(&duel).1.iter().map(|r| r.index).collect::<Vec<_>>(),
        vec![1]
    );
    assert!(
        read(&duel)
            .0
            .iter()
            .any(|l| l.text.contains("Selected:") && l.text.contains("Bear"))
    );
    assert!(
        duel.interaction
            .as_ref()
            .unwrap()
            .is_selected(ObjectId::new(18, 0))
    );
    assert!(duel.outbox.is_empty());
    for index in [1, targeting::NEXT, targeting::filter_index(None)] {
        assert_eq!(crate::choices::preview_object(&duel, index), None);
    }
    crate::input::pick_choice(&mut duel, targeting::filter_index(None));
    assert_eq!(read(&duel).1[0].index, 0);
    assert_eq!(target_filters(&duel, Lang::En).len(), 4);
}

#[test]
#[allow(clippy::too_many_lines)] // one click, from the `?` to the text it inserts
fn name_search_syntax_help_inserts_into_naming_field() {
    use crate::ui_button::UiButton;
    use bevy::camera::NormalizedRenderTarget;
    use bevy::picking::backend::HitData;
    use bevy::picking::pointer::{Location, PointerButton, PointerId};
    use bevy::window::WindowRef;
    use std::time::Duration;

    let mut app = App::new();
    let fonts = UiFonts::default();
    app.init_resource::<Duel>();
    let naming = Naming {
        panel: None,
        restriction: None,
        facts: None,
        lists: None,
        lacking: None,
        syntax_open: false,
        hint: String::new(),
    };
    let col = {
        let mut queue = bevy::ecs::world::CommandQueue::default();
        let col = {
            let mut commands = Commands::new(&mut queue, app.world());
            let field = commands.spawn(Node::default()).id();
            name_search(&mut commands, &fonts, Lang::En, field, &naming, false)
        };
        queue.apply(app.world_mut());
        col
    };

    let help = app
        .world_mut()
        .query_filtered::<(Entity, &Node), With<DrawerSyntaxHelp>>()
        .single(app.world())
        .expect("DrawerSyntaxHelp `?` button exists in name_search");
    assert_eq!(help.1.min_height, px(28.0));
    let help_entity = help.0;

    let click = |app: &mut App, entity: Entity| {
        let ev = crate::test_pointer::aim(
            PointerId::Mouse,
            Location {
                target: NormalizedRenderTarget::Window(
                    WindowRef::Primary
                        .normalize(Some(Entity::PLACEHOLDER))
                        .unwrap(),
                ),
                position: Vec2::ZERO,
            },
            crate::test_pointer::Click {
                button: PointerButton::Primary,
                hit: HitData::new(entity, 0.0, None, None),
                duration: Duration::ZERO,
                count: 1,
            },
            entity,
        );
        app.world_mut().trigger(ev);
        app.world_mut().flush();
    };

    click(&mut app, help_entity);
    assert!(
        app.world()
            .get_resource::<DrawerSyntax>()
            .is_some_and(|s| s.open),
        "clicking `?` opens DrawerSyntax"
    );

    app.world_mut().entity_mut(col).despawn();
    let open_naming = Naming {
        syntax_open: true,
        ..naming
    };
    {
        let mut queue = bevy::ecs::world::CommandQueue::default();
        {
            let mut commands = Commands::new(&mut queue, app.world());
            let field = commands.spawn(Node::default()).id();
            name_search(&mut commands, &fonts, Lang::En, field, &open_naming, false);
        }
        queue.apply(app.world_mut());
    }
    let oracle_row = app
        .world_mut()
        .query_filtered::<(Entity, &Children), With<UiButton>>()
        .iter(app.world())
        .find_map(|(entity, kids)| {
            kids.iter().find_map(|k| {
                app.world()
                    .get::<Text>(k)
                    .filter(|t| t.0 == "o:draw")
                    .map(|_| entity)
            })
        })
        .expect("card name search supports POOL syntax (`o:draw`)");
    click(&mut app, oracle_row);
    assert_eq!(
        app.world().resource::<Duel>().naming.search.field.text(),
        "o:draw"
    );
    assert!(
        app.world()
            .get_resource::<DrawerSyntax>()
            .is_some_and(|s| !s.open)
    );
}

#[test]
fn drawer_zoom_stays_quiet_at_rest() {
    use std::time::Duration;

    let mut zoom_app = App::new();
    zoom_app
        .init_resource::<Time>()
        .init_resource::<crate::prefs::Prefs>()
        .add_systems(Update, zoom_the_drawer);
    let panel = zoom_app
        .world_mut()
        .spawn((
            DrawerZoom {
                t: 1.0,
                closing: false,
            },
            UiTransform::default(),
        ))
        .id();
    zoom_app
        .world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(16));
    zoom_app.update();
    let tick = zoom_app.world().read_change_tick();
    zoom_app
        .world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(16));
    zoom_app.update();
    let now = zoom_app.world().read_change_tick();
    let p = zoom_app.world().entity(panel);
    let zoom_changed = p
        .get_ref::<DrawerZoom>()
        .unwrap()
        .last_changed()
        .is_newer_than(tick, now)
        || p.get_ref::<UiTransform>()
            .unwrap()
            .last_changed()
            .is_newer_than(tick, now);
    assert!(!zoom_changed, "`zoom_the_drawer` must stay quiet at rest");
}

/// Report 01a230fd: in German (`Lang::De`), target chooser options and
/// `Ausgewählt:` localize Soldier & Treasure tokens (`Soldat`, `Schatz`)
/// and resolve Soldier Artifact token artwork (`SOLDIER_ARTIFACT_1_1`),
/// while rendering a non-blank fallback badge whenever artwork is absent.
#[test]
fn target_chooser_localizes_tokens_in_german_and_never_draws_blank_selected_box() {
    let soldier_id =
        baylee_cards::tokens::token_id(&baylee_cards::generated_tokens::SOLDIER_ARTIFACT_1_1);
    let treasure_id = baylee_cards::tokens::token_id(&baylee_cards::tokens::TREASURE);

    let mut soldier = baylee_client_core::test_support::token(240, 1, "Soldier", 1, 1);
    soldier.token = Some(soldier_id);
    soldier.status = baylee_view::ObjectStatus::TOKEN;

    let mut treasure = baylee_client_core::test_support::token(241, 0, "Treasure", 0, 0);
    treasure.token = Some(treasure_id);
    treasure.types = baylee_core::types::TypeSet::ARTIFACT;
    treasure.power = None;
    treasure.toughness = None;
    treasure.status = baylee_view::ObjectStatus::TOKEN;

    let view = baylee_client_core::test_support::ViewBuilder::new(2)
        .with_battlefield(0, vec![treasure])
        .with_battlefield(1, vec![soldier])
        .build();
    let mut duel = Duel {
        view: Some(view),
        interaction: Some(baylee_client_core::Interaction::new(
            Pending::ChooseTargets {
                player: PlayerId::new(0),
                options: vec![ObjectId::new(240, 0), ObjectId::new(241, 0)],
                player_options: vec![],
                min: 0,
                max: 1,
                reason: baylee_engine::choice::TargetPrompt::Targets,
            },
            PlayerId::new(0),
        )),
        ..default()
    };

    let texts = crate::cardtext::CardTexts::default();
    let mut lines = Vec::new();
    let mut rows = Vec::new();
    target_reading(&duel, Lang::De, &texts, false, &mut lines, &mut rows);
    assert!(
        rows.iter().any(|r| r.label.starts_with("Soldat —")),
        "expected German Soldier label in {rows:?}"
    );
    assert!(
        rows.iter().any(|r| r.label.starts_with("Schatz —")),
        "expected German Treasure label in {rows:?}"
    );

    // Selecting the Soldier populates `selected_targets` with localized
    // name, token art key, and 1/1 stats for non-blank fallback rendering.
    crate::input::pick_choice(&mut duel, 0);
    let chosen = selected_target_cards(&duel, Lang::De, &texts);
    assert_eq!(chosen.len(), 1);
    assert_eq!(chosen[0].name, "Soldat");
    assert_eq!(
        chosen[0].art,
        Some(baylee_client_core::images::ImageKey::token(
            soldier_id,
            baylee_client_core::images::ArtSize::Small,
        ))
    );
    assert_eq!(chosen[0].pt, Some((1, 1)));

    // Rendering the `Ausgewählt:` strip with `None` picture renders the
    // `1/1` fallback badge inside the card slot instead of an empty box.
    let mut app = App::new();
    let fonts = UiFonts::default();
    let mut queue = bevy::ecs::world::CommandQueue::default();
    {
        let mut commands = Commands::new(&mut queue, app.world());
        let _ = selected_targets(
            &mut commands,
            &fonts,
            Lang::De,
            &chosen,
            Controls::default(),
        );
    }
    queue.apply(app.world_mut());
    let labels: Vec<String> = app
        .world_mut()
        .query::<&Text>()
        .iter(app.world())
        .map(|t| t.0.clone())
        .collect();
    assert!(
        labels.iter().any(|t| t == "Soldat"),
        "selected target label must be localized: {labels:?}"
    );
    assert!(
        labels.iter().any(|t| t == "1/1"),
        "fallback slot must show P/T instead of a blank box: {labels:?}"
    );
}

/// A run on the sheet: every tile says whose life it takes and what is left
/// after all that is aimed, each card stands there once, and the title is
/// the trigger's own, since the line under it counts.
#[test]
fn a_run_says_the_life_in_each_tile_and_shows_each_card_once() {
    use crate::recall::tests::Table;
    use baylee_client_core::targeting::{Target, preview::Impact};
    let texts = crate::cardtext::CardTexts::default();
    let look = |duel: &Duel| reading(duel, Lang::En, &texts, &mut ForecastCache::default());
    let (mut table, [first, second]) = Table::scrapping();
    table.ask();
    let sheet = look(&table.duel());
    let says = |sheet: &DrawerRevision| -> Vec<String> {
        sheet
            .faces
            .iter()
            .filter_map(|face| Some(face.outcome.as_ref()?.0.clone()))
            .collect()
    };
    assert_eq!(
        sheet.lines[0].text,
        "4 equal triggers wait. Choose a target for each, or one for all."
    );
    assert_eq!(says(&sheet), ["20 → 17?", "20 → 17?"]);
    let title = &sheet.head.as_ref().expect("a head").title;
    assert!(title.starts_with("Targets for"), "{title}");

    let pick = |table: &mut Table, id| {
        let mut duel = table.duel();
        duel.interaction.as_mut().unwrap().toggle(id);
    };
    pick(&mut table, first);
    let sheet = look(&table.duel());
    assert_eq!(sheet.lines[0].text, "1 of 4 aimed");
    assert_eq!(says(&sheet), ["20 → 17", "20 → 14?"]);
    let preview = crate::recall::foretold(&table.duel(), Target::Object(second));
    assert!(
        matches!(preview, Some(Impact::DestroyAndHit(hit)) if hit.after() == 14),
        "the card's preview names the tile's number: {preview:?}"
    );
    assert!(
        sheet.selected_targets.is_empty(),
        "it is marked where it is offered"
    );
}

/// The confirm of a run whose hits add up sends all of it at the one player
/// aimed at, so the counter says what that leaves, not only what is aimed.
#[test]
fn a_run_says_what_its_confirm_leaves() {
    use crate::recall::tests::Table;
    let them = PlayerId::new(1);
    let texts = crate::cardtext::CardTexts::default();
    let look = |duel: &Duel| reading(duel, Lang::En, &texts, &mut ForecastCache::default());
    let mut table = Table::new();
    table.waiting(3);
    table.ask();
    table.click(them);
    let one = crate::recall::total(
        &table.duel(),
        baylee_client_core::targeting::Target::Player(them),
    )
    .expect("a counted loss");
    let line = look(&table.duel()).lines[0].text.clone();
    assert!(line.starts_with("1 of 3 aimed  ·  All 3 at "), "{line}");
    assert!(
        line.ends_with(&format!(": 20 → {}", 20 - 3 * one.amount)),
        "{line}"
    );
    table.click(PlayerId::new(2));
    assert_eq!(look(&table.duel()).lines[0].text, "2 of 3 aimed");
}

/// An answer the memory gives goes out in a moment: no sheet comes up only to
/// go again, and the shelf says the target and the life it leaves.
#[test]
fn no_sheet_stands_while_the_memory_answers() {
    use crate::recall::tests::Table;
    let them = PlayerId::new(1);
    let texts = crate::cardtext::CardTexts::default();
    let look = |duel: &Duel| reading(duel, Lang::En, &texts, &mut ForecastCache::default());
    let mut table = Table::new();
    table.ask();
    table.remember(2);
    table.click(them);
    assert_eq!(table.wait(0.1).len(), 1, "the click is the answer");
    table.wait(0.0);
    table.receive();
    assert!(table.duel().answering().is_some());
    assert_eq!(look(&table.duel()), DrawerRevision::default());
    let left = crate::recall::total(
        &table.duel(),
        baylee_client_core::targeting::Target::Player(them),
    )
    .expect("a counted loss");
    let said = super::super::shelf_headline(&table.duel(), Lang::En, &texts).expect("said");
    assert!(
        said.ends_with(&format!(" · 20 → {}", left.after())),
        "{said}"
    );
    table.duel().stop_remembered(true);
    assert!(
        look(&table.duel()).head.is_some(),
        "stopped, it is asked as ever"
    );
}
