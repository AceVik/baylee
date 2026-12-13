use super::*;

fn test_seats(count: usize, teams: bool) -> Vec<Seat> {
    (0..count)
        .map(|i| {
            let team = teams.then_some(u8::from(i >= count / 2));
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
        let plan = compute_layout(Vec2::new(w, h), &seats);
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
                let plan = compute_layout(Vec2::new(w, h), &seats);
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
    let plan = compute_layout(Vec2::new(1440.0, 900.0), &initial);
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

    // Simulate async stats, rank, Elo, and deck arrival updating strictly in place:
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
    )>::new(app.world_mut());
    {
        let (mut cmds, mut q) = system_state.get_mut(app.world_mut()).expect("slot query");
        apply_slot_updates(&mut cmds, &mut q, &initial, &deck_art, None, Lang::De);
    }
    system_state.apply(app.world_mut());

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
