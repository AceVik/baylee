use super::{Check, Phase, Script, at, entry, timeline_of, with_lines};
use crate::replay::cards::{CardPlays, own_seat};
use crate::replay::{Source, TapePerspective};
use baylee_core::ids::{CardIndex, ObjectId, PlayerId, PrintRef};
use baylee_view::{CardIdentity, LogEntry, LogEvent, LogFrom, LogObject, LogZone};

const ME: PlayerId = PlayerId::new(0);
const THEM: PlayerId = PlayerId::new(1);

fn known(print: u16, face: u8) -> LogObject {
    LogObject::Known {
        id: ObjectId::new(u32::from(print), 0),
        card: Some(CardIdentity {
            index: CardIndex::new(3),
            print: PrintRef::new(print),
            face,
        }),
        token: None,
        name: "Test".into(),
    }
}

fn cast(spell: LogObject, player: PlayerId, owner: Option<PlayerId>) -> LogEntry {
    LogEntry {
        event: LogEvent::Cast {
            player,
            spell,
            from: owner.map(|owner| LogFrom {
                owner,
                zone: LogZone::Exile,
            }),
        },
        ..entry(0)
    }
}

#[test]
fn card_plays_reject_unattributed_seats() {
    let mut header = Script::new(vec![]).tape().header;
    assert!(own_seat(&header, ME));
    assert!(!own_seat(&header, THEM));
    header.own = false;
    assert!(!own_seat(&header, ME));
    header.own = true;
    for perspective in [TapePerspective::Public, TapePerspective::AllHands] {
        header.perspective = perspective;
        assert!(!own_seat(&header, ME));
    }
    header.perspective = TapePerspective::Seat;
    header.source = Source::File;
    assert!(!own_seat(&header, ME));
}

#[test]
fn card_plays_require_a_named_owned_card_played_by_the_viewer() {
    let mut token = known(1, 0);
    if let LogObject::Known { card, token, .. } = &mut token {
        *card = None;
        *token = Some(2);
    }
    let log = [
        cast(known(1, 0), ME, Some(THEM)),
        cast(known(1, 0), THEM, Some(ME)),
        cast(known(1, 0), ME, None),
        cast(LogObject::Hidden, ME, Some(ME)),
        cast(
            LogObject::FaceDown {
                id: ObjectId::new(2, 0),
            },
            ME,
            Some(ME),
        ),
        cast(token, ME, Some(ME)),
        entry(1), // A reveal of the very same object is not a play.
    ];
    let timeline = timeline_of(with_lines(&[7]));
    assert_eq!(
        CardPlays::through(&timeline, 0, ME, &log),
        CardPlays::default()
    );
}

#[test]
fn card_plays_follow_seeks_merge_printings_and_stop_at_divergence() {
    let timeline = timeline_of(vec![
        at(1, Phase::FirstMain).lines(1),
        at(2, Phase::FirstMain).lines(2).check(Check::Seen),
        at(3, Phase::FirstMain).lines(1).check(Check::Unverified),
    ]);
    let log = [
        LogEntry {
            turn: 1,
            ..cast(known(1, 0), ME, Some(ME))
        },
        LogEntry {
            turn: 2,
            repeat: 3,
            ..cast(known(2, 0), ME, Some(ME))
        },
        LogEntry {
            turn: 2,
            event: LogEvent::LandPlayed {
                player: ME,
                land: known(2, 1),
                from: Some(LogFrom {
                    owner: ME,
                    zone: LogZone::Hand,
                }),
            },
            ..entry(2)
        },
        cast(known(3, 0), ME, Some(ME)),
    ];
    let plays = CardPlays::through(&timeline, 2, ME, &log);
    assert_eq!((plays.casts, plays.lands, plays.rows.len()), (4, 1, 2));
    assert!(!plays.rows[0].land);
    assert!(plays.rows[1].land);
    assert_eq!(
        (plays.rows[0].count, plays.rows[0].step, plays.rows[0].turn),
        (4, 1, 2)
    );
    assert_eq!((plays.rows[1].face, plays.rows[1].count), (1, 1));
    let first = CardPlays::through(&timeline, 0, ME, &log);
    assert_eq!((first.casts, first.lands, first.rows.len()), (1, 0, 1));
    assert_eq!(first, CardPlays::through(&timeline, 1, ME, &log[..2]));
    assert_eq!(plays, CardPlays::through(&timeline, 1, ME, &log));
}
