//! A maintenance an administrator orders from the game client: from its
//! beginning on no new game starts here, and it is over by itself.
//!
//! It is a hold of its own beside the deploy's file (`admission.rs`), which
//! only the machine's operator places and takes away; [`refusal`] is the one
//! question every start asks about both. `/health` says it in a field of its
//! own, so a deploy reads what it always read.
//!
//! Until it begins everybody is told, by an announcement with a countdown that
//! comes and goes with it. When it begins, the games that count for nothing are
//! ended where the order says so ([`Fate`]); a game a player has something to
//! lose in is played to its end whatever the order says, so nobody can take one
//! away with a maintenance. A game restored after a restart is not a new one.
//!
//! What is planned is a row of the store (`baylee_db::manage::settings`), so a
//! restart in the middle forgets nothing.

use std::time::Duration;

use baylee_db::manage::{notices, settings};
use futures_util::StreamExt as _;
use parking_lot::RwLock;
use sea_orm::{DbErr, TransactionTrait};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::Shared;
use crate::admin::TableKind;
use crate::lobby::LobbyGame;
use crate::moderation::By;

/// What a refused start says while a maintenance is under way.
pub(crate) const UNDER_WAY: &str =
    "this server is under maintenance: no new game starts until it is over";

/// What a player whose game is ended for it is told.
const ENDED: &str = "This server is under maintenance";

/// How long before it begins no ranked match is taken any more: one that
/// Central has just made here still begins.
const NO_MATCH_BEFORE: time::Duration = time::Duration::minutes(2);

/// Where what is planned stands in the store.
const KEY: &str = "maintenance";

/// Who ends games and takes the announcement back when the clock does it.
const CLOCK: &str = "maintenance";

/// Games that are ended at the same time: each waits for its engine.
const AT_ONCE: usize = 16;

/// How often the clock is looked at.
const TICK: Duration = Duration::from_secs(1);

/// What is told with it, as the words a client has in its own language
/// (`Announcement::words`) and in English for one that has none.
const TOLD: [(&str, &str); 2] = [
    (
        "maintenance_keeps",
        "From then on no new game starts. Games that are being played go on.",
    ),
    (
        "maintenance_ends",
        "From then on no new game starts, and games in rooms and against the AI are ended. \
         Ranked games, challenges, the Tower, drafts and the Adventure go on.",
    ),
];

/// The words for the announcement that says `text`, where it is one of this
/// module's.
pub(crate) fn words(text: &str) -> Option<&'static str> {
    TOLD.iter()
        .find(|(_, said)| *said == text)
        .map(|(words, _)| *words)
}

/// A maintenance: planned, or under way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Planned {
    /// When it begins.
    pub(crate) begins: OffsetDateTime,
    /// When it is over by itself.
    pub(crate) ends: OffsetDateTime,
    /// Whether the games that count for nothing are ended when it begins.
    pub(crate) end_games: bool,
    /// What everybody is told with it.
    pub(crate) said: Uuid,
}

impl Planned {
    /// Whether no new game starts at `now`.
    fn holds(&self, now: OffsetDateTime) -> bool {
        self.begins <= now && now < self.ends
    }

    /// The row's value: at most 80 characters.
    fn written(&self) -> String {
        format!(
            "{} {} {} {}",
            self.begins.unix_timestamp(),
            self.ends.unix_timestamp(),
            if self.end_games { "end" } else { "keep" },
            self.said
        )
    }

    /// Reads [`Planned::written`].
    fn read(value: &str) -> Option<Self> {
        let mut parts = value.split(' ');
        let mut moment = || {
            let at = parts.next()?.parse().ok()?;
            OffsetDateTime::from_unix_timestamp(at).ok()
        };
        let (begins, ends) = (moment()?, moment()?);
        let end_games = match parts.next()? {
            "end" => true,
            "keep" => false,
            _ => return None,
        };
        let said = parts.next()?.parse().ok()?;
        parts.next().is_none().then_some(Self {
            begins,
            ends,
            end_games,
            said,
        })
    }
}

/// What is planned here, if anything.
#[derive(Default)]
pub(crate) struct Maintenance {
    planned: RwLock<Option<Planned>>,
    /// Held across a change's writes and their taking effect.
    changing: tokio::sync::Mutex<()>,
}

/// Why one was not begun.
#[derive(Debug)]
pub(crate) enum NotBegun {
    /// There is one already.
    Another,
    /// The end would be outside the supported calendar.
    Date,
    /// As many announcements hold as there may be, and nobody would be told.
    Untold,
    /// The store did not take it.
    Store(DbErr),
}

impl From<DbErr> for NotBegun {
    fn from(e: DbErr) -> Self {
        Self::Store(e)
    }
}

impl Maintenance {
    /// What is planned or under way at `now`.
    fn at(&self, now: OffsetDateTime) -> Option<Planned> {
        self.planned.read().filter(|planned| now < planned.ends)
    }

    /// What is planned or under way.
    pub(crate) fn planned(&self) -> Option<Planned> {
        self.at(OffsetDateTime::now_utc())
    }

    /// Whether no new game starts now.
    pub(crate) fn holds(&self) -> bool {
        let now = OffsetDateTime::now_utc();
        self.at(now).is_some_and(|planned| planned.holds(now))
    }

    /// Whether no ranked match is taken any more.
    pub(crate) fn no_match(&self) -> bool {
        let now = OffsetDateTime::now_utc();
        self.at(now)
            .is_some_and(|planned| planned.begins - NO_MATCH_BEFORE <= now)
    }
}

/// Why no new game may start now, in the words a player is told: a deploy's
/// hold or a maintenance. `None` where one may.
pub(crate) fn refusal(state: &Shared) -> Option<&'static str> {
    if state.admission.held() {
        Some(crate::admission::HELD)
    } else if state.maintenance.holds() {
        Some(UNDER_WAY)
    } else {
        None
    }
}

/// What becomes of the running games when a maintenance that ends games
/// begins.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Fate {
    /// Those it ends: rooms, the games against the AI among them, and the lab's
    /// tables.
    pub(crate) end: Vec<String>,
    /// How many go on whatever it says: ranked games, challenges, the Tower, a
    /// draft's and the Adventure's.
    pub(crate) stay: usize,
}

/// Whether nobody has anything to lose in `game` but the evening, by the game
/// alone; a match of a draft looks like a room's.
fn counts_for_nothing(game: &LobbyGame) -> bool {
    matches!(TableKind::of(game), TableKind::Room | TableKind::Lab)
}

/// What would become of the games that run now. The number an administrator is
/// shown before the order and what the order does both come from here.
pub(crate) fn fate(state: &Shared) -> Fate {
    let running: Vec<(String, bool)> = {
        let lobby = state.lobby.lock();
        lobby
            .running()
            .map(|game| (game.id.clone(), counts_for_nothing(game)))
            .collect()
    };
    let mut fate = Fate::default();
    // Asked without the lobby's lock.
    for (id, nothing) in running {
        if nothing && !state.drafts.holds(&id) {
            fate.end.push(id);
        } else {
            fate.stay += 1;
        }
    }
    fate
}

/// The legacy relative order and the dated one share the same schedule.
pub(crate) async fn begin(
    state: &Shared,
    begins: OffsetDateTime,
    minutes: u16,
    end_games: bool,
    text: Option<&str>,
    by: &By,
    receipt: &mut crate::audit::Receipt,
) -> Result<(), NotBegun> {
    let _turn = state.maintenance.changing.lock().await;
    if state.maintenance.planned().is_some() {
        return Err(NotBegun::Another);
    }
    let now = OffsetDateTime::now_utc();
    if text.is_some() && begins <= now {
        return Err(NotBegun::Date);
    }
    let ends = begins
        .checked_add(time::Duration::minutes(minutes.into()))
        .ok_or(NotBegun::Date)?;
    let told = notices::NewAnnouncement {
        weight: "maintenance",
        said: text.unwrap_or(TOLD[usize::from(end_games)].1).to_owned(),
        starts_at: Some(begins),
        until: ends,
        by: by.admin.clone(),
    };
    let tx = state.db.begin().await?;
    let said = notices::make(&tx, &told, now)
        .await?
        .ok_or(NotBegun::Untold)?;
    let planned = Planned {
        begins,
        ends,
        end_games,
        said,
    };
    settings::set(&tx, KEY, &planned.written(), Some(&by.admin)).await?;
    receipt
        .commit(
            tx,
            format!(
                "{} to {} end_games={end_games}",
                begins.unix_timestamp(),
                ends.unix_timestamp()
            ),
        )
        .await?;
    *state.maintenance.planned.write() = Some(planned);
    tell(state).await;
    Ok(())
}

/// Ends the maintenance, or calls the planned one off. `false` where there is
/// none.
pub(crate) async fn end(
    state: &Shared,
    by: &str,
    expected: Option<Uuid>,
    receipt: Option<&mut crate::audit::Receipt>,
) -> Result<bool, DbErr> {
    let _turn = state.maintenance.changing.lock().await;
    let Some(planned) = *state.maintenance.planned.read() else {
        return Ok(false);
    };
    if expected.is_some_and(|id| id != planned.said) {
        return Ok(false);
    }
    let tx = state.db.begin().await?;
    settings::unset(&tx, KEY).await?;
    notices::end(&tx, planned.said, by, OffsetDateTime::now_utc()).await?;
    if let Some(receipt) = receipt {
        receipt.commit(tx, "off".into()).await?;
    } else {
        tx.commit().await?;
    }
    *state.maintenance.planned.write() = None;
    tell(state).await;
    Ok(true)
}

/// The lists that are open show how it stands.
async fn tell(state: &Shared) {
    if let Err(e) = state.board.reload(&state.db).await {
        tracing::warn!("announcements: could not read them again: {e}");
    }
    state.lobby_moved();
}

/// Reads what is planned, before the gateway lets anybody in, and keeps its
/// time from then on.
///
/// # Errors
///
/// When the store does not answer.
pub(crate) async fn start(state: &Shared) -> Result<(), DbErr> {
    let rows = settings::all(&state.db).await?;
    let row = rows.iter().find(|row| row.key == KEY);
    *state.maintenance.planned.write() = row.and_then(|row| Planned::read(&row.value));
    let state = state.clone();
    tokio::spawn(async move {
        // The one whose beginning was seen. A gateway that was away for it sees
        // it now: a game that has begun since is none this ends.
        let mut begun = None;
        let mut clock = tokio::time::interval(TICK);
        clock.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            clock.tick().await;
            let Some(planned) = *state.maintenance.planned.read() else {
                continue;
            };
            let now = OffsetDateTime::now_utc();
            if planned.ends <= now {
                match end(&state, CLOCK, Some(planned.said), None).await {
                    Ok(_) => tracing::info!("the maintenance is over"),
                    Err(e) => tracing::warn!("a maintenance that is over is still on file: {e}"),
                }
            } else if planned.holds(now) && begun != Some(planned.said) {
                begun = Some(planned.said);
                tracing::info!(until = %planned.ends, "a maintenance begins");
                state.lobby_moved();
                if planned.end_games {
                    // Behind the clock: it may be called off meanwhile.
                    tokio::spawn(end_games(state.clone()));
                }
            }
        }
    });
    Ok(())
}

/// Ends the games that count for nothing.
async fn end_games(state: Shared) {
    let by = By {
        admin: CLOCK.to_owned(),
        door: "gateway",
    };
    let ended = futures_util::stream::iter(fate(&state).end)
        .map(|game| {
            let (state, by) = (&state, by.clone());
            // One that is over by now has its result.
            async move {
                crate::moderation::close(state, &game, ENDED, by)
                    .await
                    .is_ok()
            }
        })
        .buffer_unordered(AT_ONCE)
        .filter(|ended| std::future::ready(*ended))
        .count()
        .await;
    tracing::info!(ended, "games were ended for a maintenance");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(secs: i64) -> OffsetDateTime {
        OffsetDateTime::from_unix_timestamp(1_800_000_000 + secs).expect("a moment")
    }

    #[test]
    fn what_is_planned_is_written_and_read_back() {
        for end_games in [false, true] {
            let planned = Planned {
                begins: at(0),
                ends: at(14_400),
                end_games,
                said: Uuid::now_v7(),
            };
            let written = planned.written();
            assert!(written.len() <= 80, "{written}");
            assert_eq!(Planned::read(&written), Some(planned));
        }
        for junk in [
            "",
            "on",
            "1 2 end",
            "1 2 end x",
            "1 2 stop 019b0000-0000-7000-8000-00000000000a",
            "1 2 end 019b0000-0000-7000-8000-00000000000a more",
        ] {
            assert_eq!(Planned::read(junk), None, "{junk}");
        }
    }

    #[test]
    fn it_holds_from_its_beginning_to_its_end() {
        let planned = Planned {
            begins: at(0),
            ends: at(60),
            end_games: false,
            said: Uuid::now_v7(),
        };
        assert!(!planned.holds(at(-1)));
        assert!(planned.holds(at(0)) && planned.holds(at(59)));
        assert!(!planned.holds(at(60)), "it is over by itself");
        let here = Maintenance::default();
        assert_eq!(here.at(at(0)), None);
        *here.planned.write() = Some(planned);
        assert_eq!(here.at(at(-1)), Some(planned));
        assert_eq!(here.at(at(60)), None);
    }

    #[test]
    fn what_is_told_fits_and_has_words() {
        for (word, text) in TOLD {
            assert!(text.chars().count() <= 300);
            assert_eq!(words(text), Some(word));
        }
        assert_eq!(words("Tournament tonight"), None);
        for said in [UNDER_WAY, crate::admission::HELD] {
            assert_eq!(crate::admission::code(said), Some("maintenance"));
        }
        assert_eq!(crate::admission::code("no such game"), None);
    }
}
