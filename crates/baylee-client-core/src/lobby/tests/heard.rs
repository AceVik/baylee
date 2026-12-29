//! What the administration tells players: one line each, no more than a few,
//! gone when the list no longer has it, and a maintenance counted down to.

use super::*;
use crate::lobby::heard::Maintenance;
use crate::manage::notices::{Announcement, TableLine, Weight};

fn said(id: &str, weight: Weight, text: &str, starts_at: Option<&str>) -> Announcement {
    Announcement {
        id: id.into(),
        weight,
        text: text.into(),
        words: None,
        starts_at: starts_at.map(str::to_owned),
        until: "2026-12-26T12:00:00Z".into(),
    }
}

/// 2026-12-26T10:00:00Z.
const TEN: i64 = 1_798_279_200;

#[test]
fn a_maintenance_is_counted_down_to_and_goes_with_the_list() {
    let mut lobby = Lobby::new();
    assert_eq!(lobby.maintenance(TEN), None);
    let list = |starts: Option<&str>| GameListing {
        announcements: vec![
            said("n", Weight::Note, "Hello", None),
            said("m", Weight::Maintenance, "An update", starts),
        ],
        ..GameListing::default()
    };
    lobby.apply(LobbyEvent::Games(list(Some("2026-12-26T10:14:32Z"))));
    assert_eq!(lobby.announcements().len(), 2);
    let left = |lobby: &Lobby, now: i64| lobby.maintenance(now).map(|m| m.said(Lang::En));
    assert_eq!(left(&lobby, TEN).as_deref(), Some("Maintenance in 14:32"));
    assert_eq!(
        left(&lobby, TEN + 866).as_deref(),
        Some("Maintenance in 0:06")
    );
    assert_eq!(
        left(&lobby, TEN - 7_200).as_deref(),
        Some("Maintenance in 2 h 14 min")
    );
    assert_eq!(lobby.maintenance(TEN + 872), Some(Maintenance::Now));
    assert_eq!(lobby.maintenance(TEN + 9_000), Some(Maintenance::Now));
    // One that says no moment is an announcement like any other.
    lobby.apply(LobbyEvent::Games(list(None)));
    assert_eq!(lobby.maintenance(TEN), None);
    lobby.apply(LobbyEvent::Games(GameListing::default()));
    assert!(lobby.announcements().is_empty());
}

#[test]
fn what_a_gateway_says_is_one_short_line_and_no_more_than_a_few() {
    let mut lobby = Lobby::new();
    let many = (0..40)
        .map(|n| {
            let text = format!("{n}\n\u{202e}{}", "x".repeat(900));
            said(&n.to_string(), Weight::Note, &text, None)
        })
        .chain([said("", Weight::Note, "nobody's", None)])
        .collect::<Vec<_>>();
    let lines = (0..40)
        .map(|n| TableLine {
            id: n.to_string(),
            text: if n == 39 { "\n".into() } else { "hello".into() },
            ..TableLine::default()
        })
        .collect::<Vec<_>>();
    assert!(lobby.hear(many.clone(), lines.clone()));
    assert!(!lobby.hear(many, lines), "the same list is no news");
    let heard = lobby.announcements();
    assert_eq!((heard.len(), heard[0].id.as_str()), (12, "0"));
    for said in heard {
        assert!(said.text.chars().count() <= 300);
        assert!(!said.text.contains(['\n', '\u{202e}']));
    }
    let lines = lobby.table_lines();
    assert_eq!(lines.last().map(|line| line.id.as_str()), Some("38"));
}
