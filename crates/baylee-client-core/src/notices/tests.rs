use super::*;

fn chat(game: &str) -> About {
    About::Chat(ConvId::Table { game: game.into() })
}

fn up(lane: &Lane<&'static str>) -> Vec<(&'static str, u32)> {
    lane.up(false).map(|i| (i.what, i.count)).collect()
}

#[test]
fn notices_about_one_thing_are_one_notice_that_counts() {
    let mut lane = Lane::default();
    lane.file(chat("a"), "one", false);
    lane.file(chat("b"), "other", false);
    lane.file(chat("a"), "two", false);
    assert_eq!(up(&lane), [("two", 2), ("other", 1)]);
}

#[test]
fn a_notice_waits_while_the_player_decides_and_then_stands_its_whole_time() {
    let mut lane = Lane::default();
    lane.file(chat("a"), "psst", false);
    for _ in 0..2_000 {
        lane.step(0.1, true, 3);
    }
    assert_eq!(lane.up(true).count(), 0, "not into the decision");
    assert_eq!(up(&lane), [("psst", 1)], "and it did not run out unseen");
    lane.step(STANDS - 0.5, false, 3);
    assert_eq!(up(&lane).len(), 1);
    lane.step(1.0, false, 3);
    assert!(lane.is_empty());
}

#[test]
fn a_game_found_and_trouble_do_not_wait() {
    for about in [About::Ranked, About::Trouble] {
        let mut lane = Lane::default();
        lane.file(about, "now", false);
        assert_eq!(lane.up(true).count(), 1);
        lane.step(STANDS + 1.0, true, 3);
        assert!(lane.is_empty(), "seen, so it ages");
    }
}

#[test]
fn what_was_read_meanwhile_never_shows() {
    let mut lane = Lane::default();
    lane.file(chat("a"), "psst", false);
    lane.settle(|item| item.about == chat("a"));
    assert!(lane.is_empty());
}

#[test]
fn what_asks_stands_until_it_is_answered() {
    let mut lane = Lane::default();
    lane.file(About::FriendRequest("af03".into()), "asks", true);
    lane.step(STANDS * 10.0, false, 3);
    assert_eq!(up(&lane), [("asks", 1)]);
    let id = lane.up(false).next().expect("it").id;
    assert_eq!(lane.take(id).expect("taken").what, "asks");
    assert!(lane.is_empty() && lane.take(id).is_none());
}

#[test]
fn the_lane_drops_the_oldest_that_asks_nothing() {
    let mut lane = Lane::default();
    lane.file(About::FriendRequest("af03".into()), "asks", true);
    for game in ["a", "b", "c", "d", "e", "f"] {
        lane.file(chat(game), "line", false);
    }
    assert_eq!(up(&lane).len(), Lane::<&str>::KEPT);
    assert!(up(&lane).contains(&("asks", 1)));
}

#[test]
fn a_kind_never_has_a_level_it_does_not_offer() {
    let mut levels = Levels::default();
    levels.set(Kind::Ranked, Level::Off);
    assert_eq!(levels.of(Kind::Ranked), Level::Silent);
    levels.set(Kind::Updates, Level::Sound);
    assert_eq!(levels.of(Kind::Updates), Level::Silent);
    for kind in Kind::ALL {
        assert!(kind.levels().contains(&Levels::default().of(kind)));
        for level in kind.levels() {
            levels.set(kind, *level);
            assert_eq!(levels.of(kind), *level, "{kind:?}");
        }
    }
}

#[test]
fn a_notice_there_is_no_room_for_waits_its_whole_time() {
    let mut lane = Lane::default();
    let said = |id: &str, urgent| About::Administration {
        id: id.into(),
        urgent,
    };
    lane.file(said("note", false), "note", false);
    lane.file(said("warning", true), "warning", false);
    lane.file(said("line", true), "line", false);
    let up = |lane: &Lane<&'static str>, held| lane.up(held).take(1).map(|i| i.what).next();
    assert_eq!(up(&lane, true), Some("line"));
    lane.step(STANDS + 1.0, true, 1);
    assert_eq!(up(&lane, true), Some("warning"));
    lane.step(STANDS - 1.0, true, 1);
    assert_eq!(
        up(&lane, true),
        Some("warning"),
        "its time began with its turn"
    );
    lane.step(2.0, true, 1);
    // What can wait does, until the player owes nothing.
    assert_eq!(up(&lane, true), None);
    assert_eq!(up(&lane, false), Some("note"));
}
