//! The Decks and the Games chapters of the books laid out by hand.

use crate::lobby::profilebook::facts::{Deck, Line, Older, Recorded, Shelf, Shown, Story, Whose};
use baylee_client_core::i18n::Lang;
use baylee_client_core::i18n::Phrase;
use baylee_client_core::lobby::profilebook::story::{Figures, Order, Seats};
use baylee_client_core::ranks::api::Format;
use baylee_client_core::replay::Perspective;
use baylee_client_core::replay::library::{Outcome, SourceFilter};
use baylee_client_core::replay::words::ReplayPhrase;
use baylee_core::ids::PlayerId;

/// These decks on a shelf, each with what its page says of it.
pub(super) fn shelf(decks: &[Deck]) -> Shelf {
    let led = [
        "Marwyn, the Nurturer",
        "Tatyova, Benthic Druid",
        "Goblin Guide",
    ];
    let shown = |(at, deck): (usize, &Deck)| Shown {
        deck: deck.clone(),
        id: format!("deck {at}"),
        starred: at == 0,
        led_by: led.get(at).map(|name| (*name).to_owned()),
        size: format!("{} cards \u{b7} saved 3 days ago", deck.copies),
        style: (at == 0).then_some("Ramp"),
        notices: if at == 2 {
            vec!["3 cards cannot be played yet".to_owned()]
        } else {
            Vec::new()
        },
        filed: if at == 1 {
            vec![
                "2 variants".into(),
                "Commander night".into(),
                "#budget".into(),
            ]
        } else {
            Vec::new()
        },
        step: Some((
            "Step 3 \u{b7} Seasoned \u{b7} streak 4".into(),
            "Win 5 more games with it for the next step.".into(),
        )),
        unplayed: deck.played.is_none(),
        ..Shown::default()
    };
    Shelf {
        decks: decks.iter().enumerate().map(shown).collect(),
        total: decks.len(),
        formats: vec![0, 1, 2],
        history: true,
        ..Shelf::default()
    }
}

/// A shelf of somebody who has built for years: these decks over and over.
pub(super) fn many(decks: &[Deck], count: usize) -> Vec<Deck> {
    let named = [
        "Night market",
        "The long way home",
        "Six drops only",
        "Paper boats",
        "Grandmaster's draft leftovers",
        "Lantern light",
        "Tuesday brew",
    ];
    let deck = |at: usize| Deck {
        index: Some(at),
        name: if at < decks.len() {
            decks[at].name.clone()
        } else {
            format!("{} {}", named[at % named.len()], at / named.len() + 1)
        },
        rating: decks[at % decks.len()].rating.filter(|_| at % 3 != 2),
        ..decks[at % decks.len()].clone()
    };
    (0..count).map(deck).collect()
}

const PEOPLE: [&str; 6] = ["Mira", "Tom\u{e1}s", "Jun", "Oda", "Priya", "Nils"];

/// So many games over the last months, every third with a replay: the
/// reader's own or what a visitor reads.
pub(super) fn story(whose: Whose, count: usize) -> Story {
    let own = whose == Whose::Own;
    let mut elo = 1500;
    let mut games: Vec<Line> = (0..count)
        .rev()
        .map(|n| {
            let outcome = match (n * 7 + 3) % 11 {
                0 => Outcome::Draw,
                1..=4 => Outcome::Lost,
                _ => Outcome::Won,
            };
            let ranked = !own || n % 4 != 3;
            let step = i32::try_from(n % 5).unwrap_or(0);
            let delta = match outcome {
                Outcome::Won => 13 + step,
                Outcome::Lost => -11 - step,
                _ => 0,
            };
            if ranked {
                elo += delta;
            }
            line(n, own, outcome, ranked.then_some((elo, delta)))
        })
        .collect();
    games.reverse();
    let mut last = None;
    for game in &mut games {
        if game.month == last {
            game.month = None;
        } else {
            last.clone_from(&game.month);
        }
    }
    Story {
        told: true,
        total: count,
        games,
        source: SourceFilter::All,
        result: None,
        seats: Seats::Any,
        order: Order::Newest,
        online: own,
        older: if count >= 25 {
            Older::More { central: true }
        } else {
            Older::None
        },
        figures: own.then_some(Figures {
            local: 14,
            online: 21,
            results: [21, 12, 2],
            streaks: [6, 2],
            average: (17, 9),
            longest: (54, 23),
            verified: 31,
            open: 14,
        }),
        matchups: if own {
            vec![
                "Marwyn, the Nurturer \u{2192} Krenko, Mob Boss: 4 / 2 / 0 \u{b7} 66%".into(),
                "Tatyova, Benthic Druid \u{2192} Atraxa, Praetors\u{2019} Voice: 2 / 3 / 1 \u{b7} 33%".into(),
            ]
        } else {
            Vec::new()
        },
        ..Story::default()
    }
}

fn line(n: usize, own: bool, outcome: Outcome, elo: Option<(i32, i32)>) -> Line {
    let (month, day) = if n < 16 {
        ("December", 24 - n)
    } else {
        ("November", 30 - (n - 16) % 30)
    };
    let name = PEOPLE[n % PEOPLE.len()];
    let house = own && elo.is_none();
    let against = match (house, n % 9 == 4) {
        (true, _) => ReplayPhrase::House.text(Lang::En).to_owned(),
        (false, true) => Phrase::BookSomebody.text(Lang::En).to_owned(),
        (false, false) => name.to_owned(),
    };
    let day = match n {
        0 => "Today".to_owned(),
        1 => "Yesterday".to_owned(),
        _ => format!("{} {day}", &month[..3]),
    };
    let chair = |name: &str, you, deck: Option<&str>, colours: &str| super::super::facts::Chair {
        name: name.to_owned(),
        you,
        deck: deck.map(str::to_owned),
        colours: colours.to_owned(),
    };
    let seat = PlayerId::new(0);
    Line {
        key: format!("game {n}"),
        outcome,
        month: Some(format!("{month} 2026")),
        when: if own {
            format!("{day}, 20:1{}", n % 10)
        } else {
            day.clone()
        },
        day,
        format: elo.map(|_| {
            if n % 5 == 2 {
                Format::Commander
            } else {
                Format::Standard
            }
        }),
        handle: (!house && n % 9 != 4).then(|| format!("{name}#{:04}", 11 + n % 6)),
        deck_elo: elo.filter(|_| own).map(|(elo, delta)| (elo + 41, delta)),
        elo,
        recorded: (own && n % 3 != 1).then(|| Recorded {
            entry: n,
            chairs: vec![
                chair("You", true, Some("Marwyn, the Nurturer"), "G"),
                chair(
                    &against,
                    false,
                    (n % 2 == 0).then_some("Krenko, Mob Boss"),
                    "BR",
                ),
            ],
            turns: Some(7 + u32::try_from(n % 9).unwrap_or(0)),
            minutes: Some(12 + u64::try_from(n % 17).unwrap_or(0)),
            here: house,
            checked: true,
            watch: true,
            from: vec![
                (Perspective::Seat(seat), ReplayPhrase::YourSeat),
                (Perspective::Public, ReplayPhrase::TheTable),
                (Perspective::AllHands(seat), ReplayPhrase::AllHands),
            ],
            shared: (!house).then_some(true),
            archived: false,
        }),
        against,
    }
}
