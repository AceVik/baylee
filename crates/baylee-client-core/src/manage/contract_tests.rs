//! The contract between the page and the servers: every made-up answer is read
//! whole, and every question and order goes where the gateway takes it.

use central_api::wire::{GatewayOrder, OrderName};
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::ai_results::{AiKind, AiResults};
use super::answers::{Cap, Kind, Overview};
use super::asks::{Order, Question, Sought};
use super::balance::Balance;
use super::card_use::{CardList, CardUse};
use super::cards::{BlockPage, CardPage, Coverage, SetCards, Sets};
use super::central::{
    self, Answer, Approval, Barred, GameResult, ReportState, SetupRead, calendar,
};
use super::connections::Connections;
use super::database::Database;
use super::games::{End, GameDecks, GamePage, Played, Sitter};
use super::log::{Errors, Level, Log};
use super::machine::Machine;
use super::modes::Modes;
use super::notices::{Announcements, Weight};
use super::play_times::People;
use super::players::{Decks, Person, PlayerPage};
use super::server::{Server, UpdateMode};
use super::statistics::Statistics;
use super::sums::change;
use super::tables::Tables;
use super::today::Today;
use super::{Live, made_up};
use crate::lobby::GameListing;

const ID: &str = "019b2f6e-1c00-7b00-8b00-00000000002a";
const BYTES: [u8; 16] = [
    0x01, 0x9b, 0x2f, 0x6e, 0x1c, 0x00, 0x7b, 0x00, 0x8b, 0x00, 0, 0, 0, 0, 0, 0x2a,
];

fn read<T: DeserializeOwned>(text: &str) -> T {
    serde_json::from_str(text).unwrap()
}

/// A reader passes over what it does not know and does without what is not
/// there, so an answer of another age is never an error.
fn lenient<T: DeserializeOwned + Default + PartialEq + std::fmt::Debug>(text: &str) {
    assert_eq!(read::<T>("{}"), T::default());
    let mut tomorrow: Value = read(text);
    tomorrow["a field of tomorrow"] = Value::Bool(true);
    assert_eq!(
        serde_json::from_value::<T>(tomorrow).unwrap(),
        read::<T>(text)
    );
    assert_ne!(read::<T>(text), T::default());
    // A server of yesterday lacks any one field of it, however deep.
    let whole: Value = read(text);
    for path in fields(&whole) {
        let mut yesterday = whole.clone();
        let (parent, field) = path.rsplit_once('/').unwrap();
        let object = yesterday.pointer_mut(parent).unwrap();
        object.as_object_mut().unwrap().remove(field);
        if let Err(why) = serde_json::from_value::<T>(yesterday) {
            panic!("without {path}: {why}");
        }
    }
}

/// Where every named field of `value` is, of a list the first entry's.
fn fields(value: &Value) -> Vec<String> {
    match value {
        Value::Object(object) => object
            .iter()
            .flat_map(|(name, value)| {
                let below = fields(value).into_iter();
                std::iter::once(format!("/{name}"))
                    .chain(below.map(move |field| format!("/{name}{field}")))
            })
            .collect(),
        Value::Array(list) => list.first().map_or_else(Vec::new, |first| {
            fields(first)
                .into_iter()
                .map(|field| format!("/0{field}"))
                .collect()
        }),
        _ => Vec::new(),
    }
}

#[test]
fn an_answer_of_another_age_is_read() {
    lenient::<Statistics>(made_up::STATISTICS);
    lenient::<GamePage>(made_up::GAMES);
    lenient::<PlayerPage>(made_up::PLAYERS);
    lenient::<GameDecks>(made_up::GAME_DECKS);
    lenient::<Person>(made_up::PLAYER);
    lenient::<Decks>(made_up::PLAYER_DECKS);
    lenient::<CardPage>(made_up::CARDS);
    lenient::<BlockPage>(made_up::BLOCKS);
    lenient::<Sets>(made_up::SETS);
    lenient::<SetCards>(made_up::SET);
    lenient::<Announcements>(made_up::ANNOUNCEMENTS);
    lenient::<Tables>(made_up::TABLES);
    lenient::<Server>(made_up::SERVER);
    lenient::<super::settings::Settings>(made_up::SETTINGS);
    lenient::<super::ordered::Orders>(made_up::ORDERS);
    lenient::<CardUse>(made_up::CARD_USE);
    lenient::<super::wanted_cards::WantedCards>(made_up::WANTED_CARDS);
    lenient::<Machine>(made_up::MACHINE);
    lenient::<Database>(made_up::DATABASE);
    lenient::<Today>(made_up::TODAY);
    lenient::<Log>(made_up::LOG);
    lenient::<Errors>(made_up::ERRORS);
    lenient::<Balance>(made_up::BALANCE);
    lenient::<People>(made_up::PEOPLE);
    lenient::<Connections>(made_up::CONNECTIONS);
    lenient::<AiResults>(made_up::AI_RESULTS);
    lenient::<Modes>(made_up::MODES);
}

#[test]
fn a_period_adds_up() {
    let told: Statistics = read(made_up::STATISTICS);
    let days = usize::from(told.days);
    let daily = &told.daily;
    assert_eq!(daily.day.len(), days);
    assert_eq!(daily.players.len(), days);
    assert!(daily.kinds.iter().all(|kind| kind.games.len() == days));
    assert!(
        daily
            .formats
            .iter()
            .all(|format| format.games.len() == days)
    );
    let begun: u64 = daily.kinds.iter().flat_map(|kind| &kind.games).sum();
    assert_eq!(
        begun,
        daily
            .formats
            .iter()
            .flat_map(|format| &format.games)
            .sum::<u64>()
    );
    assert_eq!(begun, told.ends.all());
    let against = told.against;
    assert_eq!(
        begun,
        against.people + against.models + against.house + against.nobody + against.unknown
    );
    assert_eq!(told.lengths.games, begun - told.ends.cut_off);
    assert_eq!(
        told.ends.void(),
        told.ends.closed + told.ends.cut_off,
        "neither has a result"
    );
    assert_eq!(told.kinds.first().unwrap().kind, Played::Ranked);
    assert!(told.kinds[0].lengths.median_secs.is_some());
    assert!(daily.formats.last().unwrap().format.is_none());
    assert!(
        told.commanders
            .iter()
            .all(|commander| commander.decks >= told.listed_from)
    );
    assert!(
        told.colours
            .iter()
            .any(|colours| colours.colours.is_empty())
    );
}

#[test]
fn the_period_before_adds_up_as_the_period_does() {
    let told: Statistics = read(made_up::STATISTICS);
    let before = told.before.expect("the period before");
    let begun: u64 = before.kinds.iter().map(|kind| kind.games).sum();
    assert_eq!(begun, before.ends.all());
    let against = before.against;
    assert_eq!(
        begun,
        against.people + against.models + against.house + against.nobody + against.unknown
    );
    let most = told.daily.players.iter().max().expect("days");
    assert!(
        told.players >= *most,
        "one day's players are the period's too"
    );
    assert!(change(told.players, before.players).is_some_and(|change| change > 0.0));
}

#[test]
fn a_card_has_a_share_only_of_enough_games() {
    let told: CardUse = read(made_up::CARD_USE);
    let uses = told
        .coverage
        .iter()
        .flat_map(|of| [of.now, of.before])
        .chain(told.cards.iter().flat_map(|card| [card.now, card.before]));
    for of in uses {
        assert!(of.decided <= of.decks);
        assert_eq!(of.won.is_some(), of.decided >= told.share_from);
        assert_eq!(of.share().is_some(), of.won.is_some());
        assert!(of.won.is_none_or(|won| won <= of.decided));
    }
    assert!(
        told.coverage
            .iter()
            .all(|of| of.never + of.played <= of.cards)
    );
    let generated = &told.cards[2];
    assert_eq!(generated.coverage, Coverage::Generated);
    assert_eq!((generated.now.cut_off, generated.now.reported), (5, 3));
}

#[test]
fn who_began_and_when_it_ended_is_told_of_enough_games() {
    let told: Balance = read(made_up::BALANCE);
    let now = &told.now;
    let began = now.began.expect("enough games");
    assert!(
        began
            .share()
            .is_some_and(|share| (0.5..0.6).contains(&share))
    );
    let by_format: u64 = now.began_by_format.iter().map(|of| of.share.games).sum();
    assert_eq!(by_format, began.games);
    assert!(now.began_by_format.iter().any(|of| of.format.is_none()));
    let shares = now
        .colours
        .iter()
        .map(|of| of.share)
        .chain(now.commanders.iter().map(|of| of.share))
        .chain(now.deck_sizes.iter().map(|of| of.share));
    for share in shares {
        assert!(share.games >= told.share_from && share.won <= share.games);
    }
    assert!(now.turns.is_sorted_by_key(|of| of.turn));
    assert!(now.turns.last().is_some_and(|of| of.later));
    assert_eq!(told.before.began, None);
}

#[test]
fn people_play_at_the_hours_of_a_week() {
    let told: People = read(made_up::PEOPLE);
    for hours in [&told.hours, &told.hours_before] {
        assert_eq!(hours.len(), 7);
        assert!(hours.iter().all(|day| day.len() == 24));
    }
    assert!(told.away_30 <= told.away_14 && told.away_14 <= told.accounts);
    assert!(told.back.is_some());
}

#[test]
fn a_connection_that_was_lost_came_back_or_the_house_sat_down() {
    let told: Connections = read(made_up::CONNECTIONS);
    for of in [told.now, told.before] {
        assert!(of.back + of.stood_in <= of.lost);
        assert!(of.games_lost <= of.stood_in);
        assert!(of.games_with_a_loss <= of.lost && of.games_with_a_clock <= of.clocks);
        assert_eq!(of.answers.median_ms.is_some(), of.answers.count > 0);
    }
    assert_eq!(told.hours.len(), 24);
    assert_eq!(told.hours[3].median_ms, None);
}

#[test]
fn an_ai_is_told_against_people_and_against_ais() {
    let told: AiResults = read(made_up::AI_RESULTS);
    assert_eq!(told.ais[0].kind, AiKind::House);
    assert_eq!(told.ais[0].name.as_deref(), Some("expert"));
    let model = &told.ais[2];
    assert_eq!(model.kind, AiKind::Model);
    assert!(model.now.stood_in >= model.now.games_stood_in);
    assert!(model.now.stood_in <= model.now.answers);
    assert_eq!(told.ais[3].name, None);
}

#[test]
fn what_is_played_ends_one_way_or_another() {
    let told: Modes = read(made_up::MODES);
    for of in told.modes.iter().flat_map(|mode| [mode.now, mode.before]) {
        let ended = of.won + of.lost + of.drawn + of.abandoned + of.void;
        assert!(ended <= of.begun && of.given_up <= of.won + of.lost);
    }
}

#[test]
fn finished_games_say_how_they_ended_and_who_sat_there() {
    let page: GamePage = read(made_up::GAMES);
    assert_eq!(
        page.next.as_deref(),
        Some(page.games.last().unwrap().id.as_str())
    );
    let table = &page.games[0];
    assert_eq!((table.kind, table.end), (Played::Room, End::Won));
    assert_eq!(table.format.as_deref(), Some("commander"));
    assert_eq!(table.chairs.iter().filter(|chair| chair.won).count(), 1);
    assert_eq!(table.chairs[3].sitter, Sitter::House);
    assert!(table.chairs[3].mind.is_some(), "which level it was");
    assert!(table.chairs[0].commander.is_some() && table.chairs[0].colours.is_some());
    let decks: GameDecks = read(made_up::GAME_DECKS);
    assert!(decks.decks[0].commanders.len() == 1 && !decks.decks[1].sideboard.is_empty());
    let kept: Decks = read(made_up::PLAYER_DECKS);
    assert!(kept.decks.iter().all(|deck| !deck.lines.cards.is_empty()));
    let ranked = &page.games[1];
    assert_eq!(ranked.kind, Played::Ranked);
    assert!(
        ranked
            .chairs
            .iter()
            .all(|chair| chair.player.is_none() && chair.account_id.is_none()),
        "only Central names them"
    );
    let cut = page.games.iter().find(|game| game.end == End::CutOff);
    assert!(cut.is_some_and(|game| game.ended_at.is_none() && game.length_secs.is_none()));
    for kind in Played::ALL {
        let word: Played = serde_json::from_value(kind.key().into()).unwrap();
        assert_eq!(word, kind);
    }
    assert_eq!(read::<Played>(r#""duel of tomorrow""#), Played::Unknown);
    assert_eq!(read::<End>(r#""a way of tomorrow""#), End::Other);
}

#[test]
fn an_account_shows_its_bans_and_never_how_it_signs_in() {
    let page: PlayerPage = read(made_up::PLAYERS);
    assert!(page.total > page.players.len() as u64);
    assert!(page.players.iter().any(|player| player.ban.is_some()));
    let person: Person = read(made_up::PLAYER);
    assert_eq!(person.player.ban.as_ref(), person.bans.first());
    assert!(person.bans.iter().any(|ban| ban.lifted_at.is_some()));
    assert!(!person.games.is_empty() && !person.yourself);
    for text in [made_up::PLAYERS, made_up::PLAYER] {
        for word in ["username", "email", "password", "session", "address"] {
            assert!(!text.contains(word), "{word}");
        }
    }
}

#[test]
fn cards_and_sets_say_how_far_they_play() {
    let found: CardPage = read(made_up::CARDS);
    assert!(found.cards[0].block.as_ref().unwrap().in_force);
    let blocks: BlockPage = read(made_up::BLOCKS);
    let ended = blocks.blocks.iter().position(|block| !block.in_force);
    assert!(
        blocks.blocks[ended.unwrap()..]
            .iter()
            .all(|block| !block.in_force)
    );
    let sets: Sets = read(made_up::SETS);
    let whole = sets.sets.iter().map(|set| set.total).sum::<u32>();
    assert_eq!(sets.pool.total, whole);
    for set in std::iter::once(&sets.pool).chain(&sets.sets) {
        let parts = set.playable() + set.partial + set.unimplemented + set.absent;
        assert_eq!(parts, set.total, "{}", set.code);
        assert!((0.0..=1.0).contains(&set.share()));
    }
    let set: SetCards = read(made_up::SET);
    assert!(
        set.cards
            .iter()
            .filter(|card| card.coverage == Coverage::Partial)
            .all(|card| card.note.is_some())
    );
    assert!((super::cards::SetLine::default().share()).abs() < f64::EPSILON);
}

/// The players read what the administration sees, and a listing without either
/// is a listing.
#[test]
fn an_announcement_is_read_by_everybody() {
    let page: Announcements = read(made_up::ANNOUNCEMENTS);
    let going = &page.announcements[0];
    assert_eq!(going.said.weight, Weight::Maintenance);
    assert!(going.said.starts_at.is_some() && going.shown);
    assert!(
        page.announcements
            .iter()
            .any(|told| told.ended_at.is_some())
    );
    let shown: Vec<_> = page
        .announcements
        .iter()
        .filter(|told| told.shown)
        .map(|told| told.said.clone())
        .collect();
    let listing: GameListing = serde_json::from_value(serde_json::json!({
        "games": [], "announcements": shown,
        "lines": [{"id": "l", "game_id": "g", "text": "Ten minutes left.", "at": "2026-12-24T18:30:00Z"}],
    }))
    .unwrap();
    assert_eq!(listing.announcements, shown);
    assert_eq!(listing.lines[0].text, "Ten minutes left.");
    let before: GameListing = read(r#"{"games": []}"#);
    assert!(before.announcements.is_empty() && before.lines.is_empty());
    for weight in [Weight::Note, Weight::Warning, Weight::Maintenance] {
        let word: Weight = serde_json::from_value(weight.key().into()).unwrap();
        assert_eq!(word, weight);
    }
    assert_eq!(read::<Weight>(r#""alarm of tomorrow""#), Weight::Note);
}

#[test]
fn a_table_may_not_say_how_it_stands() {
    let now: Tables = read(made_up::TABLES);
    assert_eq!(now.tables[0].life.as_deref(), Some(&[34, 12, 40, 21][..]));
    assert_eq!(now.tables[0].asked[0].seat, 1);
    assert!(now.tables.iter().any(|table| table.life.is_none()));
    assert!(now.tables.iter().any(|table| table.remove));
    assert!(now.tables.iter().any(|table| !table.say));
}

#[test]
fn the_servers_columns_are_as_long_as_its_time() {
    let told: Server = read(made_up::SERVER);
    let history = &told.history;
    let points = history.at.len();
    assert_eq!(
        points as u64 * u64::from(told.step_secs),
        u64::from(told.hours) * 3600
    );
    for column in [
        &history.cpu,
        &history.mem_used,
        &history.disk_used,
        &history.sockets,
        &history.games,
        &history.requests,
        &history.errors,
        &history.db_ms,
        &history.db_ms_max,
        &history.people,
        &history.answer_ms,
        &history.net_in,
        &history.net_out,
    ] {
        assert_eq!(column.len(), points);
        assert!(column.iter().any(Option::is_none), "it was away");
    }
    assert_eq!(told.engines.iter().filter(|build| build.current).count(), 1);
    assert!(told.backup.is_some() && told.disk.is_some());
}

/// A gateway from before the operator's cap says nothing of it, and one after
/// this client may have a word it does not know: neither offers more than the
/// orders about play.
#[test]
fn a_gateway_that_does_not_say_what_may_be_ordered_offers_what_it_always_did() {
    for (said, cap) in [
        ("", Cap::Play),
        (r#""orders": "all","#, Cap::All),
        (r#""orders": "play","#, Cap::Play),
        (r#""orders": "off","#, Cap::Off),
        (r#""orders": "some","#, Cap::Play),
    ] {
        let overview: Overview = read(&format!(r#"{{"role": "gateway", {said} "stats": {{}}}}"#));
        assert_eq!(overview.orders, cap, "{said}");
    }
}

/// A Central from before its administrators' orders of 0.6.0 says nothing of them, and
/// one after says that nothing holds: the page offers them there alone.
#[test]
fn central_says_whether_it_takes_an_administrators_orders() {
    let account = |bar: &str| {
        let told = format!(r#"{{"answer": "account", "account": {{}}, "gateways": []{bar}}}"#);
        match Answer::read(read(&told)) {
            Ok(Answer::Account { barred, .. }) => barred,
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(account(""), Barred::Unsaid);
    assert_eq!(account(r#", "bar": null"#), Barred::No);
    let told = account(r#", "bar": {"since": 1, "until": 2, "reason": "Why"}"#);
    assert!(matches!(told, Barred::Held(bar) if bar.reason == "Why"));
    let ais = Answer::read(read(r#"{"answer": "ai_players", "players": []}"#));
    let Ok(Answer::AiPlayers {
        most_daily_games, ..
    }) = ais
    else {
        panic!("AI players");
    };
    assert_eq!(most_daily_games, None);
}

/// What Central itself writes for its calendar is what this client reads.
#[test]
fn centrals_calendar_is_read_as_central_writes_it() {
    use central_api::admin::calendar as real;
    let day = 86_400;
    let written = real::Calendar {
        ladder: vec![real::LadderSeason {
            id: [1; 16],
            starts_at: 0,
            ends_at: None,
            players: 12,
            matches: 30,
        }],
        stock: vec![real::stock("daily", day, 5, &[0, day])],
        entries: [
            real::Standing::Published,
            real::Standing::Withdrawn,
            real::Standing::Prepared,
        ]
        .map(|standing| real::Entry {
            id: [2; 16],
            kind: "tower".into(),
            starts_at: 0,
            ends_at: 7 * day,
            standing,
        })
        .into(),
    };
    let told: calendar::Calendar =
        serde_json::from_value(serde_json::to_value(&written).unwrap()).unwrap();
    assert_eq!(told.ladder[0].players, 12);
    assert_eq!(
        (told.stock[0].days, told.stock[0].until),
        (1, Some(2 * day))
    );
    let standings: Vec<_> = told.entries.iter().map(|entry| entry.standing).collect();
    assert_eq!(
        standings,
        [
            calendar::Standing::Published,
            calendar::Standing::Withdrawn,
            calendar::Standing::Prepared
        ]
    );
    let Ok(Answer::Seasons { calendar }) = Answer::read(read(made_up::central::SEASONS)) else {
        panic!("the seasons");
    };
    assert!(calendar.entries.len() > 20 && calendar.stock.len() == 2);
}

/// Every answer of Central's, and what is worth a check in each.
#[test]
#[expect(clippy::too_many_lines, reason = "one answer after the other")]
fn centrals_answers_are_read() {
    use made_up::central as told;
    let answer = |text: &str| Answer::read(read(text)).unwrap();
    let Answer::Overview { overview } = answer(told::OVERVIEW) else {
        panic!("an overview");
    };
    assert!(overview.gateways_pending > 0);
    let Answer::Statistics { statistics } = answer(told::STATISTICS) else {
        panic!("statistics");
    };
    let cohort = |day| statistics.cohorts.iter().find(|cohort| cohort.day == day);
    assert!(!statistics.retention.is_empty());
    for cell in &statistics.retention {
        assert!(cohort(cell.cohort).unwrap().count >= cell.accounts);
    }
    let Answer::Countries { counts } = answer(told::COUNTRIES) else {
        panic!("countries");
    };
    assert!(counts.iter().any(|count| count.count.is_none()));
    let Answer::Games { games, next } = answer(told::GAMES) else {
        panic!("games");
    };
    assert_eq!(next, Some(games.last().unwrap().id));
    assert_eq!(games[0].players[0].result, GameResult::Win);
    assert!(
        games
            .iter()
            .flat_map(|game| &game.players)
            .any(|player| player.ai.is_some())
    );
    let Answer::Seated {
        games,
        switched_off: false,
    } = answer(told::SEATED)
    else {
        panic!("who sits in a ranked game");
    };
    let kept_back = Answer::read(serde_json::json!({
        "answer": "seated", "games": [], "switched_off": true,
    }));
    assert!(matches!(
        kept_back,
        Ok(Answer::Seated { games, switched_off: true }) if games.is_empty()
    ));
    let [person, model] = &games[0].players[..] else {
        panic!("two players");
    };
    assert!(person.ai.is_none() && model.ai.is_some());
    assert!(
        person.rating.is_some_and(|rating| rating.rank.is_some()),
        "the rank is read"
    );
    let Answer::Accounts { accounts, more } = answer(told::ACCOUNTS) else {
        panic!("accounts");
    };
    assert!(
        more && accounts
            .iter()
            .any(|account| account.display_name.is_none())
    );
    let Answer::Account {
        account,
        gateways,
        barred: Barred::Held(bar),
    } = answer(told::ACCOUNT)
    else {
        panic!("an account that is kept out of ranked matches");
    };
    assert!(account.tag.is_some() && gateways[0].approved);
    assert_eq!(account.barred_until, Some(bar.until));
    let Answer::AiPlayers {
        players,
        most_daily_games: Some(_),
    } = answer(told::AI_PLAYERS)
    else {
        panic!("AI players");
    };
    assert!(players.iter().any(|player| !player.enabled));
    assert_eq!(players[0].runner.setup, SetupRead::Current);
    let Answer::AiSettings { settings, .. } = answer(told::AI_SETTINGS) else {
        panic!("settings");
    };
    assert!(central_api::admin::AiSettings::from(settings).valid());
    let Answer::Reports { reports, total } = answer(told::REPORTS) else {
        panic!("reports");
    };
    assert!(total > reports.len() as u64);
    for report in &reports {
        let state = report.status.status().unwrap();
        assert_eq!(
            serde_json::to_value(state).unwrap(),
            serde_json::to_value(state).unwrap()
        );
        assert_ne!(report.status, ReportState::Unknown);
    }
    let Answer::Report { report } = answer(told::REPORT) else {
        panic!("a report");
    };
    assert_eq!(report.notes.len() as u32, report.report.notes);
    let Answer::Gateways { gateways, .. } = answer(told::GATEWAYS) else {
        panic!("gateways");
    };
    assert_eq!(gateways[0].state, Approval::Pending);
    let Answer::Audit { events, .. } = answer(told::AUDIT) else {
        panic!("the audit trail");
    };
    assert!(events.iter().any(|event| event.actor.is_none()));
    assert_eq!(
        answer(r#"{"answer":"a page of tomorrow","x":1}"#),
        Answer::Unknown
    );
}

#[test]
fn central_names_accounts_as_the_gateway_does() {
    assert_eq!(central::written(BYTES), ID);
    assert_eq!(
        central::handle(Some("Ada"), Some(7)).as_deref(),
        Some("Ada#0007")
    );
    assert_eq!(central::handle(Some("Ada"), None).as_deref(), Some("Ada"));
    assert_eq!(central::handle(None, Some(7)), None);
}

#[test]
fn centrals_ladder_says_how_ratings_move_and_who_was_filled_in() {
    let Answer::Ladder { ladder } = Answer::read(read(made_up::central::LADDER)).unwrap() else {
        panic!("no ladder");
    };
    for format in &ladder.formats {
        for spread in [&format.people, &format.ais] {
            let accounts: u64 = spread.steps.iter().map(|step| step.accounts).sum();
            assert_eq!(accounts, spread.accounts);
            assert!(spread.steps.is_sorted_by_key(|step| step.from));
        }
    }
    let now = ladder.now;
    assert!(now.people.gained + now.ais.gained > 0, "the ladder rises");
    assert!(now.filled_share().is_some_and(|share| share < 0.5));
    assert!(now.median_wait_secs <= now.p90_wait_secs);
    assert_eq!(ladder.before.waits, 0);
    assert_eq!(ladder.before.median_wait_secs, None);

    let results = Answer::read(read(made_up::central::AI_RESULTS)).unwrap();
    let Answer::AiResults { players } = results else {
        panic!("no results");
    };
    assert_eq!(players[0].kind, AiKind::House);
    let tally = players[0].now.people;
    assert_eq!(tally.won + tally.drawn + tally.lost(), tally.games);
}

#[test]
fn centrals_tasks_and_tower_say_how_they_went() {
    let tasks = Answer::read(read(made_up::central::CHALLENGES)).unwrap();
    let Answer::Challenges { challenges } = tasks else {
        panic!("no tasks");
    };
    let floors = challenges.tower.floors.iter().map(|floor| floor.tries);
    let tries = challenges
        .kinds
        .iter()
        .flat_map(|kind| [kind.now, kind.before])
        .chain(challenges.tasks.iter().map(|task| task.tries))
        .chain(floors);
    for of in tries {
        assert!(of.won + of.lost + of.given_up + of.void <= of.begun);
        assert!(of.players <= of.begun);
    }
    for runs in [&challenges.tower.now, &challenges.tower.before] {
        assert_eq!(
            runs.conquered + runs.exhausted + runs.given_up + runs.open,
            runs.begun
        );
        assert_eq!(runs.cleared.iter().sum::<u64>(), runs.begun);
    }
}

#[test]
fn centrals_chat_is_told_in_counts() {
    let health = Answer::read(read(made_up::central::CHAT_HEALTH)).unwrap();
    let Answer::ChatHealth { chat } = health else {
        panic!("no chat");
    };
    let days: u64 = chat.days.iter().map(|day| day.accepted).sum();
    assert_eq!(days, chat.now.accepted);
    let refused: u64 = chat.now.refused.iter().map(|of| of.count).sum();
    assert_eq!(
        refused,
        chat.days.iter().map(|day| day.refused).sum::<u64>()
    );
}

#[test]
fn the_decks_have_an_address_of_their_own() {
    assert_eq!(
        Question::GameDecks { game: ID.into() }.path(),
        format!("/manage/games/{ID}/decks")
    );
    assert_eq!(
        Question::PlayerDecks { id: ID.into() }.path(),
        format!("/manage/players/{ID}/decks")
    );
}

#[test]
fn what_is_asked_of_the_machine_names_its_address() {
    let path = |question: Question| question.path();
    assert_eq!(
        path(Question::Server { hours: 24 }),
        "/manage/server?hours=24"
    );
    let log = |text: &str, before| {
        path(Question::Log {
            level: Level::Warn,
            text: text.into(),
            before,
        })
    };
    assert_eq!(log(" ", None), "/manage/log?level=warn");
    assert_eq!(
        log("a&b=ü", Some(7)),
        "/manage/log?level=warn&find=a%26b%3D%C3%BC&before=7"
    );
    assert_eq!(path(Question::Errors { days: 7 }), "/manage/errors?days=7");
    assert_eq!(path(Question::Today { since: None }), "/manage/today");
}

#[test]
fn a_list_is_asked_for_page_by_page() {
    let wanted = |offset| Question::WantedCards { offset }.path();
    assert_eq!(wanted(0), "/manage/cards/wanted");
    assert_eq!(wanted(500), "/manage/cards/wanted?offset=500");
}

#[test]
fn a_question_names_its_address() {
    let path = |question: Question| question.path();
    assert_eq!(
        path(Question::CardUse {
            days: 7,
            list: CardList::Played,
            coverage: None,
            offset: 0
        }),
        "/manage/statistics/cards?days=7&list=played"
    );
    assert_eq!(
        path(Question::CardUse {
            days: 365,
            list: CardList::Faults,
            coverage: Some(Coverage::Generated),
            offset: 50
        }),
        "/manage/statistics/cards?days=365&list=faults&coverage=generated&offset=50"
    );
    let balance = |people_only| {
        path(Question::Balance {
            days: 30,
            people_only,
        })
    };
    assert_eq!(balance(false), "/manage/statistics/balance?days=30");
    assert_eq!(
        balance(true),
        "/manage/statistics/balance?days=30&people_only=true"
    );
    for (question, last) in [
        (Question::People { days: 90 }, "people"),
        (Question::Connections { days: 90 }, "connections"),
        (Question::AiResults { days: 90 }, "ai"),
        (Question::Modes { days: 90 }, "modes"),
    ] {
        assert_eq!(path(question), format!("/manage/statistics/{last}?days=90"));
    }
    assert_eq!(
        path(Question::Statistics { days: 30 }),
        "/manage/statistics?days=30"
    );
    assert_eq!(path(Question::Games(Sought::default())), "/manage/games");
    let sought = Sought {
        kind: Some(Played::Draft),
        format: Some("commander".into()),
        player: Some(ID.into()),
        name: Some("Ada".into()),
        day: Some("2026-12-24".into()),
        before: Some("b".into()),
    };
    assert_eq!(
        path(Question::Games(sought)),
        format!(
            "/manage/games?kind=draft&format=commander&player={ID}&name=Ada&day=2026-12-24&before=b"
        )
    );
    let players = |text: &str, offset| {
        path(Question::Players {
            text: text.into(),
            offset,
        })
    };
    assert_eq!(players("", 0), "/manage/players");
    assert_eq!(
        players("#af03 &x=1", 50),
        "/manage/players?q=%23af03+%26x%3D1&offset=50"
    );
    assert_eq!(
        path(Question::Player { id: ID.into() }),
        format!("/manage/players/{ID}")
    );
    assert_eq!(
        path(Question::Cards {
            text: "Jötun".into()
        }),
        "/manage/cards?q=J%C3%B6tun"
    );
    assert_eq!(path(Question::Blocks { offset: 0 }), "/manage/cards/blocks");
    assert_eq!(
        path(Question::Set { code: "arn".into() }),
        "/manage/sets/arn"
    );
    assert_eq!(path(Question::Settings), "/manage/settings");
    assert_eq!(path(Question::Orders { before: None }), "/manage/orders");
    let before = Some(ID.to_owned());
    assert_eq!(
        path(Question::Orders { before }),
        format!("/manage/orders?before={ID}")
    );
    // What is no id leads nowhere else.
    for text in ["", "..", "a/b", "a?b", "a#b", "%2e%2e", &"a".repeat(65)] {
        assert_eq!(
            path(Question::Player { id: text.into() }),
            "/manage/players/-"
        );
    }
}

#[test]
fn an_order_goes_where_its_token_says() {
    let id = || ID.to_owned();
    let line = || "Be kind.".to_owned();
    let until = || Some("2026-12-31T12:00:00Z".to_owned());
    for (order, path, token, body) in [
        (
            Order::Ban {
                account: id(),
                reason: line(),
                until: until(),
            },
            format!("/manage/players/{ID}/ban"),
            GatewayOrder::Ban { account: BYTES },
            r#"{"reason":"Be kind.","token":"t","until":"2026-12-31T12:00:00Z"}"#,
        ),
        (
            Order::LiftBan { account: id() },
            format!("/manage/players/{ID}/unban"),
            GatewayOrder::LiftBan { account: BYTES },
            r#"{"token":"t"}"#,
        ),
        (
            Order::BlockCard {
                card: 7,
                reason: line(),
                until: None,
            },
            "/manage/cards/blocks".into(),
            GatewayOrder::BlockCard { card: 7 },
            r#"{"card":7,"reason":"Be kind.","token":"t","until":null}"#,
        ),
        (
            Order::LiftBlock { block: id() },
            format!("/manage/cards/blocks/{ID}/lift"),
            GatewayOrder::LiftBlock { block: BYTES },
            r#"{"token":"t"}"#,
        ),
        (
            Order::Announce {
                text: line(),
                weight: Weight::Maintenance,
                starts_at: until(),
                until: "2026-12-31T13:00:00Z".into(),
            },
            "/manage/announcements".into(),
            GatewayOrder::Announce {},
            r#"{"starts_at":"2026-12-31T12:00:00Z","text":"Be kind.","token":"t","until":"2026-12-31T13:00:00Z","weight":"maintenance"}"#,
        ),
        (
            Order::EndAnnouncement { announcement: id() },
            format!("/manage/announcements/{ID}/end"),
            GatewayOrder::EndAnnouncement {
                announcement: BYTES,
            },
            r#"{"token":"t"}"#,
        ),
        (
            Order::Say {
                game: id(),
                text: line(),
            },
            format!("/manage/games/{ID}/say"),
            GatewayOrder::Say { game: BYTES },
            r#"{"text":"Be kind.","token":"t"}"#,
        ),
        (
            Order::Remove {
                game: id(),
                account: id(),
            },
            format!("/manage/games/{ID}/remove"),
            GatewayOrder::Remove {
                game: BYTES,
                account: BYTES,
            },
            r#"{"account":"019b2f6e-1c00-7b00-8b00-00000000002a","token":"t"}"#,
        ),
    ] {
        assert_eq!(order.path(), path);
        assert_eq!(order.token(), Some(token));
        let said: Value = order.body("t");
        assert_eq!(said, read::<Value>(body), "{path}");
    }
    let nobody = Order::LiftBan {
        account: "guest".into(),
    };
    assert_eq!(nobody.token(), None, "there is nobody to ask Central about");
}

/// An order about the gateway itself goes to one address, and what it says there
/// is what Central signed.
#[test]
fn an_order_about_the_gateway_says_what_was_signed() {
    for (order, token, body) in [
        (
            Order::update_mode(UpdateMode::Tell).expect("a switch"),
            GatewayOrder::SetSwitch {
                switch: OrderName::new("updates").expect("a name"),
                to: OrderName::new("tell").expect("a name"),
            },
            r#"{"token":"t","order":{"order":"set_switch","switch":"updates","to":"tell"}}"#,
        ),
        (
            Order::update_yes("0.6.1-beta.1").expect("a version"),
            GatewayOrder::AgreeToUpdate {
                version: OrderName::new("0.6.1-beta.1").expect("a name"),
            },
            r#"{"token":"t","order":{"order":"agree_to_update","version":"0.6.1-beta.1"}}"#,
        ),
    ] {
        assert_eq!(order.path(), "/manage/orders");
        assert_eq!(order.token(), Some(token));
        assert_eq!(order.body("t"), read::<Value>(body));
    }
    assert_eq!(Order::update_yes("../agent"), None, "that is no version");
}

/// `GET /manage/live` knows the kinds of the finished games too.
#[test]
fn a_running_table_has_the_words_of_a_finished_game() {
    for kind in Played::ALL {
        let live: Live = serde_json::from_value(serde_json::json!({
            "tables": [{"id": "g", "kind": kind.key()}]
        }))
        .unwrap();
        let same = matches!(
            (kind, live.tables[0].kind),
            (Played::Room | Played::Unknown, Kind::Room)
                | (Played::Ranked, Kind::Ranked)
                | (Played::Draft, Kind::Draft)
                | (Played::Adventure, Kind::Adventure)
                | (Played::Challenge, Kind::Challenge)
                | (Played::Tower, Kind::Tower)
                | (Played::Lab, Kind::Lab)
        );
        assert!(same, "{kind:?}");
    }
}

#[test]
fn inspection_reads_answers_of_another_age() {
    use super::{configuration, database, detail, machine, ordered, players, range, search};
    lenient::<configuration::Configuration>(
        r#"{"rows":[{"name":"DATABASE_URL","value":"set","masked":true}],"toml":"..."}"#,
    );
    lenient::<detail::RunningGame>(
        r#"{"id":"g","waiting":[{"seat":0,"waited_ms":123}],"samples":{"rss":[42,null]}}"#,
    );
    lenient::<detail::GameTimeline>(
        r#"{"turns":[{"turn":1,"seats":[{"life":20,"cards":7,"used_ms":200}]}],"tape":"/manage/games/g/tape"}"#,
    );
    lenient::<detail::RecordPage>(r#"{"lines":[{"kind":"end"}],"total":1}"#);
    lenient::<players::Activity>(
        r#"{"connections":[3],"groups":[{"by":"hour","label":"18","games":2}],"bans":[]}"#,
    );
    lenient::<database::Detail>(
        r#"{"tables":[{"table":"audit","indexed":3}],"backup":{"bytes":800,"drill_ok":false},"readings":[{"series":"growth","amount":42}]}"#,
    );
    lenient::<range::Counts>(
        r#"{"rows":[{"series":"return_1","n":9,"eligible":11}],"conversions":null}"#,
    );
    lenient::<machine::Resources>(
        r#"{"current":[{"anonymous":80,"files":42}],"daily":[{"mean":5.5}],"disk":[{"kind":"state","bytes":42}]}"#,
    );
    lenient::<ordered::Orders>(r#"{"orders":[{"action":"limit.set","was":"10","became":"40"}]}"#);
    let hits = r#"{"hits":[{"kind":"tomorrow","label":"new"},{"kind":"log","id":"engine"}]}"#;
    lenient::<search::Results>(hits);
    let found: search::Results = read(hits);
    assert_eq!(found.hits[0].kind, search::Kind::Other);
    assert_eq!(found.hits[1].kind, search::Kind::Log);
}
