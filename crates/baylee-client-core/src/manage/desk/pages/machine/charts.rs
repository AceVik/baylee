//! The machine's measurements over time, today's with yesterday's behind them.

use super::super::super::moments::Clock;
use super::super::now::BYTES;
use super::super::{Block, Cx, Hue, Phrase, Plot, Scale, Series, Shape, halves};
use super::DISK_LIMIT;
use crate::manage::answers::Metrics;
use crate::manage::asks::HOURS_IN_MEMORY;
use crate::manage::history::Column as Measured;
use crate::manage::server::{Server, ServerHistory};

/// How many places the last hour is drawn in where the gateway keeps only
/// that.
const HOUR_PLACES: usize = 60;
/// Answers that take longer than this are felt, in milliseconds.
const SLOW_ANSWERS: f64 = 500.0;

/// A column of the measurements.
type Column = fn(&ServerHistory) -> &Vec<Option<f64>>;

/// One chart of the measurements.
struct Drawn<'a> {
    id: &'static str,
    title: Phrase,
    scale: Scale,
    series: &'a [(Phrase, Hue, Column)],
    limit: Option<f64>,
}

impl<'a> Drawn<'a> {
    const fn new(
        id: &'static str,
        title: Phrase,
        scale: Scale,
        series: &'a [(Phrase, Hue, Column)],
    ) -> Self {
        Self {
            id,
            title,
            scale,
            series,
            limit: None,
        }
    }

    const fn limited(mut self, limit: Option<f64>) -> Self {
        self.limit = limit;
        self
    }

    /// The chart, with the same hours of the days before behind it: all of them
    /// behind one line, the latest behind several.
    fn of(&self, cx: &Cx<'_>, server: &Server) -> Block {
        let at = &server.history.at;
        let values = |history: &ServerHistory, column: Column| {
            let mut values = column(history).clone();
            values.resize(at.len(), None);
            values
        };
        let series = self
            .series
            .iter()
            .map(|(name, hue, column)| Series {
                name: cx.text(*name),
                hue: *hue,
                values: values(&server.history, *column),
            })
            .collect();
        let shown = if self.series.len() == 1 {
            server.before.len()
        } else {
            1
        };
        let before = server
            .before
            .iter()
            .take(shown)
            .flat_map(|before| {
                let when = match before.days {
                    1 => cx.text(Phrase::ManageYesterday),
                    7 => cx.text(Phrase::ManageWeekAgo),
                    days => Phrase::ManageDaysAgo.fill_count(
                        cx.lang,
                        usize::from(days),
                        &[&days.to_string()],
                    ),
                };
                self.series.iter().map(move |(name, hue, column)| Series {
                    name: if self.series.len() == 1 {
                        when.clone()
                    } else {
                        format!("{} · {when}", cx.text(*name))
                    },
                    hue: *hue,
                    values: values(&before.history, *column),
                })
            })
            .filter(|series| series.values.iter().any(Option::is_some))
            .collect();
        Block::Plot(Plot {
            before,
            limit: self.limit,
            series,
            ..frame(cx, self.id, self.title, self.scale, at, server.hours)
        })
    }
}

/// A chart without its lines, over moments of so many `hours`.
fn frame(
    cx: &Cx<'_>,
    id: &'static str,
    title: Phrase,
    scale: Scale,
    at: &[u64],
    hours: u16,
) -> Plot {
    let clock: Clock = cx.clock;
    let at = at.iter().map(|at| i64::try_from(*at).unwrap_or(0));
    let of_a_day = hours <= HOURS_IN_MEMORY;
    Plot {
        places: at
            .clone()
            .map(|at| {
                let short = if of_a_day {
                    clock.hour(at)
                } else {
                    clock.day(cx.lang, (at + i64::from(clock.offset)).div_euclid(86_400))
                };
                (clock.moment(cx.lang, at), short)
            })
            .collect(),
        clock: if of_a_day {
            at.map(|at| clock.of_day(at)).collect()
        } else {
            Vec::new()
        },
        id,
        title: cx.text(title),
        shape: Shape::Lines,
        scale,
        along: cx.text(Phrase::ManageWhen),
        ..Plot::default()
    }
}

/// How fast the database answered, and how slowly at worst: each on a scale of
/// its own, as the worst is so many times the usual that it would lie flat.
pub(super) fn database(cx: &Cx<'_>, server: &Server) -> (Block, Block) {
    let usual = Drawn::new(
        "database",
        Phrase::ManageDatabase,
        Scale::Millis,
        &[(Phrase::ManageMiddle, Hue::One, |of| &of.db_ms)],
    );
    let slowest = Drawn::new(
        "database-slowest",
        Phrase::ManageDatabaseSlowest,
        Scale::Millis,
        &[(Phrase::ManageSlowest, Hue::Two, |of| &of.db_ms_max)],
    );
    (usual.of(cx, server), slowest.of(cx, server))
}

/// Everything the page of the machine draws of `server`, whose memory is `mem`
/// bytes.
#[expect(clippy::cast_precision_loss, reason = "bytes, to be drawn")]
pub(super) fn over_time(cx: &Cx<'_>, server: &Server, mem: Option<u64>) -> Vec<Block> {
    let one = |drawn: Drawn<'_>| drawn.of(cx, server);
    let limit = |all: Option<u64>, share: f64| all.map(|all| all as f64 * share);
    let mut charts = vec![
        one(Drawn::new(
            "cpu",
            Phrase::ManageCpu,
            Scale::Share,
            &[(Phrase::ManageCpu, Hue::One, |of| &of.cpu)],
        )),
        one(Drawn::new(
            "memory",
            Phrase::ManageMemory,
            BYTES,
            &[(Phrase::ManageMemory, Hue::One, |of| &of.mem_used)],
        )
        .limited(limit(mem, super::MEMORY_LIMIT))),
        one(people_and_games()),
        one(Drawn::new(
            "answers",
            Phrase::ManageAnswer,
            Scale::Millis,
            &[(Phrase::ManageAnswer, Hue::One, |of| &of.answer_ms)],
        )
        .limited(Some(SLOW_ANSWERS))),
        one(Drawn::new(
            "requests",
            Phrase::ManageRequests,
            Scale::Rate,
            &[(Phrase::ManageRequests, Hue::One, |of| &of.requests)],
        )),
        one(Drawn::new(
            "errors",
            Phrase::ManageFailedRequests,
            Scale::Count,
            &[(Phrase::ManageFailedRequests, Hue::One, |of| &of.errors)],
        )),
        one(Drawn::new(
            "network",
            Phrase::ManageNetwork,
            BYTES,
            &[
                (Phrase::ManageNetOut, Hue::One, |of| &of.net_out),
                (Phrase::ManageNetIn, Hue::Two, |of| &of.net_in),
            ],
        )),
        one(Drawn::new(
            "disk",
            Phrase::ManageDisk,
            BYTES,
            &[(Phrase::ManageDisk, Hue::One, |of| &of.disk_used)],
        )
        .limited(limit(server.disk.map(|disk| disk.total), DISK_LIMIT))),
    ]
    .into_iter();
    let mut pairs = Vec::new();
    while let (Some(a), Some(b)) = (charts.next(), charts.next()) {
        pairs.push(halves(a, b));
    }
    pairs
}

/// Who was here, and how busy the machine was: the day on the front page.
/// `mem` is the machine's memory, in bytes.
#[expect(clippy::cast_precision_loss, reason = "a share of bytes")]
pub(super) fn front(cx: &Cx<'_>, server: &Server, mem: Option<u64>) -> Block {
    let mut busy = frame(
        cx,
        "busy",
        Phrase::ManageCpuAndMemory,
        Scale::Share,
        &server.history.at,
        server.hours,
    );
    let mem = mem.filter(|mem| *mem > 0).map(|mem| mem as f64);
    let used = |history: &ServerHistory| {
        let used = history.mem_used.iter();
        used.map(|used| used.zip(mem).map(|(used, mem)| used / mem))
            .collect()
    };
    busy.series = [
        (Phrase::ManageCpu, Hue::One, server.history.cpu.clone()),
        (Phrase::ManageMemory, Hue::Two, used(&server.history)),
    ]
    .into_iter()
    .map(|(name, hue, mut values): (_, _, Vec<Option<f64>>)| {
        values.resize(server.history.at.len(), None);
        Series {
            name: cx.text(name),
            hue,
            values,
        }
    })
    .collect();
    halves(people_and_games().of(cx, server), Block::Plot(busy))
}

const fn people_and_games() -> Drawn<'static> {
    Drawn::new(
        "people",
        Phrase::ManagePeopleAndGames,
        Scale::Count,
        &[
            (Phrase::ManageHereNow, Hue::One, |of| &of.people),
            (Phrase::ManageRunningGames, Hue::Two, |of| &of.games),
        ],
    )
}

/// What a gateway from before it had more draws: its connections and its
/// database among it.
pub(super) fn over_a_day(cx: &Cx<'_>, server: &Server) -> Vec<Block> {
    let one = |drawn: Drawn<'_>| drawn.of(cx, server);
    vec![
        halves(
            one(Drawn::new(
                "cpu",
                Phrase::ManageCpu,
                Scale::Share,
                &[(Phrase::ManageCpu, Hue::One, |of| &of.cpu)],
            )),
            one(Drawn::new(
                "memory",
                Phrase::ManageMemory,
                BYTES,
                &[(Phrase::ManageMemory, Hue::One, |of| &of.mem_used)],
            )),
        ),
        halves(
            one(Drawn::new(
                "people",
                Phrase::ManageCarried,
                Scale::Count,
                &[
                    (Phrase::ManageConnections, Hue::One, |of| &of.sockets),
                    (Phrase::ManageRunningGames, Hue::Two, |of| &of.games),
                ],
            )),
            database(cx, server).0,
        ),
        halves(
            one(Drawn::new(
                "requests",
                Phrase::ManageRequests,
                Scale::Rate,
                &[(Phrase::ManageRequests, Hue::One, |of| &of.requests)],
            )),
            one(Drawn::new(
                "errors",
                Phrase::ManageFailedRequests,
                Scale::Count,
                &[(Phrase::ManageFailedRequests, Hue::One, |of| &of.errors)],
            )),
        ),
        one(Drawn::new(
            "disk",
            Phrase::ManageDisk,
            BYTES,
            &[(Phrase::ManageDisk, Hue::One, |of| &of.disk_used)],
        )),
    ]
}

/// The last hour of a gateway that keeps no more.
pub(super) fn last_hour(cx: &Cx<'_>, metrics: &Metrics) -> Vec<Block> {
    let newest = cx
        .desk
        .history
        .since()
        .map_or(cx.clock.now, |at| i64::try_from(at).unwrap_or(0));
    let step = 3600 / HOUR_PLACES as i64;
    let at: Vec<u64> = (0..HOUR_PLACES as i64)
        .map(|place| u64::try_from(newest - (HOUR_PLACES as i64 - 1 - place) * step).unwrap_or(0))
        .collect();
    // `bars` says shares of the most: turned back into what was measured.
    let measured = |column: Measured| -> Vec<Option<f64>> {
        let most = cx.desk.history.most(column);
        cx.desk
            .history
            .bars(column, HOUR_PLACES, metrics.keep, most)
            .into_iter()
            .map(|share| share.map(|share| f64::from(share) * most))
            .collect()
    };
    let one = |id, title: Phrase, scale, column| {
        Block::Plot(Plot {
            series: vec![Series {
                name: cx.text(title),
                hue: Hue::One,
                values: measured(column),
            }],
            ..frame(cx, id, title, scale, &at, 1)
        })
    };
    vec![
        halves(
            one("cpu", Phrase::ManageCpu, Scale::Share, Measured::Cpu),
            one("memory", Phrase::ManageMemory, BYTES, Measured::Memory),
        ),
        halves(
            one(
                "database",
                Phrase::ManageDatabase,
                Scale::Millis,
                Measured::Database,
            ),
            one(
                "answers",
                Phrase::ManageAnswer,
                Scale::Millis,
                Measured::Answer,
            ),
        ),
    ]
}
