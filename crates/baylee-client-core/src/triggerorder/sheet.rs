//! From the question in the view to what the sheet shows, and from what the
//! player sent back to what they taught.
//!
//! `docs/protocol/decisions.md` §"The order of triggers (view 86)": the
//! rows are `PlayerView::trigger_order`, and an answer lists its handles
//! top to bottom, the first resolving first, which is the order
//! everything here already speaks in.

use super::book::{Book, Brought, Counted};
use super::facts::{self, Facts, Follower, Reading};
use super::forecast::{self, Forecast};
use super::memory::TriggerMemory;
use super::rule::{NoRule, Reach, Rule};
use super::ways::{self, Way};
use super::{Reason, Standing, Suggestion, Table, TriggerKey, Waiting, doubt, outcome, suggest};
use crate::decision::resource_player;
use baylee_core::ids::{AbilityRef, ObjectId, PlayerId};
use baylee_view::{CardIdentity, GameStatic, OrderedTrigger, PlayerView, StackItem};

/// What the player's teaching is filed under, when anything can be: a
/// keyword's trigger is `AbilityRef::SYNTHETIC`, which two keywords of one
/// card share, and a rule's own trigger names nothing. Those are always
/// asked, because the teaching could not tell them from another.
#[must_use]
pub fn key_of(trigger: &OrderedTrigger) -> Option<TriggerKey> {
    let StackItem::Ability { ability, token, .. } = &trigger.item else {
        return None;
    };
    match (ability, token) {
        (Some(ability), _) if ability.index != AbilityRef::SYNTHETIC => {
            Some(TriggerKey::Card(*ability))
        }
        (None, Some(token)) => Some((*token).into()),
        _ => None,
    }
}

/// The card a row's picture comes from: its source while this seat can see
/// the printing, else the card the ability is printed on.
#[must_use]
pub fn card_of(trigger: &OrderedTrigger, view: &PlayerView) -> Option<CardIdentity> {
    let StackItem::Ability { source, rules, .. } = trigger.item else {
        return None;
    };
    let shown = view.object(source).and_then(|object| object.card);
    match (shown, rules) {
        (Some(card), Some(rules)) if card.index == rules.card => Some(card),
        (_, Some(rules)) => Some(CardIdentity {
            index: rules.card,
            print: baylee_core::ids::PrintRef::UNKNOWN,
            face: rules.face,
        }),
        (shown, None) => shown,
    }
}

/// The public ability's own token identity survives its source leaving play.
/// Run equipment and ordinary tokens therefore keep their picture even though
/// neither has a printed card. This is the same precedence as the stack.
///
/// A row whose printing this seat cannot see (a token copy of a card, which
/// has none, or a source gone from view) is drawn from the card the ability
/// is printed on, through the registry ([`crate::images::ImageSource::Card`]),
/// as the battlefield draws a copy: never from the unknown printing, which
/// has no picture and left an empty frame (feedback 01a23646, two token
/// copies of General Tazri).
#[must_use]
pub fn art_of(trigger: &OrderedTrigger, view: &PlayerView) -> Option<crate::images::ImageKey> {
    use crate::images::{ArtSize, ImageKey};
    if let StackItem::Ability {
        token: Some(token), ..
    } = trigger.item
    {
        return Some(ImageKey::token(token.token, ArtSize::Small));
    }
    card_of(trigger, view).map(|card| {
        if card.print == baylee_core::ids::PrintRef::UNKNOWN {
            ImageKey::card(card.index, card.face, ArtSize::Small)
        } else {
            ImageKey::of(card, ArtSize::Small)
        }
    })
}

/// Whether the player may decline this row as it resolves.
#[must_use]
pub fn is_optional(trigger: &OrderedTrigger, view: &PlayerView) -> bool {
    let reading = Reading {
        me: resource_player(view),
        allies: &[],
        opponents: &[],
        event_player: trigger.about_player,
        event_amount: trigger.amount,
    };
    key_of(trigger)
        .and_then(facts::ability)
        .is_some_and(|ability| {
            facts::of_ability(ability, &reading)
                .deeds
                .has(facts::Deeds::MAY)
        })
}

/// The table as the seat plates show it, from the viewer's chair. Who is out
/// of the game is not at it.
#[must_use]
pub fn table_of(view: &PlayerView, statics: Option<&GameStatic>) -> Table {
    table_from(view, statics, view.seat)
}

/// The same from the chair of `me`, whose triggers they may be while somebody
/// else decides for that player.
fn table_from(view: &PlayerView, statics: Option<&GameStatic>, me: PlayerId) -> Table {
    let team_of = |seat: PlayerId| {
        statics?
            .seats
            .iter()
            .find(|s| s.player == seat)
            .and_then(|s| s.team)
    };
    let mine = team_of(me);
    Table {
        me,
        players: view
            .seats
            .iter()
            .filter(|seat| seat.loss.is_none())
            .map(|seat| Standing {
                seat: seat.player,
                life: seat.life,
                poison: u32::from(seat.poison),
                library: seat.library_count,
                ally: seat.player == me || (mine.is_some() && team_of(seat.player) == mine),
            })
            .collect(),
    }
}

/// The other head of the asked player's team where they have a trigger here,
/// and whether every trigger is the asked player's own.
///
/// In Two-Headed Giant the captain orders what triggered for both heads
/// (CR 805), and a row does not say for whom. What it comes from does, while
/// it is in play; what has left is nobody's for certain, for its owner need
/// not have controlled it.
fn heads_of(view: &PlayerView, table: &Table) -> (Option<PlayerId>, bool) {
    if !view.two_headed_giant() {
        return (None, true);
    }
    let heads: Vec<Option<PlayerId>> = view
        .trigger_order
        .iter()
        .map(|trigger| {
            let StackItem::Ability { source, .. } = trigger.item else {
                return None;
            };
            view.battlefield
                .iter()
                .find(|object| object.id == source)
                .map(|object| object.controller)
        })
        .collect();
    let partner = heads.iter().flatten().copied().find(|head| {
        *head != table.me
            && table
                .players
                .iter()
                .any(|player| player.seat == *head && player.ally)
    });
    (partner, heads.iter().all(|head| *head == Some(table.me)))
}

/// What the player's own permanents would do if a trigger set them off.
fn followers_of(view: &PlayerView, reading: &Reading<'_>) -> Vec<Follower> {
    view.battlefield
        .iter()
        .filter(|object| object.controller == reading.me)
        .filter_map(|object| baylee_cards::by_index(object.card?.index))
        .flat_map(|card| card.abilities)
        .filter_map(|ability| facts::follower(ability, reading))
        .collect()
}

/// One row of the question, as the suggestion reads it.
fn waiting_of(trigger: &OrderedTrigger, reading: &Reading<'_>) -> Waiting {
    let key = key_of(trigger);
    let source = match trigger.item {
        StackItem::Ability { source, .. } => Some(source),
        StackItem::Spell => None,
    };
    Waiting {
        key,
        source,
        twin: trigger.twin,
        facts: key
            .and_then(facts::ability)
            .map_or_else(Facts::default, |ability| {
                facts::of_ability(ability, reading)
            }),
    }
}

/// The name a game goes by in the device's [`Book`]. A game this device hosts
/// for itself is called the same every time, so its table's seed is added.
#[must_use]
pub fn game_of(statics: &GameStatic) -> String {
    let seat = statics.your_seat.get();
    if statics.game_id == "local" {
        format!("local-{:x}/{seat}", statics.table_seed)
    } else {
        format!("{}/{seat}", statics.game_id)
    }
}

/// One question, told from every other. A handle alone does not: the next
/// question may give out the same ones. The number of the view does not
/// either, for the same question comes again with every one of them.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Question {
    turn: u32,
    /// The stack it is asked over: an answered one lies on it.
    stack: Vec<ObjectId>,
    asked: Vec<Asked>,
}

/// One trigger of a [`Question`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Asked {
    handle: ObjectId,
    key: Option<TriggerKey>,
    twin: u32,
    source: Option<ObjectId>,
    about: Option<ObjectId>,
    amount: Option<u32>,
}

impl Asked {
    fn of(trigger: &OrderedTrigger) -> Self {
        Self {
            handle: trigger.handle,
            key: key_of(trigger),
            twin: trigger.twin,
            source: match trigger.item {
                StackItem::Ability { source, .. } => Some(source),
                StackItem::Spell => None,
            },
            about: trigger.about_object,
            amount: trigger.amount,
        }
    }
}

impl Question {
    /// The question in this view, an empty one where it asks none.
    #[must_use]
    pub fn of(view: &PlayerView) -> Self {
        Self {
            turn: view.turn,
            stack: view.stack.iter().map(|item| item.id).collect(),
            asked: view.trigger_order.iter().map(Asked::of).collect(),
        }
    }

    /// Whether this view still asks it.
    #[must_use]
    pub fn stands_in(&self, view: &PlayerView) -> bool {
        !self.asked.is_empty()
            && self.turn == view.turn
            && self
                .stack
                .iter()
                .copied()
                .eq(view.stack.iter().map(|item| item.id))
            && self
                .asked
                .iter()
                .copied()
                .eq(view.trigger_order.iter().map(Asked::of))
    }
}

/// What a rule said to this question.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub enum Ruled {
    /// There is none for these triggers.
    #[default]
    Silent,
    /// It answers, with this order.
    Answers {
        /// How far it reaches.
        reach: Reach,
        /// The rule.
        rule: Rule,
        /// The order it gives.
        order: Vec<ObjectId>,
    },
    /// It could cost the player the game, so they are asked.
    Held {
        /// How far it reaches.
        reach: Reach,
        /// What a better order brings, where one is known.
        reason: Option<Reason>,
    },
}

/// What the key and the button that send an order do with the one on show.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pressing {
    /// It is sent.
    Sends,
    /// It gives away what this names, for certain: the press takes the
    /// suggestion instead, and only a deliberate one sends the order.
    Takes(Reason),
    /// It seems to give that away, but not everything here is certain: the
    /// player is warned, and the press sends it.
    Warns(Reason),
}

/// Hand-made answers after which the sheet points at the rule that would
/// give them from then on.
const OFFERED_AFTER: u32 = 3;

/// Times a combination came up before its counts are worth quoting.
const WORTH_QUOTING: u32 = 3;

/// What stands between the sheet's head and its foot.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Page {
    /// The triggers in their order.
    #[default]
    Rows,
    /// The counts of this device.
    Counts,
    /// The keys.
    Keys,
}

/// What the player has done to the sheet, and not to the order.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Desk {
    /// Folded to its bar, so the table can be seen.
    pub folded: bool,
    /// Triggers of one ability beside each other are one row, whatever they
    /// are about.
    pub grouped: bool,
    /// What stands between the head and the foot.
    pub page: Page,
    /// Never asked where the order is all the same, as the player has it now.
    pub skips_same: bool,
    /// How far the answer reaches.
    pub reach: Reach,
    /// The triggers of the row in the player's hand. It stays a row of its
    /// own beside its twins until it is let go.
    pub carried: Vec<ObjectId>,
    /// How often a row was moved by a step or put down: the list follows it.
    pub steps: u32,
    /// The order as it was last looked at.
    seen: Vec<ObjectId>,
    undo: Vec<Vec<ObjectId>>,
    redo: Vec<Vec<ObjectId>>,
}

/// Orders kept to go back to.
const MAX_UNDO: usize = 64;

/// Rows from which the sheet is drawn close together.
pub const MANY: usize = 7;

/// What is shown for one question, and what its answer is measured against.
#[derive(Clone, PartialEq, Eq, Debug)]
#[allow(clippy::struct_excessive_bools)] // independent answers about one question
pub struct Sheet {
    /// The question this is for.
    question: Question,
    /// The player besides the asked one who has triggers here, and whom the
    /// asked one decides for.
    for_another: Option<PlayerId>,
    /// Every trigger is the asked player's own, for certain. Only then does
    /// anything of theirs answer, learn or count.
    own: bool,
    /// And that player is an opponent.
    hostile: bool,
    /// By place: something in play changes what its numbers come to.
    shaky: Vec<bool>,
    /// The question's triggers as they are read, and the table they meet.
    waiting: Vec<Waiting>,
    table: Table,
    /// By place: something is still to be decided about it.
    open: Vec<bool>,
    /// By place: the player may decline it.
    optional: Vec<bool>,
    /// By place: it asks for a target.
    aimed: Vec<bool>,
    /// Every order comes out the same.
    indifferent: bool,
    /// The totals are all there is to these triggers and nothing in play
    /// changes them: what the forecast says is what will happen.
    certain: bool,
    /// What is known of this combination.
    counted: Counted,
    /// What a rule said.
    ruled: Ruled,
    /// What the player did to the sheet.
    pub desk: Desk,
    /// How far an answer reaches unless the player says otherwise.
    usual: Reach,
    /// The handles as the question offered them.
    offered: Vec<ObjectId>,
    /// The suggestion, the first to resolve first.
    suggested: Vec<ObjectId>,
    /// Why, in one line.
    reason: Reason,
    /// The handles the player's teaching placed.
    remembered: Vec<ObjectId>,
    /// What each handle is filed under.
    keys: Vec<(ObjectId, Option<TriggerKey>)>,
    /// The player allowed this one to go on without asking.
    unasked: bool,
    /// The player does not want to be asked where the order is all the same.
    skips_same: bool,
    /// Twins the player wants to place one by one.
    split: Vec<u32>,
}

impl Sheet {
    /// The sheet for the question in this view, if it asks one.
    #[must_use]
    #[allow(clippy::too_many_lines)] // one reading of the question, field by field
    pub fn of(
        view: &PlayerView,
        statics: &GameStatic,
        memory: &TriggerMemory,
        book: &Book,
    ) -> Option<Self> {
        if view.trigger_order.is_empty() {
            return None;
        }
        let me = resource_player(view);
        let table = table_from(view, Some(statics), me);
        let (partner, all_mine) = heads_of(view, &table);
        let own = me == view.seat && all_mine;
        let for_another = if me == view.seat { partner } else { Some(me) };
        let sides = doubt::Sides::of(&table);
        let reading_of = |trigger: Option<&OrderedTrigger>| Reading {
            me,
            allies: &sides.mine,
            opponents: &sides.theirs,
            event_player: trigger.and_then(|trigger| trigger.about_player),
            event_amount: trigger.and_then(|trigger| trigger.amount),
        };
        let followers = followers_of(view, &reading_of(None));
        let rows = &view.trigger_order;
        let mut waiting: Vec<Waiting> = rows
            .iter()
            .map(|trigger| {
                let mut read = waiting_of(trigger, &reading_of(Some(trigger)));
                read.facts = read.facts.with_followers(&followers);
                read
            })
            .collect();
        let printed: Vec<doubt::Row<'_>> = rows
            .iter()
            .zip(&waiting)
            .map(|(trigger, one)| doubt::Row {
                ability: one.key.and_then(facts::ability),
                reading: reading_of(Some(trigger)),
                source: one.source.and_then(|source| view.object(source)),
            })
            .collect();
        let doubt = doubt::read(view, &sides, &waiting, &printed);
        // By the numbers as they are printed, whatever changes them.
        let ends_nobody = if doubt.unseen {
            outcome::ends_nobody(&doubt::at_their_worst(&waiting), &table)
        } else {
            outcome::ends_nobody(&waiting, &table)
        };
        for (one, shaky) in waiting.iter_mut().zip(&doubt.shaky) {
            if *shaky {
                one.facts.changes.clear();
            }
        }
        let none = TriggerMemory::default();
        // What the player taught is about their own triggers.
        let memory = if own { memory } else { &none };
        // What is best for an opponent is nobody's advice to give.
        let hostile = me != view.seat
            && !table
                .players
                .iter()
                .any(|player| player.seat == view.seat && player.ally);
        let suggestion = if hostile {
            Suggestion::none(waiting.len())
        } else {
            suggest(&waiting, &table, memory)
        };
        let handle = |index: usize| rows[index].handle;
        let game = game_of(statics);
        let keys: Vec<Option<TriggerKey>> = waiting.iter().map(|one| one.key).collect();
        let read = |trigger: &OrderedTrigger, says: fn(&_, &Reading<'_>) -> bool| {
            key_of(trigger)
                .and_then(facts::ability)
                .map(|ability| says(ability, &reading_of(Some(trigger))))
        };
        let certain = rows.iter().all(|t| {
            !t.asks_targets
                && !t.modal
                && !is_optional(t, view)
                && read(t, facts::says_it_all).unwrap_or_default()
        }) && !doubt.any;
        // Whether an answer may be given for the player: nobody can fall
        // whatever the order, or all of it is known and none is better.
        let harmless = |order: &[usize]| {
            !doubt.harm
                && (ends_nobody || (certain && outcome::is_the_best(&waiting, &table, order)))
        };
        let ruled = ruling(&waiting, &suggestion.order, |rules| match rules {
            _ if !own => None,
            Reach::Game => book.rules(&game),
            _ => Some(&memory.rules),
        });
        let ruled = ruled.map_or(Ruled::Silent, |(reach, rule, order)| {
            if harmless(&order) {
                Ruled::Answers {
                    reach,
                    rule,
                    order: order.into_iter().map(handle).collect(),
                }
            } else {
                Ruled::Held {
                    reach,
                    reason: outcome::given_away(&waiting, &table, &order),
                }
            }
        });
        let unasked = suggestion.goes_unasked(memory) && harmless(&suggestion.order);
        let reach = if own { memory.reach } else { Reach::Once };
        Some(Self {
            question: Question::of(view),
            for_another,
            own,
            hostile,
            open: rows
                .iter()
                .zip(&doubt.shaky)
                .map(|(t, shaky)| {
                    *shaky
                        || t.asks_targets
                        || t.modal
                        || read(t, facts::leaves_open).unwrap_or_default()
                })
                .collect(),
            shaky: doubt.shaky,
            optional: rows.iter().map(|t| is_optional(t, view)).collect(),
            aimed: rows.iter().map(|t| t.asks_targets).collect(),
            indifferent: rows.iter().all(|t| t.twin == rows[0].twin) || (certain && ends_nobody),
            certain,
            skips_same: memory.skip_same && certain && ends_nobody,
            counted: if own {
                book.counted(&game, &keys)
            } else {
                Counted::default()
            },
            ruled,
            usual: reach,
            desk: Desk {
                reach,
                skips_same: memory.skip_same,
                seen: suggestion.order.iter().map(|i| handle(*i)).collect(),
                ..Desk::default()
            },
            offered: view.trigger_order.iter().map(|t| t.handle).collect(),
            suggested: suggestion.order.iter().map(|i| handle(*i)).collect(),
            reason: suggestion.reason,
            remembered: suggestion
                .remembered
                .iter()
                .enumerate()
                .filter(|(_, remembered)| **remembered)
                .map(|(index, _)| handle(index))
                .collect(),
            keys: view
                .trigger_order
                .iter()
                .map(|t| (t.handle, key_of(t)))
                .collect(),
            unasked,
            split: Vec::new(),
            waiting,
            table,
        })
    }

    fn place(&self, handle: ObjectId) -> Option<usize> {
        self.offered.iter().position(|one| *one == handle)
    }

    fn places(&self, order: &[ObjectId]) -> Vec<usize> {
        order.iter().filter_map(|one| self.place(*one)).collect()
    }

    fn handles(&self, order: &[usize]) -> Vec<ObjectId> {
        order.iter().map(|at| self.offered[*at]).collect()
    }

    /// Whether swapping triggers nobody could tell apart is all that is
    /// between these orders.
    #[must_use]
    pub fn same_order(&self, one: &[ObjectId], other: &[ObjectId]) -> bool {
        let twins = |order: &[ObjectId]| -> Vec<u32> {
            self.places(order)
                .into_iter()
                .map(|at| self.waiting[at].twin)
                .collect()
        };
        twins(one) == twins(other)
    }

    /// What these rows lead to.
    #[must_use]
    pub fn forecast(&self, runs: &[Vec<ObjectId>]) -> Forecast {
        let rows: Vec<Vec<usize>> = runs.iter().map(|run| self.places(run)).collect();
        forecast::run(&self.waiting, &self.open, &self.table, &rows)
    }

    /// Whether every order comes out the same, as far as this can be proven.
    #[must_use]
    pub const fn is_indifferent(&self) -> bool {
        self.indifferent
    }

    /// The win or the survival this order gives away.
    #[must_use]
    pub fn gives_away(&self, order: &[ObjectId]) -> Option<Reason> {
        // Whoever decides for an opponent may well want them to lose.
        if self.hostile {
            return None;
        }
        outcome::given_away(&self.waiting, &self.table, &self.places(order))
    }

    /// Whether the player whose triggers these are is out with this order, as
    /// far as is known ([`Self::is_certain`]). Nobody is told so of an
    /// opponent.
    #[must_use]
    pub fn loses(&self, order: &[ObjectId]) -> bool {
        let rows: Vec<Vec<ObjectId>> = order.iter().map(|one| vec![*one]).collect();
        !self.hostile && self.forecast(&rows).ending == forecast::Ending::Lost
    }

    /// What a press on "Confirm" does with this order.
    ///
    /// The suggestion is only offered instead where it gives nothing away
    /// itself: a press that could never send anything would be a trap.
    #[must_use]
    pub fn pressing(&self, order: &[ObjectId]) -> Pressing {
        match self.gives_away(order) {
            Some(better) if self.gives_away(&self.suggested).is_some() => Pressing::Warns(better),
            Some(better) if self.certain => Pressing::Takes(better),
            Some(better) => Pressing::Warns(better),
            None => Pressing::Sends,
        }
    }

    /// Whether the order makes no difference and everything about these
    /// triggers is known: nothing to choose, nothing to decline, nobody who
    /// could fall on the way. Only then may a question go unasked for it.
    #[must_use]
    pub fn makes_no_difference(&self) -> bool {
        self.certain && outcome::ends_nobody(&self.waiting, &self.table)
    }

    /// Whether this question goes on by itself because its order is all the
    /// same and the player does not want to be asked then.
    #[must_use]
    pub const fn skips_same(&self) -> bool {
        self.skips_same
    }

    /// How often the player sorted this combination as suggested now, of how
    /// often it came up, where that is most of the time and nothing weightier
    /// speaks for the suggestion.
    #[must_use]
    pub fn quoted(&self) -> Option<(u32, u32)> {
        if !matches!(self.reason, Reason::Remembered | Reason::NoOpinion) {
            return None;
        }
        let order = super::book::abilities(&self.keys_of(&self.suggested))?;
        let times = self
            .counted
            .orders
            .iter()
            .find(|(known, _)| *known == order)
            .map(|(_, times)| *times)?;
        let of = self.counted.in_all;
        (of >= WORTH_QUOTING && times * 2 > of).then_some((times, of))
    }

    /// The player has just sorted this combination the same way often enough
    /// in this game that a rule would save them the question. Said once.
    #[must_use]
    pub fn offers_a_rule(&self) -> bool {
        self.counted.by_hand == OFFERED_AFTER
            && self.ruled == Ruled::Silent
            && self.rule_for(&self.suggested).is_ok()
    }

    /// How often the player sorted this combination by hand in this game.
    #[must_use]
    pub const fn sorted_by_hand(&self) -> u32 {
        self.counted.by_hand
    }

    /// The rule that would give this order again.
    ///
    /// # Errors
    /// Where no rule can.
    pub fn rule_for(&self, order: &[ObjectId]) -> Result<Rule, NoRule> {
        Rule::of(
            &self.waiting,
            &self.places(order),
            &self.places(&self.suggested),
        )
    }

    /// What a rule said to this question.
    #[must_use]
    pub const fn ruled(&self) -> &Ruled {
        &self.ruled
    }

    /// How far an answer reaches unless the player says otherwise.
    #[must_use]
    pub const fn usual_reach(&self) -> Reach {
        self.usual
    }

    /// The table the question is asked at.
    #[must_use]
    pub const fn table(&self) -> &Table {
        &self.table
    }

    /// What is known of this combination.
    #[must_use]
    pub const fn counted(&self) -> &Counted {
        &self.counted
    }

    /// The counts were forgotten.
    pub fn forget_counts(&mut self) {
        self.counted = Counted::default();
    }

    /// Whether anything about this row is still to be decided.
    #[must_use]
    pub fn is_open(&self, handle: ObjectId) -> bool {
        self.place(handle).is_some_and(|at| self.open[at])
    }

    /// The orders one press brings here: only what makes a difference for
    /// these triggers, and the same icons for as long as the question stands.
    #[must_use]
    pub fn ways(&self) -> Vec<Way> {
        let offered: Vec<usize> = (0..self.offered.len()).collect();
        let some = |has: &dyn Fn(usize) -> bool| {
            let count = offered.iter().filter(|at| has(**at)).count();
            count > 0 && count < offered.len()
        };
        Way::ALL
            .into_iter()
            .filter(|way| match way {
                Way::Suggested | Way::Reverse => offered
                    .iter()
                    .any(|at| self.waiting[*at].twin != self.waiting[0].twin),
                Way::Came => !self.same_order(&self.offered, &self.suggested),
                Way::Last => self
                    .last()
                    .is_some_and(|last| !self.same_order(&last, &self.suggested)),
                Way::BySource => {
                    let gathered = self.way(*way, &self.suggested);
                    !self.same_order(&gathered, &self.suggested)
                }
                Way::OptionalFirst => some(&|at| self.optional[at]),
                Way::TargetsFirst => some(&|at| self.aimed[at]),
                Way::LifeFirst => some(&|at| self.heals_me(at)),
            })
            .collect()
    }

    fn heals_me(&self, at: usize) -> bool {
        self.waiting[at].facts.deeds.has(facts::Deeds::HEALS_ME)
    }

    /// The order this combination was sorted in the last time.
    fn last(&self) -> Option<Vec<ObjectId>> {
        let last = self.counted.last.as_ref()?;
        let suggested = self.places(&self.suggested);
        let order: Vec<usize> = last
            .iter()
            .flat_map(|key| {
                suggested
                    .iter()
                    .copied()
                    .filter(|at| self.waiting[*at].key == Some(*key))
            })
            .collect();
        (order.len() == self.offered.len()).then(|| self.handles(&order))
    }

    /// What `way` makes of this order.
    #[must_use]
    pub fn way(&self, way: Way, order: &[ObjectId]) -> Vec<ObjectId> {
        let now = self.places(order);
        let sorted = match way {
            Way::Suggested => return self.suggested.clone(),
            Way::Came => return self.offered.clone(),
            Way::Last => return self.last().unwrap_or_else(|| order.to_vec()),
            // Triggers of one kind keep their order among themselves, which
            // no player means to turn around.
            Way::Reverse => {
                let mut rows = ways::gathered_runs(&now, |at| self.waiting[at].twin);
                rows.reverse();
                rows.concat()
            }
            Way::BySource => ways::gathered(&now, |at| {
                (self.waiting[at].source, self.waiting[at].key.is_none())
            }),
            Way::OptionalFirst => ways::in_front(&now, |at| self.optional[at]),
            Way::TargetsFirst => ways::in_front(&now, |at| self.aimed[at]),
            Way::LifeFirst => ways::in_front(&now, |at| self.heals_me(at)),
        };
        self.handles(&sorted)
    }

    /// Whether this is the order looked at last.
    #[must_use]
    pub fn has_seen(&self, order: &[ObjectId]) -> bool {
        self.desk.seen == order
    }

    /// Takes note of the order as it stands: a change becomes something to
    /// undo. Answers whether there was one.
    pub fn look(&mut self, order: &[ObjectId]) -> bool {
        if self.desk.seen == order {
            return false;
        }
        let before = std::mem::replace(&mut self.desk.seen, order.to_vec());
        self.desk.undo.push(before);
        if self.desk.undo.len() > MAX_UNDO {
            self.desk.undo.remove(0);
        }
        self.desk.redo.clear();
        true
    }

    /// The order before the last change.
    pub fn undo(&mut self) -> Option<Vec<ObjectId>> {
        let before = self.desk.undo.pop()?;
        self.desk
            .redo
            .push(std::mem::replace(&mut self.desk.seen, before.clone()));
        Some(before)
    }

    /// The order undone last.
    pub fn redo(&mut self) -> Option<Vec<ObjectId>> {
        let after = self.desk.redo.pop()?;
        self.desk
            .undo
            .push(std::mem::replace(&mut self.desk.seen, after.clone()));
        Some(after)
    }

    /// Whether there is something to undo, and something to redo.
    #[must_use]
    pub const fn can_undo_redo(&self) -> (bool, bool) {
        (!self.desk.undo.is_empty(), !self.desk.redo.is_empty())
    }

    /// Whether grouping by ability would fold anything that is no twin.
    #[must_use]
    pub fn can_group(&self) -> bool {
        let kinds = ways::kinds(&self.places(&self.offered), |at| self.kin(at));
        kinds < self.offered.len() && kinds > 1
    }

    /// The order with every ability's triggers beside each other.
    #[must_use]
    pub fn gathered(&self, order: &[ObjectId]) -> Vec<ObjectId> {
        self.handles(&ways::gathered(&self.places(order), |at| self.kin(at)))
    }

    /// One ability, or where nothing names it one kind of twin.
    fn kin(&self, at: usize) -> (Option<TriggerKey>, Option<u32>) {
        let one = &self.waiting[at];
        (one.key, one.key.is_none().then_some(one.twin))
    }

    /// What this order brings the asking player for certain.
    #[must_use]
    pub fn brings(&self, order: &[ObjectId]) -> Brought {
        let rows: Vec<Vec<ObjectId>> = order.iter().map(|one| vec![*one]).collect();
        let mut brought = Brought::default();
        for moved in self.forecast(&rows).total {
            let ally = self
                .table
                .players
                .iter()
                .any(|player| player.seat == moved.who && player.ally);
            if moved.who == self.table.me {
                brought.life = moved.life;
                brought.cards = moved.cards;
            } else if !ally {
                brought.taken -= moved.life;
            }
        }
        brought
    }

    /// The abilities of an order, for the [`Book`].
    #[must_use]
    pub fn abilities(&self, order: &[ObjectId]) -> Vec<Option<TriggerKey>> {
        self.keys_of(order)
    }

    /// Whether this sheet is for the question in this view.
    #[must_use]
    pub fn answers(&self, view: &PlayerView) -> bool {
        self.question.stands_in(view)
    }

    /// The question it is for.
    #[must_use]
    pub const fn question(&self) -> &Question {
        &self.question
    }

    /// The player besides the asked one who has triggers here: one they
    /// decide for (CR 724), or the other head of their team (CR 805).
    #[must_use]
    pub const fn for_another(&self) -> Option<PlayerId> {
        self.for_another
    }

    /// Whether every trigger is the asked player's own, for certain. Nothing
    /// is answered for them, kept or counted where one is not.
    #[must_use]
    pub const fn is_own(&self) -> bool {
        self.own
    }

    /// The player whose triggers these are, where that is an opponent.
    #[must_use]
    pub fn for_an_opponent(&self) -> Option<PlayerId> {
        self.hostile.then_some(self.table.me)
    }

    /// Whether the numbers add up to what will happen: every row is decided
    /// and nothing else has a say in it.
    #[must_use]
    pub const fn is_certain(&self) -> bool {
        self.certain
    }

    /// Whether something in play changes what this row's numbers come to.
    #[must_use]
    pub fn is_shaky(&self, handle: ObjectId) -> bool {
        self.place(handle).is_some_and(|at| self.shaky[at])
    }

    /// Whether what this row does waits for a choice of the player's own: a
    /// yes, a target or a mode.
    #[must_use]
    pub fn waits_for_a_choice(&self, handle: ObjectId) -> bool {
        self.place(handle)
            .is_some_and(|at| self.optional[at] || self.aimed[at])
    }

    /// The suggestion, the first to resolve first.
    #[must_use]
    pub fn suggested(&self) -> &[ObjectId] {
        &self.suggested
    }

    /// The handles as the question offered them, which is what the clock
    /// sends when it runs out.
    #[must_use]
    pub fn offered(&self) -> &[ObjectId] {
        &self.offered
    }

    /// Why the suggestion stands as it does.
    #[must_use]
    pub const fn reason(&self) -> Reason {
        self.reason
    }

    /// Whether the player's teaching placed this row.
    #[must_use]
    pub fn is_remembered(&self, handle: ObjectId) -> bool {
        self.remembered.contains(&handle)
    }

    /// Whether this question goes on without being asked.
    #[must_use]
    pub const fn goes_unasked(&self) -> bool {
        self.unasked
    }

    /// The pile as the sheet's rows: twins side by side stand as one row, an
    /// answer listing every handle all the same, unless the player asked to
    /// place them one by one.
    #[must_use]
    pub fn runs(&self, pile: &[ObjectId], rows: &[OrderedTrigger]) -> Vec<Vec<ObjectId>> {
        let twin_of = |handle: ObjectId| {
            rows.iter()
                .find(|row| row.handle == handle)
                .map(|row| row.twin)
        };
        let carried = |handle: ObjectId| self.desk.carried.contains(&handle);
        let kin_of = |handle: ObjectId| self.place(handle).map(|at| self.kin(at));
        let mut runs: Vec<Vec<ObjectId>> = Vec::new();
        for &handle in pile {
            let twin = twin_of(handle);
            let together = twin.is_some_and(|twin| !self.is_split(twin))
                && runs
                    .last()
                    .and_then(|run| run.first())
                    .is_some_and(|first| {
                        carried(*first) == carried(handle)
                            && (twin_of(*first) == twin
                                || (self.desk.grouped && kin_of(*first) == kin_of(handle)))
                    });
            match runs.last_mut().filter(|_| together) {
                Some(run) => run.push(handle),
                None => runs.push(vec![handle]),
            }
        }
        runs
    }

    /// Whether these twins are placed one by one.
    #[must_use]
    pub fn is_split(&self, twin: u32) -> bool {
        self.split.contains(&twin)
    }

    /// Places these twins one by one, or together again.
    pub fn toggle_split(&mut self, twin: u32) {
        if let Some(at) = self.split.iter().position(|t| *t == twin) {
            self.split.remove(at);
        } else {
            self.split.push(twin);
        }
    }

    fn keys_of(&self, order: &[ObjectId]) -> Vec<Option<TriggerKey>> {
        order
            .iter()
            .map(|handle| {
                self.keys
                    .iter()
                    .find(|(id, _)| id == handle)
                    .and_then(|(_, key)| *key)
            })
            .collect()
    }

    /// What the player's answer taught. Answers whether it taught anything.
    pub fn teach(&self, chosen: &[ObjectId], memory: &mut TriggerMemory) -> bool {
        self.own && memory.learn(&self.keys_of(&self.suggested), &self.keys_of(chosen))
    }
}

/// What the rules say to these triggers: this game's before the account's.
type Ruling = (Reach, Rule, Vec<usize>);

fn ruling<'a>(
    waiting: &[Waiting],
    suggested: &[usize],
    rules: impl Fn(Reach) -> Option<&'a super::rule::Rules>,
) -> Option<Ruling> {
    [Reach::Game, Reach::Always].into_iter().find_map(|reach| {
        let rule = rules(reach)?.covering(waiting)?;
        let order = rule.order(waiting, suggested);
        Some((reach, rule.clone(), order))
    })
}

/// Where a card's row stands among the rows.
pub(super) fn row_of(runs: &[Vec<ObjectId>], card: ObjectId) -> Option<usize> {
    runs.iter().position(|run| run.contains(&card))
}

/// The pile with `card`'s row one row earlier or later, or `None` at the end
/// of the list.
#[must_use]
pub fn stepped(runs: &[Vec<ObjectId>], card: ObjectId, later: bool) -> Option<Vec<ObjectId>> {
    let at = row_of(runs, card)?;
    let to = if later { at + 1 } else { at.checked_sub(1)? };
    if to >= runs.len() {
        return None;
    }
    let mut runs = runs.to_vec();
    runs.swap(at, to);
    Some(runs.concat())
}

/// The pile with `card`'s row at this place among the rows, the last where
/// there are fewer. `None` where it stands there already.
#[must_use]
pub fn placed(runs: &[Vec<ObjectId>], card: ObjectId, to: usize) -> Option<Vec<ObjectId>> {
    let from = row_of(runs, card)?;
    let to = to.min(runs.len() - 1);
    if from == to {
        return None;
    }
    let mut runs = runs.to_vec();
    let row = runs.remove(from);
    runs.insert(to, row);
    Some(runs.concat())
}

/// The pile with `card`'s row where `onto`'s row stands: the answer to
/// dropping one on the other. `None` when they are one row.
#[must_use]
pub fn dropped(runs: &[Vec<ObjectId>], card: ObjectId, onto: ObjectId) -> Option<Vec<ObjectId>> {
    let from = row_of(runs, card)?;
    let to = row_of(runs, onto)?;
    if from == to {
        return None;
    }
    let mut runs = runs.to_vec();
    let row = runs.remove(from);
    runs.insert(to, row);
    Some(runs.concat())
}

/// The first card of the row next to `card`'s, for the keyboard.
#[must_use]
pub fn neighbour(runs: &[Vec<ObjectId>], card: ObjectId, later: bool) -> Option<ObjectId> {
    let at = row_of(runs, card)?;
    let to = if later { at + 1 } else { at.checked_sub(1)? };
    runs.get(to)?.first().copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::ids::{CardIndex, ObjectId};

    const fn id(n: u32) -> ObjectId {
        ObjectId::queued_trigger(n)
    }

    fn row(handle: u32, twin: u32, ability: Option<AbilityRef>) -> OrderedTrigger {
        OrderedTrigger {
            handle: id(handle),
            item: StackItem::Ability {
                source: ObjectId::new(1, 0),
                ability,
                text: None,
                rules: None,
                token: None,
            },
            name: "A card".into(),
            twin,
            about_object: None,
            about_name: None,
            about_player: None,
            amount: None,
            asks_targets: false,
            modal: false,
        }
    }

    fn a_sheet() -> Sheet {
        Sheet {
            question: Question::default(),
            for_another: None,
            own: true,
            hostile: false,
            shaky: Vec::new(),
            waiting: Vec::new(),
            table: Table {
                me: PlayerId::new(0),
                players: Vec::new(),
            },
            open: Vec::new(),
            optional: Vec::new(),
            aimed: Vec::new(),
            indifferent: false,
            certain: false,
            skips_same: false,
            counted: Counted::default(),
            ruled: Ruled::Silent,
            desk: Desk::default(),
            usual: Reach::default(),
            offered: Vec::new(),
            suggested: Vec::new(),
            reason: Reason::NoOpinion,
            remembered: Vec::new(),
            keys: Vec::new(),
            unasked: false,
            split: Vec::new(),
        }
    }

    /// A trigger of a token copy of a card (which has no printing) or of a
    /// source gone from view is drawn from the card it is printed on,
    /// through the registry: never from the unknown printing, which has no
    /// picture (feedback 01a23646: two token copies of General Tazri).
    #[test]
    fn a_trigger_without_a_visible_printing_is_drawn_from_its_card() {
        use crate::images::{ArtSize, ImageKey};
        use crate::test_support::{ViewBuilder, printed, token};
        let tazri = baylee_view::RulesFace {
            card: CardIndex::new(15446),
            face: 0,
        };
        let copy = token(209, 0, "General Tazri", 3, 4);
        let original = printed(56, 0, "Earth King's Lieutenant", 55);
        let seen = original.card.expect("a printed card");
        let view = ViewBuilder::new(2)
            .with_battlefield(0, [copy, original.clone()])
            .build();
        let trigger = |source: ObjectId, rules: baylee_view::RulesFace| OrderedTrigger {
            item: StackItem::Ability {
                source,
                ability: None,
                text: None,
                rules: Some(rules),
                token: None,
            },
            ..row(0, 0, None)
        };
        let drawn = Some(ImageKey::card(tazri.card, 0, ArtSize::Small));
        assert_eq!(art_of(&trigger(ObjectId::new(209, 0), tazri), &view), drawn);
        assert_eq!(
            art_of(&trigger(ObjectId::new(999, 0), tazri), &view),
            drawn,
            "a source gone from view"
        );
        assert_eq!(
            art_of(&trigger(original.id, seen.into()), &view),
            Some(ImageKey::of(seen, ArtSize::Small)),
            "a printing in view is drawn as printed"
        );
    }

    /// Two keywords of one card share one handle and a rule's own trigger
    /// has none: neither may be remembered as if it were one ability.
    #[test]
    fn what_cannot_be_told_apart_or_named_is_filed_under_nothing() {
        let card = CardIndex::new(5);
        let printed = AbilityRef::new(card, 1);
        assert_eq!(
            key_of(&row(0, 0, Some(printed))),
            Some(TriggerKey::Card(printed))
        );
        let keyword = AbilityRef::new(card, AbilityRef::SYNTHETIC);
        assert_eq!(key_of(&row(0, 0, Some(keyword))), None);
        assert_eq!(key_of(&row(0, 0, None)), None);
    }

    #[test]
    fn twins_side_by_side_are_one_row_until_the_player_splits_them() {
        let rows = [
            row(0, 1, None),
            row(1, 1, None),
            row(2, 2, None),
            row(3, 1, None),
        ];
        let pile = [id(0), id(1), id(2), id(3)];
        let mut sheet = a_sheet();
        assert_eq!(
            sheet.runs(&pile, &rows),
            vec![vec![id(0), id(1)], vec![id(2)], vec![id(3)]],
            "twins apart stay apart"
        );
        sheet.toggle_split(1);
        assert_eq!(sheet.runs(&pile, &rows).len(), 4);
        sheet.toggle_split(1);
        assert_eq!(sheet.runs(&pile, &rows).len(), 3);
    }

    #[test]
    fn a_row_moves_whole_past_its_neighbour_and_stops_at_the_ends() {
        let runs = vec![vec![id(0), id(1)], vec![id(2)], vec![id(3), id(4)]];
        assert_eq!(
            stepped(&runs, id(1), true),
            Some(vec![id(2), id(0), id(1), id(3), id(4)])
        );
        assert_eq!(stepped(&runs, id(0), false), None);
        assert_eq!(stepped(&runs, id(4), true), None);
    }

    #[test]
    fn a_row_dropped_takes_the_place_of_the_row_under_it() {
        let runs = vec![vec![id(0), id(1)], vec![id(2)], vec![id(3)]];
        assert_eq!(
            dropped(&runs, id(0), id(3)),
            Some(vec![id(2), id(3), id(0), id(1)])
        );
        assert_eq!(
            dropped(&runs, id(3), id(1)),
            Some(vec![id(3), id(0), id(1), id(2)])
        );
        assert_eq!(dropped(&runs, id(0), id(1)), None, "one row");
    }

    #[test]
    fn the_keyboard_walks_rows_and_stops_at_the_ends() {
        let runs = vec![vec![id(0), id(1)], vec![id(2)]];
        assert_eq!(neighbour(&runs, id(1), true), Some(id(2)));
        assert_eq!(neighbour(&runs, id(2), false), Some(id(0)));
        assert_eq!(neighbour(&runs, id(0), false), None);
        assert_eq!(neighbour(&runs, id(2), true), None);
    }
}
