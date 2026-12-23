use super::*;
use crate::lobby::home::Fit;
use crate::lobby::{GameSeat, SeatKind};

/// A table with this many chairs taken.
fn table(name: &str, taken: usize, chairs: u32) -> GameSummary {
    GameSummary {
        id: name.into(),
        name: name.into(),
        state: "waiting".into(),
        seats: (0..chairs)
            .map(|seat| GameSeat {
                seat,
                kind: if (seat as usize) < taken {
                    SeatKind::Human
                } else {
                    SeatKind::Open
                },
                taken: (seat as usize) < taken,
                ..GameSeat::default()
            })
            .collect(),
        ..GameSummary::default()
    }
}

/// Nothing of ours reaches into the room: every rectangle of the page lies
/// below the guests, the deck box's below its own cards.
#[test]
fn nothing_stands_before_the_guests() {
    for kind in Kind::ALL {
        let area = kind.boxes()[0];
        let highest = if kind == Kind::Table {
            CARDS_RISE
        } else {
            ROOM_ENDS
        };
        assert!(area.y0 >= highest, "{kind:?}");
        let plate = kind.carriers()[0].area;
        assert!(
            plate.x0 >= area.x0
                && plate.x1 <= area.x1
                && plate.y0 >= area.y0
                && plate.y1 <= area.y1,
            "{kind:?}: its plate is not part of it"
        );
        assert!(area.y1 < SHEET.y0, "{kind:?} lies under the sheet");
    }
    assert!(SHEET.y0 > ROOM_ENDS);
}

/// No two rectangles meet, and all of them are seen in the narrowest window.
#[test]
fn the_three_things_stand_apart_and_in_every_window() {
    for pair in Kind::ALL.windows(2) {
        assert!(pair[0].boxes()[0].x1 < pair[1].boxes()[0].x0, "{pair:?}");
    }
    let window = (1600.0, 1200.0);
    let fit = Fit::of(window, window).expect("4:3");
    for area in Kind::ALL.map(|k| k.boxes()[0]).into_iter().chain([SHEET]) {
        let area = fit.area(area);
        assert!(area.x0 >= 0.0 && area.x1 <= window.0, "{area:?}");
    }
}

#[test]
fn the_arrows_go_from_thing_to_thing() {
    for (i, kind) in Kind::ALL.into_iter().enumerate() {
        assert_eq!(kind.beside(Step::Right), Kind::ALL.get(i + 1).copied());
        let left = i.checked_sub(1).map(|i| Kind::ALL[i]);
        assert_eq!(kind.beside(Step::Left), left);
        assert_eq!(kind.beside(Step::Down), None);
    }
}

/// Friends first, then draft rounds, then the fullest table; and nothing
/// that cannot be sat down at.
#[test]
fn the_sheet_lists_what_waits_in_its_order() {
    let mut mine = table("mine", 1, 2);
    mine.seats[0].you = true;
    let mut running = table("running", 2, 2);
    running.state = "playing".into();
    let mut locked = table("locked", 3, 4);
    locked.locked = true;
    let games = [
        table("empty", 1, 4),
        mine,
        running,
        table("full", 4, 4),
        locked,
        table("friend", 1, 4),
    ];
    let rounds = [Round {
        packs: "Alpha".into(),
        taken: 5,
        chairs: 8,
    }];
    let lines = waiting(&games, &rounds, |g| g.name == "friend", Lang::En);
    let order: Vec<_> = lines.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(order, ["friend", "Draft round", "locked", "empty"]);
    let to: Vec<_> = lines.iter().map(|l| l.to).collect();
    assert_eq!(
        to,
        [
            Leads::Table(5),
            Leads::Draft(0),
            Leads::Table(4),
            Leads::Table(0)
        ]
    );
    assert!(lines[0].facts.ends_with("1 of 4 · a friend"), "{lines:?}");
    assert_eq!(lines[1].facts, "Alpha · 5 of 8 · starts when full");
    assert!(lines[2].locked && lines[2].facts.ends_with("password"));
    assert!(!lines[3].locked && lines[3].facts.ends_with("1 of 4"));
}

/// The number on the home's folded card is the number of lines here.
#[test]
fn the_folded_card_counts_the_lines_of_the_sheet() {
    let mut again = table("again", 1, 2);
    again.rematch = true;
    let mut locked = table("locked", 1, 4);
    locked.locked = true;
    let games = [table("a", 1, 2), table("b", 2, 2), again, locked];
    let round = Round {
        packs: "Alpha".into(),
        taken: 1,
        chairs: 8,
    };
    for rounds in [&[][..], std::slice::from_ref(&round)] {
        let lines = waiting(&games, rounds, |_| false, Lang::En);
        assert_eq!(lines.len(), 2 + rounds.len());
        assert_eq!(count(&games, rounds), lines.len());
    }
}
