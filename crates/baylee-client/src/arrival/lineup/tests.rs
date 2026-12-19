use super::*;

#[test]
fn provisional_seats_never_flash_and_late_profiles_get_a_layout_pass() {
    let mut stage = Staging::default();
    assert!(!stage.ready(0., false, true, false));
    assert!(!stage.ready(4., false, false, false));
    assert!(!stage.ready(5., true, true, true));
    assert!(!stage.ready(5.2, true, false, true));
    assert!(!stage.ready(5.3, true, true, false));
    assert!(!stage.ready(5.4, true, false, false));
    assert!(stage.ready(5.5, true, false, false));
}

#[test]
fn optional_data_has_a_deadline_per_table() {
    let mut stage = Staging::default();
    assert!(!stage.ready(0., true, true, true));
    assert!(!stage.ready(0.999, true, false, true));
    assert!(stage.ready(1., true, false, true));
    assert!(!stage.ready(2., false, true, true));
    assert!(!stage.ready(8., true, true, true));
}

#[test]
fn offline_team_names_are_bound_to_the_local_projection_only_for_its_handover() {
    let room = GameSummary {
        id: "offline".into(),
        ..GameSummary::default()
    };
    let mut hand = baylee_client_core::lobby::SeatHandover {
        game_id: room.id.clone(),
        seat: 0,
        seat_token: String::new(),
        local: true,
    };
    assert_eq!(projected_game_id(&room, Some(&hand)), "local");
    hand.local = false;
    assert_eq!(projected_game_id(&room, Some(&hand)), "offline");
    hand.local = true;
    hand.game_id = "other".into();
    assert_eq!(projected_game_id(&room, Some(&hand)), "offline");
    assert_eq!(projected_game_id(&room, None), "offline");
}

fn test_seats(count: usize, teams: bool) -> Vec<Seat> {
    (0..count)
        .map(|i| {
            let team = teams.then_some(1 + u8::from(i >= count / 2));
            seat(
                &format!("Player{i}#100{i}"),
                i == 0,
                false,
                team,
                None,
                Lang::De,
            )
        })
        .collect()
}

fn rects_overlap(a: SeatPlacement, b: SeatPlacement) -> bool {
    let eps = 0.5;
    a.left < b.left + b.width - eps
        && a.left + a.width > b.left + eps
        && a.top < b.top + b.height - eps
        && a.top + a.height > b.top + eps
}

fn rect_hits_circle(r: SeatPlacement, cx: f32, cy: f32, radius: f32) -> bool {
    let closest_x = cx.clamp(r.left, r.left + r.width);
    let closest_y = cy.clamp(r.top, r.top + r.height);
    let dx = closest_x - cx;
    let dy = closest_y - cy;
    dx * dx + dy * dy < radius * radius
}

fn check_roster(plan: &LayoutPlan, seats: &[Seat]) {
    if plan.mode == LayoutMode::MixedTeams {
        assert!(plan.scale.sep_h >= 18., "room for the team name");
    }
    let mut seen = [false; 8];
    let mut side = [0; 2];
    let canvas = plan.canvas;
    for (i, &rect) in plan.placements.iter().enumerate() {
        assert!(rect.seat_idx < seats.len() && !seen[rect.seat_idx]);
        seen[rect.seat_idx] = true;
        side[usize::from(rect.left > canvas.x * 0.5)] += 1;
        assert!(rect.top >= plan.safe_top - 0.5);
        assert!(rect.top + rect.height <= plan.safe_bottom + 0.5);
        assert!(rect.left >= plan.gold_inner_x + 10.);
        assert!(rect.left + rect.width <= canvas.x - plan.gold_inner_x - 10.);
        assert!(!rect_hits_circle(
            rect,
            canvas.x * 0.5,
            canvas.y * 0.44,
            canvas.y * 0.214 + 6.
        ));
        assert!((rect.height - plan.scale.total_height()).abs() < 0.01);
        assert!(!plan.placements[..i].iter().any(|&p| rects_overlap(rect, p)));
    }
    assert!(seen[..seats.len()].iter().all(|&yes| yes));
    assert!(side.iter().all(|n| (1..=4).contains(n)));
    for header in &plan.team_headers {
        assert!(header.top >= plan.safe_top);
        assert!(header.top + 20. <= header.rail_top);
        assert!(seats.iter().any(|s| s.team == Some(header.team_number)));
    }
}

#[test]
fn all_team_partitions_with_independent_solos_fit_the_landscape_floor() {
    // Introduce each team in first-seen order. Relabelling the same teams
    // does not change their geometry; zero is always a separate solo seat.
    fn visit(seats: &mut [Seat], i: usize, max_id: u8) -> usize {
        if i == seats.len() {
            let plan = compute_layout(Vec2::new(1280., 720.), seats, 0.);
            check_roster(&plan, seats);
            return 1;
        }
        let mut visited = 0;
        for id in 0..=max_id + 1 {
            seats[i].team = (id > 0).then_some(id);
            visited += visit(seats, i + 1, max_id.max(id));
        }
        visited
    }
    for (count, partitions) in (3..=8).zip([15, 52, 203, 877, 4140, 21147]) {
        let mut seats = test_seats(count, false);
        assert_eq!(visit(&mut seats, 0, 0), partitions);
    }
}

#[test]
fn unequal_and_interleaved_full_tables_survive_resizing_and_camera_cutouts() {
    for (ids, expected) in [
        ([8, 8, 8, 8, 8, 8, 8, 1], "7 v 1"),
        ([1, 2, 1, 2, 2, 1, 3, 3], "3 v 3 v 2"),
        ([1, 2, 3, 4, 1, 2, 3, 4], "2 v 2 v 2 v 2"),
        ([1, 8, 1, 0, 8, 8, 1, 0], "3 v 3 v 1 v 1"),
        ([8, 7, 6, 5, 4, 3, 2, 1], "8 × 1"),
    ] {
        let mut seats = test_seats(8, false);
        for (seat, team) in seats.iter_mut().zip(ids) {
            seat.team = (team > 0).then_some(team);
        }
        for (width, height, inset) in [
            (844., 390., 48.),
            (1280., 960., 0.),
            (1366., 768., 35.),
            (1536., 864., 88.),
            (1920., 1080., 0.),
            (2560., 1080., 0.),
        ] {
            let size = Vec2::new(width, height);
            let plan = compute_layout(size, &seats, inset);
            check_roster(&plan, &seats);
            assert!((plan.canvas * plan.fit).abs_diff_eq(size, 0.01));
            assert_eq!(wings::matchup(&seats, plan.mode), expected);
        }
    }
}

#[test]
fn mixed_groups_stay_together_when_possible_and_use_names_from_the_room() {
    let mut seats = test_seats(7, false);
    for (s, id) in seats.iter_mut().zip([8, 3, 1, 8, 1, 3, 1]) {
        s.team = Some(id);
        s.team_name = (id == 8).then(|| "Baylee und die Gefährten".to_owned());
    }
    let [left, right] = seating::wings(&seats);
    assert_eq!(left, [0, 3, 1, 5]);
    assert_eq!(right, [2, 4, 6]);
    assert_eq!(
        wings::team_label(Some(8), &seats, Lang::De),
        "Baylee und die Gefährten"
    );
    assert_eq!(wings::team_label(Some(3), &seats, Lang::De), "Team 3");
    assert_eq!(wings::team_label(None, &seats, Lang::De), "Solo");
    assert_eq!(display_handle(&seats[0]), "Player0");
    assert_eq!(seats[0].handle, "Player0#1000");
}

#[test]
fn avatar_three_rows_and_emblem_share_exact_combined_height() {
    for s in [
        PlateScale::wide_full(),
        PlateScale::full(),
        PlateScale::medium(),
        PlateScale::compact(),
    ] {
        let combined = s.row1_h + s.row2_h + s.row3_h + 2.0 * s.row_gap;
        assert!(
            (combined - s.header_h).abs() < 0.01,
            "3 text rows ({combined}) must match Avatar & Emblem height ({})",
            s.header_h
        );
        let deck_combined = s.deck_rows_height();
        assert!(
            (deck_combined - s.deck_h).abs() < 0.01,
            "deck text rows ({deck_combined}) must match Deck Art & Emblem height ({})",
            s.deck_h
        );
        // Guarantee generous >= 1.32x line-height ratio on every row so Bevy
        // CosmicText ascenders/descenders and FontAwesome icons never clip.
        assert!(s.row1_h >= s.name_sz * 1.32, "row1 clip risk: {s:?}");
        assert!(s.row2_h >= s.rank_sz * 1.32, "row2 clip risk: {s:?}");
        assert!(s.row3_h >= s.stat_sz * 1.32, "row3 clip risk: {s:?}");
        assert!(
            s.deck_row1_h >= s.deck_name_sz * 1.32,
            "deck_row1 clip risk: {s:?}"
        );
        assert!(
            s.deck_row2_h >= s.deck_rank_sz * 1.32,
            "deck_row2 clip risk: {s:?}"
        );
        if s.show_deck_row3 {
            assert!(
                s.deck_row3_h >= s.deck_stat_sz * 1.32,
                "deck_row3 clip risk: {s:?}"
            );
        }
        assert!(s.deck_inset >= 6.0 && s.deck_inset <= 14.0);
        assert!(
            s.deck_h >= 32.0,
            "compact deck height {} must prevent 2-line descender clipping",
            s.deck_h
        );
    }
}

#[test]
fn versus_layout_clears_astrolabe_header_footer_and_outer_frame_across_desktop_resolutions() {
    let seats = test_seats(2, false);
    for (w, h) in [(1280.0_f32, 720.0_f32), (1440.0, 900.0), (1920.0, 1080.0)] {
        let plan = compute_layout(Vec2::new(w, h), &seats, 0.);
        assert_eq!(plan.mode, LayoutMode::Versus);
        assert_eq!(plan.placements.len(), 2);

        let cx = w * 0.5;
        let cy = h * 0.44;
        let astrolabe_r = h * 0.214; // outer ranked astrolabe ring
        for p in &plan.placements {
            assert!(
                !rect_hits_circle(*p, cx, cy, astrolabe_r + 6.0),
                "{w}x{h}: versus plate overlaps central astrolabe: {p:?}"
            );
            assert!(
                p.left >= plan.gold_inner_x + 18.0,
                "{w}x{h}: left margin too close to gold border ({} vs {})",
                p.left,
                plan.gold_inner_x
            );
            assert!(
                p.left + p.width <= w - plan.gold_inner_x - 18.0,
                "{w}x{h}: right edge too close to gold border"
            );
            assert!(
                p.top >= plan.safe_top && p.top + p.height <= plan.safe_bottom,
                "{w}x{h}: vertical overflow ({p:?} vs {}..{})",
                plan.safe_top,
                plan.safe_bottom
            );
        }
        let vs_top = plan.vs_top_px.expect("VS crest in 1v1");
        assert!(vs_top >= h * 0.675 + 10.0);
        assert!(vs_top + 26.0 <= plan.safe_bottom + 2.0);
    }
}

#[test]
fn orbital_ffa_and_team_layouts_clear_astrolabe_and_never_overlap_for_3_to_8_players() {
    for (w, h) in [(1280.0_f32, 720.0_f32), (1440.0, 900.0), (1920.0, 1080.0)] {
        let cx = w * 0.5;
        let cy = h * 0.44;
        let astrolabe_r = h * 0.214;

        for count in 3..=8 {
            for teams in [false, true] {
                if teams && count % 2 != 0 {
                    continue;
                }
                let seats = test_seats(count, teams);
                let plan = compute_layout(Vec2::new(w, h), &seats, 0.);
                assert_eq!(
                    plan.mode,
                    if teams {
                        LayoutMode::TwoTeams
                    } else {
                        LayoutMode::OrbitalFfa
                    }
                );
                assert_eq!(plan.placements.len(), count);
                for (i, a) in plan.placements.iter().enumerate() {
                    assert!(
                        !rect_hits_circle(*a, cx, cy, astrolabe_r + 6.0),
                        "{count}P (teams={teams}) @ {w}x{h}: seat {i} overlaps astrolabe: {a:?}"
                    );
                    assert!(
                        a.left >= plan.gold_inner_x + 10.0
                            && a.left + a.width <= w - plan.gold_inner_x - 10.0,
                        "{count}P (teams={teams}) @ {w}x{h}: seat {i} encroaches outer gold frame: {a:?}"
                    );
                    assert!(
                        a.top >= plan.safe_top - 1.0 && a.top + a.height <= plan.safe_bottom + 2.0,
                        "{count}P (teams={teams}) @ {w}x{h}: seat {i} overflows vertical band: {a:?} ({}..{})",
                        plan.safe_top,
                        plan.safe_bottom
                    );
                    for (j, b) in plan.placements.iter().enumerate().skip(i + 1) {
                        assert!(
                            !rects_overlap(*a, *b),
                            "{count}P (teams={teams}) @ {w}x{h}: seats {i} and {j} overlap: {a:?} vs {b:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn enriching_seat_stats_and_deck_updates_in_place_without_rebuilding_cards_and_omits_forbidden_tags()
 {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(UiFonts::default())
        .insert_resource(Journey {
            destination: Destination::Table,
            ..default()
        });
    let fonts = app.world().resource::<UiFonts>().clone();
    let root = app.world_mut().spawn((Lineup, Node::default())).id();
    let mut initial = vec![
        seat("Viktor#4201", true, false, None, None, Lang::De),
        seat("Klara#8819", false, false, None, None, Lang::De),
    ];
    let plan = compute_layout(Vec2::new(1440.0, 900.0), &initial, 0.);
    let deck_art = HashMap::new();
    let mut commands = app.world_mut().commands();
    draw_layout(
        &mut commands,
        root,
        &fonts,
        &initial,
        &plan,
        &deck_art,
        None,
        Lang::De,
    );
    app.world_mut().flush();

    // Verify none of the forbidden tags ("Spieler", "Bereit", "Am Tisch") appear anywhere!
    let all_texts: Vec<String> = app
        .world_mut()
        .query::<&Text>()
        .iter(app.world())
        .map(|t| t.0.clone())
        .collect();
    for forbidden in ["Spieler", "Bereit", "Am Tisch"] {
        assert!(
            !all_texts.iter().any(|t| t.contains(forbidden)),
            "forbidden tag {forbidden:?} found in rendered plate texts: {all_texts:?}"
        );
    }

    let original_cards: Vec<Entity> = app
        .world_mut()
        .query::<(Entity, &SeatSlot)>()
        .iter(app.world())
        .filter(|(_, s)| s.field == SlotField::CardFrame)
        .map(|(e, _)| e)
        .collect();
    assert_eq!(original_cards.len(), 2);

    #[cfg(not(target_arch = "wasm32"))]
    let deck_plate = {
        use crate::rank_art::table::{LineupTrim, SeatFrame};
        for &plate in &original_cards {
            assert!(app.world().get::<LineupTrim>(plate).is_some());
        }
        let (entity, _, frame) = app
            .world_mut()
            .query::<(Entity, &SeatSlot, &SeatFrame)>()
            .iter(app.world())
            .find(|(_, slot, _)| slot.seat == 0 && slot.field == SlotField::DeckSubPlate)
            .expect("the selected deck has its own mount");
        assert!(matches!(frame, SeatFrame::Deck(None)));
        assert!(app.world().get::<LineupTrim>(entity).is_some());
        entity
    };

    // Simulate async stats, rank, Elo, and deck arrival updating strictly in place:
    let before = initial.clone();
    let name = app
        .world_mut()
        .query::<(Entity, &SeatSlot)>()
        .iter(app.world())
        .find(|(_, field)| field.seat == 0 && field.field == SlotField::Name)
        .expect("first name")
        .0;
    app.world_mut().entity_mut(name).insert(Text::new("Vik…"));
    let original_portraits: Vec<_> = app
        .world_mut()
        .query::<(Entity, &Portrait)>()
        .iter(app.world())
        .map(|(e, p)| (p.seat, e))
        .collect();
    assert_eq!(original_portraits.len(), 2);
    initial[1].handle = "Baylee#8819".into();
    #[cfg(not(target_arch = "wasm32"))]
    {
        initial[0].player_frame = RankArt::frame("silver", Some(1), None);
        initial[0].deck_badge = RankArt::badge("platinum", Some(1), true, None);
        initial[0].deck_frame = RankArt::deck_frame("platinum", Some(1), None);
    }
    initial[0].player_rank = "Diamant II".into();
    initial[0].player_elo = "1942 Elo".into();
    initial[0].season_stats = Some(SeasonStats {
        games: 48,
        wins: 31,
        losses: 16,
        draws: 1,
    });
    initial[0].deck_name = "Azorius Tempo Control".into();
    initial[0].deck_rank = "Platin I".into();
    initial[0].deck_elo = "1875 Elo".into();

    let mut system_state = bevy::ecs::system::SystemState::<(
        Commands,
        Query<SlotRow<'_>, SlotFilter>,
        Query<(Entity, &Portrait, &ChildOf, Option<&avatar::Avatar>)>,
    )>::new(app.world_mut());
    {
        let (mut cmds, mut q, portraits) =
            system_state.get_mut(app.world_mut()).expect("slot query");
        apply_slot_updates(
            &mut cmds,
            &mut q,
            &before,
            &initial,
            &deck_art,
            None,
            Lang::De,
        );
        portrait::refresh(&mut cmds, &fonts, &portraits, &before, &initial);
    }
    system_state.apply(app.world_mut());
    assert_eq!(app.world().get::<Text>(name).unwrap().0, "Vik…");
    #[cfg(not(target_arch = "wasm32"))]
    {
        use crate::rank_art::table::SeatFrame;
        let frame = app
            .world()
            .get::<SeatFrame>(deck_plate)
            .expect("same deck mount");
        assert!(matches!(frame, SeatFrame::Deck(Some(_))));
        assert!(*frame == SeatFrame::deck(initial[0].deck_badge));
    }

    for (index, disc) in original_portraits {
        if index == 0 {
            let own = app
                .world()
                .get::<avatar::Avatar>(disc)
                .expect("same avatar");
            assert_eq!(own.handle, "Viktor#4201");
            #[cfg(not(target_arch = "wasm32"))]
            assert_eq!(
                app.world().get::<UiTransform>(own.plate).unwrap().scale,
                Vec2::splat(
                    initial[0]
                        .player_frame
                        .expect("silver frame")
                        .portrait_scale()
                )
            );
        } else {
            assert!(app.world().get::<Portrait>(disc).is_none());
            assert!(
                app.world_mut()
                    .query::<&avatar::Avatar>()
                    .iter(app.world())
                    .any(|face| face.handle == "Baylee#8819")
            );
        }
    }
    let after_cards: Vec<Entity> = app
        .world_mut()
        .query::<(Entity, &SeatSlot)>()
        .iter(app.world())
        .filter(|(_, s)| s.field == SlotField::CardFrame)
        .map(|(e, _)| e)
        .collect();
    assert_eq!(
        original_cards, after_cards,
        "data enrichment must never rebuild card entities"
    );
    let elo_text: String = app
        .world_mut()
        .query::<(&SeatSlot, &Text)>()
        .iter(app.world())
        .find(|(s, _)| s.seat == 0 && s.field == SlotField::PlayerElo)
        .map(|(_, t)| t.0.clone())
        .unwrap();
    assert_eq!(elo_text, "1942 Elo");

    let wins_text: String = app
        .world_mut()
        .query::<(&SeatSlot, &Text)>()
        .iter(app.world())
        .find(|(s, _)| s.seat == 0 && s.field == SlotField::SeasonWins)
        .map(|(_, t)| t.0.clone())
        .unwrap();
    assert_eq!(wins_text, "31 S");

    let rate_text: String = app
        .world_mut()
        .query::<(&SeatSlot, &Text)>()
        .iter(app.world())
        .find(|(s, _)| s.seat == 0 && s.field == SlotField::SeasonRate)
        .map(|(_, t)| t.0.clone())
        .unwrap();
    assert_eq!(rate_text, "65%");
}
