//! The games of a book, as the Games chapter writes them: what the filters
//! leave, in order, and in words. The reader's own come out of three lists
//! (`client-core`'s `profilebook::story`), a visitor's out of what Central
//! shows of that player and nothing else.

use super::shelf::Written;
use super::{Listed, Told};
use crate::lobby::replays::{self, Online, local_offset, local_time, seat_deck, seat_name};
use crate::lobby::{Field, LobbyState, replay_matchups};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::profilebook::story::{
    self, Figures, Game, Known, Opponent, Order, Row, Seats,
};
use baylee_client_core::ranks::api::Format;
use baylee_client_core::ranks::format_name;
use baylee_client_core::replay::library::{
    Entry, EntryCheck, EntrySource, Outcome, Player, ResultFilter, SourceFilter,
};
use baylee_client_core::replay::words::ReplayPhrase;
use baylee_client_core::replay::{Perspective, Perspectives};
use baylee_client_core::social::text::clean_name;
use baylee_core::ids::PlayerId;
use time::{Date, Duration};

/// Somebody at the table.
#[derive(Clone, PartialEq, Debug, Default)]
pub(crate) struct Chair {
    pub name: String,
    pub you: bool,
    /// Its commander's name.
    pub deck: Option<String>,
    pub colours: String,
}

/// What the page beside the list says of a recorded game, and offers.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Recorded {
    /// Its place in the library, for the presses.
    pub entry: usize,
    pub chairs: Vec<Chair>,
    pub turns: Option<u32>,
    pub minutes: Option<u64>,
    /// Kept on this computer.
    pub here: bool,
    /// How far it is known to play the same today.
    pub check: EntryCheck,
    /// Whether this device can show it.
    pub watch: bool,
    /// From where, by the names of the chairs.
    pub from: Vec<(Perspective, ReplayPhrase)>,
    /// Whether others see the reader's hand and deck in it, where that is
    /// the reader's to say.
    pub shared: Option<bool>,
    pub archived: bool,
}

/// One game.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Line {
    /// What it is known by, whatever stands before it in the list.
    pub key: String,
    pub outcome: Outcome,
    /// The month that begins with it, while the games stand by their dates.
    pub month: Option<String>,
    pub day: String,
    /// The day in full, and the hour where one is known.
    pub when: String,
    /// The ladder's format.
    pub format: Option<Format>,
    pub against: String,
    /// The handle of an opponent whose book can be opened.
    pub handle: Option<String>,
    /// The Elo after it, and what it changed.
    pub elo: Option<(i32, i32)>,
    /// The same of the deck.
    pub deck_elo: Option<(i32, i32)>,
    pub recorded: Option<Recorded>,
}

/// Whether there are older games than those that stand here.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Older {
    /// None, or nobody can say.
    #[default]
    None,
    /// They can be asked for: Central's, or the gateway's alone.
    More {
        central: bool,
    },
    Reading,
    /// They could not be read.
    Failed {
        central: bool,
    },
}

/// The chapter.
#[derive(Clone, PartialEq, Debug, Default)]
#[allow(clippy::struct_excessive_bools)] // independent facts of one chapter
pub(crate) struct Story {
    /// Whether the book has it at all.
    pub told: bool,
    /// Whether it only says that a visitor is shown none.
    pub closed: bool,
    pub games: Vec<Line>,
    /// How many there are without the filters.
    pub total: usize,
    pub search: Written,
    pub source: SourceFilter,
    pub result: Option<Outcome>,
    pub seats: Seats,
    pub order: Order,
    pub filtered: bool,
    /// Whether the gateway keeps games of this reader.
    pub online: bool,
    pub older: Older,
    /// What the recorded ones come to.
    pub figures: Option<Figures>,
    /// The commanders met most, in words.
    pub matchups: Vec<String>,
}

/// The calendar a page is written from.
#[derive(Clone, Copy)]
pub(crate) struct Calendar {
    lang: Lang,
    offset: i32,
    today: Date,
}

impl Calendar {
    fn now(lang: Lang) -> Self {
        let offset = local_offset();
        let ms = crate::lobby::parts::now_secs().saturating_mul(1000);
        Self {
            lang,
            offset,
            today: local_time(ms, offset).map_or(Date::MIN, time::OffsetDateTime::date),
        }
    }

    /// As it is read on this day.
    #[cfg(any(test, feature = "dev-control"))]
    pub fn on(today: Date, lang: Lang) -> Self {
        Self {
            lang,
            offset: 0,
            today,
        }
    }

    /// A day in a word or two; its year where that is not this one.
    pub fn day(self, day: Date) -> String {
        match (self.today - day).whole_days() {
            0 => ReplayPhrase::Today.text(self.lang).to_owned(),
            1 => ReplayPhrase::Yesterday.text(self.lang).to_owned(),
            _ if day.year() == self.today.year() => self.lang.month_day(day),
            _ => format!("{} {}", self.lang.month_day(day), day.year()),
        }
    }

    pub fn month(self, day: Date) -> String {
        format!("{} {}", self.lang.month_name(day.month()), day.year())
    }
}

/// The calendar day a game of Central's ended on. It is said as it stands:
/// it belongs to no time zone.
fn day_of(game: &Game) -> Date {
    let first = Date::from_ordinal_date(1970, 1).unwrap_or(Date::MIN);
    let days = i32::try_from(game.day).unwrap_or(0);
    first
        .checked_add(Duration::days(days.into()))
        .unwrap_or(Date::MIN)
}

/// Who sat opposite, and the handle of a book that can be opened. The name was
/// chosen by that player: it is shown as text and cleaned of what does not show.
fn opponent(of: &Opponent, lang: Lang) -> (String, Option<String>) {
    match of {
        Opponent::Unnamed => (Phrase::BookSomebody.text(lang).to_owned(), None),
        Opponent::Person { name, tag } => (clean_name(name), Some(format!("{name}#{tag:04}"))),
        Opponent::Ai { name, tag, .. } => {
            let handle = format!("{name}#{tag:04}");
            let shown = baylee_client_core::aiplayers::named(&handle, lang);
            (clean_name(&shown), Some(handle))
        }
    }
}

/// The others at the table in one line.
fn against(entry: &Entry, lang: Lang) -> String {
    let mut others = entry.players.iter().filter(|player| !player.you);
    let first = others.next().map(|player| seat_name(player, lang));
    match (first, others.count()) {
        (None, _) => String::new(),
        (Some(name), 0) => name,
        (Some(name), more) => format!("{name} + {more}"),
    }
}

fn recorded(at: usize, entry: &Entry, state: &LobbyState) -> Recorded {
    let lang = state.lobby.lang();
    let seat = PlayerId::new(entry.seat);
    let chair = |player: &Player| {
        let (deck, colours) = seat_deck(entry, player);
        Chair {
            name: seat_name(player, lang),
            you: player.you,
            deck,
            colours,
        }
    };
    let from = [
        (Perspective::Seat(seat), ReplayPhrase::YourSeat),
        (Perspective::Public, ReplayPhrase::TheTable),
        (Perspective::AllHands(seat), ReplayPhrase::AllHands),
    ];
    let offers = |can: Perspectives| from.into_iter().filter(move |(from, _)| can.offers(*from));
    Recorded {
        entry: at,
        chairs: entry.players.iter().map(chair).collect(),
        turns: entry.turns,
        minutes: entry.minutes(),
        here: entry.is_local(),
        check: entry.check,
        watch: replays::SHOWN,
        from: if replays::SHOWN {
            offers(entry.can).collect()
        } else {
            Vec::new()
        },
        shared: entry.sharing,
        archived: entry.archived,
    }
}

/// What a recorded game is known by, wherever it stands in the library.
pub(crate) fn kept_as(entry: &Entry) -> String {
    match &entry.source {
        EntrySource::Local { file } => format!("file {file}"),
        EntrySource::Hosted { gateway, game } => format!("{gateway} {game} {}", entry.seat),
    }
}

fn key(row: &Row, known: &Known) -> String {
    if let Some(at) = row.entry {
        return kept_as(&known.entries[at]);
    }
    if let Some(seen) = row.seen.map(|at| &known.seen[at]) {
        return format!("seen {}", uuid::Uuid::from_bytes(seen.id));
    }
    // Central gives no number, and needs none: the Elo it left is its own.
    row.central.map_or_default(|at| {
        let game = &known.central[at];
        format!(
            "central {} {:?} {} {}",
            game.day, game.format, game.elo, game.delta
        )
    })
}

fn line(row: &Row, known: &Known, state: &LobbyState, calendar: Calendar) -> Line {
    let lang = calendar.lang;
    let game = row.central.map(|at| &known.central[at]);
    let entry = row.entry.map(|at| (at, &known.entries[at]));
    let at = row
        .at(known)
        .and_then(|ms| local_time(u64::try_from(ms).ok()?, calendar.offset));
    let date = at.map(time::OffsetDateTime::date).or(game.map(day_of));
    let (named, handle) = game.map_or((None, None), |game| {
        let (name, handle) = opponent(&game.opponent, lang);
        (Some(name), handle)
    });
    let said = entry.map(|(_, entry)| against(entry, lang));
    // Central names whoever may be named, as they are called today; where it
    // says no more than "a player", the table's own list may know the name.
    let against = match (named, said) {
        (Some(name), _) if handle.is_some() => name,
        (_, Some(name)) if !name.is_empty() => name,
        (Some(name), _) => name,
        _ => Phrase::BookSomebody.text(lang).to_owned(),
    };
    let day = date.map_or_default(|date| calendar.day(date));
    Line {
        key: key(row, known),
        outcome: row.outcome(known),
        month: date.map(|date| calendar.month(date)),
        when: at.map_or_else(
            || day.clone(),
            |at| format!("{day}, {:02}:{:02}", at.hour(), at.minute()),
        ),
        day,
        format: row.format(known),
        against,
        handle,
        elo: row.elo(known),
        deck_elo: row.seen.map(|at| known.seen[at].deck),
        recorded: entry.map(|(at, entry)| recorded(at, entry, state)),
    }
}

/// Leaves each month only on the first of its games.
fn by_month(games: &mut [Line]) {
    let mut last = None;
    for game in games {
        if game.month == last {
            game.month = None;
        } else {
            last.clone_from(&game.month);
        }
    }
}

/// What Central shows of another player's games.
pub(super) fn visited(listed: Option<&Listed>, lang: Lang) -> Story {
    let Some(listed) = listed else {
        return Story::default();
    };
    let calendar = Calendar::now(lang);
    let mut games: Vec<Line> = listed
        .games
        .iter()
        .enumerate()
        .map(|(at, game)| {
            let (against, handle) = opponent(&game.opponent, lang);
            let date = day_of(game);
            Line {
                key: at.to_string(),
                outcome: story::outcome(game.result),
                month: Some(calendar.month(date)),
                day: calendar.day(date),
                when: calendar.day(date),
                format: Some(game.format),
                against,
                handle,
                elo: Some((game.elo, game.delta)),
                deck_elo: None,
                recorded: None,
            }
        })
        .collect();
    by_month(&mut games);
    Story {
        told: true,
        closed: listed.closed,
        total: games.len(),
        games,
        older: older(Some(listed), None),
        ..Story::default()
    }
}

/// Whether there is more to read, at Central or at the gateway.
fn older(central: Option<&Listed>, gateway: Option<(Online, bool)>) -> Older {
    let (online, more) = gateway.unwrap_or((Online::Read, false));
    if central.is_some_and(|list| list.reading) || matches!(online, Online::Asking(_)) {
        Older::Reading
    } else if central.is_some_and(|list| list.failed) {
        Older::Failed { central: true }
    } else if online == Online::Missed {
        Older::Failed { central: false }
    } else if central.is_some_and(|list| list.more) {
        Older::More { central: true }
    } else if more {
        Older::More { central: false }
    } else {
        Older::None
    }
}

/// The commanders met most, of the games of two that are kept.
fn matchups(entries: &[Entry]) -> Vec<String> {
    replay_matchups::matchups(entries)
        .iter()
        .filter_map(|pair| {
            let own = replays::card_name(pair.own)?;
            let other = replays::card_name(pair.opponent)?;
            let share = pair.wins * 100 / pair.games();
            Some(format!(
                "{own} \u{2192} {other}: {} / {} / {} \u{b7} {share}%",
                pair.wins, pair.losses, pair.draws
            ))
        })
        .take(3)
        .collect()
}

/// Reads the reader's own.
pub(super) fn own(state: &LobbyState, told: &Told) -> Story {
    let lang = state.lobby.lang();
    let ui = &state.replays;
    let online = state.can_use_server_replays();
    let entries = ui.library.entries();
    let known = Known {
        gateway: &state.gateway,
        entries,
        seen: &told.seen,
        central: told.played.as_ref().map_or(&[], |list| &list.games),
    };
    let mut filters = ui.filters.clone();
    if !online && matches!(filters.source, SourceFilter::Online | SourceFilter::House) {
        filters.source = SourceFilter::All;
    }
    state
        .lobby
        .field(Field::ReplaySearch)
        .clone_into(&mut filters.query);
    let mut rows = story::rows(&known);
    let archived = entries.iter().filter(|entry| entry.archived).count();
    let total = if filters.source == SourceFilter::Archived {
        archived
    } else {
        rows.len() - archived
    };
    let named = |row: &Row| {
        let mut words = Vec::new();
        if let Some(game) = row.central.map(|at| &known.central[at]) {
            words.push(opponent(&game.opponent, lang).0);
        }
        words.extend(
            row.format(&known)
                .map(|of| format_name(of, lang).to_owned()),
        );
        words.join(" ")
    };
    story::sift(
        &mut rows,
        &known,
        &filters,
        (ui.seats, ui.order),
        &replays::card_name,
        &named,
    );
    let calendar = Calendar::now(lang);
    let mut games: Vec<Line> = rows
        .iter()
        .map(|row| line(row, &known, state, calendar))
        .collect();
    if ui.order == Order::Newest {
        by_month(&mut games);
    } else {
        for game in &mut games {
            game.month = None;
        }
    }
    let result = match filters.result {
        ResultFilter::Any => None,
        ResultFilter::Only(only) => Some(only),
    };
    let gateway = match filters.source {
        SourceFilter::House => None,
        SourceFilter::Archived => Some((ui.archived, false)),
        _ => Some((ui.online, online && ui.library.more_online())),
    };
    Story {
        closed: false,
        told: true,
        games,
        total,
        search: Written::read(state, Field::ReplaySearch),
        source: filters.source,
        result,
        seats: ui.seats,
        order: ui.order,
        filtered: result.is_some()
            || ui.seats != Seats::Any
            || filters.source != SourceFilter::All
            || !filters.query.trim().is_empty(),
        online,
        older: older(
            told.played
                .as_ref()
                .filter(|_| matches!(filters.source, SourceFilter::All | SourceFilter::Online)),
            gateway,
        ),
        figures: (!entries.is_empty()).then(|| Figures::over(entries)),
        matchups: matchups(entries),
    }
}
