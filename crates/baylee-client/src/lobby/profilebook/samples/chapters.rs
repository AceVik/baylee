//! The Decks and the Games chapters of the books laid out by hand.

use crate::lobby::profilebook::facts::{
    Calendar, Deck, Filing, Line, Older, Recorded, Shelf, Shown, Story, Whose, how_far,
};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::DeckSummary;
use baylee_client_core::lobby::profilebook::story::{Figures, Order, Seats};
use baylee_client_core::lobby::shelf::portrait::Style;
use baylee_client_core::prefs::DeckPlayStats;
use baylee_client_core::ranks::api::Format;
use baylee_client_core::replay::Perspective;
use baylee_client_core::replay::library::{EntryCheck, Outcome, SourceFilter};
use baylee_client_core::replay::words::ReplayPhrase;
use baylee_core::ids::PlayerId;
use time::Date;

/// The day on which these books are read.
const CHRISTMAS: Date = match Date::from_calendar_date(2026, time::Month::December, 24) {
    Ok(day) => day,
    Err(_) => Date::MIN,
};

/// These decks on a shelf, each with what its page says of it.
pub(super) fn shelf(decks: &[Deck], lang: Lang) -> Shelf {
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
        size: size(deck, lang),
        style: Style::Ramp
            .label()
            .filter(|_| at == 0)
            .map(|style| style.text(lang)),
        waits: if at == 2 { 3 } else { 0 },
        notices: if at == 2 {
            vec![Phrase::DecksUnplayable.fill_count(lang, 3, &[])]
        } else {
            Vec::new()
        },
        filed: if at == 1 {
            vec![
                Phrase::DecksVariantsBadge.fill(lang, &["2"]),
                "Commander night".into(),
                "#budget".into(),
            ]
        } else {
            Vec::new()
        },
        step: Some(how_far(PLAYED, lang)),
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

/// Makes it the house's: nobody has played these, rated or filed them.
pub(super) fn of_the_house(shelf: &mut Shelf) {
    shelf.house = true;
    for shown in &mut shelf.decks {
        *shown = Shown {
            deck: Deck {
                rating: None,
                played: None,
                ..shown.deck.clone()
            },
            id: std::mem::take(&mut shown.id),
            led_by: shown.led_by.take(),
            size: std::mem::take(&mut shown.size),
            ..Shown::default()
        };
    }
}

/// Opens the folders and tags in the list's place, with the first deck's own
/// beside them.
pub(super) fn file(shelf: &mut Shelf) {
    shelf.collections = Some(vec![
        ("Commander night".into(), 3, false),
        ("Lent to friends".into(), 1, false),
        ("#budget".into(), 2, true),
    ]);
    shelf.filing = shelf.decks.first().map(|shown| Filing {
        deck: shown.id.clone(),
        fits: true,
        ..Filing::default()
    });
}

/// The deck's cards and when it was saved, as the lobby says it.
fn size(deck: &Deck, lang: Lang) -> String {
    let now = crate::lobby::parts::now_secs();
    let leaders = deck.size.leaders;
    let summary = DeckSummary {
        copies: deck.size.cards + leaders,
        commanders: (0..leaders).map(|at| at.to_string()).collect(),
        updated_at: now.saturating_sub(3 * 24 * 60 * 60),
        ..DeckSummary::default()
    };
    baylee_client_core::lobby::shelf::meta_line(lang, &summary, now)
}

const PLAYED: DeckPlayStats = DeckPlayStats {
    games_played: 49,
    wins: 31,
    current_streak: 4,
    best_streak: 4,
};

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
pub(super) fn story(whose: Whose, count: usize, lang: Lang) -> Story {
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
            line((n, lang), own, outcome, ranked.then_some((elo, delta)))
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

fn line((n, lang): (usize, Lang), own: bool, outcome: Outcome, elo: Option<(i32, i32)>) -> Line {
    let date = CHRISTMAS - time::Duration::days(i64::try_from(n).unwrap_or(0));
    let calendar = Calendar::on(CHRISTMAS, lang);
    let name = PEOPLE[n % PEOPLE.len()];
    let house = own && elo.is_none();
    let against = match (house, n % 9 == 4) {
        (true, _) => ReplayPhrase::House.text(lang).to_owned(),
        (false, true) => Phrase::BookSomebody.text(lang).to_owned(),
        (false, false) => name.to_owned(),
    };
    let day = calendar.day(date);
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
        month: Some(calendar.month(date)),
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
                chair(
                    ReplayPhrase::You.text(lang),
                    true,
                    Some("Marwyn, the Nurturer"),
                    "G",
                ),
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
            check: EntryCheck::Checked,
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
