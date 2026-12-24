use super::*;
use crate::features7::encode_state7;
use crate::housedeck::HouseDeck;
use baylee_client_core::test_support::{ViewBuilder, token};
use baylee_core::preset::{AIProfile, RULES_REVISION};
use baylee_view::{PermanentMark, PermanentMarks};

const ME: PlayerId = PlayerId::new(0);

/// What a seat knows of a game recorded at `rules_revision`.
fn recorded_at(rules_revision: u16) -> SeatKnowledge4 {
    let deck = HouseDeck::named("victory").unwrap();
    let mut preset = crate::selfplay::table_for(12, &[&deck, &deck], &[AIProfile::STEADY; 2], &[]);
    preset.house_rules.rules_revision = rules_revision;
    SeatKnowledge4::from_preset(&preset, ME)
}

/// Two alike creatures, the second one carrying `marks`.
fn two_bears(marks: PermanentMarks) -> PlayerView {
    let mut second = token(2, 0, "Bear", 2, 2);
    second.marks = marks;
    ViewBuilder::new(2)
        .with_battlefield(0, vec![token(1, 0, "Bear", 2, 2), second])
        .build()
}

/// `COMPAT(rules_revision 6)`: a mark parts two alike permanents from revision
/// 6 on, and in a socket's game. A record from before it converts as it did
/// when the view told no marks.
#[test]
fn a_mark_parts_a_group_from_the_revision_that_told_it_on() {
    let plain = two_bears(PermanentMarks::NONE);
    for mark in PermanentMark::ALL {
        let marked = two_bears(PermanentMarks::NONE.with(mark));
        let groups = |known: Option<&SeatKnowledge4>| {
            group_battlefield_permanents(&marked, None, known).len()
        };
        let told = match mark {
            PermanentMark::Goaded | PermanentMark::Returning => 7,
            _ => 6,
        };
        for revision in 0..told {
            let known = recorded_at(revision);
            assert_eq!(groups(Some(&known)), 1, "{mark:?} at {revision}");
            let row = |view| {
                serde_json::to_string(&encode_state7(view, None, Some(&known), &[])).unwrap()
            };
            assert_eq!(row(&marked), row(&plain), "{mark:?} at {revision}");
        }
        for revision in told..=RULES_REVISION {
            let known = recorded_at(revision);
            assert_eq!(groups(Some(&known)), 2, "{mark:?} at {revision}");
        }
        assert_eq!(groups(Some(&SeatKnowledge4::empty(ME, 2))), 2, "{mark:?}");
        assert_eq!(groups(None), 2, "{mark:?}");
    }
}

/// A stored memory (`netplay4`'s snapshots) keeps what its game plays by, and
/// one stored before the switch reads as a game of today's rules.
#[test]
fn a_stored_memory_keeps_its_games_rule() {
    for (revision, marks, goaded) in [(5, false, false), (6, true, false), (7, true, true)] {
        let stored = serde_json::to_value(recorded_at(revision)).unwrap();
        assert_eq!(stored.get("groups_without_marks").is_none(), marks);
        assert_eq!(stored.get("groups_without_goaded").is_none(), goaded);
        let read: SeatKnowledge4 = serde_json::from_value(stored).unwrap();
        let parting = read.marks_that_part();
        assert_eq!(parting.has(PermanentMark::Monstrous), marks);
        assert_eq!(parting.has(PermanentMark::Goaded), goaded);
    }
}
