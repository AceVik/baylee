use super::*;
use crate::{shellkit::focus::Activated, ui_button::testing};

#[test]
fn elo_columns_select_distinct_confirmed_receipts_by_touch_or_pointer() {
    use super::super::journal::{Choice, Game, Journal};
    use baylee_account::ranked::{Outcome, Season};
    use bevy::picking::pointer::{PointerAction, PointerButton, PointerId};
    let mut app = testing::app();
    let fonts = UiFonts::default();
    let kit = Kit {
        fonts: &fonts,
        language: Lang::En,
        m: crate::lobby::header::kit_metrics(
            860.,
            420.,
            crate::shellkit::TextSize::default(),
            InputClass::default(),
        ),
    };
    let p = Profile {
        account: [6; 16],
        season: Season {
            id: [2; 16],
            name: "S2".into(),
            starts: 0,
            ends: None,
        },
        formats: vec![],
        awards: vec![],
        ai: None,
    };
    let mut journal = Journal::default();
    for n in 1..=2 {
        journal.data.record(Game {
            id: [n; 16],
            replay_id: None,
            seat: 0,
            format: Format::Standard,
            observed: i64::from(n),
            elo: 1400 + i32::from(n),
            delta: 1,
            deck_elo: 1300,
            deck_delta: 1,
            result: Outcome::FirstWins,
            rank: Rank {
                league: League::Silver,
                division: Some(2),
                champion_place: None,
            },
        });
    }
    let parent = app.world_mut().spawn(Node::default()).id();
    let state = crate::lobby::LobbyState::new();
    journey::draw(
        &mut app.world_mut().commands(),
        parent,
        kit,
        &p,
        &journal,
        &state,
        None,
    );
    app.world_mut().flush();
    let mut query = app.world_mut().query::<(Entity, &Choice)>();
    let mut columns = query
        .iter(app.world())
        .filter_map(|(e, choice)| match choice {
            Choice::Match(id) => Some((id[0], e)),
            _ => None,
        })
        .collect::<Vec<_>>();
    columns.sort_by_key(|(id, _)| *id);
    assert_eq!(columns.len(), 2);
    testing::click(&mut app, columns[0].1);
    testing::frame(
        &mut app,
        PointerId::Touch(1),
        Some(columns[1].1),
        &[PointerAction::Press(PointerButton::Primary)],
    );
    testing::frame(
        &mut app,
        PointerId::Touch(1),
        None,
        &[PointerAction::Release(PointerButton::Primary)],
    );
    assert_eq!(
        app.world().resource::<testing::Activations>().0,
        [columns[0].1, columns[1].1]
    );
}

#[test]
fn ranked_profile_refresh_and_close_accept_the_pressed_sheet_controls() {
    let mut app = testing::app();
    app.init_resource::<Page>()
        .add_message::<Activated>()
        .add_systems(Update, super::super::act);
    let fonts = UiFonts::default();
    let kit = Kit {
        fonts: &fonts,
        language: baylee_client_core::Lang::En,
        m: crate::lobby::header::kit_metrics(
            1000.,
            700.,
            crate::shellkit::TextSize::default(),
            InputClass::default(),
        ),
    };
    app.world_mut().resource_mut::<Page>().open("Laurel#1234");
    app.world_mut().resource_mut::<Page>().refresh = false;
    sheet_body(&mut app.world_mut().commands(), kit, "Laurel#1234", None);
    app.world_mut().flush();
    let mut controls = app.world_mut().query::<(Entity, &Action)>();
    let refresh = controls
        .iter(app.world())
        .find(|(_, a)| matches!(a, Action::Refresh))
        .unwrap()
        .0;
    let close = controls
        .iter(app.world())
        .find(|(_, a)| matches!(a, Action::Close))
        .unwrap()
        .0;
    testing::click(&mut app, refresh);
    assert!(app.world().resource::<Page>().refresh);
    testing::click(&mut app, close);
    assert!(!app.world().resource::<Page>().visible());
}
