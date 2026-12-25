use super::*;
use crate::replay::Perspectives;
use crate::replay::library::{EntryCheck, Player};

const TODAY: i64 = 20_000;
const HERE: &str = "https://here.example";

fn player(name: &str, you: bool) -> Player {
    Player {
        seat: u8::from(!you),
        name: name.into(),
        you,
        house: None,
        model: false,
        former: false,
        shared: true,
    }
}

/// A hosted duel that ended `hours` into `day`.
fn hosted(id: &str, day: i64, hours: i64, against: &str, result: Outcome) -> Entry {
    let ended = u64::try_from(day * DAY + hours * 3_600_000).expect("a time");
    Entry {
        source: EntrySource::Hosted {
            gateway: HERE.into(),
            game: id.into(),
        },
        started: ended - 20 * 60_000,
        ended: Some(ended),
        players: vec![player("Me#0001", true), player(against, false)],
        decks: Vec::new(),
        result,
        turns: Some(9),
        check: EntryCheck::Exact,
        can: Perspectives::LOCAL,
        seat: 0,
        house: None,
        sharing: Some(true),
        archived: false,
    }
}

fn seen(id: u8, replay: Option<&str>, day: i64, elo: (i32, i32)) -> Seen {
    Seen {
        id: [id; 16],
        replay: replay.map(str::to_owned),
        seat: 0,
        format: Format::Standard,
        at: day * DAY + 12 * 3_600_000,
        won: Some(elo.1 > 0),
        elo,
        deck: (1500, 0),
    }
}

fn game(day: i64, elo: (i32, i32), against: Opponent) -> Game {
    Game {
        day,
        format: Format::Standard,
        season: "Season 1".into(),
        result: if elo.1 > 0 {
            Verdict::Won
        } else {
            Verdict::Lost
        },
        delta: elo.1,
        elo: elo.0,
        opponent: against,
    }
}

fn person(name: &str, tag: u32) -> Opponent {
    Opponent::Person {
        name: name.into(),
        tag,
    }
}

fn all<'a>(entries: &'a [Entry], seen: &'a [Seen], central: &'a [Game]) -> Known<'a> {
    Known {
        gateway: HERE,
        entries,
        seen,
        central,
    }
}

fn places(rows: &[Row]) -> Vec<(Option<usize>, Option<usize>, Option<usize>)> {
    rows.iter()
        .map(|row| (row.entry, row.seen, row.central))
        .collect()
}

#[test]
fn a_game_three_lists_know_is_one_row() {
    let entries = [hosted("a", TODAY, 13, "Ana#0007", Outcome::Won)];
    let journal = [seen(1, Some("a"), TODAY, (1512, 12))];
    let central = [game(TODAY, (1512, 12), person("Ana", 7))];
    let known = all(&entries, &journal, &central);
    let rows = rows(&known);
    assert_eq!(places(&rows), [(Some(0), Some(0), Some(0))]);
    assert_eq!(rows[0].elo(&known), Some((1512, 12)));
    assert_eq!(rows[0].outcome(&known), Outcome::Won);
}

#[test]
fn another_device_finds_the_replay_of_a_game_only_central_counted() {
    // No journal here: the opponent, the day and the result say which.
    let entries = [
        hosted("b", TODAY, 15, "Ben#0002", Outcome::Won),
        hosted("a", TODAY, 13, "Ana#0007", Outcome::Won),
    ];
    let central = [game(TODAY, (1512, 12), person("Ana", 7))];
    let known = all(&entries, &[], &central);
    assert_eq!(
        places(&rows(&known)),
        [(Some(0), None, None), (Some(1), None, Some(0))]
    );
}

#[test]
fn a_game_is_paired_by_its_player_day_and_result_alone() {
    let once = |against: &str, day: i64, result: Outcome, central: Opponent| {
        let entries = [hosted("a", day, 13, against, result)];
        let central = [game(TODAY, (1512, 12), central)];
        rows(&all(&entries, &[], &central)).len() == 1
    };
    let ana = || person("Ana", 7);
    // Past midnight, and renamed.
    assert!(once("Ana#0007", TODAY + 1, Outcome::Won, ana()));
    assert!(once("Anna#0007", TODAY, Outcome::Won, ana()));
    // Somebody nobody names: the game may have been a casual one, and is not
    // given the Elo of the other.
    assert!(!once("Former player", TODAY, Outcome::Won, ana()));
    assert!(!once("Ana#0007", TODAY, Outcome::Won, Opponent::Unnamed));
    // Another day, another end, another player.
    assert!(!once("Ana#0007", TODAY - 3, Outcome::Won, ana()));
    assert!(!once("Ana#0007", TODAY, Outcome::Lost, ana()));
    assert!(!once("Ben#0002", TODAY, Outcome::Won, ana()));
}

#[test]
fn two_games_alike_stay_two() {
    // Won, lost and won again: the Elo stands where it stood.
    let journal = [
        seen(1, None, TODAY, (1510, 10)),
        seen(2, None, TODAY, (1500, -10)),
        seen(3, None, TODAY, (1510, 10)),
    ];
    let central = [
        game(TODAY, (1510, 10), Opponent::Unnamed),
        game(TODAY, (1500, -10), Opponent::Unnamed),
        game(TODAY, (1510, 10), Opponent::Unnamed),
    ];
    assert_eq!(rows(&all(&[], &journal, &central)).len(), 3);
    // Central has sent only its newest: the older ones are this computer's.
    assert_eq!(rows(&all(&[], &journal, &central[..1])).len(), 3);
}

#[test]
fn a_result_seen_days_later_is_still_its_game() {
    let journal = [seen(1, None, TODAY + 4, (1512, 12))];
    let central = [game(TODAY, (1512, 12), Opponent::Unnamed)];
    assert_eq!(rows(&all(&[], &journal, &central)).len(), 1);
    let before = [seen(1, None, TODAY - 4, (1512, 12))];
    assert_eq!(rows(&all(&[], &before, &central)).len(), 2);
}

#[test]
fn games_only_central_knows_stand_on_their_day_in_its_order() {
    let entries = [
        hosted("late", TODAY, 20, "Ben#0002", Outcome::Lost),
        hosted("ana", TODAY, 13, "Ana#0007", Outcome::Won),
        hosted("old", TODAY - 1, 9, "Ben#0002", Outcome::Won),
    ];
    let central = [
        game(TODAY, (1520, 8), person("Cid", 3)),
        game(TODAY, (1512, 12), person("Ana", 7)),
        game(TODAY - 2, (1500, -3), Opponent::Unnamed),
    ];
    let known = all(&entries, &[], &central);
    let rows = rows(&known);
    assert_eq!(
        places(&rows),
        [
            (Some(0), None, None),
            // After Ana's by Central's order, and no hour is known.
            (None, None, Some(0)),
            (Some(1), None, Some(1)),
            (Some(2), None, None),
            (None, None, Some(2)),
        ]
    );
    assert_eq!(rows[1].at(&known), None);
}

fn sifted(known: &Known, filters: &Filters, how: (Seats, Order)) -> Vec<Row> {
    let mut rows = rows(known);
    sift(&mut rows, known, filters, how, &|_| None, &|row| {
        row.central
            .map_or_else(String::new, |at| match &known.central[at].opponent {
                Opponent::Unnamed => String::new(),
                Opponent::Person { name, .. } | Opponent::Ai { name, .. } => name.clone(),
            })
    });
    rows
}

#[test]
fn the_filters_hold_for_games_without_a_replay_too() {
    let mut old = hosted("old", TODAY - 1, 9, "Ben#0002", Outcome::Lost);
    old.archived = true;
    let mut table = hosted("table", TODAY - 2, 9, "Ben#0002", Outcome::Won);
    table.players.push(player("Cid#0003", false));
    let entries = [old, table];
    let central = [game(TODAY, (1512, 12), person("Ana", 7))];
    let known = all(&entries, &[], &central);
    let any = (Seats::Any, Order::Newest);
    let of = |filters: Filters, how| places(&sifted(&known, &filters, how));
    assert_eq!(
        of(Filters::default(), any),
        [(None, None, Some(0)), (Some(1), None, None)]
    );
    let archived = Filters {
        source: SourceFilter::Archived,
        ..Filters::default()
    };
    assert_eq!(of(archived, any), [(Some(0), None, None)]);
    let house = Filters {
        source: SourceFilter::House,
        ..Filters::default()
    };
    assert_eq!(of(house, any), []);
    let lost = Filters {
        result: ResultFilter::Only(Outcome::Lost),
        ..Filters::default()
    };
    assert_eq!(of(lost, any), []);
    let ana = Filters {
        query: " ANA ".into(),
        ..Filters::default()
    };
    assert_eq!(of(ana, any), [(None, None, Some(0))]);
    assert_eq!(
        of(Filters::default(), (Seats::Several, Order::Newest)),
        [(Some(1), None, None)]
    );
    // What says nothing of its length comes after what does.
    assert_eq!(
        of(Filters::default(), (Seats::Any, Order::Longest)),
        [(Some(1), None, None), (None, None, Some(0))]
    );
}

#[test]
fn the_figures_count_a_run_until_it_broke() {
    use Outcome::{Draw, Lost, Unfinished, Won};

    let of = |results: &[Outcome]| {
        let entries: Vec<Entry> = results
            .iter()
            .map(|result| hosted("x", TODAY, 5, "Ana#0007", *result))
            .collect();
        Figures::over(&entries)
    };
    let figures = of(&[Won, Unfinished, Won, Lost, Won, Won, Won, Draw]);
    assert_eq!(figures.streaks, [3, 2]);
    assert_eq!(figures.results, [5, 1, 1]);
    assert_eq!((figures.online, figures.local), (8, 0));
    assert_eq!((figures.average, figures.longest), ((20, 9), (20, 9)));
    assert_eq!((figures.verified, figures.open), (8, 8));
    assert_eq!(of(&[]), Figures::default());
}
