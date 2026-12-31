//! The question, its numbered options, and an answer read back against them.
//!
//! [`question`] writes what `Pending` asks in English and keeps what each
//! option means ([`Menu`]); [`Menu::resolve`] turns a model's [`Decision`]
//! into the [`Act`] the seat carries out. Every id in an answer is read
//! against the question's own offer, so a stale id or one from another
//! question is refused with a reason the model can act on, never mapped to
//! whatever holds that slot now.

use super::{PriorCast, Style, Table, board, tag, words};
use crate::mind::Request;
use crate::reports::Report;
use crate::wake::{
    Reach, ReachFrom, Way, reachable, reachable_abilities, reachable_foretell, reachable_suspend,
};
use baylee_cards_dsl::{AbilityDef, CostDeed, CostFrom, CostTo};
use baylee_client_core::manaplan::{self, Tap};
use baylee_core::ids::{AbilityRef, CardIndex, Defender, ObjectId, PlayerId, SubtypeId};
use baylee_core::mana::{ManaColor, ManaCost, ManaPayment};
use baylee_engine::choice::{
    ArrangePile, ArrangePlace, ArrangePrompt, AttackerBound, BlockCapacity, BlockOption, CardTotal,
    CastModeDesc, CastModeKind, LegalActions, NumberPrompt, Pending, PlayerAction, TargetPrompt,
    YesNoPrompt,
};
use baylee_engine::engine::{NotedToken, TokensInsteadNote};
use baylee_view::{ManaPoolView, PublicObject, StackItem};
use serde_json::Value;
use std::fmt::Write as _;

mod builder;
mod offered_search;
mod payment;
mod plan;

pub use plan::{GRAMMAR, React, Step, Stop, Until, asked};

/// What a question's options mean.
#[derive(Clone, Debug)]
pub struct Menu {
    /// The question this menu answers.
    pub question: u64,
    ask: Ask,
    options: Vec<Choice>,
    /// Every object the view shows now, for `then.targets`.
    visible: Vec<ObjectId>,
    /// Every seat at the table.
    players: Vec<PlayerId>,
    me: PlayerId,
    /// What the question listed for the model to answer with, in order.
    offered: Vec<Offered>,
    /// The player decided for, when it is a player whose turn the seat
    /// controls (CR 724.5) and not the seat.
    controlled: Option<PlayerId>,
}

/// One thing a question listed for the model to answer with, as the model
/// read it: the id it answers with and the words the question wrote beside
/// it, for a report's `decision.options` (`docs/llm-seat.md` §"Reports and
/// lookups").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offered {
    /// The id: an option's (`a1`, `p`, `y`), an object's (`#45`), a
    /// player's (`P2`), a damage part's (`d3`).
    pub id: String,
    /// The words beside it: an option's label, an object's line without its
    /// id, a player's description.
    pub text: String,
}

/// What kind of answer a question takes.
#[derive(Clone, Debug)]
enum Ask {
    /// Exact, identity-bound prevention allocation.
    Prevention { pending: Box<Pending> },
    /// One option id.
    Pick,
    /// Objects from a list, as few and as many as the question allows.
    Objects {
        from: Vec<ObjectId>,
        min: usize,
        max: usize,
        /// An optional payment must be complete if accepted.
        exactly_or_none: Option<u32>,
    },
    /// Targets: objects and players.
    Targets {
        objects: Vec<ObjectId>,
        players: Vec<PlayerId>,
        min: usize,
        max: usize,
    },
    /// An attack declaration.
    Attack {
        attackers: Vec<ObjectId>,
        defenders: Vec<Defender>,
        pending: Box<Pending>,
    },
    /// A block declaration. How many attackers a blocker may take is the
    /// engine's to say, so the question is kept to check the answer against.
    Block {
        options: Vec<BlockOption>,
        pending: Box<Pending>,
    },
    /// A number in a range.
    Number { min: u32, max: u32 },
    /// A subtype, by name.
    Subtype { options: Vec<SubtypeId> },
    /// A card name within the question's printed-face restrictions.
    CardName {
        types: baylee_core::types::TypeSet,
        excluded_types: baylee_core::types::TypeSet,
        excluded_supertypes: baylee_core::types::SupertypeSet,
    },
    /// Cards into piles.
    Arrange {
        cards: Vec<ObjectId>,
        piles: Vec<ArrangePile>,
    },
    /// Nothing: the game is over.
    Nothing,
}

/// One numbered option.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Choice {
    id: String,
    /// Another spelling a model may use for it ("pass", "red", "yes").
    alias: Option<String>,
    label: String,
    act: Act,
    /// The card an option casts or activates, for its `then.targets`.
    card: Option<CardIndex>,
    /// Raised cast option (`Buyback`, `Kicker`, …) chosen when picking this item.
    way: Option<(ObjectId, Way)>,
}

/// What the seat does for an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// One action.
    Now(PlayerAction),
    /// Taps for mana, in order, and then the action they pay for: a cast,
    /// an activation, or a pass that pays what is owed.
    Taps {
        /// The taps.
        steps: Vec<manaplan::Step>,
        /// What they pay for.
        then: PlayerAction,
    },
}

impl Act {
    /// The action sent first.
    #[must_use]
    pub fn first(&self) -> PlayerAction {
        match self {
            Self::Now(action) => action.clone(),
            Self::Taps { steps, then } => steps.first().map_or_else(|| then.clone(), tap),
        }
    }
}

/// The action that makes one tap of a plan.
#[must_use]
pub const fn tap(step: &manaplan::Step) -> PlayerAction {
    match step.tap {
        Tap::Intrinsic => PlayerAction::ActivateManaAbility {
            source: step.source,
        },
        Tap::Ability(ability_index) => PlayerAction::ActivateAbility {
            source: step.source,
            ability_index,
        },
    }
}

/// One pre-named target in a [`Hint`], preserving the exact order written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetHint {
    /// A targeted object.
    Object(ObjectId),
    /// A targeted player.
    Player(PlayerId),
}

/// Targets named ahead of the question that asks for them (`then.targets`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hint {
    /// The card whose spell or ability the targets are for.
    pub card: CardIndex,
    /// The objects, as the view named them when the hint was given.
    pub objects: Vec<ObjectId>,
    /// The players.
    pub players: Vec<PlayerId>,
    /// All targets in the order named, consumed across sequential multi-clause
    /// target prompts (`targets`, `second_targets`, `third_targets`).
    pub ordered: std::collections::VecDeque<TargetHint>,
}

/// An answer read against its question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolved {
    /// What the seat does.
    pub act: Act,
    /// The option in words, for the terminal and the next message.
    pub label: String,
    /// Targets for the question that follows, when the model named them.
    pub hint: Option<Hint>,
    /// The phases or steps the model wants to be woken in.
    pub stops: Option<Stops>,
    /// The steps that answer the questions after this one, read.
    pub plan: Vec<Step>,
    /// How long the seat passes for the model after this answer.
    pub until: Option<Until>,
    /// What an opponent's spell does while `until` holds.
    pub react: React,
    /// Whether the model asked to see the whole board next time.
    pub board_full: bool,
    /// Raised cast option (`Buyback`, `Kicker`, …) picked on this answer.
    pub way: Option<(ObjectId, Way)>,
}

/// A model's answer, read from a `decide` or `concede` call, or from a JSON
/// answer.
///
/// Read leniently where the meaning is plain (a single id where a list was
/// asked for, a number sent as a string), because a refusal costs the
/// seat a round trip; never where it is not.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Decision {
    /// The question it answers, as `q12`.
    pub ask: Option<String>,
    /// Option ids, object ids or player ids.
    pub pick: Vec<String>,
    /// `(attacker, at)` pairs.
    pub attacks: Vec<(String, String)>,
    /// `(blocker, attacker)` pairs.
    pub blocks: Vec<(String, String)>,
    /// Damage-part IDs and their prevention amounts.
    pub prevention: Vec<(String, String)>,
    /// A number, as written.
    pub number: Option<String>,
    /// Piles of ids.
    pub piles: Vec<Vec<String>>,
    /// A name: a creature type, a card.
    pub name: Option<String>,
    /// `then.targets`.
    pub then_targets: Vec<String>,
    /// One sentence for the person watching.
    pub say: Option<String>,
    /// The phases or steps the model wants to be woken in on its turns and theirs.
    pub stops: Option<Stops>,
    /// The steps that answer the questions after this one ([`Step`]), as
    /// written.
    pub plan: Vec<String>,
    /// `until`, as written; the older `hold: "until_my_turn"` reads as
    /// `until: "my_turn"`.
    pub until: Option<String>,
    /// `react`, as written.
    pub react: Option<String>,
    /// `board`, as written: `full` asks for the whole board next time.
    pub board: Option<String>,
    /// A concession, with its reason.
    pub concede: Option<String>,
    /// A rules or engine error the model reports beside its answer
    /// ([`crate::reports`]).
    pub report: Option<Report>,
    /// A card the model wants to read before it answers
    /// ([`crate::lookup`]).
    pub lookup: Option<String>,
}

/// The phases or steps the model wants to be woken in: the table's
/// three-way phase toggles, as a mind sets them. A step named on neither
/// list is passed (dim); one on `mine` or `theirs` is a stop (lit), where
/// an `until` of the mind's still passes; one on `hard_mine` or
/// `hard_theirs` is a hard stop (red), where the mind is woken even while
/// an `until` holds. A hard stop is a stop too, and is on both lists.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stops {
    /// On its own turns.
    pub mine: Vec<String>,
    /// On the other side's turns.
    pub theirs: Vec<String>,
    /// The hard stops among [`Self::mine`].
    pub hard_mine: Vec<String>,
    /// The hard stops among [`Self::theirs`].
    pub hard_theirs: Vec<String>,
}

impl Stops {
    /// The stops a model wrote, each list read by [`Self::named`], and each
    /// hard stop put on its side's list of stops too if it was left off.
    #[must_use]
    pub fn written(
        mine: &[String],
        theirs: &[String],
        hard_mine: &[String],
        hard_theirs: &[String],
    ) -> Self {
        let hard_mine = Self::named(hard_mine);
        let hard_theirs = Self::named(hard_theirs);
        let with = |lit: &[String], hard: &[String]| {
            let mut named = Self::named(lit);
            for id in hard {
                if !named.contains(id) {
                    named.push(id.clone());
                }
            }
            named
        };
        Self {
            mine: with(mine, &hard_mine),
            theirs: with(theirs, &hard_theirs),
            hard_mine,
            hard_theirs,
        }
    }

    /// Reads a `stops` object: `mine` and `theirs`, and `hard` with its own
    /// `mine` and `theirs`. A field left out is an empty list.
    #[must_use]
    pub fn read(value: &Value) -> Option<Self> {
        let stops = value.as_object()?;
        let names =
            |of: Option<&Value>, key: &str| of.and_then(|of| of.get(key)).map_or_default(list);
        let hard = stops.get("hard");
        Some(Self::written(
            &names(Some(value), "mine"),
            &names(Some(value), "theirs"),
            &names(hard, "mine"),
            &names(hard, "theirs"),
        ))
    }

    /// The header's line for these stops: `stops: mine [...], theirs [...]`,
    /// and the hard ones after it where there are any.
    #[must_use]
    pub fn summary(&self) -> String {
        let line = format!(
            "stops: mine [{}], theirs [{}]",
            self.mine.join(", "),
            self.theirs.join(", ")
        );
        if self.hard_mine.is_empty() && self.hard_theirs.is_empty() {
            return line;
        }
        format!(
            "{line}; hard (asked even under until): mine [{}], theirs [{}]",
            self.hard_mine.join(", "),
            self.hard_theirs.join(", ")
        )
    }

    /// The steps `written` names, by the names the header uses
    /// ([`crate::wake::stop_row`] reads the rules' names too), each once,
    /// in the order written. A name that is no step is left out, so the
    /// header's `stops:` line says what the seat will stop at.
    fn named(written: &[String]) -> Vec<String> {
        let mut named: Vec<String> = Vec::new();
        for id in written
            .iter()
            .filter_map(|name| crate::wake::stop_row(name))
            .map(crate::wake::stop_id)
        {
            if !named.iter().any(|kept| kept == id) {
                named.push(id.to_string());
            }
        }
        named
    }
}

impl Decision {
    /// Reads the input of a `decide` call.
    ///
    /// # Errors
    /// When the input is not an object.
    pub fn from_decide(input: &Value) -> Result<Self, String> {
        let Some(map) = input.as_object() else {
            return Err("the decide input must be a JSON object".into());
        };
        let text = |key: &str| map.get(key).and_then(scalar);
        let pairs = |key: &str, a: &str, b: &str| -> Vec<(String, String)> {
            map.get(key)
                .and_then(Value::as_array)
                .map_or_default(|items| {
                    items
                        .iter()
                        .map(|item| {
                            (
                                item.get(a).and_then(scalar).unwrap_or_default(),
                                item.get(b).and_then(scalar).unwrap_or_default(),
                            )
                        })
                        .collect()
                })
        };
        Ok(Self {
            ask: text("ask"),
            pick: map.get("pick").map_or_default(list),
            attacks: pairs("attacks", "attacker", "at"),
            blocks: pairs("blocks", "blocker", "attacker"),
            prevention: pairs("prevention", "part", "amount"),
            number: text("number"),
            piles: map
                .get("piles")
                .and_then(Value::as_array)
                .map_or_default(|piles| piles.iter().map(list).collect()),
            name: text("name"),
            then_targets: map
                .get("then")
                .and_then(|then| then.get("targets"))
                .map_or_default(list),
            say: text("say"),
            stops: map.get("stops").and_then(Stops::read),
            plan: map.get("plan").map_or_default(list),
            until: text("until").or_else(|| text("hold")),
            react: text("react"),
            board: text("board"),
            concede: None,
            report: map.get("report").and_then(Report::read),
            lookup: text("lookup")
                .filter(|name| !name.is_empty())
                .map(|name| name.chars().take(crate::lookup::NAME_CHARS).collect()),
        })
    }

    /// Whether it carries an answer to its question beside `ask`: a pick,
    /// attacks, blocks, a prevention, a number, piles, a name or a
    /// concession. One that does is taken as it is; only one that does not
    /// asks for its `lookup` (`docs/protocol/llm-protocol.md` §"Reports
    /// and lookups").
    #[must_use]
    pub fn answers(&self) -> bool {
        let given = |text: &Option<String>| text.as_deref().is_some_and(|t| !t.is_empty());
        self.concede.is_some()
            || !self.pick.is_empty()
            || !self.attacks.is_empty()
            || !self.blocks.is_empty()
            || !self.prevention.is_empty()
            || given(&self.number)
            || !self.piles.is_empty()
            || given(&self.name)
    }

    /// Reads the input of a `concede` call.
    #[must_use]
    pub fn from_concede(input: &Value) -> Self {
        Self {
            ask: input.get("ask").and_then(scalar),
            concede: Some(
                input
                    .get("reason")
                    .and_then(scalar)
                    .unwrap_or_else(|| "no reason given".into()),
            ),
            say: input.get("reason").and_then(scalar),
            ..Self::default()
        }
    }

    /// Reads a JSON answer (the structured-output mode): the `decide`
    /// fields, or `{"concede": "<reason>", "ask": "q12"}`.
    ///
    /// # Errors
    /// When the value is not an object.
    pub fn from_json_answer(value: &Value) -> Result<Self, String> {
        if let Some(reason) = value.get("concede").and_then(scalar)
            && !reason.is_empty()
        {
            return Ok(Self {
                ask: value.get("ask").and_then(scalar),
                concede: Some(reason.clone()),
                say: Some(reason),
                ..Self::default()
            });
        }
        Self::from_decide(value)
    }
}

/// A string or a number as text.
fn scalar(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.trim().to_string()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

/// A list of ids, or one id where a list was asked for.
fn list(value: &Value) -> Vec<String> {
    match value {
        Value::Array(items) => items.iter().filter_map(scalar).collect(),
        Value::Null => Vec::new(),
        other => scalar(other).into_iter().collect(),
    }
}

impl Menu {
    /// What the question listed for the model to answer with, in the order
    /// it listed them: its options, the objects and the players it offered.
    /// Empty for a question answered by a number or a name.
    #[must_use]
    pub fn offered(&self) -> &[Offered] {
        &self.offered
    }

    /// The option ids, in order, for a refusal that names them.
    fn ids(&self) -> String {
        self.options
            .iter()
            .map(|c| c.id.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Reads `decision` against this question.
    ///
    /// # Errors
    /// Why the answer does not answer this question, in words the model
    /// can act on.
    pub fn resolve(&self, decision: &Decision) -> Result<Resolved, String> {
        let asked = format!("q{}", self.question);
        match decision.ask.as_deref().map(normal) {
            None => return Err(format!("name the question in ask: ask=\"{asked}\"")),
            Some(ask) if ask.trim_start_matches('q') != self.question.to_string() => {
                return Err(format!(
                    "ask names {ask}, but this question is {asked}; answer {asked}"
                ));
            }
            Some(_) => {}
        }
        if decision.concede.is_some() {
            // A controller never concedes for the player it controls
            // (CR 724.6): a concession is only ever the seat's own.
            if let Some(p) = self.controlled.map(Table::player_id) {
                return Err(format!(
                    "you cannot concede for {p}: you decide for {p} while you control {p}'s \
                     turn, and only {p} may concede for {p} (CR 724.6); your own concession is \
                     yours to make in a decision of your own. Answer {asked} for {p}"
                ));
            }
            return Ok(now(PlayerAction::Concede, "concede the game".into()));
        }
        // The orders around the answer are read first: one that is not
        // understood refuses the whole answer, before anything is sent.
        let plan = decision
            .plan
            .iter()
            .map(|step| Step::parse(step))
            .collect::<Result<Vec<_>, _>>()?;
        let until = decision
            .until
            .as_deref()
            .map(Until::parse)
            .transpose()?
            .flatten();
        let react = decision
            .react
            .as_deref()
            .map(React::parse)
            .transpose()?
            .unwrap_or_default();
        let board_full = match decision.board.as_deref().map(normal).as_deref() {
            None | Some("") => false,
            Some("full") => true,
            Some(other) => return Err(format!("board «{other}» is not full")),
        };
        match &self.ask {
            Ask::Prevention { pending } => Self::prevention(pending, decision),
            Ask::Pick => self.pick(decision),
            Ask::Objects {
                from,
                min,
                max,
                exactly_or_none,
            } => Self::objects(decision, from, *min, *max, *exactly_or_none),
            Ask::Targets {
                objects,
                players,
                min,
                max,
            } => self.targets(&decision.pick, objects, players, *min, *max),
            Ask::Attack {
                attackers,
                defenders,
                pending,
            } => self.attack(decision, attackers, defenders, pending),
            Ask::Block { options, pending } => Self::block(decision, options, pending),
            Ask::Number { min, max } => Self::number(decision, *min, *max),
            Ask::Subtype { options } => {
                let name = named(decision)?;
                let subtype = baylee_core::generated::subtypes::by_name(&name)
                    .filter(|s| options.contains(s))
                    .ok_or_else(|| {
                        format!("«{name}» is not one of the types this question allows")
                    })?;
                Ok(now(
                    PlayerAction::ChooseSubtype(subtype),
                    format!("choose {name}"),
                ))
            }
            Ask::CardName {
                types,
                excluded_types,
                excluded_supertypes,
            } => Self::card_name_choice(decision, *types, *excluded_types, *excluded_supertypes),
            Ask::Arrange { cards, piles } => Self::arrange(decision, cards, piles),
            Ask::Nothing => Err("this question takes no answer".into()),
        }
        .map(|mut resolved| {
            resolved.stops.clone_from(&decision.stops);
            resolved.plan = plan;
            resolved.until = until;
            resolved.react = react;
            resolved.board_full = board_full;
            resolved
        })
    }

    fn card_name_choice(
        decision: &Decision,
        types: baylee_core::types::TypeSet,
        excluded_types: baylee_core::types::TypeSet,
        excluded_supertypes: baylee_core::types::SupertypeSet,
    ) -> Result<Resolved, String> {
        let name = named(decision)?;
        let (card, face) = card_name(&name).ok_or_else(|| not_a_card_here(&name))?;
        let eligible = baylee_cards::by_index(card)
            .and_then(|def| def.faces.get(usize::from(face)))
            .is_some_and(|printed| {
                (types.is_empty() || printed.types.intersects(types))
                    && !printed.types.intersects(excluded_types)
                    && !printed.supertypes.intersects(excluded_supertypes)
            });
        if !eligible {
            return Err(format!("«{name}» is not eligible for this naming question"));
        }
        Ok(now(
            PlayerAction::ChooseCardName { card, face },
            format!("name {name}"),
        ))
    }

    fn pick(&self, decision: &Decision) -> Result<Resolved, String> {
        let [chosen] = decision.pick.as_slice() else {
            return Err(if decision.pick.is_empty() {
                format!("pick one option id: {}", self.ids())
            } else {
                format!(
                    "pick exactly one option id, not {}: {}",
                    decision.pick.len(),
                    self.ids()
                )
            });
        };
        let chosen = normal(chosen);
        let choice = self
            .options
            .iter()
            .find(|c| {
                normal(&c.id) == chosen || c.alias.as_deref().is_some_and(|a| normal(a) == chosen)
            })
            .ok_or_else(|| format!("«{chosen}» is not an option here: {}", self.ids()))?;
        let hint = choice
            .card
            .filter(|_| !decision.then_targets.is_empty())
            .and_then(|card| self.hint(card, &decision.then_targets));
        Ok(Resolved {
            hint,
            way: choice.way,
            ..now_act(
                choice.act.clone(),
                format!("{} {}", choice.id, choice.label),
            )
        })
    }

    /// `then.targets`, read against what the view shows now; `None` when any
    /// of them names nothing, since a hint is only ever a shortcut.
    fn hint(&self, card: CardIndex, targets: &[String]) -> Option<Hint> {
        let mut hint = Hint {
            card,
            objects: Vec::new(),
            players: Vec::new(),
            ordered: std::collections::VecDeque::new(),
        };
        for target in targets {
            if let Some(p) = self.player(target) {
                hint.players.push(p);
                hint.ordered.push_back(TargetHint::Player(p));
            } else {
                let id = object(target, &self.visible).ok()?;
                hint.objects.push(id);
                hint.ordered.push_back(TargetHint::Object(id));
            }
        }
        Some(hint)
    }

    /// A player id: `P2`, or `you`/`me` for this seat.
    fn prevention(pending: &Pending, decision: &Decision) -> Result<Resolved, String> {
        let Pending::AllocatePrevention { choice, .. } = pending else {
            return Err("not a prevention allocation".into());
        };
        let allocation: Result<Vec<_>, String> = decision
            .prevention
            .iter()
            .map(|(part, amount)| {
                let id = part
                    .strip_prefix('d')
                    .ok_or_else(|| format!("unknown damage part {part}"))?
                    .parse::<u32>()
                    .map_err(|_| format!("invalid damage part {part}"))?;
                let amount = amount
                    .parse::<u32>()
                    .map_err(|_| format!("invalid prevention amount {amount}"))?;
                Ok((id, amount))
            })
            .collect();
        let action = PlayerAction::AllocatePrevention {
            choice: *choice,
            allocation: allocation?,
        };
        if let Some(fault) = pending.answer_fault(&action) {
            return Err(format!("invalid prevention allocation: {fault:?}"));
        }
        Ok(now(action, "distribute prevention".into()))
    }

    fn player(&self, written: &str) -> Option<PlayerId> {
        let written = normal(written);
        if written == "you" || written == "me" {
            return Some(self.me);
        }
        let n: usize = written.strip_prefix('p')?.parse().ok()?;
        self.players.get(n.checked_sub(1)?).copied()
    }

    fn number(decision: &Decision, min: u32, max: u32) -> Result<Resolved, String> {
        let written = decision
            .number
            .clone()
            .or_else(|| decision.pick.first().cloned())
            .ok_or_else(|| format!("give number=<an integer from {min} to {max}>"))?;
        let n: u32 = written
            .trim()
            .parse()
            .map_err(|_| format!("«{written}» is not a whole number from {min} to {max}"))?;
        if !(min..=max).contains(&n) {
            return Err(format!("{n} is not from {min} to {max}"));
        }
        Ok(now(PlayerAction::ChooseNumber(n), format!("choose {n}")))
    }

    fn objects(
        decision: &Decision,
        from: &[ObjectId],
        min: usize,
        max: usize,
        exactly_or_none: Option<u32>,
    ) -> Result<Resolved, String> {
        let objects = Self::chosen(&decision.pick, from, min, max)?;
        if let Some(count) = exactly_or_none
            && !objects.is_empty()
            && u32::try_from(objects.len()) != Ok(count)
        {
            return Err(format!("choose exactly {count} objects or none"));
        }
        let label = format!("choose {}", ids(&objects));
        Ok(now(PlayerAction::ChooseObjects { objects }, label))
    }

    fn chosen(
        picked: &[String],
        from: &[ObjectId],
        min: usize,
        max: usize,
    ) -> Result<Vec<ObjectId>, String> {
        let objects = picked
            .iter()
            .map(|id| object(id, from))
            .collect::<Result<Vec<_>, _>>()?;
        distinct(&objects)?;
        within(objects.len(), min, max)?;
        Ok(objects)
    }

    fn targets(
        &self,
        picked: &[String],
        offered: &[ObjectId],
        offered_players: &[PlayerId],
        min: usize,
        max: usize,
    ) -> Result<Resolved, String> {
        let mut objects = Vec::new();
        let mut players = Vec::new();
        for id in picked {
            if let Some(p) = self.player(id) {
                if !offered_players.contains(&p) {
                    return Err(format!("{id} is not a player this can target"));
                }
                if players.contains(&p) {
                    return Err(format!("{id} is named twice"));
                }
                players.push(p);
            } else {
                objects.push(object(id, offered)?);
            }
        }
        distinct(&objects)?;
        within(objects.len() + players.len(), min, max)?;
        let mut named: Vec<String> = objects.iter().map(|&o| tag(o)).collect();
        named.extend(players.iter().map(|&p| Table::player_id(p)));
        let label = if named.is_empty() {
            "no targets".into()
        } else {
            format!("target {}", named.join(", "))
        };
        Ok(now(PlayerAction::ChooseTargets { objects, players }, label))
    }

    fn attack(
        &self,
        decision: &Decision,
        attackers: &[ObjectId],
        defenders: &[Defender],
        pending: &Pending,
    ) -> Result<Resolved, String> {
        let mut declared = Vec::new();
        for (attacker, at) in &decision.attacks {
            let creature = object(attacker, attackers)?;
            if declared.iter().any(|(c, _)| *c == creature) {
                return Err(format!("{attacker} attacks twice"));
            }
            let defender = if let Some(p) = self.player(at) {
                Defender::Player(p)
            } else {
                let objects: Vec<ObjectId> = defenders
                    .iter()
                    .filter_map(|d| match d {
                        Defender::Planeswalker(id) | Defender::Battle(id) => Some(*id),
                        Defender::Player(_) => None,
                    })
                    .collect();
                let id = object(at, &objects)?;
                *defenders.iter().find(|defender| matches!(defender,
                    Defender::Planeswalker(object) | Defender::Battle(object) if *object == id
                )).expect("selected from the offered defenders")
            };
            if !defenders.contains(&defender) {
                return Err(format!("{attacker} cannot attack {at}"));
            }
            declared.push((creature, defender));
        }
        let label = if declared.is_empty() {
            "attack with nothing".into()
        } else {
            let pairs: Vec<String> = declared
                .iter()
                .map(|(c, d)| format!("{} → {}", tag(*c), defender_id(*d)))
                .collect();
            format!("attack: {}", pairs.join(", "))
        };
        let answer = PlayerAction::DeclareAttackers {
            attackers: declared,
        };
        if let Some(fault) = pending.answer_fault(&answer) {
            return Err(fault.reason().to_owned());
        }
        Ok(now(answer, label))
    }

    fn block(
        decision: &Decision,
        options: &[BlockOption],
        pending: &Pending,
    ) -> Result<Resolved, String> {
        let blockers: Vec<ObjectId> = options.iter().map(|o| o.blocker).collect();
        let mut declared = Vec::new();
        for (blocker, attacker) in &decision.blocks {
            let creature = object(blocker, &blockers)?;
            let may = options
                .iter()
                .find(|o| o.blocker == creature)
                .map_or_default(|o| o.attackers.as_slice());
            let target =
                object(attacker, may).map_err(|_| format!("{blocker} cannot block {attacker}"))?;
            declared.push((creature, target));
        }
        let label = if declared.is_empty() {
            "block nothing".into()
        } else {
            let pairs: Vec<String> = declared
                .iter()
                .map(|(b, a)| format!("{} blocks {}", tag(*b), tag(*a)))
                .collect();
            pairs.join(", ")
        };
        let answer = PlayerAction::DeclareBlockers { blockers: declared };
        if let Some(fault) = pending.answer_fault(&answer) {
            return Err(fault.reason().to_owned());
        }
        Ok(now(answer, label))
    }

    fn arrange(
        decision: &Decision,
        cards: &[ObjectId],
        piles: &[ArrangePile],
    ) -> Result<Resolved, String> {
        if decision.piles.len() != piles.len() {
            return Err(format!(
                "give piles as {} lists, one per pile in the order listed",
                piles.len()
            ));
        }
        let answer = decision
            .piles
            .iter()
            .map(|pile| pile.iter().map(|id| object(id, cards)).collect())
            .collect::<Result<Vec<Vec<ObjectId>>, String>>()?;
        if let Some(fault) = baylee_engine::choice::arrangement_fault(cards, piles, &answer) {
            return Err(format!("that arrangement is not allowed: {fault}"));
        }
        let label = answer
            .iter()
            .enumerate()
            .map(|(i, pile)| format!("pile {}: {}", i + 1, ids(pile)))
            .collect::<Vec<_>>()
            .join("; ");
        Ok(now(PlayerAction::Arrange { piles: answer }, label))
    }
}

fn now(action: PlayerAction, label: String) -> Resolved {
    now_act(Act::Now(action), label)
}

/// `act`, with nothing around it.
fn now_act(act: Act, label: String) -> Resolved {
    Resolved {
        act,
        label,
        hint: None,
        stops: None,
        plan: Vec::new(),
        until: None,
        react: React::All,
        board_full: false,
        way: None,
    }
}

/// An id as compared: trimmed, lower case, without quotes.
fn normal(written: &str) -> String {
    written
        .trim()
        .trim_matches(|c| c == '"' || c == '\'' || c == '«' || c == '»')
        .to_lowercase()
}

/// The name an answer gives, from `name` or a single `pick`.
fn named(decision: &Decision) -> Result<String, String> {
    decision
        .name
        .clone()
        .or_else(|| match decision.pick.as_slice() {
            [one] => Some(one.clone()),
            _ => None,
        })
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
        .ok_or_else(|| "give the name in name=\"…\"".to_string())
}

/// A card name, and the face it names.
fn card_name(name: &str) -> Option<(CardIndex, u8)> {
    let card = baylee_cards::decks::by_name(name)?;
    let def = baylee_cards::by_index(card)?;
    let face = def
        .faces
        .iter()
        .position(|f| f.name.eq_ignore_ascii_case(name))
        .unwrap_or(0);
    Some((card, u8::try_from(face).unwrap_or(0)))
}

/// Why `name` cannot be named here. What may be named is the pool the
/// deckbuilder shows, which is what the engine takes (owner, 4.11.2026). A
/// real card without a script is told apart from a name that is no card at
/// all: no deck here can hold it, so naming it could only ever miss, while
/// "not a card" would tell a model its true name was wrong (Cabal Therapy
/// naming Return to Dust).
fn not_a_card_here(name: &str) -> String {
    if baylee_cards_index::row_by_name(name).is_some() {
        format!(
            "«{name}» exists, but it isn't in this game's pool: name any card this game has, as \
             in its deckbuilder (naming one nobody can hold simply misses)"
        )
    } else {
        format!("«{name}» is not the name of a card this game has")
    }
}

/// Sentinel index used for an intrinsic land mana ability (`ActivateManaAbility`)
/// so plans can name it via `activate #<land>`. Never collides with printed
/// indices or `granted_ability` (which sets the high bit).
const INTRINSIC_MANA_SLOT: u32 = 0x4000_0000;

/// The object and ability an option activates, paid now or by taps first.
const fn activation(act: &Act) -> Option<(ObjectId, u32)> {
    match act {
        Act::Now(PlayerAction::ActivateAbility {
            source,
            ability_index,
        })
        | Act::Taps {
            then:
                PlayerAction::ActivateAbility {
                    source,
                    ability_index,
                },
            ..
        } => Some((*source, *ability_index)),
        Act::Now(PlayerAction::ActivateManaAbility { source }) => {
            Some((*source, INTRINSIC_MANA_SLOT))
        }
        _ => None,
    }
}

/// The abilities of `source` among `options`, each once, sorted by
/// `ability_index` so transitions between `legal.abilities` and
/// `legal.unpaid_abilities` never swap ability numbers mid-plan.
fn offered_abilities(options: &[Choice], source: ObjectId) -> Vec<u32> {
    let mut abilities = Vec::new();
    for (of, index) in options.iter().filter_map(|c| activation(&c.act)) {
        if of == source && !abilities.contains(&index) {
            abilities.push(index);
        }
    }
    abilities.sort_unstable();
    abilities
}

/// Stable `(number, ability_index)` pairs for each offered ability of `source`.
///
/// Sorting by `ability_index` keeps numbering invariant when floating mana moves
/// an ability between `legal.abilities` and `legal.unpaid_abilities`; anchoring
/// printed activated abilities to their card's full activated-ability ordinal
/// also prevents renumbering when one ability becomes temporarily unpayable.
fn ability_ordinals(
    view: &baylee_view::PlayerView,
    options: &[Choice],
    source: ObjectId,
) -> Vec<(usize, u32)> {
    let offered = offered_abilities(options, source);
    if offered.is_empty() {
        return Vec::new();
    }
    let mut all = offered.clone();
    let card = view.object(source).and_then(|o| o.card).or_else(|| {
        baylee_client_core::decision::known_cards(view)
            .find(|c| c.id == source)
            .map(|c| c.card)
    });
    if let Some(card) = card
        && let Some(def) = baylee_cards::by_index(card.index)
    {
        let has_self_untap = def.abilities.iter().any(|ab| match ab {
            baylee_cards_dsl::AbilityDef::Activated { effects, .. }
            | baylee_cards_dsl::AbilityDef::ActivatedConditional { effects, .. } => effects
                .iter()
                .any(|e| matches!(e, baylee_cards_dsl::Effect::UntapSelf)),
            _ => false,
        });
        for (idx, ab) in def.abilities.iter().enumerate() {
            let Ok(idx) = u32::try_from(idx) else {
                break;
            };
            let include = match ab {
                baylee_cards_dsl::AbilityDef::Activated {
                    cost, mana_ability, ..
                }
                | baylee_cards_dsl::AbilityDef::ActivatedConditional {
                    cost, mana_ability, ..
                }
                | baylee_cards_dsl::AbilityDef::ModalActivated {
                    cost, mana_ability, ..
                } => {
                    !*mana_ability
                        || has_self_untap
                        || cost.mana != ManaCost::ZERO
                        || cost
                            .parts
                            .iter()
                            .any(|part| *part != baylee_cards_dsl::CostPart::TapSelf)
                }
                baylee_cards_dsl::AbilityDef::Loyalty { .. } => true,
                _ => false,
            };
            if include && !all.contains(&idx) {
                all.push(idx);
            }
        }
    }
    all.sort_unstable();
    all.dedup();
    offered
        .into_iter()
        .map(|index| {
            let number = all
                .iter()
                .position(|&candidate| candidate == index)
                .map_or(1, |pos| pos + 1);
            (number, index)
        })
        .collect()
}

/// One of `among` by its `#` handle.
fn object(written: &str, among: &[ObjectId]) -> Result<ObjectId, String> {
    let bare = normal(written);
    let bare = bare.trim_start_matches('#');
    // A trigger waiting for its place has no object to be the handle of.
    if let Some(number) = bare.strip_prefix('t').and_then(|n| n.parse::<u32>().ok()) {
        return among
            .iter()
            .copied()
            .find(|id| id.queued_trigger_place().map(|place| place + 1) == Some(number))
            .ok_or_else(|| format!("{written} is not one of the choices: {}", ids(among)));
    }
    let (slot, generation) = match bare.split_once(['.', '#']) {
        Some((slot, generation)) => (slot, Some(generation)),
        None => (bare, None),
    };
    let slot: u32 = slot
        .parse()
        .map_err(|_| format!("«{written}» is not an object id like #45"))?;
    let generation: Option<u8> = generation.and_then(|g| g.parse().ok());
    let found: Vec<ObjectId> = among
        .iter()
        .copied()
        .filter(|id| id.slot() == slot && generation.is_none_or(|g| id.generation() == g))
        .collect();
    match found.as_slice() {
        [one] => Ok(*one),
        [] => Err(if among.is_empty() {
            format!("#{slot} is not one of the choices: there are none")
        } else {
            format!("#{slot} is not one of the choices: {}", ids(among))
        }),
        _ => Err(format!("#{slot} is ambiguous here")),
    }
}

fn distinct(objects: &[ObjectId]) -> Result<(), String> {
    for (i, id) in objects.iter().enumerate() {
        if objects[..i].contains(id) {
            return Err(format!("{} is named twice", tag(*id)));
        }
    }
    Ok(())
}

fn within(n: usize, min: usize, max: usize) -> Result<(), String> {
    if (min..=max).contains(&n) {
        return Ok(());
    }
    Err(if min == max {
        format!("choose exactly {min}, not {n}")
    } else {
        format!("choose from {min} to {max}, not {n}")
    })
}

fn ids(objects: &[ObjectId]) -> String {
    if objects.is_empty() {
        return "nothing".into();
    }
    objects
        .iter()
        .map(|&o| tag(o))
        .collect::<Vec<_>>()
        .join(", ")
}

fn defender_id(defender: Defender) -> String {
    match defender {
        Defender::Player(p) => Table::player_id(p),
        Defender::Planeswalker(id) | Defender::Battle(id) => tag(id),
    }
}

/// How many, in words: "exactly 2", "from 0 to 3", "up to 3".
fn how_many(min: usize, max: usize) -> String {
    if min == max {
        format!("exactly {min}")
    } else if min == 0 {
        format!("up to {max}")
    } else {
        format!("from {min} to {max}")
    }
}

/// The answer shape of a question that picks ids from a list.
fn pick_shape(min: usize, max: usize) -> String {
    match (min, max) {
        (1, 1) => "pick=[one id from the list]".into(),
        (0, 1) => "pick=[one id from the list], or pick=[] for none".into(),
        (0, _) => format!("pick=[up to {max} ids from the list], or pick=[] for none"),
        _ => format!("pick=[{} ids from the list]", how_many(min, max)),
    }
}

/// Builds one question's text and menu.
struct Builder<'t, 'a> {
    table: &'t Table<'a>,
    request: &'t Request,
    style: Style,
    prior: PriorCast<'t>,
    free_mulligans: Option<u8>,
    text: String,
    options: Vec<Choice>,
    ask: Ask,
    /// What the text lists for the model to answer with ([`Menu::offered`]).
    offered: Vec<Offered>,
}

/// Writes `request`'s question and the menu that reads its answer.
pub(super) fn question<'t>(
    table: &'t Table<'_>,
    request: &'t Request,
    style: Style,
    prior: PriorCast<'t>,
    free_mulligans: Option<u8>,
) -> (String, Menu) {
    let mut q = Builder {
        table,
        request,
        style,
        prior,
        free_mulligans,
        text: String::new(),
        options: Vec::new(),
        ask: Ask::Pick,
        offered: Vec::new(),
    };
    q.write();
    let view = table.view;
    let visible = view
        .battlefield
        .iter()
        .chain(&view.stack)
        .chain(view.graveyards.iter().flatten())
        .chain(view.exile.iter().flatten())
        .chain(view.command.iter().flatten())
        .chain(&view.looking_at)
        .chain(&view.library_tops)
        .map(|o| o.id)
        .chain(baylee_client_core::decision::known_cards(view).map(|c| c.id))
        .collect();
    let menu = Menu {
        question: request.question,
        ask: q.ask,
        options: q.options,
        visible,
        players: view.seats.iter().map(|s| s.player).collect(),
        me: view.seat,
        offered: q.offered,
        controlled: table.controlled(),
    };
    (q.text, menu)
}

fn regeneration_words() -> (String, String, String) {
    (
        "Which regeneration replacement should apply?".into(),
        "consume a regeneration shield".into(),
        "use the permanent's standing regeneration and keep the shield".into(),
    )
}

fn buyback_words(
    cost: &ManaCost,
    parts: baylee_engine::choice::BuybackParts,
) -> (String, String, String) {
    (
        format!(
            "Pay its buyback ({})? If you do, the spell goes back to your hand as it \
             resolves instead of into your graveyard, and you may cast it again; if it is \
             countered, or every target is gone, it goes to your graveyard and the cost \
             stays paid.",
            baylee_client_core::interaction::buyback_price(
                baylee_client_core::Lang::En,
                *cost,
                parts
            )
        ),
        "pay it, and have the spell back as it resolves".into(),
        "cast it without it, and it goes to your graveyard".into(),
    )
}

fn kicker_option_words(
    index: u8,
    cost: &ManaCost,
    parts: baylee_engine::choice::BuybackParts,
) -> (String, String, String) {
    let price =
        baylee_client_core::interaction::buyback_price(baylee_client_core::Lang::En, *cost, parts);
    let label = if price.is_empty() {
        format!("kicker option {}", usize::from(index) + 1)
    } else {
        price
    };
    (
        format!(
            "Pay kicker cost {label} (option {})?",
            usize::from(index) + 1
        ),
        format!("pay {label}"),
        format!("don't pay {label}"),
    )
}

/// Concrete narration for `YesNoPrompt::ChooseFirstCostBranch { index }`:
/// reads the `index`-th `CostPart::Either(first, second)` on `source` so the
/// Yes and No choices always name the exact cost each branch actually pays.
fn choose_cost_branch_words(index: u8, source: Option<AbilityRef>) -> (String, String, String) {
    let pair =
        source.and_then(|src| baylee_client_core::interaction::either_cost_branch(src, index));
    if let Some((first, second)) = pair {
        let first_desc = describe_cost(first);
        let second_desc = describe_cost(second);
        return (
            format!(
                "Choose how to pay the additional cost — {first_desc} instead of {second_desc}?"
            ),
            first_desc,
            second_desc,
        );
    }
    (
        format!(
            "Choose how to pay cost clause {} — pay the first cost option instead of the second?",
            u16::from(index) + 1
        ),
        "pay the first cost option".into(),
        "pay the second cost option".into(),
    )
}

#[allow(clippy::too_many_lines)]
fn describe_cost(cost: &baylee_cards_dsl::Cost) -> String {
    use baylee_cards_dsl::CostPart;
    let mut clauses: Vec<String> = Vec::new();
    if cost.mana != ManaCost::ZERO {
        clauses.push(format!("pay {}", cost.mana));
    }
    let mut i = 0;
    while i < cost.parts.len() {
        let part = &cost.parts[i];
        let mut count = 1usize;
        while i + count < cost.parts.len() && cost.parts[i + count] == *part {
            count += 1;
        }
        let phrase = match part {
            CostPart::PayLife(n) => format!("pay {} life", u32::from(*n) * count as u32),
            CostPart::PayEnergy(n) => format!("pay {} energy", u32::from(*n) * count as u32),
            CostPart::Discard(filter) => describe_card_cost("discard", filter, count, None),
            CostPart::DiscardRandom => {
                if count == 1 {
                    "discard a card at random".into()
                } else {
                    format!("discard {count} cards at random")
                }
            }
            CostPart::DiscardHand => "discard your hand".into(),
            CostPart::SacrificeSelf => "sacrifice this permanent".into(),
            CostPart::Sacrifice(filter) => describe_permanent_cost("sacrifice", filter, count),
            CostPart::TapSelf => "tap this permanent".into(),
            CostPart::TapOther(filter) => describe_permanent_cost("tap an untapped", filter, count),
            CostPart::Teamwork(total) => {
                format!("tap any number of untapped creatures with total power {total} or more")
            }
            CostPart::TapN { filter, count: n } => {
                describe_permanent_cost("tap", filter, (*n as usize) * count)
            }
            CostPart::UntapOther(filter) => describe_permanent_cost("untap", filter, count),
            CostPart::RevealFromHand(filter) => {
                describe_card_cost("reveal", filter, count, Some("from your hand"))
            }
            CostPart::ExileFromGraveyard(filter) => {
                describe_card_cost("exile", filter, count, Some("from your graveyard"))
            }
            CostPart::ExileForSymbols { color, least, .. } => format!(
                "exile cards from your graveyard with {least} or more {} mana symbols among \
                 their mana costs",
                words::color_name(ManaColor::from_color(*color))
            ),
            CostPart::MoveCard(moved) => {
                let from = match moved.from {
                    CostFrom::YourGraveyard => "from your graveyard",
                    CostFrom::AnyGraveyard => "from a graveyard",
                    CostFrom::YourHand => "from your hand",
                    CostFrom::Exile => "from exile",
                    CostFrom::ExiledWithThis => "exiled with this permanent",
                    CostFrom::YourSpells => "you control from the stack",
                };
                let (verb, to) = match moved.to {
                    CostTo::LibraryTop => ("put", " on top of your library"),
                    CostTo::LibraryBottom => ("put", " on the bottom of your library"),
                    CostTo::Graveyard => ("put", " into its owner's graveyard"),
                    CostTo::Exile => ("exile", ""),
                };
                describe_card_cost(verb, moved.filter, count, Some(&format!("{from}{to}")))
            }
            CostPart::Do(deed) => match deed {
                CostDeed::Mill(1) => "mill a card".into(),
                CostDeed::Mill(n) => format!("mill {n} cards"),
                CostDeed::UnattachSelf | CostDeed::UnattachGrantor => {
                    "unattach the Equipment".into()
                }
                CostDeed::OthersGainLife(n) => {
                    format!("have each other player gain {n} life")
                }
                CostDeed::PayLife(_) => "pay the life the ability says".into(),
            },
            CostPart::PutSelfOnLibraryBottom => {
                "put this card on the bottom of your library".into()
            }
            CostPart::ExileFromHand(filter) => {
                describe_card_cost("exile", filter, count, Some("from your hand"))
            }
            CostPart::ReturnToHand(filter) => {
                let obj = describe_permanent_noun(filter, count);
                format!("return {obj} to your hand")
            }
            CostPart::Forage => {
                "forage (exile three cards from your graveyard or sacrifice a Food)".into()
            }
            CostPart::RemoveCounterSelf { kind, n } => {
                let total = (*n as usize) * count;
                let label = baylee_client_core::interaction::counter_label_counted(
                    *kind,
                    baylee_client_core::Lang::En,
                    total,
                );
                format!("remove {label}")
            }
            CostPart::RemoveAnyCounter { kind, count: n, .. } => {
                let total = usize::from(*n) * count;
                match kind {
                    Some(k) => {
                        let label = baylee_client_core::interaction::counter_label_counted(
                            *k,
                            baylee_client_core::Lang::En,
                            total,
                        );
                        format!("remove {label}")
                    }
                    None if total == 1 => "remove a counter".into(),
                    None => format!("remove {total} counters"),
                }
            }
            other => format!("{other:?}"),
        };
        clauses.push(phrase);
        i += count;
    }
    if clauses.is_empty() {
        "pay nothing".into()
    } else {
        clauses.join(" and ")
    }
}

fn filter_noun(filter: &baylee_cards_dsl::Filter) -> Option<String> {
    use baylee_cards_dsl::Filter;
    use baylee_core::types::TypeSet;
    match filter {
        Filter::HasType(types) => {
            let mut names = Vec::new();
            for (t, name) in [
                (TypeSet::CREATURE, "creature"),
                (TypeSet::ARTIFACT, "artifact"),
                (TypeSet::ENCHANTMENT, "enchantment"),
                (TypeSet::LAND, "land"),
                (TypeSet::PLANESWALKER, "planeswalker"),
                (TypeSet::INSTANT, "instant"),
                (TypeSet::SORCERY, "sorcery"),
            ] {
                if types.contains(t) {
                    names.push(name);
                }
            }
            (!names.is_empty()).then(|| names.join(" "))
        }
        Filter::HasSubtype(st) => baylee_core::generated::subtypes::name(*st).map(str::to_string),
        Filter::And(parts) => {
            let nouns: Vec<String> = parts.iter().filter_map(filter_noun).collect();
            (!nouns.is_empty()).then(|| nouns.join(" "))
        }
        Filter::Or(parts) => {
            let nouns: Vec<String> = parts.iter().filter_map(filter_noun).collect();
            (!nouns.is_empty()).then(|| nouns.join(" or "))
        }
        _ => None,
    }
}

fn indefinite_article(word: &str) -> &'static str {
    match word.chars().next().map(|c| c.to_ascii_lowercase()) {
        Some('a' | 'e' | 'i' | 'o' | 'u') => "an",
        _ => "a",
    }
}

fn describe_card_cost(
    verb: &str,
    filter: &baylee_cards_dsl::Filter,
    count: usize,
    zone: Option<&str>,
) -> String {
    let noun = filter_noun(filter);
    let obj = match (count, noun) {
        (1, None) => "a card".to_string(),
        (n, None) => format!("{n} cards"),
        (1, Some(kind)) => format!("{} {kind} card", indefinite_article(&kind)),
        (n, Some(kind)) => format!("{n} {kind} cards"),
    };
    match zone {
        Some(z) => format!("{verb} {obj} {z}"),
        None => format!("{verb} {obj}"),
    }
}

fn describe_permanent_noun(filter: &baylee_cards_dsl::Filter, count: usize) -> String {
    let noun = filter_noun(filter).unwrap_or_else(|| "permanent".to_string());
    if count == 1 {
        format!("{} {noun}", indefinite_article(&noun))
    } else {
        format!("{count} {noun}s")
    }
}

fn describe_permanent_cost(verb: &str, filter: &baylee_cards_dsl::Filter, count: usize) -> String {
    if verb == "tap an untapped" && count == 1 {
        let noun = filter_noun(filter).unwrap_or_else(|| "permanent".to_string());
        format!("tap an untapped {noun}")
    } else if verb == "tap an untapped" {
        let noun = filter_noun(filter).unwrap_or_else(|| "permanent".to_string());
        format!("tap {count} untapped {noun}s")
    } else {
        format!("{verb} {}", describe_permanent_noun(filter, count))
    }
}

/// A yes/no question in words: the question, what yes does, what no does.
#[allow(clippy::too_many_lines)] // one arm per `YesNoPrompt` variant
fn yes_no_words(
    table: &Table<'_>,
    prompt: &YesNoPrompt,
    source: Option<AbilityRef>,
) -> (String, String, String) {
    match prompt {
        YesNoPrompt::EnterTappedForCounters { kind, amount } => entry_counter_words(*kind, *amount),
        YesNoPrompt::SacrificeToEnter { count } => entry_sacrifice_words(*count),
        YesNoPrompt::PayLifeOrEnterTapped { amount } => entry_life_words(*amount),
        YesNoPrompt::ManaAnyType => north_star_words(),
        YesNoPrompt::UseRegenerationShield { .. } => regeneration_words(),
        YesNoPrompt::UseShieldCounter { permanent } => shield_counter_words(table, *permanent),
        YesNoPrompt::UseDamageClearingReplacement { permanent } => {
            match source.and_then(|source| baylee_cards::by_index(source.card)) {
                Some(card) => replacement_words(table, *permanent, card.faces[0].name),
                None => damage_clearing_words(table, *permanent),
            }
        }
        YesNoPrompt::ApplyAdditionalCountersNext {
            permanent,
            additional,
            kind,
        } => additional_counter_words(table, *permanent, *additional, *kind),
        YesNoPrompt::Kicker => (
            "Pay the kicker or additional cost?".into(),
            "pay it".into(),
            "cast it without it".into(),
        ),
        YesNoPrompt::Bargain => (
            "Bargain — sacrifice an artifact, enchantment, or token as an additional cost?".into(),
            "bargain (sacrifice one)".into(),
            "cast it without bargaining".into(),
        ),
        YesNoPrompt::Offspring { cost, parts } => {
            let price = baylee_client_core::interaction::buyback_price(
                baylee_client_core::Lang::En,
                *cost,
                *parts,
            );
            let label = if price.is_empty() {
                "offspring".into()
            } else {
                price
            };
            (
                format!(
                    "Offspring — pay {label} as an additional cost to create a 1/1 token copy when it enters?"
                ),
                format!("pay offspring ({label})"),
                "cast it without offspring".into(),
            )
        }
        YesNoPrompt::Casualty { min_power } => (
            format!(
                "Casualty {min_power} — sacrifice a creature with power {min_power} or greater as an additional cost to copy this spell?"
            ),
            format!("pay casualty {min_power} (sacrifice a creature with power >= {min_power})"),
            "cast it without casualty".into(),
        ),
        YesNoPrompt::Conspire => (
            "Conspire — tap two untapped creatures you control that share a color with this spell \
             as an additional cost to copy it?"
                .into(),
            "pay conspire (tap two matching creatures)".into(),
            "cast it without conspire".into(),
        ),
        YesNoPrompt::Tribute {
            permanent,
            counters,
        } => (
            format!(
                "Tribute {counters} — have {} enter with {counters} additional +1/+1 counter{}?",
                table.named(*permanent),
                if *counters == 1 { "" } else { "s" }
            ),
            format!("pay tribute {counters}"),
            "do not pay tribute".into(),
        ),
        YesNoPrompt::Gift { kind } => {
            let (gift_name, gift_desc) = match kind {
                baylee_cards::dsl::GiftKind::Card => ("a card", "chosen opponent draws a card"),
                baylee_cards::dsl::GiftKind::Food => {
                    ("a Food", "chosen opponent creates a Food token")
                }
                baylee_cards::dsl::GiftKind::TappedFish => (
                    "a tapped Fish",
                    "chosen opponent creates a tapped 1/1 blue Fish token",
                ),
                baylee_cards::dsl::GiftKind::Treasure => {
                    ("a Treasure", "chosen opponent creates a Treasure token")
                }
                baylee_cards::dsl::GiftKind::Octopus => (
                    "an Octopus",
                    "chosen opponent creates an 8/8 blue Octopus token",
                ),
                baylee_cards::dsl::GiftKind::ExtraTurn => (
                    "an extra turn",
                    "chosen opponent takes an extra turn after this one",
                ),
            };
            (
                format!("Gift {gift_name} — promise an opponent {gift_name} ({gift_desc})?"),
                format!("promise gift ({gift_name})"),
                "cast it without promising a gift".into(),
            )
        }
        YesNoPrompt::Riot { permanent } => riot_words(table, *permanent),
        YesNoPrompt::Unleash { permanent } => unleash_words(table, *permanent),
        YesNoPrompt::ChooseFirstCostBranch { index } => choose_cost_branch_words(*index, source),
        YesNoPrompt::AdditionalVote => (
            "Vote an additional time?".into(),
            "vote an additional time".into(),
            "do not vote an additional time".into(),
        ),
        YesNoPrompt::SearchAndShuffle => (
            "Search your library and shuffle it afterward?".into(),
            "search and then shuffle".into(),
            "leave the library untouched".into(),
        ),
        YesNoPrompt::SearchLibrary => (
            "Search your library? If you do, you'll shuffle it afterward.".into(),
            "search the library".into(),
            "search only the graveyard".into(),
        ),
        YesNoPrompt::OpeningHandBattlefield => (
            "Begin the game with this card from your opening hand on the battlefield?".into(),
            "begin with it on the battlefield".into(),
            "keep it in hand".into(),
        ),
        YesNoPrompt::OpeningHandReveal => (
            "Reveal this card from your opening hand for its opening-hand ability?".into(),
            "reveal it from your opening hand".into(),
            "keep it unrevealed".into(),
        ),
        YesNoPrompt::AssignDamageAsThoughUnblocked { attacker } => (
            format!(
                "Have {} assign its combat damage as though it weren't blocked?",
                table.named(*attacker)
            ),
            "assign combat damage to its defender if still in combat, otherwise assign none".into(),
            "assign combat damage to its blockers".into(),
        ),
        YesNoPrompt::Endure(n) => (
            format!(
                "Endure {n} — put {n} +1/+1 {} on it instead of creating a {n}/{n} white Spirit creature token?",
                if *n == 1 { "counter" } else { "counters" }
            ),
            format!(
                "put {n} +1/+1 {}",
                if *n == 1 {
                    "counter on it"
                } else {
                    "counters on it"
                }
            ),
            format!("create a {n}/{n} white Spirit creature token"),
        ),
        YesNoPrompt::KickerOption { index, cost, parts } => {
            kicker_option_words(*index, cost, *parts)
        }
        YesNoPrompt::Buyback { cost, parts } => buyback_words(cost, *parts),
        YesNoPrompt::PayTax { mana } => (
            format!("Pay {{{mana}}} for this tax?"),
            format!("pay {{{mana}}}"),
            "don't pay".into(),
        ),
        YesNoPrompt::PayWaterbend { mana } => (
            format!("Waterbend {{{mana}}}?"),
            format!("waterbend {{{mana}}}"),
            "don't pay".into(),
        ),
        YesNoPrompt::Assist => (
            "Help pay mana toward this spell with assist?".into(),
            "assist".into(),
            "don't assist".into(),
        ),
        YesNoPrompt::PayMana { cost } => (
            format!("Pay {cost}?"),
            format!("pay {cost}"),
            "don't pay".into(),
        ),
        YesNoPrompt::PayManaAndLife { cost, life } => mixed_payment_words(cost, *life),
        YesNoPrompt::RemoveCountersInsteadOfUntapping {
            permanent,
            kind,
            count,
        } => counter_untap_words(table, *permanent, *kind, *count),
        YesNoPrompt::PayPact { cost } => pact_words(table, cost),
        YesNoPrompt::PayEnergy { amount } => (
            format!("Pay {amount} energy counters?"),
            "pay".into(),
            "do not pay".into(),
        ),
        YesNoPrompt::ProliferatePlayer { player } => proliferate_words(*player),
        YesNoPrompt::PayLife { amount, permanent } => pay_life_words(table, *amount, *permanent),
        YesNoPrompt::Miracle { card } => miracle_words(table, *card),
        YesNoPrompt::Exert { attacker } => (
            format!(
                "Exert {} as it attacks? It won't untap during your next untap step.",
                table.named(*attacker)
            ),
            "exert the attacker".into(),
            "attack without exerting".into(),
        ),
        YesNoPrompt::RevealForMiracle { card } => (
            format!(
                "Reveal {} for miracle? Revealing it puts a miracle trigger on the stack; \
                 you choose whether to cast it for its miracle cost when that trigger resolves.",
                table.named(*card)
            ),
            "reveal the drawn card".into(),
            table.for_decider("keep it hidden in your hand"),
        ),
        YesNoPrompt::Madness { card } => madness_words(table, *card),
        YesNoPrompt::DrawOffer { proposer } => (
            format!("{} offers a draw. Accept?", Table::player_id(*proposer)),
            "accept the draw".into(),
            "play on".into(),
        ),
        YesNoPrompt::CommanderZone { card } => commander_zone_words(table, *card),
        YesNoPrompt::CommanderReplace { card, to_library } => {
            commander_replace_words(table, *card, *to_library)
        }
        YesNoPrompt::CastWithoutPaying { card } => (
            format!("Cast {} without paying its mana cost?", table.named(*card)),
            "cast it".into(),
            "don't cast it".into(),
        ),
        YesNoPrompt::CastPaying { card } => (
            format!("Cast {}, paying its costs?", table.named(*card)),
            "cast it and pay".into(),
            "don't cast it".into(),
        ),
        YesNoPrompt::ContinueRemovingCounters { target, remaining } => (
            format!(
                "Remove up to {remaining} more counters from {}?",
                table.named(*target)
            ),
            "choose a number for another kind of counter".into(),
            "stop removing counters".into(),
        ),
        YesNoPrompt::MayDo => source
            .filter(|source| source.index == AbilityRef::UNSPENT_MANA)
            .and_then(|source| baylee_cards::by_index(source.card))
            .map(|card| unspent_mana_words(card.faces[0].name))
            .or_else(|| offered_search::words(source))
            .or_else(|| may_pay_words(source))
            .unwrap_or_else(|| may_do_words(table)),
        YesNoPrompt::TopOfLibrary { card }
            if baylee_client_core::interaction::puts_second_from_the_top(table.view) =>
        {
            (
                format!(
                    "Put {} into its owner's library second from the top? (No puts it on the bottom.)",
                    table.named(*card)
                ),
                "second from the top".into(),
                "the bottom".into(),
            )
        }
        YesNoPrompt::TopOfLibrary { card } => (
            format!(
                "Put {} on the top of its owner's library? (No puts it on the bottom.)",
                table.named(*card)
            ),
            "the top".into(),
            "the bottom".into(),
        ),
        YesNoPrompt::ClashBottom { card } => (
            format!(
                "Put revealed {} on the bottom of your library? (No leaves it on top.)",
                table.named(*card)
            ),
            "put on the bottom".into(),
            "leave on top".into(),
        ),
        YesNoPrompt::Discover { card } => discover_words(table, *card),
        YesNoPrompt::SkipTurn { source } => skip_turn_words(table, *source),
        YesNoPrompt::GuessNamedCardInHand { holder, card, face } => {
            guess_words(table, *holder, *card, *face)
        }
        YesNoPrompt::RevealHandForGuess {
            guesser,
            card,
            face,
            guessed_in_hand,
        } => reveal_guess_words(table, *guesser, *card, *face, *guessed_in_hand),
        YesNoPrompt::Generic => source
            .and_then(baylee_client_core::interaction::luck_offer_card)
            .map_or_else(
                || ("Yes or no?".into(), "yes".into(), "no".into()),
                luck_offer_words,
            ),
    }
}

/// Gemstone Caverns' opening-hand offer (CR 103.6a, report 01a27940): the
/// engine asks it as a plain yes-or-no, and "Yes or no?" left the seat to
/// guess as it left the table's player. The deal is said whole: the land,
/// its luck counter, and the card from the hand it costs.
fn luck_offer_words(card: &str) -> (String, String, String) {
    (
        format!(
            "Opening hand: begin the game with {card} on the battlefield with a luck counter on \
             it? If you do, you then exile a card from your hand."
        ),
        format!("put {card} onto the battlefield and exile a card from your hand"),
        format!("keep {card} in your hand"),
    )
}

/// Time Vault's turn trade, both consequences named.
fn skip_turn_words(table: &Table<'_>, source: ObjectId) -> (String, String, String) {
    (
        format!("Skip this turn to untap {}?", table.named(source)),
        "skip this turn; untap it when the next turn begins".into(),
        "take this turn; leave it tapped".into(),
    )
}

fn riot_words(table: &Table<'_>, permanent: ObjectId) -> (String, String, String) {
    (
        format!(
            "Riot — have {} enter with an additional +1/+1 counter? (No gives it haste instead.)",
            table.named(permanent)
        ),
        "enter with a +1/+1 counter".into(),
        "gain haste instead".into(),
    )
}

fn unleash_words(table: &Table<'_>, permanent: ObjectId) -> (String, String, String) {
    (
        format!(
            "Unleash — have {} enter with an additional +1/+1 counter? (It can't block while it has a +1/+1 counter.)",
            table.named(permanent)
        ),
        "enter with a +1/+1 counter (unleashed)".into(),
        "enter without the +1/+1 counter".into(),
    )
}

/// Liar's Pendulum's guess, naming the card whose name was chosen aloud
/// and whose hand it is about.
fn guess_words(
    table: &Table<'_>,
    holder: PlayerId,
    card: baylee_core::ids::CardIndex,
    face: u8,
) -> (String, String, String) {
    let name = baylee_cards::by_index(card)
        .and_then(|def| def.faces.get(usize::from(face)))
        .map_or("the chosen name", |face| face.name);
    (
        format!(
            "Guess: does {} have a card named {name} in hand?",
            table.player(holder)
        ),
        format!("yes, {name} is in that hand"),
        format!("no, {name} is not in that hand"),
    )
}

/// Liar's Pendulum's optional hand reveal after the opponent's guess.
fn reveal_guess_words(
    table: &Table<'_>,
    guesser: PlayerId,
    card: baylee_core::ids::CardIndex,
    face: u8,
    guessed_in_hand: bool,
) -> (String, String, String) {
    let name = baylee_cards::by_index(card)
        .and_then(|def| def.faces.get(usize::from(face)))
        .map_or("the chosen name", |face| face.name);
    let guess = if guessed_in_hand {
        format!("has a card named {name}")
    } else {
        format!("does not have a card named {name}")
    };
    let whose = table.whose(table.decider());
    let draws = if table.decider() == table.me() {
        "you draw a card".to_string()
    } else {
        format!("{} draws a card", table.player(table.decider()))
    };
    (
        format!(
            "{} guessed that {whose} hand {guess}. Reveal {whose} hand? \
             (If revealed and the guess was wrong, {draws}.)",
            table.player(guesser),
        ),
        format!("reveal {whose} hand"),
        format!("do not reveal {whose} hand"),
    )
}

/// The English name of a token an offer lists: a registry token's, or the
/// card's a copy is made of.
fn offered_token_name(token: NotedToken) -> Option<String> {
    let name = match token {
        NotedToken::Token(id) => baylee_cards::tokens::by_token_id(id)?.name,
        NotedToken::Card(card, face) => {
            let faces = baylee_cards::by_index(card)?.faces;
            faces.get(usize::from(face))?.name
        }
        NotedToken::Chosen | NotedToken::Unnamed => return None,
    };
    Some(name.to_string())
}

/// Which of several effects says what unspent mana becomes (CR 616.1).
fn unspent_mana_words(card: &str) -> (String, String, String) {
    (
        format!("You would lose your unspent mana: change it as {card} says instead?"),
        format!("change it as {card} says"),
        "change it as the other effect says".into(),
    )
}

fn may_do_words(table: &Table<'_>) -> (String, String, String) {
    // "The same number and kind of counters": which they are.
    let about = table
        .view
        .stack
        .last()
        .filter(|top| {
            matches!(top.stack_item, Some(StackItem::Ability { .. })) && !top.counters.is_empty()
        })
        .map_or_default(|top| format!(" ({})", super::board::counters_about(top)));
    (
        format!("Do what the ability says you may do{about}?"),
        "do it".into(),
        "don't".into(),
    )
}

/// "Sacrifice it unless you sacrifice three creatures and pay 3 life": the
/// creatures are asked for next, the life is not, so the question says it.
fn may_pay_words(source: Option<AbilityRef>) -> Option<(String, String, String)> {
    use baylee_client_core::interaction::{may_cost_life, whole_price};
    let price = whole_price(baylee_client_core::Lang::En, may_cost_life(source?)?);
    Some((
        format!("Pay what the ability asks, all of it as one price: {price}?"),
        format!("pay all of it: {price}"),
        "pay no part of it".into(),
    ))
}

fn mixed_payment_words(cost: &ManaCost, life: u32) -> (String, String, String) {
    (
        format!("Pay {cost} and {life} life as one price?"),
        format!("pay {cost} and {life} life"),
        "pay neither part".into(),
    )
}

fn counter_untap_words(
    table: &Table<'_>,
    permanent: ObjectId,
    kind: baylee_cards_dsl::CounterKind,
    count: u16,
) -> (String, String, String) {
    let counters = baylee_client_core::interaction::counter_label_counted(
        kind,
        baylee_client_core::Lang::En,
        usize::from(count),
    );
    (
        format!(
            "Remove {count} {counters} from {} instead of untapping?",
            table.named(permanent)
        ),
        format!("remove {count} {counters} and leave it tapped"),
        "choose another applicable untap replacement; this does not untap it".into(),
    )
}

fn pact_words(table: &Table<'_>, cost: &baylee_core::mana::ManaCost) -> (String, String, String) {
    if let Some(p) = table.controlled().map(Table::player_id) {
        return (
            format!("Pay {cost} for {p}'s pact? If it is not paid, {p} loses the game."),
            format!("pay {cost} with {p}'s mana"),
            format!("don't pay, and {p} loses the game"),
        );
    }
    (
        format!("Pay {cost} for the pact? If you don't, you lose the game."),
        format!("pay {cost}"),
        "don't pay, and lose the game".into(),
    )
}

/// Which of several replacements of one destruction (CR 616.1).
fn replacement_words(
    table: &Table<'_>,
    permanent: ObjectId,
    card: &str,
) -> (String, String, String) {
    (
        format!(
            "{} would be destroyed: do what {card} says instead?",
            table.named(permanent)
        ),
        format!("do what {card} says instead of destroying it"),
        "use another applicable destruction replacement".into(),
    )
}

fn damage_clearing_words(table: &Table<'_>, permanent: ObjectId) -> (String, String, String) {
    (
        format!(
            "Replace destruction of {} by removing all marked damage?",
            table.named(permanent)
        ),
        "remove all marked damage instead of destroying it".into(),
        "use another applicable destruction replacement".into(),
    )
}

/// From rules revision 1 the card was revealed as it was drawn, and the cast
/// is asked by its trigger, which is on the stack resolving (CR 702.94a).
/// Below it, with no trigger anywhere, the one question reveals and casts.
fn miracle_words(table: &Table<'_>, card: ObjectId) -> (String, String, String) {
    let triggered = table.view.stack.iter().any(|object| {
        matches!(object.stack_item, Some(baylee_view::StackItem::Ability {
            source,
            ability: Some(ability),
            ..
        }) if source == card && ability.index == AbilityRef::MIRACLE)
    });
    let question = if triggered {
        format!(
            "Cast {} for its miracle cost? Its miracle trigger is resolving; \
             this is the only chance.",
            table.named(card)
        )
    } else {
        // COMPAT(rules_revision 1): below revision 1 no trigger is on the
        // stack, and this one question reveals and casts the card at once.
        format!(
            "Reveal {} and cast it for its miracle cost?",
            table.named(card)
        )
    };
    (
        question,
        "cast it for its miracle cost".into(),
        table.for_decider("keep it in your hand"),
    )
}

/// A printed mana price, including the `{0}` that an empty `ManaCost` means.
fn printed_mana_cost(cost: &ManaCost) -> String {
    let text = cost.to_string();
    if text.is_empty() { "{0}".into() } else { text }
}

/// The visible printed madness cost, word for word for every part the
/// reader admits. A future part gets the generic question rather than a
/// price that only looks complete.
fn madness_cost_words(table: &Table<'_>, card: ObjectId) -> Option<String> {
    let identity = baylee_client_core::decision::known_cards(table.view)
        .find(|known| known.id == card)
        .map(|known| known.card)
        .or_else(|| table.view.object(card).and_then(|object| object.card))?;
    let cost = baylee_cards::by_index(identity.index)?
        .faces
        .get(usize::from(identity.face))?
        .madness?;
    let mut words = vec![printed_mana_cost(&cost.mana)];
    for part in cost.parts {
        match part {
            baylee_cards_dsl::CostPart::PayLife(amount) if *amount > 0 => {
                words.push(format!("pay {amount} life"));
            }
            baylee_cards_dsl::CostPart::PayLife(_) => {}
            _ => return None,
        }
    }
    Some(words.join(" and "))
}

fn madness_words(table: &Table<'_>, card: ObjectId) -> (String, String, String) {
    let price = madness_cost_words(table, card).map_or_default(|price| format!(" {price}"));
    (
        format!(
            "Cast {} for its madness cost{price}? If you don't, it goes into your graveyard.",
            table.named(card)
        ),
        format!("cast it for its madness cost{price}"),
        table.for_decider("put it into your graveyard"),
    )
}

/// "Pay N life?", and for which permanent where the payment is for one,
/// with whose it is: Cleansing asks each player, land by land, whether to
/// pay 1 life so that land is not destroyed (CR 608.2d), and a seat told
/// only "Pay 1 life?" paid for ten lands it could not tell apart (Carbon b8,
/// segment 3, attempt 27, q163-q173).
fn pay_life_words(
    table: &Table<'_>,
    amount: u32,
    permanent: Option<ObjectId>,
) -> (String, String, String) {
    let Some(permanent) = permanent else {
        return (
            format!("Pay {amount} life?"),
            format!("pay {amount} life"),
            "don't pay".into(),
        );
    };
    let named = table.named(permanent);
    let whose = table
        .view
        .object(permanent)
        .map_or_else(String::new, |object| {
            format!("{} ", table.whose(object.controller))
        });
    (
        format!("Pay {amount} life for {whose}{named}?"),
        format!("pay {amount} life for {named}"),
        format!("don't pay for {named}"),
    )
}

fn shield_counter_words(table: &Table<'_>, permanent: ObjectId) -> (String, String, String) {
    (
        format!(
            "Use a shield counter on {} instead of regeneration?",
            table.named(permanent)
        ),
        "remove one shield counter and replace the destruction".into(),
        "use regeneration and keep the shield counter".into(),
    )
}

fn additional_counter_words(
    table: &Table<'_>,
    permanent: ObjectId,
    additional: u16,
    kind: Option<baylee_cards_dsl::CounterKind>,
) -> (String, String, String) {
    let counters = kind.map_or_else(
        || "counters of each kind".into(),
        |kind| {
            baylee_client_core::interaction::counter_label_counted(
                kind,
                baylee_client_core::Lang::En,
                usize::from(additional),
            )
        },
    );
    (
        format!(
            "Apply {additional} additional {counters} to {} next?",
            table.named(permanent)
        ),
        "apply the additive counter replacement next".into(),
        "apply another replacement first; this does not decline the additional counters".into(),
    )
}

fn north_star_words() -> (String, String, String) {
    (
        "Use North Star for this spell’s mana cost? Additional costs are paid normally.".into(),
        "use the permission".into(),
        "save the permission".into(),
    )
}

fn proliferate_words(player: PlayerId) -> (String, String, String) {
    (
        format!(
            "Give {} another counter of each kind already present?",
            Table::player_id(player)
        ),
        "proliferate".into(),
        "skip this player".into(),
    )
}

fn commander_zone_words(table: &Table<'_>, card: ObjectId) -> (String, String, String) {
    let returns = table
        .view
        .object(card)
        .is_some_and(|object| object.marks.has(baylee_view::PermanentMark::Returning));
    (
        table.for_decider(&format!(
            "Put your commander {} into the command zone?{}",
            table.named(card),
            if returns {
                " Left in exile, it returns to the battlefield by itself."
            } else {
                ""
            }
        )),
        "move it to the command zone".into(),
        "leave it where it is".into(),
    )
}

fn commander_replace_words(
    table: &Table<'_>,
    card: ObjectId,
    to_library: bool,
) -> (String, String, String) {
    let destination = if to_library { "library" } else { "hand" };
    (
        table.for_decider(&format!(
            "Your commander {} is about to go to your {destination}. Put it into the command zone instead?",
            table.named(card)
        )),
        "put it into the command zone".into(),
        table.for_decider(&format!("let it go to your {destination}")),
    )
}

fn discover_words(table: &Table<'_>, card: ObjectId) -> (String, String, String) {
    (
        table.for_decider(&format!(
            "Cast {} without paying its mana cost? If you don't, it goes into your hand.",
            table.named(card)
        )),
        "cast it".into(),
        table.for_decider("put it into your hand"),
    )
}

/// An object's name and nothing else, for a zone that is not the
/// battlefield.
fn plain(object: &PublicObject) -> String {
    super::object_name(object)
}

/// The printed ability an offered `(source, index)` names, where the card
/// prints one: the object's rules face (a copy's is the copied card's), a
/// token's definition, or the card in hand.
fn ability_def(table: &Table<'_>, source: ObjectId, index: u32) -> Option<&'static AbilityDef> {
    let view = table.view;
    let list: &'static [AbilityDef] = if let Some(object) = view.object(source) {
        if let Some(slot) = baylee_engine::choice::granted_slot(index) {
            let grant = object.grant(slot)?;
            let rules = grant.rules?;
            return baylee_cards::by_index(rules.card)?
                .abilities_for_face(usize::from(rules.face))
                .get(usize::try_from(grant.ability?).ok()?);
        }
        if let Some(rules) = object.rules.or_else(|| {
            (!object.status.is_face_down())
                .then_some(object.card)
                .flatten()
                .map(Into::into)
        }) {
            baylee_cards::by_index(rules.card)?.abilities_for_face(usize::from(rules.face))
        } else if !object.status.is_face_down() {
            baylee_cards::tokens::by_token_id(object.token?)?.abilities
        } else {
            return None;
        }
    } else {
        let card = baylee_client_core::decision::known_cards(view)
            .into_iter()
            .find(|c| c.id == source)?
            .card;
        baylee_cards::by_index(card.index)?.abilities_for_face(usize::from(card.face))
    };
    list.get(usize::try_from(index).ok()?)
}

/// The printed sentence of an offered ability, where the line table knows
/// it. A granted ability's is its own words: the printed ability it
/// inherits, or the one ability its grant quotes ([`granted_words`]), never
/// the sentence that granted it.
fn ability_sentence(table: &Table<'_>, source: ObjectId, index: u32) -> Option<&'static str> {
    let view = table.view;
    if let Some(object) = view.object(source)
        && !object.status.is_face_down()
        && object.rules.is_none()
        && object.card.is_none()
        && let Some(token) = object.token
        && baylee_cards::tokens::tower::potion_kind(token).is_some()
        && let Some(text) = baylee_cards::tokens::ability_text(token, index)
    {
        return Some(text);
    }
    if let Some(slot) = baylee_engine::choice::granted_slot(index) {
        let grant = view.object(source)?.grant(slot)?;
        let rules = grant.rules?;
        let face = usize::from(rules.face);
        if let Some(at) = grant
            .ability
            .and_then(|ability| baylee_cards::lines::ability_line(rules.card, face, ability))
            && let Some(own) = baylee_cards::oracle::sentence(rules.card, face, at.line)
            && !own.contains(['"', '“'])
        {
            return Some(own);
        }
        return granted_words(granting_sentence(table, source, index)?);
    }
    let rules = view
        .object(source)
        .and_then(|o| {
            o.rules.or_else(|| {
                (!o.status.is_face_down())
                    .then_some(o.card)
                    .flatten()
                    .map(Into::into)
            })
        })
        .or_else(|| {
            baylee_client_core::decision::known_cards(view)
                .into_iter()
                .find(|c| c.id == source)
                .map(|c| baylee_view::RulesFace::from(c.card))
        })?;
    let face = usize::from(rules.face);
    let at = baylee_cards::lines::ability_line(rules.card, face, index)?;
    baylee_cards::oracle::sentence(rules.card, face, at.line)
}

/// The sentence that granted an offered granted ability, where the line
/// table knows it: Wandering Fumarole's whole `{2}{U}{R}` animation for the
/// `{0}` switch it grants.
fn granting_sentence(table: &Table<'_>, source: ObjectId, index: u32) -> Option<&'static str> {
    let slot = baylee_engine::choice::granted_slot(index)?;
    let grant = table.view.object(source)?.grant(slot)?;
    let rules = grant.rules?;
    baylee_cards::oracle::sentence(rules.card, usize::from(rules.face), grant.text?.line)
}

/// The one ability a granting sentence quotes, as the card words it (CR
/// 113.1a, 602.1): `{0}: Switch this creature's power and toughness until
/// end of turn.` out of Wandering Fumarole's animation. `None` where the
/// sentence quotes none, or several and the grant does not say which: the
/// granting sentence is then told as that, never as the ability's own
/// (Carbon b7, 11.11.2026: the `{0}` switch was offered as "{2}{U}{R}: Until
/// end of turn…" with two Islands untapped).
fn granted_words(sentence: &'static str) -> Option<&'static str> {
    let mut quotes = sentence.match_indices(['"', '“', '”']);
    let (open, mark) = quotes.next()?;
    let (close, _) = quotes.next()?;
    if quotes.next().is_some() {
        return None;
    }
    let inner = sentence.get(open + mark.len()..close)?.trim();
    (!inner.is_empty()).then_some(inner)
}

/// The sentence of the ability a yes/no question comes from.
fn ability_ref_sentence(source: AbilityRef) -> Option<&'static str> {
    let at = baylee_cards::lines::ability_line(source.card, 0, source.index)?;
    baylee_cards::oracle::sentence(source.card, 0, at.line)
}

/// A spell's name and its printed kicker or additional-cost sentence, for
/// the question whether to pay it.
fn additional_cost(source: AbilityRef) -> Option<(&'static str, &'static str)> {
    const KEYWORDS: [&str; 9] = [
        "Kicker",
        "Multikicker",
        "Buyback",
        "Entwine",
        "Bargain",
        "Casualty",
        "Offspring",
        "Squad",
        "Gift",
    ];
    let def = baylee_cards::by_index(source.card)?;
    let line = baylee_cards::oracle::face(source.card, 0)?
        .lines()
        .find(|line| {
            line.contains("additional cost") || KEYWORDS.iter().any(|k| line.starts_with(k))
        })?;
    Some((def.name(), line))
}

/// The sentence a target question is about.
fn targeting_sentence(targeting: &baylee_view::TargetingContext) -> Option<String> {
    let rules = targeting
        .source
        .rules
        .or_else(|| targeting.source.card.map(Into::into))?;
    if let Some(text) = targeting.text {
        return baylee_cards::oracle::sentence(rules.card, usize::from(text.face), text.line)
            .map(str::to_string);
    }
    if targeting.whole_spell {
        return baylee_cards::oracle::face(rules.card, usize::from(rules.face))
            .map(|text| text.replace('\n', " "));
    }
    None
}

/// A face-down cast, named for the keyword the card has. The engine has one
/// mode for both (CR 702.37c, 702.168a), and a morph card is not told
/// "disguise".
fn face_down_label(card: Option<baylee_view::CardIdentity>, cost: &str) -> String {
    let keyword = card
        .and_then(crate::wake::face_down_keyword)
        .unwrap_or("disguise");
    format!("Cast it face down with {keyword} for {cost}")
}

/// A cast mode in words, with its cost.
/// What each ending does, because the choice is between outcomes and a model
/// has only these words to weigh them with.
fn spell_ending_label(ending: baylee_engine::choice::SpellEnding) -> &'static str {
    use baylee_engine::choice::SpellEnding;
    match ending {
        SpellEnding::Hand => "Buyback: it goes back to your hand, to cast again at its full price",
        SpellEnding::Rebound => {
            "Rebound: exile it, and cast it free at the start of your next upkeep, once"
        }
        SpellEnding::Adventure => {
            "Adventure: exile it, and you may cast the creature from exile later at its price"
        }
        SpellEnding::Omen => "Omen: shuffle it into its owner's library",
        SpellEnding::Exile => "Exile it, and nothing more comes of it",
    }
}

fn cast_mode_label(card: Option<baylee_view::CardIdentity>, option: &CastModeDesc) -> String {
    mode_label(card, option, None)
}

/// [`cast_mode_label`], with the ability that asks where the question's note
/// names it: its place in the face's list.
#[allow(clippy::too_many_lines)] // Exhaustive one-arm-per-variant CastModeKind label table.
fn mode_label(
    card: Option<baylee_view::CardIdentity>,
    option: &CastModeDesc,
    asking: Option<u32>,
) -> String {
    let face = card.map_or(0, |c| usize::from(c.face));
    let sentence = |line: Option<baylee_cards::lines::AbilityLine>| {
        let card = card?;
        baylee_cards::oracle::sentence(card.index, face, line?.line)
    };
    let cost = spoken_cost(&option.cost);
    let harmonize = card
        .and_then(|c| baylee_cards::by_index(c.index))
        .and_then(|def| baylee_cards_dsl::harmonize_cost(def.abilities));
    match option.kind {
        CastModeKind::Permission(Some(_)) if harmonize == Some(option.cost) => format!(
            "Cast it from your graveyard for its harmonize cost {cost}; you may tap one creature \
             to pay generic mana up to its power, and it is exiled afterwards"
        ),
        CastModeKind::Permission(source) => source.map_or_else(
            || "Use an unrestricted casting permission".to_string(),
            |source| format!("Use the casting permission from {source:?}"),
        ),
        CastModeKind::Normal => format!("Cast it normally for {cost}"),
        CastModeKind::Kicked => format!("Cast it kicked for {cost}"),
        CastModeKind::OptionalCost => {
            let face = card
                .and_then(|c| baylee_cards::by_index(c.index))
                .and_then(|def| def.faces.get(face));
            let grants_flash = face.is_some_and(|f| f.optional_cost_grants_flash);
            let teamwork = face
                .and_then(|f| f.optional_cost)
                .and_then(|optional| optional.teamwork());
            if let Some(total) = teamwork {
                let timing = if grants_flash { " with flash" } else { "" };
                format!("Cast it{timing} {}", using_teamwork(total, &cost))
            } else if grants_flash {
                format!("Cast it with flash by paying its optional additional cost for {cost}")
            } else {
                format!("Cast it with its optional additional cost for {cost}")
            }
        }
        CastModeKind::Alternative(i) => {
            let words = card
                .and_then(|c| sentence(baylee_cards::lines::alternative_line(c.index, face, i)));
            words.map_or_else(
                || format!("Cast it for its alternative cost {cost}"),
                |w| format!("Cast it for its alternative cost ({cost}): \"{w}\""),
            )
        }
        CastModeKind::Mode(i) => {
            let words = card
                .and_then(|c| sentence(baylee_cards::lines::mode_line(c.index, face, i)))
                .or_else(|| {
                    card.and_then(|c| baylee_cards::lines::inline_mode_words(c.index, face, i))
                });
            if card.is_some_and(|c| baylee_cards::lines::mode_is_none(c.index, face, i)) {
                return "Choose none of these modes: nothing happens".to_string();
            }
            words.map_or_else(
                || format!("Mode {} for {cost}", i + 1),
                |w| format!("Mode \"{w}\" for {cost}"),
            )
        }
        CastModeKind::Modes(set) => modes_label(card, face, set, &cost, asking),
        CastModeKind::RepeatedModes(packed) => repeated_modes_label(card, face, packed, &cost),
        CastModeKind::Face(i) | CastModeKind::PlayLandFace(i) => {
            let name = card
                .and_then(|c| baylee_cards::by_index(c.index))
                .and_then(|def| def.faces.get(i))
                .map_or_else(|| format!("face {}", i + 1), |f| f.name.to_string());
            if matches!(option.kind, CastModeKind::PlayLandFace(_)) {
                format!("Play it as the land {name}")
            } else {
                format!("Cast it as {name} for {cost}")
            }
        }
        CastModeKind::Prototype => format!("Cast it prototyped for {cost}"),
        CastModeKind::Disguise => face_down_label(card, &cost),
        CastModeKind::Miracle => format!("Cast it for its miracle cost {cost}"),
        CastModeKind::Madness => {
            format!(
                "Cast it for its madness cost {}",
                printed_mana_cost(&option.cost)
            )
        }
        CastModeKind::Foretell => format!("Cast it with foretell for {cost}"),
        CastModeKind::Plot => format!("Cast this plotted card from exile for {cost}"),
        CastModeKind::Impending => {
            let counters = card
                .and_then(|c| baylee_cards::by_index(c.index))
                .and_then(|def| def.faces.get(face))
                .and_then(|f| f.impending)
                .map(|(n, _)| n);
            counters.map_or_else(
                || format!("Cast it with impending for {cost}"),
                |n| {
                    format!(
                        "Cast it with impending {n} for {cost} (enters with {n} time counters, not a creature until the last is removed)"
                    )
                },
            )
        }
        CastModeKind::Flashback => {
            if option.cost == ManaCost::ZERO {
                format!("Cast it with {}", board::flashback_note(card, option.cost))
            } else {
                format!("Cast it with flashback for {cost}")
            }
        }
        CastModeKind::BeamMeUp => {
            format!("Cast it with beam me up for {cost}, returning a creature you control")
        }
        CastModeKind::Mayhem => format!("Cast it with mayhem for {cost}"),
        CastModeKind::Dash => format!("Cast it with dash for {cost}"),
        CastModeKind::Blitz => format!("Cast it with blitz for {cost}"),
        CastModeKind::Warp => format!("Cast it from hand with warp for {cost}"),
        CastModeKind::Sneak => {
            format!("Cast it with sneak for {cost}, returning an unblocked creature you control")
        }
        CastModeKind::Emerge => {
            format!("Cast it with emerge for {cost}, sacrificing a matching permanent")
        }
        CastModeKind::Fused => {
            format!("Cast both halves fused together from your hand for {cost}")
        }
        CastModeKind::Dungeon(dungeon) => format!("Enter {}", dungeon.name()),
        CastModeKind::DungeonRoom { dungeon, room } => {
            let at = usize::from(room);
            match (dungeon.rooms().get(at), dungeon.room_effects().get(at)) {
                (Some(name), Some(effect)) => format!("Enter {name}: {effect}"),
                _ => "Enter a room".to_string(),
            }
        }
        CastModeKind::MutatePosition(top) => {
            if top { "Put on top" } else { "Put underneath" }.to_string()
        }
        CastModeKind::SpellEnding(ending) => spell_ending_label(ending).to_string(),
        CastModeKind::VoteOption(idx) => {
            let name = card
                .and_then(|c| baylee_cards::by_index(c.index))
                .and_then(|def| def.vote_option_name(face, idx));
            name.map_or_else(
                || format!("Vote for option {}", u16::from(idx) + 1),
                |n| format!("Vote for \"{n}\""),
            )
        }
        CastModeKind::Mutate => format!("Cast it with mutate for {cost}"),
        CastModeKind::Bestow => format!("Cast it bestowed as an Aura for {cost}"),
        CastModeKind::Awaken => {
            format!(
                "Cast it with awaken for {cost}, putting +1/+1 counters on target land you control"
            )
        }
        CastModeKind::JumpStart => {
            format!("Cast it with jump-start for {cost}, discarding a card")
        }
        CastModeKind::Retrace => {
            format!("Cast it with retrace for {cost}, discarding a land card")
        }
        CastModeKind::Escape => format!("Cast it with escape for {cost}"),
        CastModeKind::EscapeGranted {
            face,
            modes,
            exile,
            kicked,
            prototype,
        } => escape_granted_label(face, modes, exile, kicked, prototype, &cost),
        CastModeKind::LibraryTopLife {
            life,
            face: route_face,
            modes,
            kicked,
        } => library_top_life_label(card, face, option, life, route_face, modes, kicked),
        CastModeKind::Counter(kind) => format!(
            "Choose {}",
            baylee_client_core::interaction::counter_label(
                kind,
                baylee_client_core::i18n::Lang::En
            )
        ),
        CastModeKind::Colors(colors) => color_choice_label(colors),
    }
}

fn escape_granted_label(
    face: usize,
    modes: u8,
    exile: u8,
    kicked: bool,
    prototype: bool,
    cost: &str,
) -> String {
    format!(
        "Escape face {}, modes {modes}{}{}, for {cost} and exile {exile} other graveyard cards",
        face + 1,
        if kicked { ", with kicker" } else { "" },
        if prototype { ", as prototype" } else { "" }
    )
}

#[allow(clippy::too_many_arguments)]
fn library_top_life_label(
    card: Option<baylee_view::CardIdentity>,
    face: usize,
    option: &CastModeDesc,
    life: u32,
    route_face: usize,
    modes: u8,
    kicked: bool,
) -> String {
    let sentence = |line: Option<baylee_cards::lines::AbilityLine>| {
        let card = card?;
        baylee_cards::oracle::sentence(card.index, face, line?.line)
    };
    let cost = spoken_cost(&option.cost);
    let mut label =
        format!("Cast the top card of your library, paying {life} life instead of its mana cost");
    if route_face != face {
        let name = card
            .and_then(|c| baylee_cards::by_index(c.index))
            .and_then(|def| def.faces.get(route_face))
            .map_or_else(
                || format!("face {}", route_face + 1),
                |f| f.name.to_string(),
            );
        let _ = std::fmt::Write::write_fmt(&mut label, format_args!(" as {name}"));
    }
    if kicked {
        label.push_str(", kicked");
    }
    for mode in 0..8 {
        if modes & (1 << mode) != 0 {
            let words = card.and_then(|c| {
                sentence(baylee_cards::lines::mode_line(
                    c.index,
                    route_face,
                    mode as usize,
                ))
                .or_else(|| {
                    baylee_cards::lines::inline_mode_words(c.index, route_face, mode as usize)
                })
            });
            let _ = std::fmt::Write::write_fmt(
                &mut label,
                format_args!(
                    ", mode {}",
                    words.map_or_else(|| (mode + 1).to_string(), str::to_string)
                ),
            );
        }
    }
    if option.cost.symbols().next().is_some() {
        let _ = std::fmt::Write::write_fmt(
            &mut label,
            format_args!(", plus {cost} for additional costs and taxes"),
        );
    }
    let pool = option.cost.cmc();
    label.push_str(if pool == 0 {
        "; no mana remains to pay"
    } else {
        "; the stated mana remains to be paid"
    });
    label
}

fn color_choice_label(colors: baylee_core::color::ColorSet) -> String {
    use baylee_core::color::Color;
    let names = [
        (Color::White, "white"),
        (Color::Blue, "blue"),
        (Color::Black, "black"),
        (Color::Red, "red"),
        (Color::Green, "green"),
    ]
    .into_iter()
    .filter_map(|(color, name)| colors.contains(color).then_some(name))
    .collect::<Vec<_>>()
    .join(" + ");
    format!("Choose {names}")
}

/// The subtypes among the seat's own cards that a question allows, for a
/// question with too many types to list.
fn own_subtypes(table: &Table<'_>, options: &[SubtypeId]) -> Vec<&'static str> {
    let mut seen: Vec<SubtypeId> = Vec::new();
    let view = table.view;
    let decider = table.decider();
    for object in view.battlefield.iter().filter(|o| o.controller == decider) {
        seen.extend(object.subtypes.iter());
    }
    for entry in &table.context.deck.main {
        if let Some(def) = baylee_cards::by_index(entry.card) {
            for face in def.faces {
                seen.extend(face.subtypes.iter().copied());
            }
        }
    }
    let mut names: Vec<&'static str> = Vec::new();
    for subtype in seen {
        if options.contains(&subtype)
            && let Some(name) = baylee_core::generated::subtypes::name(subtype)
            && !names.contains(&name)
        {
            names.push(name);
        }
    }
    names.truncate(20);
    names
}

fn entry_counter_words(
    kind: baylee_cards_dsl::CounterKind,
    amount: u16,
) -> (String, String, String) {
    let label = baylee_client_core::interaction::counter_label(kind, baylee_client_core::Lang::En);
    (
        format!("Enter tapped and get {amount} {label}?"),
        "enter tapped and receive the counters".into(),
        "decline this entry replacement".into(),
    )
}

fn entry_sacrifice_words(count: u8) -> (String, String, String) {
    (
        format!("Sacrifice {count} eligible permanents so this card can enter?"),
        "sacrifice".into(),
        "put the card in its owner's graveyard".into(),
    )
}

fn entry_life_words(amount: u16) -> (String, String, String) {
    (
        format!("Pay {amount} life so that it enters untapped?"),
        format!("pay {amount} life; it enters untapped"),
        "it enters tapped".to_string(),
    )
}

/// The price of a spell cast using teamwork, in full: the mana does not say
/// that creatures are tapped too.
fn using_teamwork(total: u8, cost: &str) -> String {
    format!(
        "using teamwork for {cost} and tapping any number of untapped creatures you control \
         with total power {total} or more"
    )
}

/// A set of modes in the card's own words. The set is a bitmask, and it was
/// written out as a count: Journey of Discovery's two modes read "Choose 3
/// modes". An entwined cast says so, because its price is what the set is for.
///
/// `asking` is the ability that asks, by its place in the face's list. The
/// sentences known are those of the face's first modal ability
/// ([`baylee_cards::lines::face_modes`]), so another one's modes have none.
fn modes_label(
    card: Option<baylee_view::CardIdentity>,
    face: usize,
    set: u8,
    cost: &str,
    asking: Option<u32>,
) -> String {
    let abilities = card
        .and_then(|c| baylee_cards::by_index(c.index))
        .map(|def| def.abilities_for_face(face));
    let asking = asking
        .and_then(|at| abilities?.get(usize::try_from(at).ok()?))
        .and_then(baylee_cards_dsl::AbilityDef::several_trigger_modes);
    let casts = asking.is_none()
        && abilities.is_none_or(|abilities| {
            abilities.iter().any(|a| a.modal_spell().is_some())
                || !abilities
                    .iter()
                    .any(|a| a.several_trigger_modes().is_some())
        });
    if set == 0 {
        return if casts {
            format!("Cast it for {cost} and choose none of its modes: it does nothing")
        } else {
            "Choose none of the modes".to_string()
        };
    }
    let spoken = asking.is_none_or(|(modes, _)| {
        abilities.is_some_and(|all| baylee_cards::lines::face_modes(all) == modes)
    });
    let words: Vec<String> = (0..usize::try_from(u8::BITS).unwrap_or(8))
        .filter(|mode| set & (1 << mode) != 0)
        .map(|mode| {
            card.filter(|_| spoken)
                .and_then(|c| {
                    baylee_cards::lines::mode_line(c.index, face, mode)
                        .and_then(|line| baylee_cards::oracle::sentence(c.index, face, line.line))
                        .or_else(|| baylee_cards::lines::inline_mode_words(c.index, face, mode))
                })
                .map_or_else(|| format!("mode {}", mode + 1), |w| format!("\"{w}\""))
        })
        .collect();
    let entwine = card
        .and_then(|c| baylee_cards::by_index(c.index))
        .and_then(|def| def.faces.get(face))
        .and_then(|f| f.entwine);
    if !casts {
        return format!("Choose these modes: {}", words.join(" and "));
    }
    let way = match entwine {
        Some(price) => match price.teamwork() {
            Some(total) => using_teamwork(total, cost),
            None => format!("with entwine for {cost}"),
        },
        None => format!("with these modes for {cost}"),
    };
    format!("Cast it {way}: {}", words.join(" and "))
}

fn repeated_modes_label(
    card: Option<baylee_view::CardIdentity>,
    face: usize,
    packed: u32,
    cost: &str,
) -> String {
    let words: Vec<String> = (0..8usize)
        .filter_map(|mode| {
            let count = baylee_engine::casting::mode_multiplicity(packed, mode);
            if count == 0 {
                return None;
            }
            let phrase = card
                .and_then(|c| {
                    baylee_cards::lines::mode_line(c.index, face, mode)
                        .and_then(|line| baylee_cards::oracle::sentence(c.index, face, line.line))
                        .or_else(|| baylee_cards::lines::inline_mode_words(c.index, face, mode))
                })
                .map_or_else(|| format!("mode {}", mode + 1), |w| format!("\"{w}\""));
            Some(if count > 1 {
                format!("{count}\u{00d7} {phrase}")
            } else {
                phrase
            })
        })
        .collect();
    if words.is_empty() {
        format!("Cast it with no modes for {cost}")
    } else {
        format!(
            "Cast it with these modes for {cost}: {}",
            words.join(" and ")
        )
    }
}

fn spoken_cost(cost: &baylee_core::mana::ManaCost) -> String {
    let cost = cost.to_string();
    if cost.is_empty() {
        "no mana".to_string()
    } else {
        cost
    }
}

#[cfg(test)]
mod label_tests;
