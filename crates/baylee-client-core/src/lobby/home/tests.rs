use super::*;
use crate::i18n::Lang;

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

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.02
}

/// A figure of the painting, in per cent of the master.
type Figure = (String, Vec<(f32, f32)>);

/// The figure mask, as it is kept beside the picture.
fn figures() -> Vec<Figure> {
    let svg = include_str!("../../../../../art/baylee/lobby/figure-mask.svg");
    let figures: Vec<Figure> = svg
        .split("<polygon ")
        .skip(1)
        .map(|part| {
            let read = |key: &str| {
                let rest = part.split_once(&format!("{key}=\"")).expect(key).1;
                rest.split_once('"').expect(key).0
            };
            let points = read("points")
                .split_whitespace()
                .map(|p| {
                    let (x, y) = p.split_once(',').expect("x,y");
                    (x.parse().expect("x"), y.parse().expect("y"))
                })
                .collect();
            (read("id").to_owned(), points)
        })
        .collect();
    assert_eq!(figures.len(), 15, "the mask lost a figure");
    figures
}

fn inside((x, y): (f32, f32), figure: &[(f32, f32)]) -> bool {
    let mut within = false;
    let mut before = figure[figure.len() - 1];
    for &at in figure {
        if (at.1 > y) != (before.1 > y)
            && x < (before.0 - at.0) * (y - at.1) / (before.1 - at.1) + at.0
        {
            within = !within;
        }
        before = at;
    }
    within
}

/// The figure one of our quads lies on, if any. Both shapes are sampled: the
/// quad's area, and the figure's corners inside the quad.
fn on_a_figure(quad: [(f32, f32); 4], figures: &[Figure]) -> Option<&str> {
    const N: u8 = 40;
    let at = |s: f32, t: f32| {
        let top = (
            quad[0].0 + (quad[1].0 - quad[0].0) * s,
            quad[0].1 + (quad[1].1 - quad[0].1) * s,
        );
        let foot = (
            quad[3].0 + (quad[2].0 - quad[3].0) * s,
            quad[3].1 + (quad[2].1 - quad[3].1) * s,
        );
        (top.0 + (foot.0 - top.0) * t, top.1 + (foot.1 - top.1) * t)
    };
    figures
        .iter()
        .find(|(_, figure)| {
            (0..=N).any(|i| {
                (0..=N).any(|j| {
                    inside(
                        at(f32::from(i) / f32::from(N), f32::from(j) / f32::from(N)),
                        figure,
                    )
                })
            }) || figure.iter().any(|p| inside(*p, &quad))
        })
        .map(|(id, _)| id.as_str())
}

fn corners(a: Area) -> [(f32, f32); 4] {
    [(a.x0, a.y0), (a.x1, a.y0), (a.x1, a.y1), (a.x0, a.y1)]
}

#[test]
fn the_home_covers_the_windows_it_was_painted_for() {
    for window in WINDOWS {
        assert!(Fit::of(window, window).is_some(), "{window:?}");
    }
    for window in [
        (1179.0, 680.0),
        (1180.0, 679.0),
        (1280.0, 1024.0),
        (844.0, 390.0),
        (0.0, 0.0),
        (f32::NAN, 720.0),
    ] {
        assert!(Fit::of(window, window).is_none(), "{window:?}");
    }
}

#[test]
fn the_picture_and_its_film_lie_where_the_design_says() {
    let full = fit((1920.0, 1080.0));
    assert_eq!(full.master, Area::of(0.0, 0.0, 1920.0, 1080.0));
    let film = full.area(FILM);
    assert!(near(film.x0, 268.8) && near(film.y0, 0.0));
    assert!(near(film.width(), 1382.4) && near(film.height(), 777.6));
    assert!(!full.wide() && near(full.beam, 52.0));

    // 4:3 crops the sides to 12.5 and 87.5 per cent.
    let tall = fit((1600.0, 1200.0));
    let seen = tall.on_the_master(Area::of(0.0, 0.0, 1600.0, 1200.0));
    assert!(near(seen.x0, 12.5) && near(seen.x1, 87.5));
    assert!(near(seen.y0, 0.0) && near(seen.y1, 100.0));

    // Wider than the picture: it keeps the window's height, in the middle,
    // and the wings reach 21:9.
    let wide = fit((2560.0, 1080.0));
    assert!(wide.wide());
    assert!(near(wide.master.x0, 320.0) && near(wide.master.width(), 1920.0));
    let with_wings = (MASTER.0 + 2.0 * WING.0) / MASTER.1;
    assert!(near(with_wings, 21.0 / 9.0));

    // The film keeps the painting's shape at every size.
    for window in WINDOWS {
        let film = fit(window).area(FILM);
        assert!(near(film.width() / film.height(), 16.0 / 9.0), "{window:?}");
    }
}

/// A small desktop window lays its interface out on a larger canvas and
/// shrinks the whole of it: the window decides whether the home is drawn,
/// the canvas how large.
#[test]
fn a_shrunk_canvas_is_measured_in_its_own_units() {
    let scale = 1180.0 / 1280.0;
    let space = (1280.0, 680.0 / scale);
    let shrunk = Fit::of((1180.0, 680.0), space).expect("covered");
    let plain = fit((1180.0, 680.0));
    assert!(near(shrunk.master.x0 * scale, plain.master.x0));
    assert!(near(shrunk.u * scale, plain.u));
    assert!(Fit::of((1179.0, 663.0), (1280.0, 720.0)).is_none());
}

/// The numbers here and the ones kept beside the picture are the same.
#[test]
fn the_places_are_the_ones_measured_on_the_picture() {
    let json: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../art/baylee/lobby/places.json"))
            .expect("places.json");
    let same = |value: &serde_json::Value, ours: &[f32], what: &str| {
        let theirs: Vec<f64> = value
            .as_array()
            .unwrap_or_else(|| panic!("{what}"))
            .iter()
            .map(|v| v.as_f64().expect("a number"))
            .collect();
        assert_eq!(theirs.len(), ours.len(), "{what}");
        for (a, b) in theirs.iter().zip(ours) {
            assert!((a - f64::from(*b)).abs() < 1e-4, "{what}: {a} is not {b}");
        }
    };
    let area = |a: Area| [a.x0, a.y0, a.x1, a.y1];
    let light = |e: Ellipse| [e.x, e.y, e.w, e.h];
    same(&json["master"]["film"], &area(FILM), "film");
    for place in Place::ALL {
        let key = match place {
            Place::Play => "play",
            Place::Ranked => "ranked",
            Place::Adventure => "adventure",
            Place::Profile => "profile",
            Place::Tower => "tower",
            Place::Tasks => "daily",
        };
        let theirs = &json["places"][key];
        same(&theirs["box"], &area(place.boxes()[0]), key);
        match place.boxes().get(1) {
            Some(second) => same(&theirs["box2"], &area(*second), key),
            None => assert!(theirs["box2"].is_null(), "{key}"),
        }
        same(&theirs["lit"], &light(place.light()), key);
        // The design leaves the slips of Ranked and Challenges open.
        if let (Some((x, y)), false) = (place.slip(), theirs["slip"].is_null()) {
            same(&theirs["slip"], &[x, y], key);
        } else {
            assert!(theirs["slip"].is_null(), "{key}");
        }
        let carriers = theirs["carriers"].as_array().expect("carriers");
        // The portrait is measured as an oval, below.
        let ours: Vec<_> = place
            .carriers()
            .iter()
            .filter(|c| c.what != What::Portrait)
            .collect();
        assert_eq!(carriers.len(), ours.len(), "{key}");
        for (theirs, ours) in carriers.iter().zip(ours) {
            same(&theirs["box"], &area(ours.area), key);
            for (field, value) in [
                ("rot", ours.tilt.turn),
                ("skew_x", ours.tilt.along_x),
                ("skew_y", ours.tilt.along_y),
                ("size", ours.size),
                ("min", ours.least),
            ] {
                let theirs = theirs[field].as_f64().expect(field);
                assert!((theirs - f64::from(value)).abs() < 1e-4, "{key} {field}");
            }
            let material = match ours.material {
                Material::Brass => "brass",
                Material::Ink => "ink",
            };
            assert_eq!(theirs["material"], material, "{key}");
        }
    }
    same(&json["lantern"]["lit"], &light(LANTERN), "lantern");
    same(&json["lantern"]["flame"], &[FLAME.0, FLAME.1], "flame");
    same(&json["sand_glow"]["lit"], &light(SAND), "sand");
    same(&json["cards_breath"]["lit"], &light(CARDS_BREATH), "cards");
    let tower = &json["places"]["tower"]["open_light"];
    same(tower, &light(TOWER_LIGHT), "tower light");
    let portrait = &json["places"]["profile"]["portrait"];
    same(&portrait["centre"], &[PORTRAIT.x, PORTRAIT.y], "portrait");
    let letters = Place::Profile
        .carriers()
        .iter()
        .find(|c| c.what == What::Portrait)
        .expect("the letters in the oval");
    let (x, y) = letters.area.centre();
    assert!(near(x, PORTRAIT.x) && near(y, PORTRAIT.y));
    let (across, down) = (
        letters.area.width() / PORTRAIT.w,
        letters.area.height() / PORTRAIT.h,
    );
    assert!(across.hypot(down) <= 1.0, "they leave the oval");
}

/// Two nested nodes draw the design's matrix, at every carrier: the turn
/// alone where nothing is sheared, and the shear where something is.
#[test]
fn a_tilt_is_drawn_exactly_by_two_nodes() {
    let mut sheared = 0;
    for place in Place::ALL {
        for carrier in place.carriers() {
            let want = carrier.tilt.matrix();
            let got = carrier.tilt.plane().matrix();
            for (want, got) in want.iter().flatten().zip(got.iter().flatten()) {
                assert!((want - got).abs() < 1e-5, "{place:?}: {want} is not {got}");
            }
            let plane = carrier.tilt.plane();
            if (plane.stretch.0 - plane.stretch.1).abs() > 0.01 {
                sheared += 1;
            }
        }
    }
    assert_eq!(sheared, 3, "the card, the book's page and the plaque");
    // The matrix itself: 15° along y drops the plaque's right end.
    let [[a, b], [c, d]] = Tilt {
        turn: 0.0,
        along_x: 0.0,
        along_y: 15.0,
    }
    .matrix();
    assert!(near(a, 1.0) && near(b, 0.0) && near(c, 0.267_949) && near(d, 1.0));
}

/// Nothing of ours lies on a figure: not a hit area, and not a plate as it
/// is tilted. The top line ends above the highest head.
#[test]
fn nothing_touches_a_figure() {
    let figures = figures();
    for window in WINDOWS {
        let fit = fit(window);
        for place in Place::ALL {
            for area in place.boxes() {
                assert_eq!(
                    on_a_figure(corners(*area), &figures),
                    None,
                    "{place:?} at {window:?}"
                );
            }
            for carrier in place.carriers() {
                let area = fit.area(carrier.area);
                let quad = carrier
                    .tilt
                    .corners(area.centre(), (area.width(), area.height()))
                    .map(|(x, y)| {
                        let at = fit.on_the_master(Area::of(x, y, x, y));
                        (at.x0, at.y0)
                    });
                assert_eq!(
                    on_a_figure(quad, &figures),
                    None,
                    "{:?} of {place:?} at {window:?}",
                    carrier.what
                );
            }
        }
        let beam = fit.on_the_master(Area::of(0.0, 0.0, fit.window.0, fit.beam));
        assert_eq!(on_a_figure(corners(beam), &figures), None, "{window:?}");
        assert!(beam.y1 <= 6.2, "the beam ends at {} per cent", beam.y1);
    }
    // The check itself sees a figure where there is one.
    let over_the_dwarf = corners(Area::of(30.0, 50.0, 40.0, 60.0));
    assert_eq!(on_a_figure(over_the_dwarf, &figures), Some("dwarf"));
}

/// Where two places' rectangles meet, the thing in front answers.
#[test]
fn the_front_thing_wins_where_two_meet() {
    let order = Place::BACK_TO_FRONT;
    let at = |p: Place| order.iter().position(|o| *o == p).expect("in the order");
    assert!(at(Place::Ranked) > at(Place::Adventure));
    assert!(at(Place::Profile) > at(Place::Ranked));
    let mut meeting = Vec::new();
    for (i, a) in Place::ALL.iter().enumerate() {
        for b in &Place::ALL[i + 1..] {
            let meet = a.boxes().iter().any(|p| {
                b.boxes()
                    .iter()
                    .any(|q| p.x0 < q.x1 && q.x0 < p.x1 && p.y0 < q.y1 && q.y0 < p.y1)
            });
            if meet {
                meeting.push((*a, *b));
            }
        }
    }
    assert_eq!(
        meeting,
        [
            (Place::Ranked, Place::Adventure),
            (Place::Ranked, Place::Profile),
        ],
        "only these may overlap"
    );
}

#[test]
fn the_arrows_follow_the_table() {
    use Leads::{Beam, Nowhere, To};
    use Step::{Down, Left, Right, Up};
    let all = |_: Place| true;
    let table = [
        (
            Place::Play,
            [
                To(Place::Ranked),
                To(Place::Tower),
                Beam { bell: false },
                To(Place::Profile),
            ],
        ),
        (
            Place::Ranked,
            [
                To(Place::Adventure),
                To(Place::Play),
                Beam { bell: false },
                To(Place::Adventure),
            ],
        ),
        (
            Place::Adventure,
            [Nowhere, To(Place::Profile), To(Place::Ranked), Nowhere],
        ),
        (
            Place::Profile,
            [
                To(Place::Adventure),
                To(Place::Tasks),
                To(Place::Play),
                Nowhere,
            ],
        ),
        (
            Place::Tower,
            [
                To(Place::Play),
                To(Place::Tasks),
                Beam { bell: true },
                To(Place::Profile),
            ],
        ),
        (
            Place::Tasks,
            [To(Place::Tower), Nowhere, To(Place::Tower), Nowhere],
        ),
    ];
    for (place, leads) in table {
        for (step, want) in [Left, Right, Up, Down].into_iter().zip(leads) {
            assert_eq!(place.leads(step, all), want, "{place:?} {step:?}");
        }
    }
    // A table without a tower or a map: the arrows step over the gap.
    let bare = |p: Place| !matches!(p, Place::Tower | Place::Adventure);
    assert_eq!(Place::Play.leads(Right, bare), To(Place::Tasks));
    assert_eq!(Place::Tasks.leads(Left, bare), To(Place::Play));
    assert_eq!(Place::Tasks.leads(Up, bare), Beam { bell: true });
    assert_eq!(Place::Ranked.leads(Left, bare), Nowhere);
    assert_eq!(Place::Profile.leads(Left, bare), Nowhere);
}

#[test]
fn words_shrink_by_half_pixels_and_stop_at_their_least() {
    let (size, fits) = size_that_fits(20.0, 12.5, (5.0, 1.0), (80.0, 40.0));
    assert!(fits && near(size, 16.0));
    let (size, fits) = size_that_fits(20.0, 12.5, (5.0, 3.0), (200.0, 41.0));
    assert!(fits && near(size, 13.5));
    let (size, fits) = size_that_fits(20.0, 12.5, (10.0, 1.0), (80.0, 40.0));
    assert!(!fits && near(size, 12.5));
    let (size, fits) = size_that_fits(20.0, 12.5, (1.0, 1.0), (80.0, 40.0));
    assert!(fits && near(size, 20.0));
}

/// The focus' four marks stand at the outer corners of what the place's
/// rectangles cover together, and so inside them.
#[test]
fn the_marks_stand_at_the_outer_corners() {
    assert_eq!(
        Place::Play.corners(),
        [(45.6, 74.2), (66.4, 77.0), (66.4, 87.0), (45.6, 87.0)]
    );
    assert_eq!(
        Place::Tower.corners(),
        [(66.4, 72.8), (71.2, 72.8), (74.4, 93.6), (62.9, 93.6)]
    );
    assert_eq!(
        Place::Ranked.corners(),
        corners(Place::Ranked.boxes()[0]),
        "one rectangle has its own four"
    );
}

/// Without a server nobody can be said to wait or not to wait.
#[test]
fn play_counts_nobody_without_a_server() {
    let mut says = Says {
        stands: [Stand::Open; 6],
        kinds: [Stand::Open; 3],
        ..Says::default()
    };
    assert!(says.slip(Place::Play, Lang::En).is_some());
    says.kinds[step::Kind::Table as usize] = Stand::Barred(Why::Unreachable);
    assert_eq!(says.slip(Place::Play, Lang::En), None);
}

#[test]
fn a_place_says_why_it_cannot_be_entered() {
    let mut says = Says {
        stands: [Stand::Open; 6],
        ..Says::default()
    };
    let slip = |says: &Says, place| says.slip(place, Lang::En);
    assert_eq!(slip(&says, Place::Ranked), None, "open, and nothing to say");
    for (stand, words) in [
        (Stand::Barred(Why::SignIn), "Sign in first"),
        (Stand::Barred(Why::Unreachable), "Not reachable right now"),
        (Stand::Closed, "Closed right now"),
    ] {
        says.stands[Place::Tower as usize] = stand;
        assert_eq!(slip(&says, Place::Tower).as_deref(), Some(words));
        assert_eq!(stand.answers(), stand == Stand::Closed);
        assert!(stand.offered() && !stand.lights());
    }
    says.stands[Place::Tower as usize] = Stand::Missing;
    assert_eq!(slip(&says, Place::Tower), None, "an ornament says nothing");
    assert!(!Stand::Missing.offered() && !Stand::Missing.answers());
    assert_eq!(slip(&says, Place::Adventure).as_deref(), Some("Pre-Alpha"));
    assert_eq!(slip(&says, Place::Profile), None);
}

/// The folded card counts the open tables, and the slip says it in words.
#[test]
fn the_folded_card_counts_the_open_tables() {
    let says = |tables| Says {
        stands: [Stand::Open; 6],
        tables,
        ..Says::default()
    };
    for (tables, card, slip) in [
        (0, None, "No one is waiting"),
        (1, Some("1"), "1 table waiting"),
        (2, Some("2"), "2 tables waiting"),
        (99, Some("99"), "99 tables waiting"),
        (140, Some("99"), "140 tables waiting"),
    ] {
        assert_eq!(says(tables).card().as_deref(), card, "{tables}");
        let said = says(tables).slip(Place::Play, Lang::En);
        assert_eq!(said.as_deref(), Some(slip), "{tables}");
    }
    let german = |n| says(n).slip(Place::Play, Lang::De);
    assert_eq!(german(1).as_deref(), Some("1 Tisch wartet"));
    assert_eq!(german(2).as_deref(), Some("2 Tische warten"));
}

#[test]
fn a_task_says_how_long_it_stays_open() {
    const HOUR: i64 = 3600;
    assert_eq!(Left::until(0, 8 * HOUR + 1), Some(Left::Hours(9)));
    assert_eq!(Left::until(0, 1), Some(Left::Hours(1)));
    assert_eq!(Left::until(0, 24 * HOUR), Some(Left::Days(1)));
    assert_eq!(Left::until(0, 95 * HOUR), Some(Left::Days(3)));
    assert_eq!(Left::until(10, 10), None, "it is over");
    assert_eq!(Left::until(i64::MAX, i64::MIN), None);
    let new = Tasks::New(Left::Hours(9));
    assert_eq!(new.text(Lang::En), "new · 9 h");
    assert_eq!(new.text(Lang::De), "neu · 9 Std.");
    assert_eq!(Tasks::Week(Left::Days(3)).text(Lang::De), "Woche · 3 T.");
    assert_eq!(Tasks::Done.text(Lang::En), "done");
}

/// A movement turned round goes back from where it had got to.
#[test]
fn a_movement_never_jumps() {
    let mut at = Tween::at(0.0);
    assert!(at.done() && !at.pass(1.0));
    at.send(1.0, 0.2, Curve::Out);
    at.pass(0.05);
    let half = at.now();
    assert!(half > 0.4 && half < 0.8, "quick at first: {half}");
    at.send(1.0, 0.2, Curve::Out);
    assert!(near(at.now(), half), "sent where it goes, it goes on");
    at.send(0.0, 0.1, Curve::Out);
    assert!(near(at.now(), half), "turned round where it was");
    at.pass(0.1);
    assert!(at.done() && at.now().abs() < f32::EPSILON);
    at.send(1.0, 0.0, Curve::In);
    assert!(
        (at.now() - 1.0).abs() < f32::EPSILON,
        "without motion it is there at once"
    );
    let mut slow = Tween::at(0.0);
    slow.send(1.0, 0.2, Curve::In);
    slow.pass(0.1);
    assert!(near(slow.now(), 0.125));
}

#[test]
fn the_flame_stays_between_dark_and_bright() {
    let at: Vec<f32> = (0..2000_u16)
        .map(|i| flicker(f32::from(i) / 200.0))
        .collect();
    assert!(at.iter().all(|v| (0.0..=1.0).contains(v)));
    assert!(at.iter().any(|v| *v > 0.8) && at.iter().any(|v| *v < 0.1));
}

#[test]
fn every_thing_knows_its_place_in_the_row() {
    for (i, thing) in Thing::ALL.into_iter().enumerate() {
        assert_eq!(thing.index(), i, "{thing:?}");
    }
    let near = |view| Thing::ALL.into_iter().filter(move |t| t.view() == view);
    assert_eq!(near(View::Home).count(), Place::ALL.len());
    assert_eq!(near(View::Close).count(), step::Kind::ALL.len());
}

/// What Play's step says of a kind that cannot be had: with a server and no
/// account it wants one, without a server it wants that.
#[test]
fn a_sleeping_kind_says_what_it_needs() {
    let kind = Thing::Kind(step::Kind::Draft);
    let note = |stand| {
        Says {
            kinds: [stand; 3],
            ..Says::default()
        }
        .note(kind, Lang::En)
    };
    assert_eq!(note(Stand::Open), None);
    assert_eq!(
        note(Stand::Barred(Why::SignIn)).as_deref(),
        Some("Sign in first")
    );
    assert_eq!(
        note(Stand::Barred(Why::Unreachable)).as_deref(),
        Some("Needs a connection")
    );
}
