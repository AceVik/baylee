//! The sheet laid out: every choice on it can be read and reached, on a small
//! desktop window and on a phone, in the languages with the longest words.
use super::*;
use crate::shellkit::{InputClass, Platform, ShellMetrics, TextSize, Viewport};
use baylee_cardtext::ListRow;
use baylee_client_core::Lang;

fn state(lang: Lang, taps: &[RulesTap]) -> LobbyState {
    let mut state = LobbyState::default();
    state.lobby.set_lang(lang);
    state.lobby.apply(client_core::lobby::LobbyEvent::LoggedIn {
        token: "local-test".into(),
        username: None,
    });
    let own = |id: &str, name: &str, format: &str| ListRow {
        id: id.into(),
        name: name.into(),
        format: format.into(),
        mine: true,
        ..ListRow::default()
    };
    let lists = vec![
        own("h", "House rules of the Thursday round", "freeform"),
        own("m", "No rings", "modern"),
    ];
    state.lobby.builder_mut().set_lists(lists, lang);
    state.play.sheet = Some((TableDraft::default(), false));
    state.lists_sheet = true;
    for tap in taps {
        press(&mut state, *tap);
    }
    state
}

fn phone(width: f32, height: f32) -> Viewport {
    Viewport {
        width,
        height,
        platform: Platform::Mobile,
        input: InputClass::Touch,
    }
}

/// The place of a format on the sheet.
fn place(state: &LobbyState, key: &str) -> usize {
    let draft = draft(state).expect("a draft");
    let formats = offered(state, draft);
    formats.iter().position(|one| one == key).expect("offered")
}

fn rect(world: &World, entity: Entity) -> Rect {
    let node = world.get::<ComputedNode>(entity).expect("laid out");
    let at = world.get::<UiGlobalTransform>(entity).expect("placed");
    let scale = node.inverse_scale_factor();
    Rect::from_center_size(at.translation * scale, node.size() * scale)
}

#[test]
fn every_choice_stands_inside_the_sheet_and_beside_the_others() {
    for lang in [Lang::En, Lang::De, Lang::Ru, Lang::Ja] {
        for view in [
            Viewport::desktop(1280., 720.),
            phone(390., 844.),
            phone(844., 390.),
        ] {
            let (width, height) = (view.width, view.height);
            let mut state = state(lang, &[RulesTap::Strict(true)]);
            for key in ["modern", "commander"] {
                let at = place(&state, key);
                press(&mut state, RulesTap::Format(at));
            }
            let (mut app, fonts) = crate::face::testing::layout_app();
            let kit = Kit {
                fonts: &fonts,
                m: ShellMetrics::of(view, TextSize::M),
                language: lang,
            };
            let mut commands = app.world_mut().commands();
            let root = commands
                .spawn(Node {
                    width: px_fixed(width),
                    height: px_fixed(height),
                    ..default()
                })
                .id();
            sheet(&mut commands, root, &state, kit, &Scrolled::default());
            app.world_mut().flush();
            for _ in 0..3 {
                app.update();
            }
            let mut query = app.world_mut().query::<(Entity, &Press)>();
            let drawn: Vec<(Press, Rect)> = query
                .iter(app.world())
                .filter(|(_, press)| matches!(press, Press::Room(RoomPress::Rules(_))))
                .map(|(entity, press)| (*press, rect(app.world(), entity)))
                .collect();
            let case = format!("{lang:?} {width}x{height}");
            // Two formats of their own, each with the three of every format and
            // the lists that fit it: a modern one stands at Modern alone.
            let own = |at: usize| {
                let of = |press: &Press| {
                    matches!(press, Press::Room(RoomPress::Rules(RulesTap::Bans(Some(n), _)))
                        if *n == at)
                };
                drawn.iter().filter(|(press, _)| of(press)).count()
            };
            assert_eq!((own(0), own(1)), (5, 4), "{case}");
            for (at, (press, one)) in drawn.iter().enumerate() {
                assert!(
                    one.min.x >= 0. && one.max.x <= width && one.width() > 8.,
                    "{case}: {press:?} at {one:?}"
                );
                for (other, two) in &drawn[at + 1..] {
                    let shared = one.intersect(*two);
                    assert!(
                        shared.width() <= 1. || shared.height() <= 1.,
                        "{case}: {press:?} lies on {other:?}"
                    );
                }
            }
            let mut query = app.world_mut().query::<(Entity, &Press, Has<Children>)>();
            let close = query
                .iter(app.world())
                .filter(|(_, press, _)| **press == Press::Room(RoomPress::CloseLists))
                .map(|(entity, ..)| rect(app.world(), entity))
                .min_by(|one, two| one.width().total_cmp(&two.width()))
                .expect("a way out");
            assert!(
                close.max.y <= height + 0.5 && close.min.y >= 0.,
                "{case}: the way out is at {close:?}"
            );
        }
    }
}

#[test]
fn a_press_writes_into_the_draft_it_stands_over() {
    let mut state = state(Lang::En, &[]);
    let modern = place(&state, "modern");
    press(&mut state, RulesTap::Format(modern));
    press(&mut state, RulesTap::Bans(None, BansChoice::List(0)));
    let draft = &state.play.sheet.as_ref().expect("the sheet").0;
    assert_eq!(draft.rules.formats[0].format, "modern");
    assert_eq!(draft.rules.list_id.as_deref(), Some("h"));
    assert!(!draft.rules.strict, "a table begins with a warning");
    assert!(state.rules_draft.is_none(), "no room has a draft");
    let line = state.lobby.draft_rules_line(draft);
    assert_eq!(
        line,
        "Modern · Ban list: House rules of the Thursday round · Only a warning"
    );
}

#[test]
fn a_rooms_sheet_is_gone_with_the_room() {
    let mut state = state(Lang::En, &[]);
    state.play.sheet = None;
    state.rules_draft = Some(TableDraft::default());
    assert!(draft(&state).is_none(), "this player sits at no room");
}
