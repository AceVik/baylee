use super::*;
use bevy::ecs::world::CommandQueue;

#[test]
fn only_android_is_a_test_version() {
    assert!(marked("android"));
    for os in ["macos", "windows", "linux", "ios", ""] {
        assert!(!marked(os), "{os}");
    }
    // And this desktop draws no chip.
    let mut world = World::new();
    world.init_resource::<UiFonts>();
    let fonts = world.remove_resource::<UiFonts>().unwrap();
    let mut queue = CommandQueue::default();
    let kit = Kit {
        fonts: &fonts,
        m: metrics(),
        language: Lang::En,
    };
    assert!(badge(&mut Commands::new(&mut queue, &world), kit, Lang::En).is_none());
}

fn metrics() -> ShellMetrics {
    crate::update::overlay_metrics(None, None, None, None)
}

/// Once for every installed version: an answer holds until the version
/// changes, and a file nobody can read counts as no answer.
#[test]
fn the_first_start_notice_comes_once_for_every_version() {
    let answered = serde_json::to_string(&Seen {
        version: "0.4.4-beta.o1".into(),
    })
    .unwrap();
    assert!(unseen(None, "0.4.4-beta.o1"));
    assert!(unseen(Some("not json"), "0.4.4-beta.o1"));
    assert!(!unseen(Some(&answered), "0.4.4-beta.o1"));
    assert!(unseen(Some(&answered), "0.4.4-beta.o2"));
}

fn app(open: Open) -> App {
    let mut app = App::new();
    app.init_resource::<UiFonts>()
        .insert_resource(open)
        .add_message::<PointerClick>()
        .add_message::<Activated>()
        .add_systems(Update, (press, show).chain());
    app
}

fn tap(app: &mut App, entity: Entity) {
    app.world_mut().write_message(Activated {
        entity,
        stop: crate::shellkit::focus::Stop::new("test", "test"),
        by_key: true,
    });
    app.update();
}

fn words(app: &mut App) -> Vec<String> {
    let mut all = app.world_mut().query::<&Text>();
    all.iter(app.world()).map(|text| text.0.clone()).collect()
}

fn part(app: &mut App, does: Does) -> Entity {
    let mut parts = app.world_mut().query::<(Entity, &Does)>();
    parts
        .iter(app.world())
        .find(|(_, found)| **found == does)
        .unwrap()
        .0
}

#[test]
fn the_notice_stays_until_its_button_is_pressed() {
    let mut app = app(Open::Warning);
    app.update();
    let notice = Phrase::TestVersionNotice.text(Lang::En);
    assert!(words(&mut app).iter().any(|text| text == notice));
    // A tap beside it does not answer it.
    let beside = app.world_mut().spawn(Does::Close).id();
    tap(&mut app, beside);
    assert_eq!(*app.world().resource::<Open>(), Open::Warning);
    let confirm = part(&mut app, Does::Confirm);
    tap(&mut app, confirm);
    assert_eq!(*app.world().resource::<Open>(), Open::Nothing);
    assert!(words(&mut app).is_empty());
}

#[test]
fn a_tap_on_the_chip_explains_it_and_the_next_tap_closes_that() {
    let mut app = app(Open::Nothing);
    let chip = app.world_mut().spawn(TestBadge).id();
    tap(&mut app, chip);
    let notice = Phrase::TestVersionNotice.text(Lang::En);
    assert!(words(&mut app).iter().any(|text| text == notice));
    let close = part(&mut app, Does::Close);
    tap(&mut app, close);
    assert!(words(&mut app).is_empty());
    // So does the back button, which is Escape here.
    tap(&mut app, chip);
    assert!(!words(&mut app).is_empty());
    let mut keys = ButtonInput::<KeyCode>::default();
    keys.press(KeyCode::Escape);
    app.insert_resource(keys);
    app.update();
    assert!(words(&mut app).is_empty());
}

#[test]
fn the_explanation_hangs_from_the_chip_and_stays_on_the_screen() {
    let screen = Vec2::new(900.0, 400.0);
    let size = Vec2::new(420.0, 120.0);
    let chip = |x: f32, y: f32| Rect::from_center_size(Vec2::new(x, y), Vec2::new(60.0, 40.0));
    assert_eq!(
        under(chip(450.0, 30.0), size, screen),
        Vec2::new(240.0, 58.0)
    );
    assert_eq!(under(chip(880.0, 30.0), size, screen).x, 472.0);
    assert_eq!(under(chip(10.0, 30.0), size, screen).x, 8.0);
    // At the lower edge it stands over the chip.
    assert_eq!(under(chip(450.0, 370.0), size, screen).y, 222.0);
}

/// Every language the client ships says it, and none of them in English.
#[test]
fn every_language_says_what_a_test_version_is() {
    for lang in Lang::ALL {
        for phrase in [
            Phrase::TestVersionTitle,
            Phrase::TestVersionNotice,
            Phrase::UpdateWhyPhone,
            Phrase::RefusalUpdatePhone,
        ] {
            let said = phrase.text(lang);
            assert!(!said.is_empty());
            assert!(
                lang == Lang::En || said != phrase.text(Lang::En),
                "{lang:?}: {said}"
            );
        }
        assert!(!Phrase::TestVersionBadge.text(lang).is_empty());
    }
}
