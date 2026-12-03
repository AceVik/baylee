use super::*;

#[test]
fn the_catalogue_has_one_entry_per_door_in_order() {
    assert_eq!(catalog().len(), usize::from(DOORS));
    for (index, entry) in catalog().iter().enumerate() {
        assert_eq!(usize::from(entry.door), index + 1);
        assert_eq!(meta(entry.door), Some(entry));
        assert!(entry.max_turns >= 1);
        for text in [
            entry.title,
            entry.goal,
            entry.opponent,
            entry.hints[0],
            entry.hints[1],
        ] {
            assert!(
                !text.de.is_empty() && !text.en.is_empty(),
                "door {}",
                entry.door
            );
        }
    }
    assert_eq!(meta(0), None);
    assert_eq!(meta(DOORS + 1), None);
}

#[test]
fn every_door_builds_a_valid_preset_and_the_same_one_twice() {
    for door in 1..=DOORS {
        let first = preset(door).unwrap_or_else(|error| panic!("door {door}: {error}"));
        assert!(first.validate().is_ok(), "door {door}");
        let again = preset(door).expect("a door builds twice");
        assert_eq!(
            serde_json::to_vec(&first).expect("a preset serialises"),
            serde_json::to_vec(&again).expect("a preset serialises"),
            "door {door} must build the same preset every time",
        );
    }
}

#[test]
fn a_door_outside_the_calendar_is_refused() {
    assert_eq!(preset(0).unwrap_err(), PuzzleError::InvalidDoor(0));
    assert_eq!(
        preset(DOORS + 1).unwrap_err(),
        PuzzleError::InvalidDoor(DOORS + 1)
    );
}

/// The gateway replays a submitted win against these seeds, and a door's
/// credit depends on the replay ending the same way: they never change.
#[test]
fn the_seeds_a_win_is_verified_against_stay_put() {
    let door = preset(7).expect("door 7 builds");
    assert_eq!(door.seed, 0xAD7E_4700_0000_0007);
    assert_eq!(
        door.house_rules.challenge_policy_seed,
        Some(0xAD7E_47A1_0000_0007)
    );
    assert_eq!(door.house_rules.starting_player, Some(0));
    let opponent = &door.seats[1].controller;
    assert!(
        matches!(opponent, SeatController::Ai(profile)
            if profile.temperature_milli == 0 && profile.foresight == 0),
        "the opponent is the frozen house AI: {opponent:?}"
    );
}
