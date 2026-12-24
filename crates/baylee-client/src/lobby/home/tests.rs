//! What the home draws, measured with the shipped faces and without a window.

mod hand;

use super::words::{Face, Ruler, fitted, height, lines};
use super::{Fit, slips};
use crate::hud::UiFonts;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::home::{
    Area, Left, News, Page, Place, Says, Stand, Tasks, Thing, View, What, Why, step,
};
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

/// The windows the design names.
const WINDOWS: [(f32, f32); 6] = [
    (1180.0, 680.0),
    (1280.0, 720.0),
    (1600.0, 1200.0),
    (1920.0, 1080.0),
    (2560.0, 1080.0),
    (3840.0, 2160.0),
];

fn fit(window: (f32, f32)) -> Fit {
    Fit::of(window, window).expect("a window the home covers")
}

/// Everything the table can say at once, the longest of each.
fn full(tasks: Tasks, news: News) -> Says {
    Says {
        stands: [Stand::Open; 6],
        kinds: [Stand::Open; 3],
        back: None,
        tables: 99,
        tasks: Some(tasks),
        page: Some(Page {
            name: "Aldermann Nine".into(),
            rank: Some("Grandmaster · 2612".into()),
            news: Some(news),
            ..Page::default()
        }),
    }
}

/// Every language's names and lines stand on their plates whole, at the
/// smallest windows and at the largest: no name is cut, none is wider than
/// its plate, and no two lines are higher than theirs together.
#[test]
fn every_language_fits_its_plates() {
    let (mut app, own) = crate::face::testing::layout_app();
    let mut wrong = Vec::new();
    for lang in Lang::SUPPORTED {
        crate::face::testing::speak(&mut app, lang);
        let fonts = own.clone();
        let found = app
            .world_mut()
            .run_system_once(move |mut ruler: Ruler| {
                let mut wrong = Vec::new();
                for (tasks, news) in [
                    (Tasks::New(Left::Hours(23)), News::Game),
                    (Tasks::Week(Left::Days(6)), News::Draft),
                    (Tasks::Done, News::Table),
                    (Tasks::Done, News::SignIn),
                    (Tasks::Done, News::Version("0.5.0".into())),
                ] {
                    let says = full(tasks, news);
                    for window in WINDOWS {
                        wrong.extend(misfits(&mut ruler, &fonts, &says, lang, window));
                    }
                }
                wrong
            })
            .expect("the ruler's resources");
        wrong.extend(found);
    }
    wrong.sort();
    wrong.dedup();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// What does not fit its plate in this window.
fn misfits(
    ruler: &mut Ruler,
    fonts: &UiFonts,
    says: &Says,
    lang: Lang,
    window: (f32, f32),
) -> Vec<String> {
    let fit = fit(window);
    let mut wrong = Vec::new();
    for place in Thing::ALL {
        for carrier in place.carriers() {
            let want = lines(says, place, carrier.what, lang);
            assert!(!want.is_empty(), "{place:?} says nothing");
            let (set, sizes) =
                fitted(ruler, fonts, &fit, carrier, &want).expect("the faces are read");
            let area = fit.area(carrier.area);
            let mut down = 0.0;
            for ((line, size), want) in set.iter().zip(&sizes).zip(&want) {
                let text = &want.parts.last().expect("words").text;
                let wide = ruler.line(line, fonts).expect("measured") * size;
                down += (line.above + height(line)) * size;
                if line.parts != want.parts {
                    wrong.push(format!("{lang:?} {window:?} {place:?}: “{text}” is cut"));
                } else if wide > area.width() + 0.1 {
                    wrong.push(format!(
                        "{lang:?} {window:?} {place:?}: “{text}” is {wide:.0} of {:.0} wide",
                        area.width()
                    ));
                }
            }
            if down > area.height() + 0.1 {
                wrong.push(format!(
                    "{lang:?} {window:?} {place:?}: {down:.0} of {:.0} high",
                    area.height()
                ));
            }
        }
    }
    wrong
}

/// A name too long for the page is cut and says so; a short one is not.
#[test]
fn only_a_long_name_is_cut() {
    let (mut app, fonts) = crate::face::testing::layout_app();
    app.update();
    app.world_mut()
        .run_system_once(move |mut ruler: Ruler| {
            let fit = fit((1280.0, 720.0));
            let carrier = Place::Profile
                .carriers()
                .iter()
                .find(|c| c.what == What::Who)
                .expect("the page");
            let mut name = |name: &str| {
                let says = Says {
                    stands: [Stand::Open; 6],
                    page: Some(Page {
                        name: name.into(),
                        ..Page::default()
                    }),
                    ..Says::default()
                };
                let want = lines(&says, Thing::Place(Place::Profile), What::Who, Lang::En);
                let (set, sizes) = fitted(&mut ruler, &fonts, &fit, carrier, &want).expect("read");
                (set[0].parts[0].text.clone(), sizes[0])
            };
            assert_eq!(name("Wanderer").0, "Wanderer");
            let (long, size) = name("The Wanderer of the Endless Moors");
            assert!(long.starts_with("The Wanderer") && long.ends_with('\u{2026}'));
            assert!((size - carrier.least).abs() < f32::EPSILON);
            assert!(name("Wanderer").1 > carrier.least);
        })
        .expect("the ruler's resources");
}

/// Every slip of paper lies on its table, in every language and window: in
/// the window, below the table's rim, and on nobody.
#[test]
fn every_slip_lies_on_the_table() {
    let (mut app, own) = crate::face::testing::layout_app();
    let mut wrong = Vec::new();
    for lang in Lang::SUPPORTED {
        crate::face::testing::speak(&mut app, lang);
        let fonts = own.clone();
        let found = app
            .world_mut()
            .run_system_once(move |mut ruler: Ruler| {
                let mut wrong = Vec::new();
                let stands = [
                    Stand::Open,
                    Stand::Closed,
                    Stand::Barred(Why::SignIn),
                    Stand::Barred(Why::Unreachable),
                    Stand::Barred(Why::Asking),
                    Stand::Barred(Why::NoHost),
                ];
                for (place, stand) in Thing::ALL
                    .into_iter()
                    .flat_map(|p| stands.map(|stand| (p, stand)))
                {
                    let says = Says {
                        stands: [stand; 6],
                        kinds: [stand; 3],
                        back: Some(Phrase::HomeTableWaits),
                        tables: 99,
                        ..Says::default()
                    };
                    // Only a game wants a host for it.
                    let game = place.view() == View::Close || place == Thing::Place(Place::Play);
                    if stand == Stand::Barred(Why::NoHost) && !game {
                        continue;
                    }
                    let rim = match place.view() {
                        View::Home => TABLE,
                        View::Close => step::ROOM_ENDS,
                        // An open book has no slips.
                        View::Book => continue,
                    };
                    let (Some(text), Some(at)) = (says.note(place, lang), place.slip()) else {
                        continue;
                    };
                    let wide = ruler
                        .width(&text, Face::Slant, &fonts)
                        .expect("the face is read");
                    for window in WINDOWS {
                        let fit = fit(window);
                        let (x, y) = slips::middle(&fit, at);
                        let (across, down) = slips::reach(&fit, wide);
                        let x = x + slips::aside(&fit, x, across * 2.0);
                        let on = fit.on_the_master(Area::of(
                            x - across,
                            y - down,
                            x + across,
                            y + down,
                        ));
                        let seen = fit.on_the_master(Area::of(0.0, 0.0, fit.window.0, fit.window.1));
                        if on.y0 < rim
                            || on.y1 > seen.y1
                            || on.x0 < seen.x0
                            || on.x1 > seen.x1
                        {
                            wrong.push(format!(
                                "{lang:?} {window:?} {place:?} “{text}”: {:.1} {:.1} to {:.1} {:.1}",
                                on.x0, on.y0, on.x1, on.y1
                            ));
                        }
                    }
                }
                wrong
            })
            .expect("the ruler's resources");
        wrong.extend(found);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Below this no figure stands before the table (`figure-mask.svg`): the
/// dwarf's coat reaches furthest down, to 78.3 per cent.
const TABLE: f32 = 78.3;

/// Every plate with raised letters keeps its highlights off them, and a
/// blank one keeps its shine.
#[test]
fn every_plate_with_letters_is_known_to_the_shader() {
    use super::scene::{PLATES, plates};
    use baylee_client_core::lobby::home::Material;

    let brass = |place: Thing| {
        place
            .carriers()
            .iter()
            .filter(|c| c.material == Material::Brass)
            .count()
    };
    let mut says = Says {
        stands: [Stand::Open; 6],
        kinds: [Stand::Open; 3],
        ..Says::default()
    };
    let known = |says: &Says, view: View| {
        let (plates, _) = plates(says, view);
        plates.iter().filter(|p| p.z > 0.0).count()
    };
    for view in [View::Home, View::Close] {
        let here = Thing::ALL.into_iter().filter(|t| t.view() == view);
        assert_eq!(here.map(brass).sum::<usize>(), PLATES, "{view:?}");
        assert_eq!(known(&says, view), PLATES, "{view:?}");
    }
    says.stands[Place::Tower as usize] = Stand::Missing;
    assert_eq!(known(&says, View::Home), PLATES - 1);
    assert_eq!(known(&says, View::Close), PLATES);
}

/// The shader is WGSL once its imports are taken in, and its list of lights
/// is as long as ours.
#[test]
fn the_scene_shader_compiles() {
    let painting = include_str!("painting.wesl");
    let source = include_str!("scene.wesl");
    assert!(source.contains(&format!("const LIGHTS: i32 = {};", super::scene::LIGHTS)));
    assert!(source.contains(&format!("const PLATES: i32 = {};", super::scene::PLATES)));
    for list in ["plates", "turns"] {
        let declared = format!("{list}: array<vec4<f32>, {}>", super::scene::PLATES);
        assert!(source.contains(&declared), "{declared}");
    }
    let prelude = "struct UiVertexOutput { @location(0) uv: vec2<f32>, \
        @builtin(position) position: vec4<f32> };\n\
        struct Globals { time: f32 };\n";
    let signs = include_str!("../../../../baylee-client-table/src/shaders/emblem.wesl");
    crate::cardmat::testing::check_wgsl(include_str!("face.wesl"), &format!("{prelude}{signs}"));
    let prelude = format!("{prelude}{painting}");
    crate::cardmat::testing::check_wgsl(source, &prelude);

    // The things that lift off the table are drawn with the same light.
    let table = include_str!("table.wesl");
    let layers = baylee_client_core::lobby::home::Layer::ALL.len();
    for (name, many) in [
        ("LIGHTS", super::scene::LIGHTS),
        ("PLATES", super::scene::PLATES),
        ("LAYERS", layers),
    ] {
        assert!(table.contains(&format!("const {name}: i32 = {many};")));
    }
    assert!(table.contains(&format!("layers: array<Layer, {layers}>")));
    crate::cardmat::testing::check_wgsl(table, &prelude);
}

/// The beam's chips are the ones the home's order of stops has, and an arrow
/// along them never leaves the beam or stops on a chip that is not there.
#[test]
fn the_beam_is_walked_from_end_to_end() {
    use super::beam::ORDER;
    use super::places::from_the_beam;
    use baylee_client_core::lobby::home::Step;

    let step = crate::lobby::orders::STEP.stops;
    for id in super::beam::STEP_ORDER {
        assert!(
            step.contains(&id),
            "{id} is on the step's beam and is no stop"
        );
    }
    let home = crate::lobby::orders::HOME.stops;
    for id in ORDER {
        assert!(home.contains(&id), "{id} is no stop of the home");
    }
    for id in home {
        let place = Place::ALL.iter().any(|place| place.id() == *id);
        assert!(place != ORDER.contains(id), "{id} is on neither or on both");
    }

    // Nothing waits, there is no season, and the platform cannot be quit.
    let missing = ["return", "advent", "quit"];
    let has = |id: &str| !missing.contains(&id);
    let everything = |_| true;
    let mut at = "baylee";
    let mut walked = vec![at];
    while let Some(next) = from_the_beam(at, Step::Right, has, everything) {
        at = next;
        walked.push(at);
    }
    let there: Vec<_> = ORDER.into_iter().filter(|id| has(id)).collect();
    assert_eq!(walked, there);
    assert_eq!(
        from_the_beam("gateway", Step::Left, has, everything),
        Some("replays")
    );
    assert_eq!(from_the_beam("baylee", Step::Left, has, everything), None);

    let down = |at, tower: bool| {
        from_the_beam(at, Step::Down, has, |place| tower || place != Place::Tower)
    };
    assert_eq!(down("decks", true), Some(Place::Play.id()));
    assert_eq!(down("bell", true), Some(Place::Tower.id()));
    assert_eq!(down("bell", false), Some(Place::Tasks.id()));
}

/// The film lies in the picture exactly where the still was taken from, in
/// every window: both are placed by one rule, and the camera moves the stage
/// that holds them both.
#[test]
fn the_film_and_the_picture_cannot_part() {
    use baylee_client_core::lobby::home::FILM;
    for window in WINDOWS {
        let fit = fit(window);
        let master = super::scene::master_in(&fit);
        let film = fit.area(FILM);
        let share = |x: f32, from: f32, over: f32, whole: f32| (x / whole - from) / over * 100.0;
        for (got, want) in [
            (share(film.x0, master.x, master.z, fit.window.0), FILM.x0),
            (share(film.x1, master.x, master.z, fit.window.0), FILM.x1),
            (share(film.y0, master.y, master.w, fit.window.1), FILM.y0),
            (share(film.y1, master.y, master.w, fit.window.1), FILM.y1),
        ] {
            assert!((got - want).abs() < 0.01, "{window:?}: {got} is not {want}");
        }
    }
}
