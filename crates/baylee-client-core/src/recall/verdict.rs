//! Whether a remembered answer may be given to the question that stands.
//!
//! [`verdict`] never decides what is good for the player. It decides only
//! whether this is the situation they spoke about, and where it is not it
//! says which part changed ([`Why`]) and leaves the answer to them.

use super::{Aim, Answer, Entry, Kills, Seen, Span, Subject};
use crate::decision;
use crate::interaction::{Interaction, Pick};
use crate::targeting::Target;
use crate::targeting::preview::{Count, Impact, Tally, trigger};
use crate::triggerorder::Table;
use crate::triggerorder::facts::{self, Reading};
use crate::triggerorder::outcome::falls;
use crate::triggerorder::sheet::table_of;
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_engine::choice::Pending;
use baylee_view::{GameStatic, PlayerView, StackItem};

/// The table as a remembered answer is weighed against it. Public facts
/// only: life, libraries, the battlefield and the stack.
pub struct Situation<'a> {
    view: &'a PlayerView,
    table: Table,
    count: Count<'a>,
    /// An opponent has answered, and that has resolved.
    answered: bool,
}

/// A question the memory can be asked about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Question {
    /// Whose memory it is filed under.
    pub subject: Subject,
    /// Whether it wants a target, or a yes or no.
    pub kind: Kind,
}

/// What a question wants.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// One target, and "don't" where `optional`.
    Target {
        /// Whether no target is an answer.
        optional: bool,
    },
    /// Yes or no.
    May,
}

/// An answer as it is given to one question.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Given {
    /// Yes.
    Yes,
    /// No, or no target.
    No,
    /// This target.
    Target(Pick),
}

/// Why a remembered answer is not given by itself.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    /// Its target is not there, or not legal.
    Gone,
    /// More than one target fits what was remembered.
    Several,
    /// An earlier trigger already destroys the target.
    Spent,
    /// The target is on the player's own side now.
    OwnSide,
    /// Another player controls the target now.
    OtherController,
    /// It costs somebody the game now.
    Kills,
    /// It no longer costs anybody the game.
    KillsNoMore,
    /// It costs the player the game.
    CostsYou,
    /// It takes life, and the client cannot count how much, or cannot read
    /// what the ability does.
    Uncounted,
    /// An opponent has something on the stack.
    Response,
    /// An opponent has answered, and that has resolved.
    Responded,
    /// The decision is another player's, whom this seat controls.
    OtherChooser,
    /// The player stopped the memory for this turn.
    Paused,
}

impl Why {
    /// Whether giving the same answer again teaches that it holds in this
    /// situation too ([`Entry::confirmed`]). A pause and a turn of somebody
    /// else's teach nothing.
    #[must_use]
    pub const fn teaches(self) -> bool {
        matches!(
            self,
            Self::OwnSide
                | Self::OtherController
                | Self::Kills
                | Self::KillsNoMore
                | Self::Response
                | Self::Responded
        )
    }
}

/// What to do with the question.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict {
    /// Nothing is remembered: ask.
    Ask,
    /// Ask, with the old answer picked where it can be, and say why.
    Suggest {
        /// The old answer, where it is still one.
        given: Option<Given>,
        /// What is different.
        why: Why,
    },
    /// Give it.
    Give(Given),
}

/// The question that stands, if it is one the memory knows how to file.
#[must_use]
pub fn question(view: &PlayerView, i: &Interaction) -> Option<Question> {
    if !i.is_mine() {
        return None;
    }
    match i.pending() {
        Pending::ChooseTargets { min, .. } if i.asks_one_target() => {
            let context = view.targeting.as_ref().filter(|context| !context.second)?;
            Some(Question {
                subject: trigger(context)?,
                kind: Kind::Target {
                    optional: *min == 0,
                },
            })
        }
        Pending::YesNo { prompt, source, .. } if prompt.automatable() => Some(Question {
            subject: source.map(Subject::Card).or_else(|| token_on_top(view))?,
            kind: Kind::May,
        }),
        _ => None,
    }
}

/// The token's ability that is resolving: a question a token asks names no
/// card, and the top of the stack is what asks it (CR 608.2).
fn token_on_top(view: &PlayerView) -> Option<Subject> {
    match view.stack.last()?.stack_item? {
        StackItem::Ability {
            token: Some(token), ..
        } => Some(token.into()),
        _ => None,
    }
}

impl<'a> Situation<'a> {
    /// The table from the viewer's chair.
    #[must_use]
    pub fn new(view: &'a PlayerView, statics: Option<&GameStatic>, count: Count<'a>) -> Self {
        Self {
            view,
            table: table_of(view, statics),
            count,
            answered: false,
        }
    }

    /// The same table, where an opponent has answered what the player did
    /// ([`super::responses::Responses`]).
    #[must_use]
    pub const fn answered(mut self, answered: bool) -> Self {
        self.answered = answered;
        self
    }

    /// The view it is read from.
    #[must_use]
    pub const fn view(&self) -> &PlayerView {
        self.view
    }

    const fn me(&self) -> PlayerId {
        self.view.seat
    }

    fn ally(&self, player: PlayerId) -> bool {
        if let Some(table) = self.view.table {
            return self.me() == player
                || ((table.roles.is_some() || table.emperor.is_some())
                    && !table.opponents(self.me(), player));
        }
        self.table
            .players
            .iter()
            .any(|p| p.seat == player && p.ally)
    }

    /// The opponents still in the game.
    fn opponents(&self) -> Vec<PlayerId> {
        self.view
            .seats
            .iter()
            .filter(|seat| {
                seat.loss.is_none()
                    && self.view.table.map_or_else(
                        || !self.ally(seat.player),
                        |table| table.opponents(self.me(), seat.player),
                    )
            })
            .map(|seat| seat.player)
            .collect()
    }

    /// Whether the target is the player, a teammate, or something of theirs.
    #[must_use]
    pub fn is_own(&self, pick: Pick) -> bool {
        match pick {
            Pick::Seat(player) => self.ally(player),
            Pick::Object(id) => self
                .view
                .object(id)
                .is_some_and(|object| self.ally(object.controller)),
        }
    }

    /// Whether an opponent has something on the stack the player might want
    /// to answer first.
    #[must_use]
    pub fn is_opposed(&self) -> bool {
        self.view.stack.iter().any(|object| {
            decision::opposes(self.view, object, self.me(), |a, b| {
                a == b || self.ally(a) == self.ally(b)
            })
        })
    }

    /// Who loses the game to this answer, by the public totals, together
    /// with what the player's earlier triggers on the stack will already do.
    /// A "no" is measured by what the yes would have done.
    #[must_use]
    pub fn falls_to(&self, i: &Interaction, question: Question, given: Given) -> Vec<PlayerId> {
        match (question.kind, given) {
            (Kind::Target { .. }, Given::Target(pick)) => self.falls_to_picks(i, &[pick]),
            (Kind::Target { .. }, Given::No) => self
                .opponents()
                .into_iter()
                .filter(|player| {
                    let pick = Pick::Seat(*player);
                    i.offers_pick(pick) && !self.falls_to_picks(i, &[pick]).is_empty()
                })
                .collect(),
            (Kind::May, _) => self.falls_to_yes(question.subject),
            (Kind::Target { .. }, Given::Yes) => Vec::new(),
        }
    }

    /// Who loses the game to these targets.
    #[must_use]
    pub fn falls_to_picks(&self, i: &Interaction, picks: &[Pick]) -> Vec<PlayerId> {
        let stands = Tally::on_the_stack(self.view, self.me(), self.count);
        stands
            .clone()
            .with(self.view, i, picks, self.count)
            .hits()
            .iter()
            .filter(|hit| hit.kills() && stands.of(hit.who) != Some(**hit))
            .map(|hit| hit.who)
            .collect()
    }

    /// Whether the target would lose life by an amount nobody can count from
    /// the table, so it cannot be said whether it kills.
    #[must_use]
    pub fn is_uncounted(&self, i: &Interaction, pick: Pick) -> bool {
        let target = Target::from(pick);
        let hit = |count: Count<'_>| {
            Impact::read(self.view, i, target, count).and_then(|impact| impact.hit(target))
        };
        hit(self.count).is_none() && hit(&|_| Some(1)).is_some()
    }

    fn falls_to_yes(&self, subject: Subject) -> Vec<PlayerId> {
        let opponents = self.opponents();
        facts::ability(subject)
            .and_then(|ability| facts::of_yes(ability, &self.reading(&opponents)))
            .map_or_else(Vec::new, |facts| falls(&facts.changes, &self.table))
    }

    const fn reading<'o>(&self, opponents: &'o [PlayerId]) -> Reading<'o> {
        Reading {
            me: self.me(),
            allies: &[],
            opponents,
            event_player: None,
            event_amount: None,
        }
    }

    /// Whether nobody can say from the table what an answer costs. A "no" is
    /// as much in the dark as the yes it is measured by.
    fn is_in_the_dark(&self, i: &Interaction, question: Question, given: Given) -> bool {
        match (question.kind, given) {
            (Kind::Target { .. }, Given::Target(pick)) => self.is_uncounted(i, pick),
            (Kind::May, _) => {
                let opponents = self.opponents();
                facts::ability(question.subject)
                    .is_none_or(|a| facts::yes_is_uncounted(a, &self.reading(&opponents)))
            }
            (Kind::Target { .. }, _) => false,
        }
    }

    /// What is true of an answer now, to be kept beside it.
    #[must_use]
    pub fn seen(&self, i: &Interaction, question: Question, given: Given) -> Seen {
        Seen {
            kills: if self.falls_to(i, question, given).is_empty() {
                Kills::No
            } else {
                Kills::Yes
            },
            opposed: self.answered || self.is_opposed(),
            of: match given {
                Given::Target(Pick::Object(id)) => self.view.object(id).map(|o| o.controller),
                _ => None,
            },
        }
    }

    /// The answer as it can be kept for this long, or `None` where it would
    /// mean nothing: a seat and an object live in one game.
    #[must_use]
    pub fn keep(&self, given: Given, span: Span) -> Option<Answer> {
        let pick = match given {
            Given::Yes => return Some(Answer::Yes),
            Given::No => return Some(Answer::No),
            Given::Target(pick) => pick,
        };
        let aim = match (pick, span.lasts()) {
            (Pick::Seat(player), false) => Aim::Seat(player),
            (Pick::Object(id), false) => Aim::Object(id),
            (Pick::Seat(player), true) if player == self.me() => Aim::Myself,
            (Pick::Seat(player), true) => {
                if self.opponents() != [player] {
                    return None;
                }
                Aim::OnlyOpponent
            }
            (Pick::Object(id), true) => {
                let object = self.view.object(id)?;
                if object.status.is_face_down() {
                    return None;
                }
                Aim::Card {
                    card: object.card?.index,
                    mine: self.ally(object.controller),
                }
            }
        };
        Some(Answer::Aim(aim))
    }

    /// The spans an answer can be kept for here, the shortest first.
    /// `deck` says whether the client knows which deck is played.
    #[must_use]
    pub fn spans(&self, given: Given, deck: bool) -> Vec<Span> {
        Span::ALL
            .into_iter()
            .filter(|span| deck || *span != Span::Deck)
            .filter(|span| self.keep(given, *span).is_some())
            .collect()
    }

    /// The target an aim means here.
    fn resolve(&self, i: &Interaction, aim: Aim) -> Result<Pick, Why> {
        let offered = |pick: Pick| i.offers_pick(pick).then_some(pick).ok_or(Why::Gone);
        match aim {
            Aim::Seat(player) => offered(Pick::Seat(player)),
            Aim::Object(id) => offered(Pick::Object(id)),
            Aim::Myself => offered(Pick::Seat(self.me())),
            Aim::OnlyOpponent => match self.opponents()[..] {
                [only] => offered(Pick::Seat(only)),
                [] => Err(Why::Gone),
                _ => Err(Why::Several),
            },
            Aim::Card { card, mine } => {
                let Pending::ChooseTargets { options, .. } = i.pending() else {
                    return Err(Why::Gone);
                };
                let mut fits = options.iter().copied().filter(|id: &ObjectId| {
                    self.view.object(*id).is_some_and(|object| {
                        !object.status.is_face_down()
                            && object.card.is_some_and(|c| c.index == card)
                            && self.ally(object.controller) == mine
                    })
                });
                match (fits.next(), fits.next()) {
                    (Some(only), None) => Ok(Pick::Object(only)),
                    (None, _) => Err(Why::Gone),
                    (Some(_), Some(_)) => Err(Why::Several),
                }
            }
        }
    }

    /// Whether one of the player's own triggers on the stack already
    /// destroys this target.
    fn is_spent(&self, pick: Pick) -> bool {
        Tally::on_the_stack(self.view, self.me(), self.count).is_spent(Target::from(pick))
    }
}

/// What the memory says to the question that stands.
#[must_use]
pub fn verdict(
    situation: &Situation<'_>,
    i: &Interaction,
    question: Question,
    entry: Option<&Entry>,
    paused: bool,
) -> Verdict {
    let Some((entry, answer)) = entry.and_then(|e| Some((e, e.answer?))) else {
        return Verdict::Ask;
    };
    let given = match (question.kind, answer) {
        (Kind::May, Answer::Yes) => Given::Yes,
        (Kind::May | Kind::Target { optional: true }, Answer::No) => Given::No,
        (Kind::Target { .. }, Answer::Aim(aim)) => match situation.resolve(i, aim) {
            Ok(pick) => Given::Target(pick),
            Err(why) => return Verdict::Suggest { given: None, why },
        },
        // An answer to another kind of question: the card asks something it
        // did not ask when it was taught.
        _ => return Verdict::Ask,
    };
    let suggest = |why| Verdict::Suggest {
        given: Some(given),
        why,
    };
    if decision::resource_player(situation.view) != situation.me() {
        return suggest(Why::OtherChooser);
    }
    if paused {
        return suggest(Why::Paused);
    }
    if let Given::Target(pick) = given
        && situation.is_spent(pick)
    {
        return Verdict::Suggest {
            given: None,
            why: Why::Spent,
        };
    }
    if situation.is_in_the_dark(i, question, given) {
        return suggest(Why::Uncounted);
    }
    let fallen = situation.falls_to(i, question, given);
    if given != Given::No && fallen.contains(&situation.me()) {
        return suggest(Why::CostsYou);
    }
    let now = situation.seen(i, question, given);
    if let Some((was, is)) = entry.seen.of.zip(now.of)
        && was != is
    {
        return suggest(if situation.ally(is) {
            Why::OwnSide
        } else {
            Why::OtherController
        });
    }
    let kills = !fallen.is_empty();
    if !entry.seen.kills.covers(kills) {
        return suggest(if kills { Why::Kills } else { Why::KillsNoMore });
    }
    if now.opposed && !entry.seen.opposed {
        return suggest(if situation.is_opposed() {
            Why::Response
        } else {
            Why::Responded
        });
    }
    Verdict::Give(given)
}
