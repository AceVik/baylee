use super::*;

#[test]
fn hand_limit_changes_invalidate_the_strip_without_a_count_change() {
    let mut view = baylee_client_core::test_support::ViewBuilder::new(2).build();
    let before = facts(
        Some(view.seat),
        &view,
        None,
        &view.seats[1],
        SeatRole::House,
        None,
        Lang::De,
    );
    view.seats[1].no_max_hand_size = true;
    let after = facts(
        Some(view.seat),
        &view,
        None,
        &view.seats[1],
        SeatRole::House,
        None,
        Lang::De,
    );
    assert_ne!(before, after);
}

/// The tier each window gets: a laptop takes eight seats whole since the
/// chips went to two lines, a phone held sideways two whole, four at the
/// middle tier and eight as initials.
#[test]
fn the_row_gives_way_by_tier_and_not_by_height() {
    let fit = |window: f32, seats: u8, step: f32| {
        let mut view = baylee_client_core::test_support::ViewBuilder::new(seats).build();
        let facts: Vec<SeatFacts> = (0..seats)
            .map(|at| seat_facts(&mut view, at, &format!("Haus-KI {}", at + 1), false))
            .collect();
        Tier::fitting(window, &facts, facts.len(), step, Lang::En)
    };
    assert_eq!(fit(1728.0, 2, 1.0), Tier::Full);
    assert_eq!(fit(1728.0, 4, 1.0), Tier::Full);
    assert_eq!(fit(1728.0, 8, 1.0), Tier::Full);
    assert_eq!(fit(844.0, 2, 1.0), Tier::Full);
    assert_ne!(
        fit(844.0, 4, 1.0),
        Tier::Pip,
        "four seats keep a name at 844"
    );
    assert_eq!(fit(844.0, 8, 1.0), Tier::Pip);
    // A larger text step gives way sooner, never later.
    for seats in [2, 4, 6, 8] {
        assert!(fit(1100.0, seats, 1.125) as u8 >= fit(1100.0, seats, 1.0) as u8);
    }
    // And nothing narrower than the narrowest: a window too small for
    // even initials still gets a row, not an empty strip.
    assert_eq!(fit(200.0, 8, 1.0), Tier::Pip);
}

#[test]
fn profile_icons_never_replace_a_delegates_model_disclosure() {
    let mut view = baylee_client_core::test_support::ViewBuilder::new(2).build();
    for name in [
        "LLM-sonnet",
        "LLM-MCP-P2",
        "LLM-MCP-P2 ★ Canopy",
        "MCP-Agent · Platz 2",
    ] {
        let mut seat = seat_facts(&mut view, 1, name, false);
        seat.role = SeatRole::Present;
        assert_eq!(seat.name_mark(Tier::Full), Some(glyph::AI_MODEL));
        assert_eq!(seat.name_mark(Tier::Compact), Some(glyph::AI_MODEL));
        if name.contains('★') {
            assert_ne!(seat.portrait_mark(), glyph::AI_MODEL);
        } else {
            assert_eq!(seat.portrait_mark(), glyph::AI_MODEL);
        }
    }
}

#[test]
fn house_chips_put_the_robot_in_the_portrait_and_keep_the_seat_number() {
    let mut view = baylee_client_core::test_support::ViewBuilder::new(2).build();
    let facts = seat_facts(&mut view, 1, "Solide 3", false);
    assert_eq!(facts.portrait_mark(), glyph::HOUSE);
    assert_eq!(facts.name_mark(Tier::Compact), None);
    assert_eq!(facts.short_name(Tier::Compact), "Solide 3");
    assert_eq!(facts.short_name(Tier::Pip), "S3");
}

/// An AI's account at the reader's ranked table: its figure instead of a
/// portrait and at its name, a person's portrait beside it.
#[test]
fn an_ai_accounts_chip_has_the_figure_and_no_portrait() {
    use crate::participant_names::Roster;
    use baylee_client_core::aiplayers::AiBadge;
    let view = baylee_client_core::test_support::ViewBuilder::new(2).build();
    let board = baylee_client_core::BoardModel::from_view(
        &view,
        baylee_client_core::board::Openings::none(),
        &[],
        crate::cardart::registry(),
    );
    let seats = ["Bob#0012", "Seat 1"].into_iter().enumerate();
    let seats = seats.map(|(at, name)| baylee_view::SeatIdentity {
        player: PlayerId::new(u8::try_from(at).unwrap()),
        display_name: name.into(),
        is_ai: false,
        away: false,
        team: None,
        guest: false,
    });
    let game = baylee_view::GameStatic {
        view_version: baylee_view::VIEW_VERSION,
        game_id: "g".into(),
        your_seat: PlayerId::new(0),
        seats: seats.collect(),
        prints: Vec::new(),
        decision_secs: None,
        reconnect_secs: None,
        table_seed: 0,
    };
    let mut duel = Duel {
        view: Some(view),
        board: Some(board),
        statics: Some(game),
        ..Duel::default()
    };
    let badge = AiBadge {
        kind: AiKind::Model,
        label: String::new(),
    };
    duel.participant_labels(Some(Roster {
        game: "g".into(),
        handles: [Some("Bob#0012".into()), Some("Nova#0a02".into())],
        ai: [None, Some(badge)],
    }));
    let chips = roster(&duel, Lang::En);
    let chip = |at: u8| chips.iter().find(|c| c.player.get() == at).unwrap();
    assert_eq!(chip(0).portrait.as_deref(), Some("Bob#0012"));
    assert_eq!(chip(0).name_mark(Tier::Full), None);
    assert_eq!(chip(1).portrait, None);
    assert_eq!(chip(1).portrait_mark(), glyph::AI_MODEL);
    assert_eq!(chip(1).name_mark(Tier::Full), Some(glyph::AI_MODEL));
}

/// A name is cut with an ellipsis at the tier's length, never past it,
/// and the narrowest keeps two initials.
#[test]
fn a_name_is_cut_to_its_tier() {
    assert_eq!(shorten("Solide 1", Tier::Full), "Solide 1");
    assert_eq!(shorten("Solide 1", Tier::Compact), "Soli… 1");
    assert_eq!(shorten("Solide 7", Tier::Compact), "Soli… 7");
    assert_eq!(shorten("AI 3", Tier::Pip), "A3");
    assert_eq!(shorten("Haus KI 5", Tier::Pip), "H5");
    assert_eq!(shorten("Rosalind Franklin", Tier::Full), "Rosalind Fran…");
    assert_eq!(shorten("Rosalind Franklin", Tier::Full).chars().count(), 14);
    assert_eq!(shorten("Rosalind Franklin", Tier::Mid), "Rosalind …");
    assert_eq!(shorten("Rosalind Franklin", Tier::Pip), "RF");
    assert_eq!(
        shorten("Du (dev#0001)", Tier::Pip),
        "Du",
        "the reader, not D("
    );
    assert_eq!(shorten("Haus-KI 2", Tier::Pip), "H2");
    assert_eq!(shorten("Du", Tier::Pip), "Du");
    assert_eq!(shorten("Anna", Tier::Pip), "An");
}

/// The progress an edge runs on: there and back at its own two paces,
/// and at the end at once for a player who asked for less motion.
#[test]
fn the_tags_follow_the_turn_and_the_wait() {
    use baylee_client_core::test_support::ViewBuilder;
    let mut view = ViewBuilder::new(4).build();
    view.active = PlayerId::new(1);
    view.awaiting = Some(PlayerId::new(2));
    let shows = |view: &baylee_view::PlayerView, kind: TagKind| -> Vec<u8> {
        (0..4u8)
            .filter(|p| kind.shows(view, PlayerId::new(*p)))
            .collect()
    };
    assert_eq!(shows(&view, TagKind::Turn), [1]);
    assert_eq!(shows(&view, TagKind::Priority), [2]);
    assert_ne!(TagKind::Turn.words(), TagKind::Priority.words());
    view.awaiting = Some(PlayerId::new(1));
    assert_eq!(shows(&view, TagKind::Priority), [1], "both on one seat");
    assert_eq!(shows(&view, TagKind::Turn), [1]);
    view.active_partner = Some(PlayerId::new(3));
    assert_eq!(shows(&view, TagKind::Turn), [1, 3]);
    assert_eq!(shows(&view, TagKind::Priority), [1]);
}

/// The bottom bar is on the seat the reader is shown: the camera's seat
/// at a ring, and under the Spotlight the seat brought across, at home
/// and after another is asked for, never the reader's own.
#[test]
fn the_bottom_bar_marks_the_seat_the_reader_is_shown() {
    use baylee_client_core::layout::{Arrangement, Seat, TableLayout};
    use baylee_client_core::test_support::ViewBuilder;
    let players: Vec<PlayerId> = (0..4u8).map(PlayerId::new).collect();
    let seats: Vec<Seat> = players.iter().map(|p| Seat::alone(*p)).collect();
    let marked = |duel: &Duel| -> Vec<u8> {
        (0..4u8)
            .filter(|p| framed(duel, PlayerId::new(*p)))
            .collect()
    };
    let table = |arrangement: Arrangement, visiting: Option<PlayerId>| Duel {
        view: Some(ViewBuilder::new(4).build()),
        layout: Some(TableLayout::arranged(&seats, 1.78, arrangement, visiting)),
        arrangement,
        visiting,
        ..Duel::default()
    };
    // A ring: the camera's seat, which at home is mine.
    assert_eq!(marked(&table(Arrangement::Ring, None)), [0]);
    assert_eq!(marked(&table(Arrangement::Ring, Some(players[3]))), [3]);
    // The Spotlight: one seat is across, and it is the marked one.
    let home = table(Arrangement::Spotlight, None);
    let across = marked(&home);
    assert_eq!(across.len(), 1, "one seat is across at home: {across:?}");
    assert_ne!(across, [0], "my own chip says nothing I could change");
    let on_felt: Vec<PlayerId> = home
        .layout
        .as_ref()
        .map_or_default(|layout| layout.on_felt().map(|slot| slot.player).collect());
    assert!(
        on_felt.contains(&PlayerId::new(across[0])),
        "the marked seat is on the felt"
    );
    for asked in [1u8, 2, 3] {
        assert_eq!(
            marked(&table(Arrangement::Spotlight, Some(PlayerId::new(asked)))),
            [asked],
            "the seat asked for is the seat across"
        );
    }
    // A Turntable's side mats are on the felt and are not across.
    assert_eq!(
        marked(&table(Arrangement::Turntable, Some(players[2]))),
        [2]
    );
    assert_eq!(marked(&table(Arrangement::Turntable, None)).len(), 1);
}

#[test]
fn an_edge_arrives_slower_than_it_leaves() {
    let arriving = approach(0.0, true, TURN_IN, TURN_OUT, 0.06, false);
    let leaving = 1.0 - approach(1.0, false, TURN_IN, TURN_OUT, 0.06, false);
    assert!(
        arriving > 0.0 && arriving < 1.0,
        "the line wipes in, not {arriving}"
    );
    assert!(leaving > arriving, "and fades out faster than it came");
    assert!((approach(0.0, true, TURN_IN, TURN_OUT, 0.001, true) - 1.0).abs() < f32::EPSILON);
    assert!(approach(1.0, false, TURN_IN, TURN_OUT, 0.001, true).abs() < f32::EPSILON);
}

/// One seat's facts as a table would hand them over: `name`, monarch or
/// not, with every counter a seat can carry when `busy`.
fn seat_facts(view: &mut PlayerView, at: u8, name: &str, busy: bool) -> SeatFacts {
    let seat = &mut view.seats[usize::from(at)];
    if busy {
        seat.life = -12;
        seat.hand_count = 12;
        seat.no_max_hand_size = true;
        seat.library_count = 100;
        seat.graveyard_count = 44;
        seat.poison = 9;
        seat.ring_temptations = 4;
        seat.commander_damage.push(baylee_view::CommanderDamage {
            source: baylee_core::ids::ObjectId::new(9, 0),
            amount: 20,
        });
    }
    SeatFacts {
        friend_mark: None,
        player: PlayerId::new(at),
        name: name.to_string(),
        portrait: None,
        colour: palette::ACCENT,
        team: None,
        side_label: None,
        plate: SeatPlate::of(view, PlayerId::new(at)).expect("a seat"),
        role: if at == 0 {
            SeatRole::Present
        } else {
            SeatRole::House
        },
        ai: None,
        mark: None,
        own: at == 0,
        turn: at == 0,
        attackable: false,
    }
}

/// The row of chips fits its window beside the owed strip's room, at
/// 844 × 390 (D20: the reader's own chip was cut there) and at 1708, for
/// two to eight seats and at the largest text step — laid out by bevy
/// with the shipped fonts. And no chip's name is cut below the tier's
/// own letters: the name node is as wide as its text.
#[test]
fn the_row_of_chips_fits_the_window_at_every_seat_count() {
    let (mut app, fonts) = crate::face::tests::layout_app();
    for window in [844.0_f32, 1280., 1708.0] {
        for seats in 2u8..=8 {
            for step in [1.0, 1.125] {
                // A phone at the largest step seats four busy chairs
                // whole; more are cut at the strip's edge (below).
                if window < 1000.0 && step > 1.0 && seats > 4 {
                    continue;
                }
                let mut view = baylee_client_core::test_support::ViewBuilder::new(seats).build();
                view.monarch = Some(PlayerId::new(1));
                let facts: Vec<SeatFacts> = (0..seats)
                    .map(|at| {
                        let name = if at == 0 {
                            "Du (dev#0001)".to_string()
                        } else {
                            format!("A very long player {}#{:04x}", at + 1, at + 1)
                        };
                        let mut facts = seat_facts(&mut view, at, &name, at % 2 == 1);
                        facts.portrait = Some(format!("Player{}#{:04x}", at + 1, at + 1));
                        facts
                    })
                    .collect();
                let tier = Tier::fitting(window, &facts, facts.len(), step, Lang::En);
                let root = app
                    .world_mut()
                    .spawn(Node {
                        width: px(window),
                        height: px(80),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .id();
                let mut commands = app.world_mut().commands();
                let mut chips = Vec::new();
                for (at, seat) in facts.iter().enumerate() {
                    let gap = if at == 0 { 0.0 } else { GAP_TEAMS };
                    let chip = spawn_button(&mut commands, &fonts, seat, gap, step, Lang::De, tier);
                    let words = write(&mut commands, &fonts, seat, tier, step, Lang::De, None);
                    commands.entity(chip).add_child(words);
                    commands.entity(root).add_child(chip);
                    chips.push(chip);
                }
                app.world_mut().flush();
                app.update();
                app.update();
                let world = app.world();
                let size = |e: Entity| {
                    let c = world.get::<ComputedNode>(e).expect("laid out");
                    c.size() * c.inverse_scale_factor()
                };
                #[allow(clippy::cast_precision_loss)]
                let row: f32 = chips.iter().map(|&c| size(c).x).sum::<f32>()
                    + GAP_TEAMS * (chips.len() - 1) as f32;
                let budget = window - 2.0 * EDGE - owed_reserve(window);
                assert!(
                    row <= budget,
                    "{window} wide, {seats} seats, step {step}, {tier:?}: the row \
                     needs {row:.0} px of {budget:.0}: {:?}",
                    chips.iter().map(|&c| size(c).x.round()).collect::<Vec<_>>()
                );
                for &chip in &chips {
                    assert!(
                        (size(chip).y - CHIP_H * step).abs() < 0.6,
                        "a chip is {} tall, not two lines",
                        size(chip).y
                    );
                }
                if tier == Tier::Full {
                    // The reader's name whole, as the rim writes it.
                    let said: Vec<String> = app
                        .world_mut()
                        .query::<&Text>()
                        .iter(app.world())
                        .map(|t| t.0.clone())
                        .collect();
                    assert!(said.iter().any(|t| t == "Du (dev)"), "{said:?}");
                    assert!(!said.iter().any(|t| t.contains("#0001")), "{said:?}");
                }
                app.world_mut().entity_mut(root).despawn();
            }
        }
    }
}

#[test]
fn eight_seat_strip_keeps_unaffected_portraits_and_updates_width_without_a_tier_change() {
    use baylee_client_core::test_support::{ViewBuilder, statics};
    let mut identities = statics(0);
    identities.seats = (0..8)
        .map(|p| baylee_view::SeatIdentity {
            player: PlayerId::new(p),
            display_name: if p == 3 {
                String::new()
            } else {
                format!("Long Display Name {p}#100{p}")
            },
            team: (p < 6).then_some((p % 3) + 1),
            is_ai: false,
            away: false,
            guest: false,
        })
        .collect();
    let mut duel = Duel {
        statics: Some(identities),
        view: Some(ViewBuilder::new(8).build()),
        ..default()
    };
    crate::rebuild_board(&mut duel);
    let mut app = App::new();
    app.insert_resource(duel)
        .init_resource::<UiFonts>()
        .init_resource::<crate::settings::ClientSettings>()
        .init_resource::<crate::prefs::Prefs>()
        .init_resource::<PlayersRevision>()
        .add_systems(Update, sync_players);
    let win = app.world_mut().spawn(Window::default()).id();
    let strip = spawn_players_strip(&mut app.world_mut().commands());
    app.world_mut().flush();
    app.update();
    let words = |app: &mut App| {
        let mut query = app
            .world_mut()
            .query_filtered::<(Entity, &ChildOf), With<Writing>>();
        let mut entries = query
            .iter(app.world())
            .map(|(e, owner)| {
                let p = app.world().get::<PlayerButton>(owner.parent()).unwrap();
                (p.player.get(), e)
            })
            .collect::<Vec<_>>();
        entries.sort_by_key(|s| s.0);
        entries
    };
    let before = words(&mut app);
    assert_eq!(before.len(), 8);
    let old = app.world().get::<Node>(strip).unwrap().max_width;
    let mut window = app.world_mut().get_mut::<Window>(win).unwrap();
    window.resolution.set(1281., 720.);
    app.world_mut()
        .resource_mut::<Duel>()
        .view
        .as_mut()
        .unwrap()
        .seats[1]
        .mana_pool
        .white = 2;
    app.update();
    assert_eq!(before, words(&mut app));
    assert_ne!(old, app.world().get::<Node>(strip).unwrap().max_width);
    app.world_mut()
        .resource_mut::<Duel>()
        .view
        .as_mut()
        .unwrap()
        .seats[4]
        .life -= 2;
    app.update();
    for ((id, was), (_, now)) in before.iter().zip(words(&mut app)) {
        assert_eq!(*was != now, *id == 4);
    }
}

/// The monarch's chip wears the crown, and only the monarch's.
#[test]
fn the_crown_is_on_the_monarchs_chip() {
    let mut view = baylee_client_core::test_support::ViewBuilder::new(3).build();
    view.monarch = Some(PlayerId::new(2));
    let facts: Vec<SeatFacts> = (0..3u8)
        .map(|at| seat_facts(&mut view, at, "Anna", false))
        .collect();
    let mut app = App::new();
    let fonts = UiFonts::default();
    let mut queue = bevy::ecs::world::CommandQueue::default();
    let mut commands = Commands::new(&mut queue, app.world());
    for seat in &facts {
        write(&mut commands, &fonts, seat, Tier::Full, 1.0, Lang::En, None);
    }
    queue.apply(app.world_mut());
    let crowned: Vec<PlayerId> = app
        .world_mut()
        .query::<&ChipCrown>()
        .iter(app.world())
        .map(|c| c.player)
        .collect();
    assert_eq!(crowned, [PlayerId::new(2)]);
}

#[test]
fn a_longer_localised_team_label_gets_more_room_until_the_shortest_tier() {
    let mut view = baylee_client_core::test_support::ViewBuilder::new(2).build();
    let mut facts = seat_facts(&mut view, 0, "A", false);
    facts.team = Some(8);
    let width = |tier, lang| chip_width(&facts, tier, 1.0, lang);
    assert!(width(Tier::Compact, Lang::It) > width(Tier::Compact, Lang::En));
    for lang in Lang::ALL {
        assert!((width(Tier::Pip, lang) - width(Tier::Pip, Lang::En)).abs() < f32::EPSILON);
    }
}

/// Colour groups the chips, but colour alone never has to carry the
/// roster's team membership: every tier says the team's number in words,
/// shortened only when the chip is at its narrowest.
#[test]
fn every_chip_names_its_team_at_every_tier() {
    let mut view = baylee_client_core::test_support::ViewBuilder::new(2).build();
    let mut facts = seat_facts(&mut view, 0, "Anna", false);
    facts.team = Some(2);
    for tier in Tier::ALL {
        let mut app = App::new();
        let fonts = UiFonts::default();
        let mut queue = bevy::ecs::world::CommandQueue::default();
        let mut commands = Commands::new(&mut queue, app.world());
        write(&mut commands, &fonts, &facts, tier, 1.0, Lang::En, None);
        queue.apply(app.world_mut());
        let said: Vec<String> = app
            .world_mut()
            .query::<&Text>()
            .iter(app.world())
            .map(|text| text.0.clone())
            .collect();
        let wanted = if tier == Tier::Pip {
            "T2".to_string()
        } else {
            Phrase::SeatSide.fill(Lang::En, &["2"])
        };
        assert!(said.contains(&wanted), "{tier:?}: {said:?}");
    }
}

/// The drawer covers no chip (`drawer::place`): the strip built as the
/// table builds it, laid out by bevy with the shipped fonts at 1280 and
/// 1920 for a duel up to eight seats, then the open sheet (one line, a
/// declaration, a target list) and the folded pill where the drawer stands
/// for it. During an attack declaration a chip aims the creatures at its
/// seat, during a question that can target a player it targets that
/// player: the sheet stood over three of five at 1280 (report 01a27b892711).
#[test]
fn the_drawer_stands_clear_of_every_chip() {
    use crate::hud::ledge::drawer::place::Clear;
    let (mut app, fonts) = crate::face::tests::layout_app();
    for window in [Vec2::new(1280.0, 720.0), Vec2::new(1920.0, 1080.0)] {
        for seats in [2u8, 3, 4, 5, 8] {
            for step in [1.0, 1.125] {
                let mut view = baylee_client_core::test_support::ViewBuilder::new(seats).build();
                let facts: Vec<SeatFacts> = (0..seats)
                    .map(|at| {
                        let name = format!("Player {}#{:04x}", at + 1, at + 1);
                        seat_facts(&mut view, at, &name, at % 2 == 1)
                    })
                    .collect();
                let tier = Tier::fitting(window.x, &facts, facts.len(), step, Lang::En);
                let frame = app
                    .world_mut()
                    .spawn(Node {
                        width: px(window.x),
                        height: px(window.y),
                        ..default()
                    })
                    .id();
                let mut commands = app.world_mut().commands();
                let strip = commands
                    .spawn((
                        PlayersStrip,
                        Node {
                            height: px(PLAYERS_STRIP_H * step),
                            max_width: px(window.x - 2.0 * EDGE - owed_reserve(window.x)),
                            ..strip_node(StripSide::Left)
                        },
                    ))
                    .id();
                commands.entity(frame).add_child(strip);
                for (at, seat) in facts.iter().enumerate() {
                    let gap = if at == 0 { 0.0 } else { GAP_TEAMS };
                    let chip = spawn_button(&mut commands, &fonts, seat, gap, step, Lang::En, tier);
                    let words = write(&mut commands, &fonts, seat, tier, step, Lang::En, None);
                    commands.entity(chip).add_child(words);
                    commands.entity(strip).add_child(chip);
                }
                app.world_mut().flush();
                app.update();
                app.update();
                let world = app.world();
                let computed = world.get::<ComputedNode>(strip).expect("laid out");
                let place = world
                    .get::<bevy::ui::UiGlobalTransform>(strip)
                    .expect("placed");
                let scale = computed.inverse_scale_factor();
                let chips =
                    Rect::from_center_size(place.translation * scale, computed.size() * scale);
                let foot = crate::hud::ledge::drawer::drawer_foot(false);
                for row in [None, Some(0.0), Some(330.0)] {
                    let clear = Clear::of(window, Some(chips), foot, row);
                    for tall in [31.0, 120.0, 480.0] {
                        let at = format!(
                            "{window}, {seats} seats, step {step}, row {row:?}: {clear:?}, {tall} tall"
                        );
                        for (what, rect) in [
                            ("sheet", clear.panel(window, foot, tall)),
                            ("pill", clear.pill(window, foot, tall)),
                        ] {
                            assert!(
                                rect.intersect(chips).is_empty(),
                                "{at}: the {what} {rect:?} over the chips {chips:?}"
                            );
                            assert!(rect.min.x >= 0.0 && rect.max.x <= window.x, "{at}: {what}");
                        }
                    }
                }
                app.world_mut().entity_mut(frame).despawn();
            }
        }
    }
}

/// The players' strip as the table builds it for `seats` (long names,
/// busy counters on every other seat), laid out by bevy with the shipped
/// fonts in a `window` at text step 1, as a rectangle in UI units.
fn laid_out_chips(app: &mut App, fonts: &UiFonts, window: Vec2, seats: u8) -> Rect {
    let mut view = baylee_client_core::test_support::ViewBuilder::new(seats).build();
    let facts: Vec<SeatFacts> = (0..seats)
        .map(|at| {
            let name = format!("Player {}#{:04x}", at + 1, at + 1);
            seat_facts(&mut view, at, &name, at % 2 == 1)
        })
        .collect();
    let tier = Tier::fitting(window.x, &facts, facts.len(), 1.0, Lang::En);
    let frame = app
        .world_mut()
        .spawn(Node {
            width: px(window.x),
            height: px(window.y),
            ..default()
        })
        .id();
    let mut commands = app.world_mut().commands();
    let strip = commands
        .spawn((
            PlayersStrip,
            Node {
                height: px(PLAYERS_STRIP_H),
                max_width: px(window.x - 2.0 * EDGE - owed_reserve(window.x)),
                ..strip_node(StripSide::Left)
            },
        ))
        .id();
    commands.entity(frame).add_child(strip);
    for (at, seat) in facts.iter().enumerate() {
        let gap = if at == 0 { 0.0 } else { GAP_TEAMS };
        let chip = spawn_button(&mut commands, fonts, seat, gap, 1.0, Lang::En, tier);
        let words = write(&mut commands, fonts, seat, tier, 1.0, Lang::En, None);
        commands.entity(chip).add_child(words);
        commands.entity(strip).add_child(chip);
    }
    app.world_mut().flush();
    app.update();
    app.update();
    let world = app.world();
    let computed = world.get::<ComputedNode>(strip).expect("laid out");
    let place = world
        .get::<bevy::ui::UiGlobalTransform>(strip)
        .expect("placed");
    let scale = computed.inverse_scale_factor();
    let chips = Rect::from_center_size(place.translation * scale, computed.size() * scale);
    app.world_mut().entity_mut(frame).despawn();
    chips
}

/// The lost connection's banner lies on no seat's place and no chip at a
/// ring's home, three to five seats, on 1280 × 720, 1920 × 1080 and the
/// report's 1920 × 1009, in every language, as the boards grow from the
/// opening to a full row (report 01a27b892711: it lay on two far boards at
/// the top). Beside the strip it stands in the strip's band, right of the
/// chips, which the camera keeps clear of every seat's place at a ring, its
/// longest sentences for a long name laid out inside it; where the strip
/// leaves too little room it stands at the top, which must then be clear:
/// a centred row as wide as its longest sentence, from 14 to 48 px, against
/// every seat's place as the camera draws it.
#[test]
fn the_banner_lies_on_no_seat_and_no_chip() {
    use crate::hud::lostbanner::{Stands, beside_need};
    use crate::table::{CameraRig, Canvas, Lens, Shot};
    use baylee_client_core::layout::{Seat, TableLayout};
    use baylee_client_core::tableview::Arrangement;
    let long = "Abcdefghijklmn#ffff";
    let (mut app, fonts) = crate::face::tests::layout_app();
    for window in [
        Vec2::new(1280.0, 720.0),
        Vec2::new(1920.0, 1080.0),
        Vec2::new(1920.0, 1009.0),
    ] {
        for seats in 3u8..=5 {
            let chips = laid_out_chips(&mut app, &fonts, window, seats);
            for lang in Lang::ALL {
                let stands = Stands::at(usize::from(seats), window, Some(chips), beside_need(lang));
                let at = format!("{window}, {seats} seats, {lang:?}: {stands:?}, chips {chips:?}");
                let said = [
                    Phrase::LostWaiting.fill(lang, &[long, "2:41"]),
                    Phrase::LostHousePlays.fill(lang, &[long]),
                ];
                match stands {
                    Stands::Beside {
                        left,
                        bottom,
                        tall,
                        wide,
                    } => {
                        let band = Rect::new(
                            left,
                            window.y - bottom - tall,
                            left + wide,
                            window.y - bottom,
                        );
                        assert!(band.min.x > chips.max.x, "{at}: on the chips");
                        assert!(band.max.x <= window.x, "{at}: off the window");
                        assert!(
                            band.min.y >= chips.min.y - 0.5 && band.max.y <= chips.max.y + 0.5,
                            "{at}: out of the strip's band"
                        );
                        for said in &said {
                            let drawn = laid_out_banner(&mut app, &fonts, window, stands, said);
                            assert!(
                                drawn.min.y >= band.min.y - 0.5
                                    && drawn.max.y <= band.max.y + 0.5
                                    && drawn.min.x >= band.min.x - 0.5
                                    && drawn.max.x <= window.x,
                                "{at}: \"{said}\" drawn at {drawn:?}, out of {band:?}"
                            );
                        }
                    }
                    Stands::Top => {
                        let wide = said
                            .iter()
                            .map(|s| crate::hud::text_width(s, 15.0 * UI_SCALE, true))
                            .fold(0.0, f32::max)
                            + 38.0;
                        let row = Rect::new(
                            (window.x - wide) / 2.0,
                            14.0,
                            f32::midpoint(window.x, wide),
                            48.0,
                        );
                        for busiest in [8, 13, 24] {
                            let roster: Vec<Seat> =
                                (0..seats).map(|p| Seat::alone(PlayerId::new(p))).collect();
                            let aspect = Canvas::for_table(window, Arrangement::Ring).aspect();
                            let layout = TableLayout::playing_ring(&roster, aspect, busiest);
                            let mut canvas = Canvas::hud(window);
                            if seats <= 4 {
                                canvas.bottom += STRIPS_H;
                            }
                            let rig = CameraRig::home_shot(&layout, canvas, Shot::default()).0;
                            let lens = Lens::new(rig, window);
                            for place in layout.corners(0.0).chunks(4) {
                                let drawn = place.iter().filter_map(|p| lens.project(*p)).fold(
                                    Rect {
                                        min: Vec2::splat(f32::INFINITY),
                                        max: Vec2::splat(f32::NEG_INFINITY),
                                    },
                                    |r, p| Rect {
                                        min: r.min.min(p),
                                        max: r.max.max(p),
                                    },
                                );
                                assert!(
                                    drawn.intersect(row).is_empty(),
                                    "{at}, {busiest} cells: a seat's place {drawn:?} under the \
                                     top row {row:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The lost connection's banner saying `said`, standing as `stands` in a
/// `window`, built as `lostbanner` builds and dresses it and laid out by
/// bevy with the shipped fonts: its pill's rectangle in UI units.
fn laid_out_banner(
    app: &mut App,
    fonts: &UiFonts,
    window: Vec2,
    stands: crate::hud::lostbanner::Stands,
    said: &str,
) -> Rect {
    let frame = app
        .world_mut()
        .spawn(Node {
            width: px(window.x),
            height: px(window.y),
            ..default()
        })
        .id();
    let mut root = Node {
        position_type: PositionType::Absolute,
        ..default()
    };
    stands.apply(&mut root);
    let mut pill = Node {
        align_items: AlignItems::Center,
        border: UiRect::all(px(1)),
        ..default()
    };
    let mut font = tf_bold(fonts, 15.0);
    stands.dress(&mut pill, &mut font);
    let mut commands = app.world_mut().commands();
    let text = commands.spawn((Text::new(said.to_owned()), font)).id();
    let pill = commands.spawn(pill).add_child(text).id();
    let root = commands.spawn(root).add_child(pill).id();
    commands.entity(frame).add_child(root);
    app.world_mut().flush();
    app.update();
    app.update();
    let world = app.world();
    let computed = world.get::<ComputedNode>(pill).expect("laid out");
    let place = world
        .get::<bevy::ui::UiGlobalTransform>(pill)
        .expect("placed");
    let scale = computed.inverse_scale_factor();
    let drawn = Rect::from_center_size(place.translation * scale, computed.size() * scale);
    app.world_mut().entity_mut(frame).despawn();
    drawn
}

/// On a phone the plates of two players stand above the finger's tray, which
/// can be as wide as the window's middle allows: the refusal of a payment
/// began under them. Where the tray hardly rises they stay on the shelf.
#[test]
fn two_plates_stand_above_a_phones_tray() {
    use crate::hud::ledge::controls::Controls;
    use baylee_client_core::test_support::ViewBuilder;
    for (ui, raised) in [(0.66, true), (1.0, false)] {
        let controls = Controls::touch(ui);
        assert_eq!(controls.roomy(), raised);
        let mut app = App::new();
        app.insert_resource(Duel {
            view: Some(ViewBuilder::new(2).build()),
            ..default()
        })
        .insert_resource(LedgeLayout {
            controls,
            ..default()
        })
        .init_resource::<UiFonts>()
        .init_resource::<crate::settings::ClientSettings>()
        .init_resource::<crate::prefs::Prefs>()
        .init_resource::<PlayersRevision>()
        .add_systems(Update, sync_players);
        app.world_mut().spawn(Window::default());
        let strip = spawn_players_strip(&mut app.world_mut().commands());
        app.world_mut().flush();
        app.update();
        let bottom = app.world().get::<Node>(strip).unwrap().margin.bottom;
        assert_eq!(bottom, px(if raised { controls.rise() } else { 0. }));
    }
}

/// My own zones stand clear of the players' chips where a finger enlarges
/// them: the strip laid out by bevy as the table fills it, the camera that
/// frames the table above it, and every pile of mine as that camera draws
/// it. A chip over the command zone took the press meant for the commander.
#[test]
fn enlarged_chips_leave_my_own_piles_to_the_finger() {
    use crate::shellkit::Platform;
    use crate::table::{CameraPose, CameraRig, Lens, frame_table, track_canvas};
    use baylee_client_core::layout::{CARD_HEIGHT, CARD_WIDTH, PileKind};
    use baylee_client_core::test_support::{ViewBuilder, printed};

    let mut covered = Vec::new();
    for size in [
        Vec2::new(844., 390.),
        Vec2::new(780., 360.),
        Vec2::new(932., 430.),
        Vec2::new(1180., 820.),
    ] {
        for seats in 2..=8u8 {
            let scale = crate::hud::scale::fit_scale(size, Platform::Mobile);
            let window = size / scale;
            let (mut app, fonts) = crate::shellkit::header::testing::layout_app();
            let commander = printed(91, 0, "Commander", 0);
            let mut duel = Duel::default();
            duel.receive_view(
                ViewBuilder::new(seats)
                    .with_commanders(0, &[&commander])
                    .build(),
            );
            crate::rebuild_board(&mut duel);
            app.insert_resource(duel)
                .insert_resource(fonts)
                .insert_resource(UiScale(scale))
                .insert_resource(LedgeLayout {
                    controls: Controls::touch(scale),
                    ..default()
                })
                .init_resource::<PlayersRevision>()
                .init_resource::<CameraRig>()
                .init_resource::<CameraPose>()
                .init_resource::<crate::settings::ClientSettings>()
                .init_resource::<crate::prefs::Prefs>()
                .add_systems(Update, (track_canvas, sync_players, frame_table).chain());
            let mut surface = Window::default();
            surface.resolution.set(size.x, size.y);
            app.world_mut().spawn(surface);
            let frame = app
                .world_mut()
                .spawn(Node {
                    width: px(window.x),
                    height: px(window.y),
                    ..default()
                })
                .id();
            let strip = spawn_players_strip(&mut app.world_mut().commands());
            app.world_mut().flush();
            app.world_mut().entity_mut(frame).add_child(strip);
            for _ in 0..4 {
                app.update();
            }
            let chips = crate::shellkit::header::testing::bounds(app.world(), strip);
            let lens = Lens::new(*app.world().resource::<CameraRig>(), window);
            let duel = app.world().resource::<Duel>();
            let mine = duel.framed_layout().and_then(|l| l.local()).expect("mine");
            for pile in [PileKind::Command, PileKind::Graveyard, PileKind::Library] {
                let half = Vec2::new(CARD_WIDTH, CARD_HEIGHT) * mine.scale / 2.;
                let middle = mine.pile_center(pile);
                let drawn = [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)]
                    .into_iter()
                    .filter_map(|(x, y)| lens.project(middle + half * Vec2::new(x, y)))
                    .fold(
                        Rect {
                            min: Vec2::MAX,
                            max: Vec2::MIN,
                        },
                        |r, p| r.union_point(p),
                    );
                if !drawn.intersect(chips).is_empty() {
                    covered.push(format!(
                        "{size}, {seats} seats: {pile:?} {drawn:?}, {chips:?}"
                    ));
                }
            }
        }
    }
    assert!(covered.is_empty(), "{}", covered.join("\n"));
}
