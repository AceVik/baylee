use super::*;
use baylee_client_core::test_support::ViewBuilder;
use baylee_view::SeatIdentity;

#[test]
fn hidden_teams_name_only_face_up_players_and_the_game_menu_checks_public_permission_again() {
    let mut view = ViewBuilder::new(3).build();
    let mate = PlayerId::new(1);
    let mut division = baylee_view::TeamTable {
        sizes: [2, 1, 0, 0, 0, 0, 0, 0],
        top_cards: 10,
        ..Default::default()
    };
    division.revealed[1] = Some(1);
    division.revealed[2] = Some(2);
    division.sharing[0].insert(mate);
    view.table = Some(baylee_view::TableFacts {
        game_type: baylee_core::preset::GameType::HiddenTeams,
        division: Some(division),
        roles: None,
        final_traitor: None,
        winners: baylee_core::ids::SeatSet::new(),
        archenemy: None,
        emperor: None,
    });
    assert!(with_role(Lang::De, "A".into(), None, &view, view.seat).contains('?'));
    assert!(with_role(Lang::De, "B".into(), None, &view, mate).contains("Team 1"));
    let setting = baylee_view::SeatSetting::ShareHand(division.sharing[0]);
    let mut duel = Duel::default();
    duel.receive_view(view);
    duel.game_menu = true;
    duel.share_from_menu(setting);
    assert_eq!(duel.take_seat_settings_outbox(), vec![setting]);
    duel.watching = true;
    duel.share_from_menu(setting);
    assert!(duel.seat_settings_outbox().is_empty());
}

#[test]
fn emperor_labels_follow_reach_and_local_draws() {
    use baylee_core::ids::SeatSet;
    let mut view = ViewBuilder::new(6).build();
    let me = PlayerId::new(0);
    let far = PlayerId::new(4);
    let mut reach = [SeatSet::new(); 6];
    reach[0] = [0, 1, 5].map(PlayerId::new).into_iter().collect();
    view.table = Some(baylee_view::TableFacts {
        game_type: baylee_core::preset::GameType::Emperor,
        roles: None,
        winners: SeatSet::new(),
        final_traitor: None,
        archenemy: None,
        emperor: Some(baylee_view::EmperorTable {
            limited: true,
            choosing_defender: false,
            reach,
            adjacent: [SeatSet::new(); 6],
            defender: None,
            drawn: [me].into_iter().collect(),
        }),
        division: None,
    });
    assert!(emperor_hint(&view, Some(me), Lang::En, far, "B".into()).contains("Out of range"));
    assert!(emperor_name(&view, Lang::De, far, "B".into()).starts_with("Kaiser"));
    let mut wide = view.clone();
    let ring = wide.table.as_mut().unwrap().emperor.as_mut().unwrap();
    ring.limited = false;
    ring.drawn = SeatSet::new();
    ring.reach = [(0..6).map(PlayerId::new).collect(); 6];
    let hint = emperor_hint(&wide, Some(me), Lang::En, far, "B".into());
    assert!(hint.contains("reach everyone") && !hint.contains("Out of range"));
    let mut duel = crate::Duel::default();
    duel.receive_view(wide);
    let near = PlayerId::new(5);
    duel.receive_choice(baylee_engine::choice::Pending::ChooseAttackers {
        player: me,
        attackers: vec![baylee_core::ids::ObjectId::new(7, 0)],
        defenders: vec![baylee_core::ids::Defender::Player(near)],
        required: vec![],
        alone: vec![],
        minimum_required: None,
        limits: vec![],
    });
    assert!(attackable(&duel, near));
    assert!(!attackable(&duel, far));
    duel.receive_choice(baylee_engine::choice::Pending::ChoosePlayer {
        player: me,
        options: vec![near, far],
    });
    assert!(!attackable(&duel, near));
    duel.receive_view(view);
    let result = baylee_engine::win::GameResult {
        winner: Some(baylee_engine::win::Victor::Team(2)),
        reason: baylee_engine::win::EndReason::LastTeamStanding,
    };
    assert_eq!(duel.result_for(me, result).winner, None);
    assert_eq!(duel.result_for(far, result), result);
}

#[test]
fn a_role_label_comes_from_the_public_cards_or_the_readers_own_card() {
    use baylee_core::preset::{GameType, Role, TraitorTable};
    let mut view = ViewBuilder::new(5).build();
    let [baron, other] = [1, 2].map(PlayerId::new);
    view.table = Some(baylee_view::TableFacts {
        division: None,
        final_traitor: None,
        archenemy: None,
        emperor: None,
        game_type: GameType::Traitor,
        roles: Some(TraitorTable {
            baron,
            truce: 3,
            revealed: None,
            shared: false,
        }),
        winners: baylee_core::ids::SeatSet::new(),
    });
    assert_eq!(role_card(&view, baron), Some(Role::Baron));
    assert_eq!(role_card(&view, view.seat), None);
    view.my_role = Some(Role::Peasant);
    assert_eq!(role_card(&view, view.seat), Some(Role::Peasant));
    assert_eq!(role_card(&view, other), None);
    view.table
        .as_mut()
        .unwrap()
        .roles
        .as_mut()
        .unwrap()
        .revealed = Some(other);
    assert_eq!(role_card(&view, other), Some(Role::Traitor));
}

#[test]
fn an_administrators_role_label_leaves_with_the_hidden_cards() {
    use baylee_client_core::administrator::Told;
    use baylee_core::preset::Role;
    let mut view = ViewBuilder::new(5).with_hidden_role(Role::Peasant).build();
    view.my_role = None;
    let mut duel = Duel {
        watching: true,
        ..Duel::default()
    };
    duel.receive_view(view);
    let player = PlayerId::new(2);
    let before = SeatStructure::of(&duel, player).unwrap();
    assert_eq!(before.card, None);
    let hidden = baylee_view::AdministratorView {
        seats: vec![baylee_view::HiddenSeat {
            player,
            role: Some(Role::Traitor),
            hand: vec![],
            library: vec![],
            sideboard: vec![],
        }],
        ..Default::default()
    };
    duel.hear_hidden(
        Told::Cards {
            view: hidden.into(),
            prints: None,
        },
        0.0,
    );
    assert_eq!(
        SeatStructure::of(&duel, player).unwrap().card,
        Some(Role::Traitor)
    );
    assert_eq!(role_card(duel.view.as_ref().unwrap(), player), None);
    assert!(duel.see_as_a_spectator());
    assert_eq!(SeatStructure::of(&duel, player).unwrap().card, None);
    duel.view
        .as_mut()
        .unwrap()
        .table
        .as_mut()
        .unwrap()
        .final_traitor = Some(player);
    assert_eq!(shown_role(&duel, player), Some(Role::Traitor));
    assert_eq!(shown_role(&duel, PlayerId::new(3)), Some(Role::Peasant));
}

#[test]
fn large_life_totals_fit_beside_the_heart_without_losing_digits() {
    let font = swash::FontRef::from_index(
        include_bytes!("../../../../baylee-client/assets/fonts/AlegreyaSans-Bold.ttf"),
        0,
    )
    .unwrap();
    let metrics = font.glyph_metrics(&[]).scale(1.0);
    for ch in "0123456789-".chars() {
        assert!(metrics.advance_width(font.charmap().map(ch)) <= 0.6);
    }
    for width in [54.0, 72.0, 108.0] {
        for value in [i32::MIN, -25476, -1, 0, 40, 999, 25476, i32::MAX] {
            let size = life_number_size(value, 24.0, width, 18.0);
            let ink: f32 = value
                .to_string()
                .chars()
                .map(|ch| metrics.advance_width(font.charmap().map(ch)))
                .sum::<f32>()
                * size
                * UI_SCALE;
            assert!(ink + 18.0 + 3.0 <= width, "{value} overflows {width}");
        }
    }
    assert_eq!(life_number_size(40, 24.0, 108.0, 18.0), 24.0);
    // Five digits still draw at least as large as before the UI scale
    // increased, even when the nominal size must shrink to fit.
    assert!(life_number_size(25476, 24.0, 108.0, 18.0) * UI_SCALE >= 28.8);
}

/// What one name cell is asked about, handed to the system that draws it.
///
/// A resource and a one-system app rather than a direct call, because
/// `name` builds through `Commands` and what is under test is the tree it
/// leaves behind — the same reason `combatlines::running` and the ledge's
/// harness are apps rather than arithmetic.
#[derive(Resource, Clone)]
struct Asked {
    lang: Lang,
    role: SeatRole,
    statics: GameStatic,
    view: PlayerView,
}

fn draw(mut commands: Commands, asked: Res<Asked>, fonts: Res<UiFonts>) {
    let seat = &asked.view.seats[OTHER];
    name(
        &mut commands,
        asked.lang,
        Some(asked.view.seat),
        Some(&asked.statics),
        &asked.view,
        seat,
        (asked.role, role_card(&asked.view, seat.player)),
        None,
        &fonts,
        240.0,
        22.0,
    );
}

/// The chair every test below is about: the opponent's, not the viewer's.
///
/// Not seat 0, because `own_seat_name` wraps the viewing seat's own name
/// — "You (Alice)" — and a test reading that would be reading the wrapper
/// rather than the name. Nothing about a role differs between the two
/// chairs; the wrapper is simply noise here.
const OTHER: usize = 1;

/// One name cell, drawn for a chair in `role` and called `called`.
fn cell(role: SeatRole, lang: Lang, called: &str) -> App {
    let view = ViewBuilder::new(2).build();
    let mut statics = baylee_client_core::test_support::statics(1);
    statics.seats = vec![SeatIdentity {
        player: view.seats[OTHER].player,
        display_name: called.to_string(),
        is_ai: role == SeatRole::House,
        away: role == SeatRole::Away,
        team: None,
        guest: false,
    }];
    let mut app = App::new();
    app.insert_resource(Asked {
        lang,
        role,
        statics,
        view,
    })
    .insert_resource(fonts())
    .add_systems(Update, draw);
    app.update();
    app
}

#[test]
fn floating_mana_does_not_replace_or_resize_either_seats_plate() {
    let mut app = table();
    let plates = |app: &mut App| {
        let mut plates = app
            .world_mut()
            .query_filtered::<(Entity, &Node), With<attached::PlateTab>>();
        plates
            .iter(app.world())
            .map(|(id, node)| (id, node.width, node.height))
            .collect::<Vec<_>>()
    };
    let before = plates(&mut app);
    assert_eq!(before.len(), 2);
    for amount in [1, 7, 0] {
        {
            let mut duel = app.world_mut().resource_mut::<Duel>();
            let view = duel.view.as_mut().unwrap();
            view.seq += 1;
            view.seats[1].mana_pool.green = amount;
            crate::rebuild_board(&mut duel);
        }
        app.update();
        assert_eq!(before, plates(&mut app));
        let mut pools = app.world_mut().query::<&attached::PoolMount>();
        assert_eq!(pools.iter(app.world()).count(), usize::from(amount > 0));
        let mut words = app.world_mut().query::<&Text>();
        let expected = format!("×{amount}");
        assert_eq!(
            words.iter(app.world()).any(|word| word.0 == expected),
            amount > 0
        );
    }
}

#[test]
fn eight_short_shelves_retain_names_life_and_steps_between_draws() {
    let mut app = table();
    {
        let mut duel = app.world_mut().resource_mut::<Duel>();
        duel.view = Some(ViewBuilder::new(8).build());
        let statics = duel.statics.as_mut().unwrap();
        statics.seats = (0..8)
            .map(|index| SeatIdentity {
                player: PlayerId::new(index),
                display_name: format!("P{index}"),
                is_ai: false,
                away: false,
                team: None,
                guest: false,
            })
            .collect();
        crate::rebuild_board(&mut duel);
    }
    let tiny = Shelf {
        middle: Vec2::ZERO,
        along: 175.,
        depth: 13.,
        tilt: 0.,
        density: Density::Mark,
    };
    app.insert_resource(Shelves((0..8).map(|p| (PlayerId::new(p), tiny)).collect()));
    app.update();
    let names = |app: &mut App| {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<attached::SeatNameInk>>()
            .iter(world)
            .collect::<Vec<_>>()
    };
    let before = names(&mut app);
    assert_eq!(before.len(), 8);
    let world = app.world_mut();
    assert_eq!(world.query::<&LifeCell>().iter(world).count(), 8);
    assert_eq!(world.query::<&StepTick>().iter(world).count(), 8 * 12);
    {
        let mut duel = world.resource_mut::<Duel>();
        let view = duel.view.as_mut().unwrap();
        view.seq += 1;
        view.seats[5].life = 123;
        view.seats[5].mana_pool.red = 3;
        crate::rebuild_board(&mut duel);
    }
    app.update();
    assert_eq!(names(&mut app), before);
    assert!(said(&mut app).iter().any(|text| text == "123"));
    assert!(said(&mut app).iter().any(|text| text == "×3"));
}

/// A two-seat table with its shelves already measured, running the real
/// [`sync_seat_bars`].
///
/// The shelves are handed in rather than projected, because what is under
/// test is the gate and not the camera: `measure_shelves` runs off a rig
/// and a window, and a harness that needed both would be testing those.
/// Long enough for `Density::Full`, so both seats get a bar with a name on
/// it. `Cloth` and its materials are left out on purpose — that is the
/// branch a machine with no GPU takes.
fn table() -> App {
    let mut duel = Duel {
        view: Some(ViewBuilder::new(2).build()),
        statics: Some(baylee_client_core::test_support::statics(1)),
        ..Duel::default()
    };
    if let Some(statics) = duel.statics.as_mut() {
        statics.seats = (0..2)
            .map(|at| SeatIdentity {
                player: PlayerId::new(at),
                display_name: format!("Seat {at}"),
                is_ai: false,
                away: false,
                team: None,
                guest: false,
            })
            .collect();
    }
    crate::rebuild_board(&mut duel);
    let shelves = Shelves(
        (0..2)
            .map(|at| {
                (
                    PlayerId::new(at),
                    Shelf {
                        middle: Vec2::new(600.0, 200.0 + f32::from(at) * 400.0),
                        along: 1100.0,
                        depth: 46.0,
                        tilt: 0.0,
                        density: Density::Full,
                    },
                )
            })
            .collect(),
    );
    let mut app = App::new();
    app.insert_resource(duel)
        .insert_resource(shelves)
        .insert_resource(fonts())
        .insert_resource(crate::settings::ClientSettings::default())
        .init_resource::<crate::prefs::Prefs>()
        .init_resource::<BarRevision>()
        .add_systems(Update, sync_seat_bars);
    app.update();
    app
}

/// Fonts with no asset server behind them: what is under test is the tree
/// the bar builds, and none of that is the GPU's.
fn fonts() -> UiFonts {
    UiFonts {
        text: Handle::default(),
        medium: Handle::default(),
        bold: Handle::default(),
        italic: Handle::default(),
        medium_italic: Handle::default(),
        serif: Handle::default(),
        serif_italic: Handle::default(),
        icons: Handle::default(),
        mana: Handle::default(),
        signs: Handle::default(),
    }
}

/// Every word the cell put on the screen.
fn said(app: &mut App) -> Vec<String> {
    let mut q = app.world_mut().query::<&Text>();
    q.iter(app.world()).map(|t| t.0.clone()).collect()
}

/// The clock, which is the whole of what a held chair says.
const CLOCK: &str = "\u{f017}";

/// A chair the house is *holding* wears a clock; the other two do not.
///
/// Three cases and not one, because each of the other two is a different
/// way to get this wrong. A present player wearing a clock is the table
/// telling everyone somebody has left when nobody has. And a chair the
/// house plays by arrangement wearing one would be saying the same thing
/// twice — its name already says the house is there — while spending the
/// name's own room on the repetition.
#[test]
fn only_a_held_chair_wears_the_clock() {
    let mut held = cell(SeatRole::Away, Lang::En, "Alice");
    assert!(
        said(&mut held).iter().any(|word| word == CLOCK),
        "a chair the house is holding says so beside its name: {:?}",
        said(&mut held)
    );
    for role in [SeatRole::Present, SeatRole::House] {
        let mut other = cell(role, Lang::En, "Alice");
        assert!(
            !said(&mut other).iter().any(|word| word == CLOCK),
            "{role:?} is not an interruption and must not wear its mark: \
                 {:?}",
            said(&mut other)
        );
    }
}

/// Before turn 1 every seat still deciding its opening hand wears the
/// caret (#257), not only the one this view's `awaiting` names — which
/// is this seat until it keeps and nobody after. The caret asks the mat
/// rim's own predicate, so this is also the proof that it does.
#[test]
fn every_seat_still_deciding_its_hand_wears_the_caret() {
    fn draw_carets(mut commands: Commands, asked: Res<Asked>, fonts: Res<UiFonts>) {
        for seat in &asked.view.seats {
            caret(&mut commands, &asked.view, seat, &fonts, 12.0, 22.0);
        }
    }
    // Seat 0's view, as `awaiting` and `deciding` would have it.
    let lit = |awaiting: Option<u8>, deciding: &[u8]| -> Vec<u8> {
        let mut view = ViewBuilder::new(2).build();
        view.awaiting = awaiting.map(PlayerId::new);
        view.deciding = deciding.iter().copied().map(PlayerId::new).collect();
        let mut app = App::new();
        app.insert_resource(Asked {
            lang: Lang::En,
            role: SeatRole::Present,
            statics: baylee_client_core::test_support::statics(1),
            view,
        })
        .insert_resource(fonts())
        .add_systems(Update, draw_carets);
        app.update();
        let world = app.world_mut();
        let carets: Vec<(PlayerId, Vec<Entity>)> = world
            .query::<(&SeatInk, &Children)>()
            .iter(world)
            .map(|(ink, kids)| (ink.player, kids.to_vec()))
            .collect();
        assert_eq!(carets.len(), 2, "one caret per seat");
        let mut lit: Vec<u8> = carets
            .into_iter()
            .filter(|(_, kids)| {
                kids.iter().any(|kid| {
                    world
                        .get::<TextColor>(*kid)
                        .is_some_and(|c| c.0 != Color::NONE)
                })
            })
            .map(|(player, _)| player.get())
            .collect();
        lit.sort_unstable();
        lit
    };
    assert_eq!(lit(Some(0), &[0, 1]), [0, 1], "nobody has kept yet");
    assert_eq!(
        lit(None, &[1]),
        [1],
        "seat 0 has kept and its view names nobody, but seat 1 is still deciding"
    );
    assert_eq!(lit(Some(1), &[]), [1], "turn 1: the one seat asked");
}

/// A chair the house plays is called the house in the player's language,
/// and a chair it is merely holding keeps its player's name.
///
/// The second half is the one worth having. `away` and `is_ai` are two
/// fields rather than one precisely so that a thirty-second hiccup does
/// not rename somebody's chair to the house — a rename that would still
/// be on the bar after they came back.
#[test]
fn a_house_chair_is_called_the_house_in_the_players_own_language() {
    let mut house = cell(SeatRole::House, Lang::De, "House AI");
    assert!(
        said(&mut house).iter().any(|word| word == "Haus-KI"),
        "a German player was still being shown an English word: {:?}",
        said(&mut house)
    );

    let mut named = cell(SeatRole::House, Lang::De, "Solide 1");
    assert!(said(&mut named).iter().any(|word| word == "Solide 1"));
    assert!(!said(&mut named).iter().any(|word| word == "Haus-KI"));

    let mut held = cell(SeatRole::Away, Lang::De, "Alice");
    assert!(
        said(&mut held).iter().any(|word| word == "Alice"),
        "a held chair still belongs to the player who left it: {:?}",
        said(&mut held)
    );
    assert!(
        !said(&mut held).iter().any(|word| word == "Haus-KI"),
        "and must not be relabelled the house while they are gone"
    );
}

/// A chair changing hands redraws the bars, although no view arrived.
///
/// The one field in [`BarRevision`] that does not come from the view, and
/// the reason it has to be there. A roster is its own payload: the host
/// marks every seat's roster stale when a chair changes hands and the
/// fresh `GameStatic` reaches this client as a separate message, so a bar
/// gated on the view's `seq` alone is built from whichever roster was in
/// hand at the time and goes on saying so.
///
/// Both directions, and the **second** is the one worth having: a clock
/// that arrives late is a nuisance, and a clock that stays after the
/// player has come back is the bar telling the table something untrue —
/// against the whole design of `away`, which is that a thirty-second
/// hiccup leaves no trace.
///
/// The counter-half is the third `update`: with the roster settled and
/// nothing else moved, the bars are *not* rebuilt. Without it this test
/// would pass just as well against a gate that had been deleted.
#[test]
fn a_chair_changing_hands_redraws_the_bar_and_settling_does_not() {
    let bars = |app: &mut App| {
        let mut q = app
            .world_mut()
            .query_filtered::<Entity, With<SeatBarRoot>>();
        q.iter(app.world()).next()
    };
    let set_away = |app: &mut App, away: bool| {
        let mut duel = app.world_mut().resource_mut::<Duel>();
        if let Some(statics) = duel.statics.as_mut() {
            statics.seats[OTHER].away = away;
        }
        crate::rebuild_board(&mut duel);
    };

    let mut app = table();
    let first = bars(&mut app).expect("the seats were given bars");

    // The player steps away. No view arrives — only the roster changes.
    set_away(&mut app, true);
    app.update();
    let held = bars(&mut app).expect("the seats still have bars");
    assert_ne!(
        held, first,
        "the roster said a chair had changed hands and the bar did not              notice, so its clock is one view behind"
    );

    // Nothing moves. The gate is a gate.
    app.update();
    assert_eq!(
        bars(&mut app),
        Some(held),
        "nothing changed and the bars were rebuilt anyway, so the test              above is not measuring a gate at all"
    );

    // And the player comes back.
    set_away(&mut app, false);
    app.update();
    let back = bars(&mut app).expect("and after they return");
    assert_ne!(
        back, held,
        "the clock would still be on a bar whose player is answering              again, which is the half of `away` that must leave no trace"
    );
}

/// The mark does not give way; the name does.
///
/// This is the claim that decides whether any of the above is ever *seen*,
/// and it is asserted on the two nodes rather than on a measured layout
/// because nothing in this repository runs `bevy_ui`'s layout in a test —
/// every other `ComputedNode` here is hand-written by the test that reads
/// it. What the pair stands for: a flex item's `min-width` is `auto`,
/// which for a `NoWrap` text resolves to the whole string, so a name long
/// enough to fill the cell refuses to shrink and everything after it is
/// pushed past the `clip_x` edge. The mark has been in this tree since the
/// bar was written and was invisible for exactly the names that matter.
#[test]
fn a_long_name_gives_way_to_the_mark_and_not_the_other_way_round() {
    let mut app = cell(SeatRole::Away, Lang::En, "Alexandra Wintersmith-Ó");
    let mut q = app.world_mut().query::<(&Text, &Node)>();
    let nodes: Vec<(String, Val, f32)> = q
        .iter(app.world())
        .map(|(text, node)| (text.0.clone(), node.min_width, node.flex_shrink))
        .collect();
    let name = nodes
        .iter()
        .find(|(word, _, _)| word != CLOCK)
        .expect("the cell drew a name");
    let mark = nodes
        .iter()
        .find(|(word, _, _)| word == CLOCK)
        .expect("and a clock beside it");
    assert_eq!(
        name.1,
        px(0),
        "the name keeps `min-width: auto`, so it is the whole string wide \
             and will not shrink: {nodes:?}"
    );
    assert!(
        name.2 > 0.0,
        "and it has to be the one that gives way: {nodes:?}"
    );
    // Not positive, rather than exactly zero: what the row does is divide
    // the overflow by the shrink factors, so any factor at all is a share
    // of the shortfall and the claim is that the mark takes none of it.
    assert!(
        mark.2 <= 0.0,
        "the mark must not be the thing that shrinks — it is one glyph, \
             and a shrunk glyph is no glyph: {nodes:?}"
    );
}

/// "You (Alice)" is said to Alice alone. A spectator is told the table from seat
/// 0, so a test on the view's seat would have called them Alice.
#[test]
fn a_seat_is_called_you_only_by_the_one_who_sits_in_it() {
    let view = ViewBuilder::new(2).build();
    let mut statics = baylee_client_core::test_support::statics(1);
    statics.seats = vec![SeatIdentity {
        player: view.seat,
        display_name: "Alice".to_string(),
        is_ai: false,
        away: false,
        team: None,
        guest: false,
    }];
    let name = |reader| {
        called(
            Lang::En,
            reader,
            Some(&statics),
            view.seat,
            SeatRole::Present,
        )
    };
    assert_eq!(name(Some(view.seat)), "You (Alice)");
    assert_eq!(name(None), "Alice");
}

/// Stepping through every phase of a turn, drawing cards, changing life, and
/// handing the turn to the opponent updates the desktop seat bars in place
/// without despawning and respawning `SeatBarRoot`.
#[test]
fn phase_steps_and_turn_handoff_update_seat_bars_in_place() {
    use baylee_view::{Phase, Step};

    let bars = |app: &mut App| {
        app.world_mut()
            .query_filtered::<Entity, With<SeatBarRoot>>()
            .iter(app.world())
            .next()
    };
    let mut app = table();
    let root_before = bars(&mut app).expect("seat bar root");

    let steps = [
        (1, 0, Phase::Beginning, Step::Untap, 20, 7),
        (1, 0, Phase::Beginning, Step::Upkeep, 20, 7),
        (1, 0, Phase::Beginning, Step::Draw, 20, 8),
        (1, 0, Phase::FirstMain, Step::Main, 20, 8),
        (1, 0, Phase::Combat, Step::CombatBegin, 20, 8),
        (1, 0, Phase::Combat, Step::DeclareAttackers, 20, 8),
        (1, 0, Phase::Combat, Step::DeclareBlockers, 20, 8),
        (1, 0, Phase::Combat, Step::CombatDamage, 17, 8),
        (1, 0, Phase::Combat, Step::CombatEnd, 17, 8),
        (1, 0, Phase::SecondMain, Step::Main, 17, 8),
        (1, 0, Phase::Ending, Step::End, 17, 8),
        (1, 0, Phase::Ending, Step::Cleanup, 17, 7),
        (2, 1, Phase::Beginning, Step::Untap, 17, 7),
        (2, 1, Phase::FirstMain, Step::Main, 17, 7),
    ];

    for (i, (turn, active, phase, step, opp_life, my_hand)) in steps.into_iter().enumerate() {
        {
            let mut duel = app.world_mut().resource_mut::<Duel>();
            let view = duel.view.as_mut().expect("view");
            view.seq = (i as u64) + 2;
            view.turn = turn;
            view.active = PlayerId::new(active);
            view.phase = phase;
            view.step = step;
            view.seats[1].life = opp_life;
            view.seats[0].hand_count = my_hand;
            crate::rebuild_board(&mut duel);
        }
        app.update();
        assert_eq!(
            bars(&mut app),
            Some(root_before),
            "phase step ({turn}, {phase:?}, {step:?}) tore down SeatBarRoot"
        );
    }

    // Verify in-place text updates actually landed on the retained tree.
    let captions: Vec<RailRow> = app
        .world_mut()
        .query::<&attached::PhaseCaption>()
        .iter(app.world())
        .map(|c| c.current)
        .collect();
    assert_eq!(captions, vec![RailRow::Main1, RailRow::Main1]);

    let all_texts: Vec<String> = app
        .world_mut()
        .query::<&Text>()
        .iter(app.world())
        .map(|t| t.0.clone())
        .collect();
    assert!(
        all_texts.iter().any(|t| t == "2"),
        "turn digit updated to 2"
    );
    assert!(
        all_texts.iter().any(|t| t == "17"),
        "opponent life updated to 17"
    );
}

#[test]
fn archenemy_identifies_the_combat_declarers() {
    let [lead, boss, mate, last] = [0, 1, 2, 3].map(PlayerId::new);
    let mut view = ViewBuilder::new(4).build();
    view.table = Some(baylee_view::TableFacts {
        game_type: baylee_core::preset::GameType::Archenemy,
        roles: None,
        division: None,
        final_traitor: None,
        emperor: None,
        winners: baylee_core::ids::SeatSet::new(),
        archenemy: Some(baylee_view::ArchenemyTable {
            boss,
            primary: lead,
            ally_primary: Some(lead),
            active_members: [lead, mate, last].into_iter().collect(),
        }),
    });
    let name = |p| with_role(Lang::De, "Name".into(), None, &view, p);
    assert!(name(boss).contains("Erzfeind"));
    assert!(name(boss).contains(Phrase::DeclaresBlocks.text(Lang::De)));
    assert!(name(lead).contains(Phrase::DeclaresAttacks.text(Lang::De)));
    assert!(!name(last).contains(Phrase::DeclaresAttacks.text(Lang::De)));
}
