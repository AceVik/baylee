//! What the table says: how each place stands, and the words on it.

use super::step::Kind;
use super::{Place, Thing};
use crate::challenges::api::Tier;
use crate::i18n::{Lang, Phrase};

/// Why an offered place cannot be entered now.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    /// It wants an account.
    SignIn,
    /// The server that holds it does not answer.
    Unreachable,
    /// Whether it can be entered is being asked.
    Asking,
    /// The gateway has nobody to run a game.
    NoHost,
}

/// How a place stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Stand {
    /// It can be entered.
    Open,
    /// Its page can be opened and nothing can be played there now: the
    /// thing stands dark.
    Closed,
    /// It is there and cannot be pressed; its slip says why.
    Barred(Why),
    /// This server has no such place: the thing on the table is an
    /// ornament, without a word on it.
    #[default]
    Missing,
}

impl Stand {
    /// Whether the place has its name and a stop for the keys.
    #[must_use]
    pub const fn offered(self) -> bool {
        !matches!(self, Self::Missing)
    }

    /// Whether a press does something.
    #[must_use]
    pub const fn answers(self) -> bool {
        matches!(self, Self::Open | Self::Closed)
    }

    /// How bright the place's light gets under the pointer, 0 to 1: whatever
    /// a press answers is lit, what can be played now the most, and what
    /// cannot be entered shows that it was met.
    #[must_use]
    pub const fn strength(self) -> f32 {
        match self {
            Self::Open => 1.0,
            Self::Closed => 0.6,
            Self::Barred(_) => 0.25,
            Self::Missing => 0.0,
        }
    }
}

/// How long something stays open, as short as a label has room for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Left {
    /// Under a day: hours, the last one begun counted whole.
    Hours(u32),
    /// Whole days.
    Days(u32),
}

impl Left {
    /// The time from `now` to `ends_at`, both Unix seconds; `None` once it
    /// is over.
    #[must_use]
    pub fn until(now: i64, ends_at: i64) -> Option<Self> {
        let seconds = u64::try_from(ends_at.checked_sub(now)?)
            .ok()
            .filter(|s| *s > 0)?;
        let whole = |n: u64| u32::try_from(n).unwrap_or(u32::MAX);
        Some(if seconds < 24 * 3600 {
            Self::Hours(whole(seconds.div_ceil(3600)))
        } else {
            Self::Days(whole(seconds / (24 * 3600)))
        })
    }

    fn text(self, lang: Lang) -> String {
        match self {
            Self::Hours(n) => Phrase::HomeHours.fill(lang, &[&n.to_string()]),
            Self::Days(n) => Phrase::HomeDays.fill(lang, &[&n.to_string()]),
        }
    }
}

/// How the challenges stand for this player.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tasks {
    /// Today's is open and not solved.
    New(Left),
    /// Today's is solved, or there is none, and the week's is not.
    Week(Left),
    /// All there are, are solved.
    Done,
}

impl Tasks {
    /// The line under the place's name.
    #[must_use]
    pub fn text(self, lang: Lang) -> String {
        match self {
            Self::New(left) => Phrase::HomeTasksNew.fill(lang, &[&left.text(lang)]),
            Self::Week(left) => Phrase::HomeTasksWeek.fill(lang, &[&left.text(lang)]),
            Self::Done => Phrase::HomeTasksDone.text(lang).to_string(),
        }
    }
}

/// The guest book's last line: one thing, the most pressing first.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum News {
    /// A game of theirs is being played without them.
    Game,
    /// They sit at a table that has not begun.
    Table,
    /// They have a draft under way.
    Draft,
    /// They play without an account.
    SignIn,
    /// They play without a connection.
    Connect,
    /// There is news of this version: it can be had, or was just installed.
    Version(String),
    /// They have an account and have played nothing yet.
    First,
    /// The deck of the next game.
    Deck(String),
}

impl News {
    /// The line.
    #[must_use]
    pub fn text(&self, lang: Lang) -> String {
        match self {
            Self::Game => Phrase::HomeContinueGame.text(lang).to_string(),
            Self::Table => Phrase::HomeTableWaits.text(lang).to_string(),
            Self::Draft => Phrase::HomeContinueDraft.text(lang).to_string(),
            Self::SignIn => Phrase::SignIn.text(lang).to_string(),
            Self::Connect => Phrase::HomeConnect.text(lang).to_string(),
            Self::Version(version) => Phrase::HomeNews.fill(lang, &[version]),
            Self::First => Phrase::HomeFirstGame.text(lang).to_string(),
            Self::Deck(name) => name.clone(),
        }
    }

    /// Whether something of the player's own waits for them.
    #[must_use]
    pub const fn waits(&self) -> bool {
        matches!(self, Self::Game | Self::Table | Self::Draft)
    }

    /// Whether it asks for something, and so is written in red.
    #[must_use]
    pub const fn calls(&self) -> bool {
        !matches!(self, Self::Deck(_) | Self::First)
    }
}

/// The colours of a player's league, as its art has them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct League {
    /// Its metal: the portrait's ring, the ribbon and the rank's ink.
    pub metal: [u8; 3],
    /// Its stone.
    pub gem: [u8; 3],
}

impl League {
    /// Ink for its name on paper: the page's own, tinted with the metal, and
    /// never too light to read.
    #[must_use]
    pub fn ink(&self) -> [f32; 3] {
        const INK: [f32; 3] = [51.0, 39.0, 28.0];
        const TINT: f32 = 0.45;
        const LIGHTEST: f32 = 0.09;
        let mixed: [f32; 3] =
            std::array::from_fn(|i| (INK[i] + (f32::from(self.metal[i]) - INK[i]) * TINT) / 255.0);
        let bright =
            0.2126 * mixed[0].powf(2.2) + 0.7152 * mixed[1].powf(2.2) + 0.0722 * mixed[2].powf(2.2);
        let darker = (LIGHTEST / bright).min(1.0).powf(1.0 / 2.2);
        mixed.map(|part| part * darker)
    }
}

/// The guest book's page.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Page {
    /// The player's name, without the number behind it.
    pub name: String,
    /// Their rank and rating, once known.
    pub rank: Option<String>,
    /// The last line.
    pub news: Option<News>,
    /// The league they play in, or last played in.
    pub league: Option<League>,
    /// The metal of their best award.
    pub award: Option<Tier>,
    /// Whether their picture is there, and stands in the oval.
    pub pictured: bool,
    /// Whether nobody is known: somebody who plays without an account.
    pub guest: bool,
}

impl Page {
    /// The letters this person wears wherever they have no picture. The oval
    /// stays empty for a guest.
    #[must_use]
    pub fn portrait(&self) -> Option<String> {
        (!self.pictured && !self.guest).then(|| crate::avatar::letters(&self.name))
    }

    /// Whether this is somebody who is not connected now: what is known of
    /// them is from before, and is shown paler.
    #[must_use]
    pub fn away(&self) -> bool {
        self.news == Some(News::Connect)
    }
}

/// Everything the table says.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Says {
    /// How each place stands, in the order of [`Place::ALL`].
    pub stands: [Stand; 6],
    /// How the kinds of game on Play's step stand, in the order of
    /// [`Kind::ALL`].
    pub kinds: [Stand; 3],
    /// What waits for the player at a table of their own, if they have one.
    pub back: Option<Phrase>,
    /// How many open tables one may join.
    pub tables: usize,
    /// How the challenges stand, once read.
    pub tasks: Option<Tasks>,
    /// The guest book's page, once it is known who reads.
    pub page: Option<Page>,
}

impl Says {
    /// How this place stands.
    #[must_use]
    pub fn stand(&self, place: Place) -> Stand {
        self.stands[place as usize]
    }

    /// How this thing stands, on whichever table it lies.
    #[must_use]
    pub fn of(&self, thing: Thing) -> Stand {
        match thing {
            Thing::Place(place) => self.stand(place),
            Thing::Kind(kind) => self.kinds[kind as usize],
        }
    }

    /// Whether this thing has something new to show by itself: open tables
    /// one may join, a task not yet solved, something of the player's own
    /// that waits.
    #[must_use]
    pub fn fresh(&self, thing: Thing) -> bool {
        let Thing::Place(place) = thing else {
            return false;
        };
        self.stand(place) == Stand::Open
            && match place {
                Place::Play => self.tables > 0,
                Place::Tasks => matches!(self.tasks, Some(Tasks::New(_))),
                Place::Profile => self
                    .page
                    .as_ref()
                    .and_then(|page| page.news.as_ref())
                    .is_some_and(News::waits),
                Place::Ranked | Place::Adventure | Place::Tower => false,
            }
    }

    /// The words on this thing's slip of paper, if it has any to say.
    #[must_use]
    pub fn note(&self, thing: Thing, lang: Lang) -> Option<String> {
        match thing {
            Thing::Place(place) => self.slip(place, lang),
            Thing::Kind(Kind::House) => None,
            Thing::Kind(kind) => match self.kinds[kind as usize] {
                Stand::Barred(Why::SignIn) => Some(Phrase::HomeSignIn),
                Stand::Barred(Why::Unreachable) => Some(Phrase::StepOffline),
                Stand::Barred(Why::Asking) => Some(Phrase::HomeAsking),
                Stand::Barred(Why::NoHost) => Some(Phrase::PlayNoHost),
                // Whoever has a table goes back to that one.
                Stand::Open if kind == Kind::Table => self.back,
                Stand::Open | Stand::Closed | Stand::Missing => None,
            }
            .map(|words| words.text(lang).into()),
        }
    }

    /// The number on the folded card: none at none, and never more than two
    /// digits.
    #[must_use]
    pub fn card(&self) -> Option<String> {
        (self.tables > 0).then(|| self.tables.min(99).to_string())
    }

    /// The words on a place's slip of paper, or `None` for a place that says
    /// everything itself.
    #[must_use]
    pub fn slip(&self, place: Place, lang: Lang) -> Option<String> {
        match (place, self.stand(place)) {
            (Place::Profile, _)
            | (_, Stand::Missing)
            | (Place::Ranked | Place::Tower | Place::Tasks, Stand::Open) => None,
            (_, Stand::Barred(Why::SignIn)) => Some(Phrase::HomeSignIn.text(lang).into()),
            (_, Stand::Barred(Why::Unreachable)) => Some(Phrase::HomeUnreachable.text(lang).into()),
            (_, Stand::Barred(Why::Asking)) => Some(Phrase::HomeAsking.text(lang).into()),
            (_, Stand::Barred(Why::NoHost)) => Some(Phrase::PlayNoHost.text(lang).into()),
            (Place::Adventure, Stand::Closed) => Some(Phrase::ShellSwitchGateway.text(lang).into()),
            (_, Stand::Closed) => Some(Phrase::HomeClosed.text(lang).into()),
            // Nobody knows who waits, and the house plays without a server.
            (Place::Play, Stand::Open)
                if self.kinds[Kind::Table as usize] == Stand::Barred(Why::Unreachable) =>
            {
                None
            }
            (Place::Play, Stand::Open) => Some(if self.tables == 0 {
                Phrase::ShellNoOneWaiting.text(lang).into()
            } else {
                Phrase::HomeTables.fill_count(lang, self.tables, &[])
            }),
            (Place::Adventure, Stand::Open) => Some(Phrase::HomePreAlpha.text(lang).into()),
        }
    }
}

impl Place {
    /// Its name on the plate.
    #[must_use]
    pub fn name(self, lang: Lang) -> Option<&'static str> {
        Some(
            match self {
                Self::Play => Phrase::HubPlay,
                Self::Ranked => Phrase::HomeRanked,
                Self::Adventure => Phrase::AdventureEntry,
                Self::Tower => Phrase::HomeTower,
                Self::Tasks => Phrase::ChallengeNav,
                Self::Profile => return None,
            }
            .text(lang),
        )
    }

    /// Its stop's name for the keys (`KEYBOARD.md` §1.3 "Home").
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Play => "play",
            Self::Ranked => "ranked",
            Self::Adventure => "adventure",
            Self::Profile => "profile",
            Self::Tower => "tower",
            Self::Tasks => "tasks",
        }
    }
}
