use super::super::words::Ruler;
use super::{Face, Lines, Measures, below, left_below};
use crate::hud::UiFonts;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::home::Fit;
use baylee_client_core::lobby::home::step::SHEET;
use bevy::ecs::system::RunSystemOnce;

const WINDOWS: [(f32, f32); 6] = [
    (1180.0, 680.0),
    (1280.0, 720.0),
    (1600.0, 1200.0),
    (1920.0, 1080.0),
    (2560.0, 1080.0),
    (3840.0, 2160.0),
];

fn measures(window: (f32, f32)) -> (Fit, Measures) {
    let fit = Fit::of(window, window).expect("a window the home covers");
    let m = Measures::of(&fit);
    (fit, m)
}

/// With any number of tables the sheet stays under the three things and over
/// the foot the design gives it.
#[test]
fn the_sheet_ends_where_it_may() {
    for window in WINDOWS {
        let (fit, m) = measures(window);
        assert!((m.area.y0 - fit.point((SHEET.x0, SHEET.y0)).1).abs() < 0.5);
        for lines in [0, 1, 4, 6, 7, 30] {
            let high = m.high(lines);
            assert!(
                high <= m.area.height() + 0.5,
                "{window:?}, {lines} lines: {high:.0} of {:.0}",
                m.area.height()
            );
        }
    }
}

/// The last line counts what lies below, and falls silent at the end.
#[test]
fn the_last_line_counts_what_lies_below() {
    let lines = Lines {
        pitch: 40.0,
        seen: 4,
        count: 30,
    };
    for (scrolled, left) in [(0.0, 26), (40.0, 25), (59.0, 25), (1040.0, 0), (2000.0, 0)] {
        assert_eq!(left_below(lines, scrolled), left, "at {scrolled}");
    }
    assert!(below(0, Lang::De).is_empty());
    assert!(below(26, Lang::De).contains("26"));
}

/// Every word of the sheet has room on it, in every language and window.
#[test]
fn every_language_fits_the_sheet() {
    let (mut app, own) = crate::face::testing::layout_app();
    let mut wrong = Vec::new();
    for lang in Lang::SUPPORTED {
        crate::face::testing::speak(&mut app, lang);
        let fonts: UiFonts = own.clone();
        let found = app
            .world_mut()
            .run_system_once(move |mut ruler: Ruler| {
                let mut wrong = Vec::new();
                for window in WINDOWS {
                    let (_, m) = measures(window);
                    let room = m.area.width() - 2.0 * m.margin;
                    let mut wide = |face, text: &str, scale: f32| {
                        ruler.width(text, face, &fonts).expect("read") * m.text * scale
                    };
                    let head = wide(Face::Name, Phrase::DiscoveryWaiting.text(lang), 1.12)
                        + wide(
                            Face::Slant,
                            &Phrase::StepWaiting.fill_count(lang, 99, &[]),
                            1.0,
                        );
                    let nobody = wide(Face::Slant, Phrase::StepNobody.text(lang), 1.0);
                    let plate = wide(Face::Name, Phrase::StepSit.text(lang), 0.92);
                    let more = wide(Face::Slant, &below(99, lang), 0.92);
                    for (what, wide, room) in [
                        ("the head", head + m.margin, room),
                        // Two lines, with a word's worth lost at the turn.
                        ("the empty sheet", nobody, room * 1.8),
                        // A name keeps at least half of its line.
                        ("the plate", plate, room * 0.4),
                        ("the last line", more, room),
                    ] {
                        if wide > room {
                            wrong.push(format!(
                                "{lang:?} {window:?} {what}: {wide:.0} of {room:.0}"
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
