use super::*;
use Place::{Adventure, Play, Profile, Ranked, Tasks, Tower};

/// Each point names what one sees there, the seams between two things too.
#[test]
fn the_pointer_means_what_it_is_on() {
    for (point, what, place) in [
        ((35.4, 83.0), "the boss", Some(Ranked)),
        ((36.0, 86.5), "the band", Some(Ranked)),
        ((28.4, 84.5), "the shield's left rim", Some(Ranked)),
        (
            (38.0, 88.9),
            "the shield's foot, over the map",
            Some(Ranked),
        ),
        ((23.5, 93.0), "the map's label", Some(Adventure)),
        ((29.5, 94.0), "the compass", Some(Adventure)),
        ((35.3, 96.0), "the seal", Some(Adventure)),
        ((24.0, 84.6), "the scroll", Some(Adventure)),
        ((51.0, 76.0), "the cards", Some(Play)),
        ((47.0, 81.0), "the box", Some(Play)),
        ((52.0, 85.0), "the box's plate", Some(Play)),
        ((61.0, 80.0), "the lantern", Some(Play)),
        ((64.6, 82.5), "the folded card", Some(Play)),
        ((46.0, 95.0), "the left page", Some(Profile)),
        ((56.0, 95.0), "the right page", Some(Profile)),
        ((66.2, 95.4), "the book's ribbon", Some(Profile)),
        ((68.9, 80.0), "the tower", Some(Tower)),
        ((67.5, 89.6), "the plaque", Some(Tower)),
        ((73.4, 89.5), "the plinth's right corner", Some(Tower)),
        ((76.7, 88.0), "the sand", Some(Tasks)),
        ((76.0, 79.8), "the hourglass's lid", Some(Tasks)),
        ((83.0, 93.4), "the paper label", Some(Tasks)),
        ((82.0, 85.0), "the bare table over the label", None),
        ((8.0, 92.0), "the floor", None),
        ((90.0, 96.0), "the rim", None),
        ((44.0, 60.0), "the tavern", None),
        ((-3.0, 120.0), "outside", None),
    ] {
        assert_eq!(place_at(point), place, "{what} at {point:?}");
    }
}

/// Whoever goes from one thing to the next never meets a third one's corner.
#[test]
fn a_way_between_two_neighbours_meets_only_them() {
    for (from, to, a, b) in [
        ((52.0, 82.0), (52.0, 94.0), Play, Profile),
        ((68.9, 82.0), (76.7, 88.0), Tower, Tasks),
        ((36.0, 84.0), (50.0, 82.0), Ranked, Play),
    ] {
        for i in 0_u8..=100 {
            let t = f32::from(i) / 100.0;
            let at = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            let place = place_at(at);
            assert!(
                place.is_none_or(|p| p == a || p == b),
                "{place:?} at {at:?}, between {a:?} and {b:?}"
            );
        }
    }
}

/// The window's points are the picture's, there and back.
#[test]
fn a_point_of_the_window_is_found_on_the_picture() {
    for window in [(1920.0, 1080.0), (1600.0, 1200.0), (2560.0, 1080.0)] {
        let fit = Fit::of(window, window).unwrap();
        let (x, y) = fit.on_the_picture(fit.point((35.4, 83.0)));
        assert!((x - 35.4).abs() < 1e-3 && (y - 83.0).abs() < 1e-3);
    }
}
