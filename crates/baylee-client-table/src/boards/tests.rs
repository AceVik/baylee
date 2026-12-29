use super::*;
use baylee_client_core::layout::LaneKind;
use baylee_client_core::test_support::{ViewBuilder, statics, token};
use baylee_core::ids::Defender;
use baylee_engine::choice::{Pending, TargetPrompt};
use baylee_view::{AttackerView, PlayerView};
use std::time::Duration;

fn obj(slot: u32) -> ObjectId {
    ObjectId::new(slot, 0)
}

fn seat(id: u8) -> PlayerId {
    PlayerId::new(id)
}

/// Four seats with a creature each, numbered as their seat, on a phone.
fn view(attack: Option<(u8, u8)>) -> PlayerView {
    let mut builder = ViewBuilder::new(4);
    for player in 0..4_u8 {
        let card = token(u32::from(player), player, "Bear", 2, 2);
        builder = builder.with_battlefield(player, vec![card]);
    }
    let mut view = builder.build();
    if let Some((from, to)) = attack {
        view.active = seat(from);
        view.combat.attackers = vec![AttackerView {
            creature: obj(u32::from(from)),
            defending: Defender::Player(seat(to)),
            blocked: false,
        }];
    }
    view
}

fn phone() -> App {
    let mut duel = Duel::default();
    let mut table = statics(0);
    table.seats = (0..4)
        .map(|i| baylee_view::SeatIdentity {
            player: seat(i),
            display_name: format!("Seat {i}"),
            is_ai: i != 0,
            away: false,
            team: None,
            guest: false,
        })
        .collect();
    duel.statics = Some(table);
    duel.canvas_frame = Some(TableFrame::Phone);
    duel.receive_view(view(None));
    crate::rebuild_board(&mut duel);
    let mut app = App::new();
    app.insert_resource(duel)
        .init_resource::<Time>()
        .add_systems(Update, follow_what_matters);
    app.update();
    app
}

fn duel(app: &mut App) -> Mut<'_, Duel> {
    app.world_mut().resource_mut::<Duel>()
}

fn wait(app: &mut App, secs: f32) {
    let mut time = app.world_mut().resource_mut::<Time>();
    time.advance_by(Duration::from_secs_f32(secs));
    app.update();
}

fn arrives(app: &mut App, view: PlayerView) {
    let mut duel = duel(app);
    duel.receive_view(view);
    crate::rebuild_board(&mut duel);
    app.update();
}

fn asks(app: &mut App, cards: &[u32], players: &[u8]) {
    duel(app).receive_choice(Pending::ChooseTargets {
        player: seat(0),
        options: cards.iter().copied().map(obj).collect(),
        player_options: players.iter().copied().map(seat).collect(),
        min: 1,
        max: 1,
        reason: TargetPrompt::Targets,
    });
    app.update();
}

/// The seats whose boards stand on the felt.
fn on_the_felt(app: &mut App) -> Vec<u8> {
    let duel = duel(app);
    let layout = duel.settled_layout().expect("a table");
    layout.on_felt().map(|slot| slot.player.get()).collect()
}

#[test]
fn a_fight_of_mine_is_laid_as_the_duel_it_is_and_the_table_comes_back() {
    let mut app = phone();
    assert_eq!(on_the_felt(&mut app).len(), 4);
    arrives(&mut app, view(Some((2, 0))));
    assert_eq!(on_the_felt(&mut app).len(), 4, "a blink moves nothing");
    wait(&mut app, 0.5);
    assert_eq!(on_the_felt(&mut app), [0, 2]);
    assert_eq!(shown(&duel(&mut app)), Some(seat(2)));
    // Its cards lie across from mine, as in a duel.
    let layout = duel(&mut app).settled_layout().cloned().unwrap();
    let row = |player| {
        layout
            .slot(seat(player))
            .unwrap()
            .lane_center(LaneKind::Creatures)
    };
    assert!(row(2).y > row(0).y);
    // Looking at a third player's board, and home to the fight.
    crate::input::navigate_to_player(&mut duel(&mut app), seat(1));
    app.update();
    assert_eq!(on_the_felt(&mut app).len(), 4);
    crate::input::navigate_home(&mut duel(&mut app));
    app.update();
    assert_eq!(on_the_felt(&mut app), [0, 2]);
    arrives(&mut app, view(None));
    assert_eq!(on_the_felt(&mut app), [0, 2], "the damage is still read");
    wait(&mut app, 1.0);
    assert_eq!(on_the_felt(&mut app).len(), 4);
}

#[test]
fn a_fight_of_two_others_moves_nothing() {
    let mut app = phone();
    arrives(&mut app, view(Some((2, 3))));
    wait(&mut app, 2.0);
    assert_eq!(on_the_felt(&mut app).len(), 4);
    assert_eq!(shown(&duel(&mut app)), None);
}

#[test]
fn a_question_leads_to_the_board_its_cards_lie_on_and_back() {
    let mut app = phone();
    asks(&mut app, &[2, 3], &[]);
    assert_eq!(
        duel(&mut app).visiting,
        Some(seat(2)),
        "the next that has one"
    );
    // The player looks further, and the question does not pull them back.
    crate::input::navigate_to_player(&mut duel(&mut app), seat(3));
    app.update();
    assert_eq!(duel(&mut app).visiting, Some(seat(3)));
    crate::input::navigate_to_player(&mut duel(&mut app), seat(2));
    duel(&mut app).receive_choice(Pending::Priority {
        player: seat(0),
        legal: Box::default(),
    });
    app.update();
    assert_eq!(duel(&mut app).visiting, None, "answered: home again");
    asks(&mut app, &[0, 2], &[]);
    assert_eq!(duel(&mut app).visiting, None, "one of them is in sight");
}

/// "Any target": a tap on a plate shows that player's board first, and one
/// more chooses the player. Where only the player can be chosen the first
/// tap does.
#[test]
fn a_plate_shows_the_board_before_it_chooses_the_player() {
    let mut app = phone();
    asks(&mut app, &[0, 1, 2, 3], &[0, 1, 2, 3]);
    let duel = &mut *duel(&mut app);
    for player in 0..4 {
        assert!(answers(duel, seat(player)), "{player}");
    }
    assert!(!shows_first(duel, seat(0)), "my own is shown");
    assert!(shows_first(duel, seat(2)));
    crate::input::navigate_to_player(duel, seat(2));
    assert!(!shows_first(duel, seat(2)));
    assert!(shows_first(duel, seat(0)), "and now mine is not");
    if let Some(question) = duel.interaction.as_mut() {
        question.toggle_player(seat(0));
    }
    assert!(!shows_first(duel, seat(0)), "a chosen player is let go");
    let mut app = phone();
    asks(&mut app, &[], &[1, 2]);
    let duel = self::duel(&mut app);
    assert!(answers(&duel, seat(1)) && !shows_first(&duel, seat(1)));
    assert!(!answers(&duel, seat(3)));
}

#[test]
fn a_desk_shows_the_whole_table_and_nothing_moves_there() {
    let mut app = phone();
    duel(&mut app).canvas_frame = Some(TableFrame::Wide);
    arrives(&mut app, view(Some((2, 0))));
    wait(&mut app, 2.0);
    asks(&mut app, &[2], &[2]);
    let duel = duel(&mut app);
    assert_eq!(duel.visiting, None);
    assert!(!answers(&duel, seat(2)) && !shows_first(&duel, seat(2)));
    assert_eq!(duel.settled_layout().unwrap().on_felt().count(), 4);
}

#[test]
fn a_finger_drawn_across_turns_the_board_and_one_drawn_up_does_not() {
    assert_eq!(turns(Vec2::new(-80.0, 10.0)), Some(true));
    assert_eq!(turns(Vec2::new(80.0, -10.0)), Some(false));
    assert_eq!(turns(Vec2::new(-40.0, 0.0)), None, "a tremor");
    assert_eq!(turns(Vec2::new(-80.0, 70.0)), None, "neither");
}
