//! baylee-ai — heuristic AI controllers with difficulty profiles (M3).
//!
//! Controllers answer filtered views and engine offers. The ordinary `act`
//! interface remains usable without privileged data. A trusted host may also
//! supply a selected-effect explanation and an explicitly authorized scouting
//! report; neither is a network message and no agent receives an engine or
//! game-state reference. Scouting exists only for a decision, never in the
//! controller retained when a human takes over an AI chair.

#![warn(missing_docs)]

// The tests look cards up, so their binary holds the pool.
#[cfg(test)]
use baylee_cards_pool as _;

mod activate;
mod attack_caps;
mod board;
pub mod combat;
mod constrained;
mod controlled;
mod copying;
mod counted;
mod damage;
mod endings;
mod exchange;
mod fight;
mod filter;
pub mod foresight;
mod granted;
mod growth;
mod held;
pub mod intelligence;
mod land;
mod lane_mixed2;
pub mod mana;
pub mod noted;
mod optional;
mod policy;
mod proliferate;
mod redirect;
mod restricted;
pub mod search;
mod shielding;
mod sides;
pub mod spend;
mod stall;
mod tactics;
mod teamwork;
mod timing;
mod work;
mod worth;
pub use restricted::only_for as mana_restriction;
pub use stall::StallMemory;
pub use work::WorkMeter;
pub use worth::mana_poured;

use baylee_core::ids::{Defender, ObjectId, PlayerId};
pub use baylee_core::preset::AIProfile;
use baylee_core::preset::Politics;
use baylee_engine::choice::{
    ArrangePrompt, ChoicePrompt, Pending, PlayerAction, YesNoPrompt, default_arrangement,
};
use baylee_view::PlayerView;

pub use held::named;

/// A deterministic controller with hand planning and bounded combat search.
#[derive(Clone, Debug)]
pub struct HeuristicAgent {
    /// Shared policy knobs; the search reads only public combat positions.
    profile: AIProfile,
    /// Which side each seat plays for, in seat order. Empty means a table
    /// with no teams on it, where every seat is a side of its own.
    teams: std::sync::Arc<[Option<u8>]>,
    /// Allegiances for this decision, from this player's projection alone.
    table: Option<baylee_view::TableFacts>,
    seed: u64,
    strategy: intelligence::Strategy,
    /// How many of this agent's answers broke the question they answered
    /// and were refitted to it ([`Self::fallbacks`]). Shared by every clone,
    /// so the agent a host seats and the copies it answers through count
    /// into the one number the host reads. It changes no answer.
    fallbacks: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    /// The last priority action given and where from ([`stall`]), shared
    /// by every clone.
    stall: StallMemory,
    /// The Mana-AI, where the host seated one ([`Self::with_mana`]): it says
    /// which permanents pay for the spell the agent chose. Without one the
    /// planner pays, as it always did.
    mana: Option<mana::ManaSeat>,
    /// What this agent's combat searches have cost and may still cost
    /// ([`WorkMeter`]). Its own and unbounded unless a host that seats many
    /// copies gives them one between them ([`Self::metered`]).
    work: std::sync::Arc<WorkMeter>,
}

impl HeuristicAgent {
    /// A default-profile agent at a table with no teams.
    #[must_use]
    pub fn new(profile: AIProfile) -> Self {
        Self {
            profile,
            teams: std::sync::Arc::default(),
            table: None,
            seed: 0,
            strategy: intelligence::Strategy::default(),
            fallbacks: std::sync::Arc::default(),
            stall: StallMemory::default(),
            mana: None,
            work: std::sync::Arc::default(),
        }
    }

    /// The level this agent plays at.
    #[must_use]
    pub const fn profile(&self) -> AIProfile {
        self.profile
    }

    /// How many answers this agent and its clones built that broke the
    /// question they answered (`Pending::answer_fault`), each refitted to
    /// the nearest answer inside it before it was given (`held::refit`) and
    /// logged as a warning.
    ///
    /// Every one is a defect in the picker that built it. The self-play
    /// sweeps assert that this stays at zero: an answer the engine never
    /// refuses because the agent caught it first would otherwise be a
    /// defect nothing reports.
    #[must_use]
    pub fn fallbacks(&self) -> usize {
        self.fallbacks.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// `proposal`, if `pending` takes it, and otherwise the nearest answer
    /// the question takes, counted and logged (`held`).
    fn held_to(
        &self,
        view: &PlayerView,
        pending: &Pending,
        proposal: PlayerAction,
    ) -> PlayerAction {
        let Some(fault) = pending.answer_fault(&proposal) else {
            return proposal;
        };
        self.fallbacks
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let refit = held::refit(view, pending, &proposal, &|seat| {
            self.hostile(seat, view.seat)
        });
        // The operator reads the warnings, and a game's cards are none of
        // theirs to read.
        log::warn!(
            "a house answer {} broke its question {} ({}); {}",
            named(&proposal),
            named(pending),
            named(&fault),
            if refit.is_some() {
                "the nearest that fits is given"
            } else {
                "none was found that fits"
            },
        );
        log::debug!("{proposal:?} to {pending:?}: {fault:?}; {refit:?} instead");
        refit.unwrap_or(proposal)
    }

    /// Tells the agent which side each seat plays for, in seat order.
    ///
    /// Teams are part of the *setup*, not of the state, which is why they
    /// arrive here rather than in a [`PlayerView`]: they are as public as the
    /// format itself, so this hands the agent nothing a networked seat lacks.
    #[must_use]
    pub fn with_teams(mut self, teams: Vec<Option<u8>>) -> Self {
        self.teams = teams.into();
        self
    }

    /// Seats the Mana-AI beside the planner: `seat` says whose payment is
    /// played and which format the game is in. The choice of *what* to cast
    /// does not change; only which permanents are tapped for it may.
    #[must_use]
    pub fn with_mana(mut self, seat: mana::ManaSeat) -> Self {
        self.mana = Some(seat);
        self
    }

    /// This agent paying with the planner alone: what a host seats in a
    /// fork, where play is imagined.
    #[must_use]
    pub fn without_mana(mut self) -> Self {
        self.mana = None;
        self
    }

    /// The Mana-AI this agent was seated with, for a host that reads its
    /// ledger.
    #[must_use]
    pub const fn mana(&self) -> Option<&mana::ManaSeat> {
        self.mana.as_ref()
    }

    /// Seeds near-equal choices independently for each game. Identical
    /// seed, seat, view and choice always produce the same answer.
    #[must_use]
    pub const fn with_seed(mut self, seed: u64) -> Self {
        self.seed = seed;
        self
    }

    /// Whether `seat` is an *opponent* of `me` — a different side, not merely
    /// a different seat (CR 102.3).
    ///
    /// The engine offers a teammate's creatures as legal targets, because
    /// they are (CR 115.4); which of the legal ones to take is the agent's
    /// own judgement, and shooting your partner is never it.
    fn hostile(&self, seat: PlayerId, me: PlayerId) -> bool {
        if seat == me {
            return false;
        }
        if let Some(table) = self.table {
            return table.opponents(me, seat);
        }
        let side = |p: PlayerId| self.teams.get(p.get() as usize).copied().flatten();
        match (side(seat), side(me)) {
            (Some(a), Some(b)) => a != b,
            _ => true,
        }
    }

    /// Who this seat swings at, per its politics profile.
    ///
    /// In a duel every policy picks the only opponent, so this only starts
    /// to matter at three seats and up — where always taking
    /// `defenders.first()` meant one player absorbed every attack in the game
    /// purely for sitting in the lowest seat.
    fn pick_defender(&self, view: &PlayerView, defenders: &[PlayerId]) -> PlayerId {
        if view.archenemy().is_some_and(|t| t.boss == view.seat) {
            return *defenders
                .iter()
                .min_by_key(|&&p| (view.seat(p).map_or(0, |s| s.life), board_pressure(view, p)))
                .unwrap_or(&defenders[0]);
        }
        // The monarch, whatever the profile: any creature that connects takes
        // the crown, a card every turn, for this seat (CR 726.2). No policy
        // read it, so at a table of house seats the crown never moved.
        if let Some(monarch) = view.monarch.filter(|m| defenders.contains(m)) {
            return monarch;
        }
        if let Some(initiative) = view.initiative.filter(|i| defenders.contains(i)) {
            return initiative;
        }
        let life = |p: &PlayerId| view.seat(*p).map_or(0, |s| s.life);
        match self.profile.politics {
            // Spread the aggression around without breaking determinism: the
            // view's sequence number is the seed, so the same game always
            // replays the same way. `std::random` here would be a replay bug.
            Politics::Random => {
                let n = view
                    .seq
                    .wrapping_add(u64::from(view.seat.get()) ^ self.seed)
                    .wrapping_mul(0x9E37_79B9_7F4A_7C15);
                defenders[(n >> 33) as usize % defenders.len()]
            }
            // Whoever is closest to winning the race; their board breaks ties.
            Politics::AttackLeader => *defenders
                .iter()
                .max_by_key(|p| (life(p), board_pressure(view, **p)))
                .unwrap_or(&defenders[0]),
            // Archenemy: the biggest board is the threat, however low their
            // life has dropped — a player on 2 life with an empty board is
            // not what loses this game.
            Politics::Archenemy => *defenders
                .iter()
                .max_by_key(|p| (board_pressure(view, **p), life(p)))
                .unwrap_or(&defenders[0]),
        }
    }

    /// Picks an action for the pending choice addressed to `view.seat`.
    #[must_use]
    pub fn act(&self, view: &PlayerView, pending: &Pending) -> PlayerAction {
        self.act_with_context(
            view,
            pending,
            &baylee_engine::engine::DecisionContext::default(),
        )
    }

    /// Answers with the engine's explanation of the selected spell or ability.
    #[must_use]
    pub fn act_with_context(
        &self,
        view: &PlayerView,
        pending: &Pending,
        context: &baylee_engine::engine::DecisionContext<'_>,
    ) -> PlayerAction {
        if let Some(mut table) = view.table {
            // Only the Traitor can plan for a future alliance. The Baron
            // has to treat every face-down player as a Peasant.
            if let Some(roles) = &mut table.roles
                && view.my_role == Some(baylee_core::preset::Role::Traitor)
            {
                roles.revealed = Some(view.seat);
            }
            let mut agent = self.clone();
            agent.table = Some(table);
            return agent.decide(view, pending, context);
        }
        self.decide(view, pending, context)
    }

    fn decide(
        &self,
        view: &PlayerView,
        pending: &Pending,
        context: &baylee_engine::engine::DecisionContext<'_>,
    ) -> PlayerAction {
        // A decision for another player this seat controls (Mindslaver,
        // CR 724.5) is made against them (`controlled`); what that has no
        // reading for is answered below, where their permanents are the
        // hostile ones. This seat's own decisions in their turn (CR 724.8)
        // are not theirs and never come here.
        if let Some(subject) = controlled::subject(view, pending)
            && let Some(action) = self.decide_against(view, pending, context, subject)
        {
            let action = self.held_to(view, pending, action);
            return self.unstalled(view, pending, action);
        }
        // Most questions are priority. Borrow its potentially large offer
        // instead of allocating a duplicate box and every legal-action list.
        let proposal = if let Pending::Priority { legal, .. } = pending {
            self.priority(view, legal)
        } else {
            self.choice(view, pending.clone(), context)
        };
        let action = self.held_to(view, pending, proposal);
        // An action the engine took back is not given again from the same
        // position (`stall`).
        self.unstalled(view, pending, action)
    }

    /// The attack this seat would like to make, before the rules have their
    /// say: [`combat::obey_attack_rules`] adds what must attack and moves
    /// what may not attack where it was sent.
    fn attack(
        &self,
        view: &PlayerView,
        squad: &[ObjectId],
        defenders: &[Defender],
    ) -> Vec<(ObjectId, Defender)> {
        let opponents: Vec<PlayerId> = defenders
            .iter()
            .filter_map(|d| match d {
                Defender::Player(p) if self.table.is_some() && !self.hostile(*p, view.seat) => None,
                Defender::Player(p) => Some(*p),
                Defender::Planeswalker(_) | Defender::Battle(_) => None,
            })
            .collect();
        if squad.is_empty() || opponents.is_empty() {
            return Vec::new();
        }
        let victim = self.pick_defender(view, &opponents);
        // Indexed once for the whole decision: every step below
        // looks creatures up by handle, one per creature.
        let board = board::Board::new(view).played_by(self.profile);
        let report = search::attackers_on(
            &board,
            squad,
            victim,
            self.profile,
            self.work.nodes(self.profile.node_budget()),
        );
        self.work.spend(u64::from(report.nodes));
        // An attack that wins goes at the player, whatever walker is
        // standing there. The search's proof is one way to know, but
        // it gives up above sixteen creatures a side and never runs
        // for the shallow profiles, so every profile also asks the
        // estimate. Before it did, a squad only the estimate saw as
        // lethal went at the cheapest walker whenever its power
        // reached the loyalty, and a board that doubled every turn
        // killed a recast commander walker every turn and never its
        // controller (self-play r001 #431).
        let lethal = report.lethal || combat::breaks_through(&board, &report.attackers, victim);
        let searched = report.attackers.len();
        let going = combat::hold_back_for_the_crack_back(
            &board,
            report.attackers,
            victim,
            lethal,
            |seat| self.hostile(seat, view.seat),
        );
        if going.is_empty() {
            return Vec::new();
        }
        // What they aim at is decided by the squad that is actually
        // going, not by the whole board: the creatures staying home
        // add nothing to either sum. Where the crack-back pass kept
        // some home, the verdict is the estimate's on what is left.
        let wins =
            lethal && (going.len() == searched || combat::breaks_through(&board, &going, victim));
        if wins && defenders.contains(&Defender::Player(victim)) {
            going
                .into_iter()
                .map(|id| (id, Defender::Player(victim)))
                .collect()
        } else {
            combat::aim(&board, victim, &going, defenders)
        }
    }

    fn priority(
        &self,
        view: &PlayerView,
        legal: &baylee_engine::choice::LegalActions,
    ) -> PlayerAction {
        // 0. Finish a payment the seat has already agreed to (CR 605.3a).
        //
        //    Before everything else because the window is not a turn: the
        //    spell is on the stack and waiting for the price, and every step
        //    below this one is about developing a board. An agent that
        //    played a land here would be answering a different question.
        if let Some(action) = self.owed_tap(view, legal) {
            return action;
        }
        if view.owed.is_some() && view.awaiting == Some(view.seat) {
            return PlayerAction::PassPriority;
        }
        if let Some(action) = granted::reveal(view, legal) {
            return action;
        }
        if let Some(action) = granted::protect(view, legal, |seat| self.hostile(seat, view.seat)) {
            return action;
        }
        // 0b. Reserve mana in this seat's own upkeep, on an empty stack or
        //    under a payment of its own.
        //
        //    The step's payments — a pact's price, echo, cumulative upkeep
        //    — wait on the stack and are demanded as they resolve (CR 605.3a
        //    lets them be paid with mana abilities then), from whatever is
        //    still untapped. A spell cast here could as well be cast a step
        //    later; a pact whose mana went on one is a game lost.
        //    An activation preventing a known loss cannot wait either: Ring
        //    of Ma'rûf must replace an empty-library draw before this upkeep
        //    ends. Only a game-saving valuation overrides the reservation.
        //    With nothing of its own to pay for, the round is an ordinary one.
        if view.is_active(view.seat)
            && view.step == baylee_view::Step::Upkeep
            && (view.stack.is_empty()
                || view.stack.iter().any(|object| {
                    object.controller == view.seat
                        && tactics::asks_its_controller_for_mana(view, object)
                }))
        {
            if let Some((source, ability_index)) = activate::urgent(view, legal, self) {
                return PlayerAction::ActivateAbility {
                    source,
                    ability_index,
                };
            }
            return PlayerAction::PassPriority;
        }
        // 0c. Nothing begun in this seat's own draw step with nothing on the
        //     stack (from `AIProfile::QUIET_DRAW_STEP`). What can be done
        //     there can be done as well in the main phase that follows, and a
        //     level that does not time its instants cast them there on sight:
        //     a pump with no combat to turn, a spell its search could not weigh
        //     (the engine forks nothing while the turn's first draw waits for
        //     its miracle check, which a draw step's first round always does).
        if self.profile.plays(AIProfile::QUIET_DRAW_STEP)
            && view.is_active(view.seat)
            && view.step == baylee_view::Step::Draw
            && view.stack.is_empty()
        {
            return PlayerAction::PassPriority;
        }
        // 1. Play a land, unless playing it costs more life than the seat
        //    can spare (`land`).
        if let Some(card) = land::pick(view, legal) {
            return PlayerAction::PlayLand { card };
        }
        // 2. Crack a fetchland.
        //
        // Before tapping, because the land it finds is mana this
        // turn, and before casting, because step 4 measures what is
        // affordable. A fetchland left alone is not a slow land, it
        // is a land that makes nothing at all — and eight of them
        // sit in the acceptance decks.
        if let Some((source, ability_index)) = activate::fetch(view, legal) {
            return PlayerAction::ActivateAbility {
                source,
                ability_index,
            };
        }
        if let Some(action) = self.planar_roll(view, legal) {
            return action;
        }
        if let Some(action) = self.spell_or_mana(view, legal) {
            return action;
        }
        // 5. Everything else the policy recognises — a
        //    planeswalker's loyalty, a permanent that draws or
        //    makes a token for a tap.
        //
        //    This used to be a comment saying activated abilities
        //    were skipped because blind activation "loops on free
        //    no-op abilities". That is true of a free ability and
        //    of nothing else: any cost that taps, sacrifices,
        //    discards, exiles or spends alters the state the next
        //    `LegalActions` is built from, so the handle is gone or
        //    unaffordable when the seat next has priority.
        //    `activate::choose` refuses the free shape and takes
        //    the rest by what `worth` says each is worth, net of
        //    its cost.
        if let Some((source, ability_index)) = activate::choose(view, legal, self) {
            return PlayerAction::ActivateAbility {
                source,
                ability_index,
            };
        }
        // 6. Mana toward an ability worth its price that waits for the mana
        //    to float before the engine offers it (`activate::floating`).
        if self.taps_for_abilities()
            && let Some(action) = activate::float_for(view, legal, self)
        {
            return action;
        }
        PlayerAction::PassPriority
    }

    #[allow(clippy::too_many_lines)] // the pending taxonomy is one flat table
    fn choice(
        &self,
        view: &PlayerView,
        pending: Pending,
        context: &baylee_engine::engine::DecisionContext<'_>,
    ) -> PlayerAction {
        let player = view.seat;
        match pending {
            Pending::ChooseManaAbility {
                choice, options, ..
            } => constrained::mana_choice(view, choice, &options)
                .unwrap_or(PlayerAction::PassPriority),
            ref pending @ (Pending::ChooseDamageSource { .. }
            | Pending::ChooseDamageEffect { .. }
            | Pending::AllocatePrevention { .. }) => {
                damage::answer(view, pending, &|other| self.hostile(player, other))
                    .unwrap_or(PlayerAction::PassPriority)
            }
            Pending::Mulligan {
                taken,
                next_is_free,
                ..
            } => self.mulligan(view, taken, next_is_free),
            Pending::MulliganBottom { count, .. } | Pending::DiscardChoice { count, .. } => {
                // Bottom (or pitch) the highest-cost cards; keep lands and
                // cheap plays.
                PlayerAction::ChooseObjects {
                    objects: self.discard(view, count as usize),
                }
            }
            Pending::Priority { .. } => unreachable!("priority is handled without cloning"),
            // Who may attack and what may be attacked both come from the
            // choice: the engine is the only thing that knows a Wall may
            // not swing (CR 508.1a) and which planeswalker is attackable
            // (CR 508.1b).
            Pending::ChooseAttackers {
                attackers: squad,
                defenders,
                required,
                alone,
                minimum_required,
                limits,
                ..
            } => {
                let chosen = self.attack(view, &squad, &defenders);
                let obeyed = combat::obey_attack_rules(
                    chosen,
                    &required,
                    &alone,
                    minimum_required,
                    &limits,
                    &defenders,
                );
                let obeyed = attack_caps::keep(self, view, obeyed, &required, &limits, &defenders);
                PlayerAction::DeclareAttackers {
                    attackers: combat::enforce_co_attackers(
                        self,
                        view,
                        obeyed,
                        &required,
                        minimum_required,
                    ),
                }
            }
            Pending::ChooseBlockers {
                blockers,
                obeying,
                demands,
                bounds,
                ..
            } => {
                let (mut pairs, nodes) = search::blockers_within_rules(
                    view,
                    &blockers,
                    &obeying,
                    &demands,
                    &bounds,
                    view.seat(player).map_or(0, |s| s.life),
                    self.profile,
                    self.work.nodes(self.profile.node_budget()),
                );
                self.work.spend(u64::from(nodes));
                let board = board::Board::new(view).played_by(self.profile);
                combat::keep_bounds(&board, &blockers, &bounds, &mut pairs);
                let demand_of = |b: ObjectId, a: ObjectId| -> u64 {
                    demands
                        .iter()
                        .find(|d| d.blocker == b && d.attacker == a)
                        .map_or(0, |d| u64::from(d.count))
                };
                let required_score: u64 = obeying.iter().map(|&(b, a)| demand_of(b, a)).sum();
                let achieved_score: u64 = pairs.iter().map(|&(b, a)| demand_of(b, a)).sum();
                if achieved_score < required_score {
                    pairs = combat::obey_block_rules(pairs, &obeying, |attacker| {
                        view.object(attacker).is_some_and(|o| {
                            o.keywords & baylee_cards_dsl::KeywordSet::MENACE.bits() != 0
                        })
                    });
                    combat::keep_bounds(&board, &blockers, &bounds, &mut pairs);
                }
                PlayerAction::DeclareBlockers { blockers: pairs }
            }
            Pending::LegendChoice { options, .. } => PlayerAction::ChooseObjects {
                objects: vec![options[0]],
            },
            Pending::ChooseCards {
                options,
                min,
                max,
                prompt,
                total,
                ..
            } => {
                if prompt == ChoicePrompt::OpeningHandAction {
                    return PlayerAction::ChooseObjects {
                        objects: options.into_iter().take(1).collect(),
                    };
                }
                // A total the question states (crew's power, CR 702.122a) is
                // a price the seat already chose to pay: the fewest cards
                // that reach it, by the weights the engine counts.
                if prompt == ChoicePrompt::CostTap
                    && let Some(total) = &total
                    && let Some(objects) = teamwork::idle_payers(view, &options, min, max, total)
                {
                    return PlayerAction::ChooseObjects { objects };
                }
                if let Some(total) = &total
                    && let Some(objects) = policy::reach_total(&options, min, max, total)
                {
                    return PlayerAction::ChooseObjects { objects };
                }
                if matches!(prompt, ChoicePrompt::BeholdOrPay { .. }) {
                    // Save the extra mana and reveal a hand card only when
                    // no permanent already on the battlefield is offered.
                    let choice = options
                        .iter()
                        .find(|id| view.battlefield.iter().any(|object| object.id == **id))
                        .or_else(|| options.first());
                    return PlayerAction::ChooseObjects {
                        objects: choice.copied().into_iter().collect(),
                    };
                }
                // Which creature is to attack something else (CR 508.7).
                if prompt == ChoicePrompt::Generic
                    && let Some(objects) = self.reselected(view, &options, context.effects)
                {
                    return PlayerAction::ChooseObjects { objects };
                }
                // A discard an effect asks, of exactly so many cards.
                if let Some(objects) =
                    self.forced_discard(view, &options, (min, max), prompt, context.effects)
                {
                    return PlayerAction::ChooseObjects { objects };
                }
                if matches!(prompt, ChoicePrompt::CostTapExactlyOrNone { .. }) {
                    // The optional benefit is not priced here. Decline rather than
                    // submitting an invalid partial payment or tapping blindly.
                    return PlayerAction::ChooseObjects {
                        objects: Vec::new(),
                    };
                }
                // Enlist (CR 702.154a): tap the highest-power helper creature
                // when it adds positive power or triggers an enlist payoff.
                if prompt == ChoicePrompt::CostTap
                    && min == 0
                    && max == 1
                    && view.step == baylee_view::Step::DeclareAttackers
                    && view
                        .battlefield_of(view.seat)
                        .any(|o| (o.keywords & baylee_cards_dsl::KeywordSet::ENLIST.bits()) != 0)
                {
                    return PlayerAction::ChooseObjects {
                        objects: enlist_choice(view, &options),
                    };
                }
                // Station / `TappedPower` tap costs (CR 702.184a): tap the
                // highest-power creature among `options` so a 0-power creature
                // is never chosen ahead of a creature that adds counters.
                if self.profile.plays(AIProfile::STATION_ACTIVATION)
                    && prompt == ChoicePrompt::CostTap
                    && min == 1
                    && max == 1
                    && context.effects.iter().any(|e| {
                        matches!(
                            e,
                            baylee_cards_dsl::Effect::AddCounter {
                                amount: baylee_cards_dsl::Amount::TappedPower,
                                ..
                            } | baylee_cards_dsl::Effect::AddMana {
                                amount: baylee_cards_dsl::Amount::TappedPower,
                                ..
                            }
                        )
                    })
                    && let Some(id) = self.tapped_power_choice(view, &options, context)
                {
                    return PlayerAction::ChooseObjects { objects: vec![id] };
                }
                if let Some(objects) = Self::time_travels(view, &options, prompt, context) {
                    return PlayerAction::ChooseObjects { objects };
                }
                if let ChoicePrompt::TappedForCounters { kind } = prompt {
                    return PlayerAction::ChooseObjects {
                        objects: options
                            .iter()
                            .copied()
                            .filter(|id| {
                                view.object(*id)
                                    .and_then(|o| self.counters(view, o, kind, 1))
                                    .is_some_and(|worth| worth > 0)
                            })
                            .take(usize::from(max))
                            .collect(),
                    };
                }
                if prompt == ChoicePrompt::Proliferate {
                    return PlayerAction::ChooseObjects {
                        objects: options
                            .iter()
                            .copied()
                            .filter(|id| {
                                view.object(*id)
                                    .is_some_and(|o| self.proliferate_object(view, o) > 0)
                            })
                            .take(usize::from(max))
                            .collect(),
                    };
                }
                // "Return a land you control" off a Karoo, forced and so ahead
                // of the skill gate inside `select_cards`.
                if let Some(objects) = land::returned(view, &options, min, max, prompt) {
                    return PlayerAction::ChooseObjects { objects };
                }
                if let Some(objects) = self.select_cards(view, &options, min, max, prompt, context)
                {
                    return PlayerAction::ChooseObjects { objects };
                }
                // Delve is the one question in this family that is part of a
                // *cost*, and declining a cost is not free. Everything else
                // here may be answered with `min` and nothing is lost;
                // answering delve with zero loses the spell, because
                // `casting::can_cast` counted the graveyard when it put the
                // card in `legal.castable` and the mana is not there without
                // it. A cast that cannot pay is reversed whole (CR 601.2h)
                // and hands priority straight back with the same
                // `LegalActions` — so an agent that declines here casts the
                // same spell again, and again: the harness reports that as
                // `Halt::Repeated` and a real table would sit in it.
                //
                // `max` rather than "as many as are needed" because it *is*
                // as many as are needed: the question is bounded by the
                // generic mana in the spell's total cost, which is the same
                // subtraction `can_cast` made to decide the spell was
                // affordable at all. Taking it is taking the offer the
                // agent was already answering.
                //
                // The untap step's determination is the one question in the
                // family where `max` is the *harmful* answer: every
                // permanent named there stays tapped, so the `max <= 2`
                // shortcut would have left a storage land tapped for the
                // rest of the game. Untapping costs nothing, which is what
                // `min` says. Whether a storage land is worth leaving
                // tapped is a real judgement and not one this heuristic
                // makes.
                // Separating piles for an opponent (Fact or Fiction): one
                // card alone, so whichever pile they take, they do not take
                // all of them, which is what naming none would hand over.
                match prompt {
                    ChoicePrompt::BlockWith { blocker } => {
                        return PlayerAction::ChooseObjects {
                            objects: self.reblock(view, blocker, &options),
                        };
                    }
                    ChoicePrompt::LeftPile => {
                        return PlayerAction::ChooseObjects {
                            objects: optional::left_pile(view, &options, max),
                        };
                    }
                    ChoicePrompt::CamouflagePile { pile, of } => {
                        return PlayerAction::ChooseObjects {
                            objects: optional::camouflage_pile(view, &options, pile, of, max),
                        };
                    }
                    _ => {}
                }
                let n = match prompt {
                    // Under an untap limit the answer is what untaps.
                    ChoicePrompt::Delve | ChoicePrompt::Untap => max,
                    // A band (CR 702.22c) is a judgement this heuristic does
                    // not make: blocking one member blocks them all, which
                    // can cost a flier its evasion, and the menu may hold
                    // two creatures without banding, which one band cannot.
                    // Attacking unbanded is always legal.
                    ChoicePrompt::LeaveTapped | ChoicePrompt::Band { .. } => min,
                    ChoicePrompt::FirstPile => max.min(1),
                    _ if max <= 2 => max,
                    _ => min,
                };
                PlayerAction::ChooseObjects {
                    objects: options[..(n as usize).min(options.len())].to_vec(),
                }
            }
            // This prompt pays for a cast, despite sharing the target-choice
            // shape. Selecting one friendly permanent too few can underpay
            // and roll the whole cast back forever (paired match seed 41), so
            // the count is measured against the cast's price and the pool.
            Pending::ChooseTargets {
                options,
                max,
                reason: baylee_engine::choice::TargetPrompt::Convoke,
                ..
            } => PlayerAction::ChooseTargets {
                objects: policy::convoke_taps(view, context, options, max),
                players: vec![],
            },
            Pending::ChooseTargets {
                mut options,
                reason: baylee_engine::choice::TargetPrompt::DistinctManaValues(values),
                max,
                ..
            } => {
                options.sort_by_cached_key(|id| std::cmp::Reverse(Self::card_value(view)(id)));
                let mut selected = std::collections::BTreeSet::new();
                options.retain(|id| {
                    values
                        .binary_search_by_key(id, |(object, _)| *object)
                        .is_ok_and(|index| selected.insert(values[index].1))
                });
                options.truncate(usize::try_from(max).unwrap_or(usize::MAX));
                PlayerAction::ChooseObjects { objects: options }
            }
            Pending::ChooseTargets {
                options,
                player_options,
                min,
                max,
                ..
            } => {
                // Concentrate evenly divided damage on one target. Splitting
                // it weakens each hit and may require an additional payment.
                let max = if min <= 1
                    && context.effects.iter().any(|effect| {
                        matches!(effect, baylee_cards_dsl::Effect::DealDamageEvenly { .. })
                    }) {
                    max.min(1)
                } else {
                    policy::strive_target_cap(view, min, max, context)
                };
                if let Some(action) =
                    self.targets(view, &options, &player_options, min, max, context)
                {
                    return action;
                }
                // An opponent's permanents first, everything else after: the
                // count may force a teammate's creature (a spell with two
                // required targets and one enemy on the board is still cast),
                // but nothing else may.
                let mut ordered: Vec<ObjectId> = options
                    .iter()
                    .copied()
                    .filter(|id| {
                        view.object(*id)
                            .is_none_or(|o| self.hostile(o.controller, player))
                    })
                    .collect();
                let enemies = ordered.len();
                for id in &options {
                    if !ordered.contains(id) {
                        ordered.push(*id);
                    }
                }
                // How many to name. The bounds are the card's own words:
                // "up to two" is 0..=2, "two target creatures" is 2..=2, and
                // "any number of target creatures" is 0..=99.
                //
                // Taking `min` for that last one takes *none*, and a
                // no-target answer to "any number" is what stalled a game at
                // turn 34: the engine put the cast back, the board was
                // unchanged, so the agent cast the same spell again and the
                // harness's loop detector ended the game. A spell was cast to
                // do something, so an open choice takes every enemy it was
                // offered, never fewer than one and never more than `max`:
                // "up to four" over eleven enemy Illusions named all eleven,
                // and the engine refused the answer as too many (the
                // trained AI's fuzzer, main 50050ff3, seeds 486 and 1931).
                let n = if max <= 2 {
                    usize::try_from(max).unwrap_or(usize::MAX)
                } else if min == 0 {
                    enemies.clamp(1, usize::try_from(max).unwrap_or(usize::MAX))
                } else {
                    usize::try_from(min).unwrap_or(usize::MAX)
                };
                let objects = ordered[..n.min(ordered.len())].to_vec();
                // "Any target" with nothing on the battlefield worth hitting
                // is still a legal spell: the rest of the count comes off the
                // face. Aiming at an opponent rather than the first player in
                // the list is the whole of the heuristic here — a burn spell
                // pointed at its own controller would be a bug that only ever
                // shows up as the AI losing.
                let want = n.saturating_sub(objects.len());
                let mut players: Vec<_> = Vec::new();
                for seat in player_options
                    .iter()
                    .filter(|p| self.hostile(**p, player))
                    .chain(player_options.iter().filter(|p| **p != player))
                    .chain(player_options.iter())
                {
                    // Targets are distinct (CR 601.2c), so naming a seat
                    // twice is not "two targets" — it is an illegal answer
                    // that would be counted as two and resolve as one.
                    if players.len() >= want {
                        break;
                    }
                    if !players.contains(seat) {
                        players.push(*seat);
                    }
                }
                PlayerAction::ChooseTargets { objects, players }
            }
            Pending::ChooseSubtype { options, .. } => PlayerAction::ChooseSubtype(
                worth::subtype_choice(self, view, &options, context)
                    .unwrap_or_else(|| self.subtype(view, &options)),
            ),
            Pending::ChooseCardType { options, .. }
                if let Some(best) = self.card_type_worth_most(view, &options, context) =>
            {
                PlayerAction::ChooseCardType(best)
            }
            Pending::ChooseCardType { options, .. } => {
                let preferred = [
                    baylee_core::types::TypeSet::CREATURE,
                    baylee_core::types::TypeSet::INSTANT,
                    baylee_core::types::TypeSet::SORCERY,
                ];
                let chosen = preferred
                    .into_iter()
                    .find(|card_type| options.contains(card_type))
                    .or_else(|| options.first().copied())
                    .expect("a card-type choice has options");
                PlayerAction::ChooseCardType(chosen)
            }
            Pending::ChooseCounterKind { choices, .. } => {
                PlayerAction::ChooseCounterKind(self.choose_counter_kind(view, &choices, context))
            }
            Pending::ChooseCardName {
                types,
                excluded_types,
                excluded_supertypes,
                ..
            } => {
                let (card, face) = if types.is_empty()
                    && excluded_types.is_empty()
                    && excluded_supertypes.is_empty()
                {
                    self.card_name(view)
                } else {
                    baylee_cards::all()
                        .find_map(|def| {
                            def.faces.iter().enumerate().find_map(|(face, printed)| {
                                ((types.is_empty() || printed.types.intersects(types))
                                    && !printed.types.intersects(excluded_types)
                                    && !printed.supertypes.intersects(excluded_supertypes))
                                .then(|| (def.index, u8::try_from(face).expect("face index fits")))
                            })
                        })
                        .expect("a matching printed face exists")
                };
                PlayerAction::ChooseCardName { card, face }
            }

            Pending::ChooseColor { options, .. } => {
                PlayerAction::ChooseColor(self.color(view, &options, context))
            }
            Pending::ChooseNumber {
                min, max, reason, ..
            } => PlayerAction::ChooseNumber(match reason {
                baylee_engine::choice::NumberPrompt::TextReplacement { kind, target } => {
                    constrained::text_word(view, kind, target).clamp(min, max)
                }
                // The cost was already paid. Evaluate the offered counters,
                // without trying to buy X again from the remaining mana pool.
                baylee_engine::choice::NumberPrompt::Counters { target, kind } => {
                    if view
                        .object(target)
                        .and_then(|object| self.counters(view, object, kind, 1))
                        .is_some_and(|worth| worth > 0)
                    {
                        max
                    } else {
                        min
                    }
                }
                baylee_engine::choice::NumberPrompt::EnergyPayment { candidates } => {
                    candidates.clamp(min, max)
                }
                baylee_engine::choice::NumberPrompt::VariableEnergyPayment => self
                    .choose_number_ex_answer(view, min, max, context)
                    .unwrap_or(max),
                baylee_engine::choice::NumberPrompt::Sacrifices => 3u32.clamp(min, max),
                baylee_engine::choice::NumberPrompt::Choice => self
                    .choose_number_ex_answer(view, min, max, context)
                    .unwrap_or_else(|| 3u32.clamp(min, max)),
                baylee_engine::choice::NumberPrompt::X => self.number(view, min, max, context),
                baylee_engine::choice::NumberPrompt::ManaPayment { preventable_damage } => {
                    preventable_damage.clamp(min, max)
                }
                baylee_engine::choice::NumberPrompt::VariableManaPayment
                | baylee_engine::choice::NumberPrompt::VariableLifePayment => self
                    .choose_number_ex_answer(view, min, max, context)
                    .unwrap_or(min),
                baylee_engine::choice::NumberPrompt::Assist => min,
                // Every payment the engine offers: it bounded the count by
                // what the floating pool pays beside the rest of the cast,
                // and each payment is the spell once more (CR 702.56a).
                baylee_engine::choice::NumberPrompt::Replicate { .. } => max,
                baylee_engine::choice::NumberPrompt::Multikicker { cost } => {
                    policy::multikicks(view, context, cost, min, max)
                }
                baylee_engine::choice::NumberPrompt::Squad { cost, parts } => {
                    policy::squads(view, context, cost, parts, min, max)
                }
                // A share of a division: what the target needs to die, if it
                // is an opponent's, within what the question allows; the
                // least for anything else.
                baylee_engine::choice::NumberPrompt::DivideDamage { target, .. }
                    if matches!(
                        baylee_cards_dsl::Effect::announced_division(
                            context.effects,
                            context.kicked
                        ),
                        Some(baylee_cards_dsl::Effect::PreventDamageDivided { .. })
                    ) =>
                {
                    Self::prevention_share(view, target, min, max)
                }
                baylee_engine::choice::NumberPrompt::DivideDamage { target, .. } => match target {
                    baylee_core::ids::TargetRef::Object(reference) => {
                        self.damage_share(view, reference.object, min, max)
                    }
                    baylee_core::ids::TargetRef::Player(player)
                        if self.hostile(player, view.seat) =>
                    {
                        max
                    }
                    baylee_core::ids::TargetRef::Player(_) => min,
                },
                baylee_engine::choice::NumberPrompt::DivideCounters { kind, target, .. } => {
                    match target {
                        baylee_core::ids::TargetRef::Object(reference) => {
                            self.counter_share(view, reference.object, kind, min, max)
                        }
                        baylee_core::ids::TargetRef::Player(_) => min,
                    }
                }
                // A trampler's damage (CR 702.19b): what the engine calls
                // lethal, so each blocker falls in turn and the rest goes
                // past them, as in a game that does not ask.
                baylee_engine::choice::NumberPrompt::CombatDamage {
                    lethal: Some(lethal),
                    ..
                } => lethal.clamp(min, max),
                // A creature's combat damage divided among two or more
                // (CR 510.1c–d, 702.22j–k): what finishes each creature in
                // turn, and the last takes the rest.
                baylee_engine::choice::NumberPrompt::CombatDamage {
                    source, recipient, ..
                } => self.combat_share(view, source, recipient, min, max),
                baylee_engine::choice::NumberPrompt::ReadAhead { saga } => {
                    self.read_ahead_chapter(view, saga, min, max)
                }
            }),
            Pending::ChoosePlayer { options, .. } => {
                PlayerAction::ChoosePlayer(self.player_target(view, &options, context))
            }
            Pending::ChooseCastMode {
                object, options, ..
            } => PlayerAction::ChooseMode(
                optional::land_or_nonland(view, object, &options)
                    .unwrap_or_else(|| self.cast_mode(view, object, &options, context.effects)),
            ),
            // Raging River's label: the side that stops this attacker least.
            Pending::ChoosePile {
                piles,
                label: Some(attacker),
                ..
            } => PlayerAction::ChooseMode(optional::river_label(view, &piles, attacker)),
            Pending::ChoosePile { piles, .. } => PlayerAction::ChooseMode(self.pile(view, &piles)),
            // An order the AI has no opinion on yet: the cards as they were
            // offered, every pile filled to its minimum first. It is always
            // an answer, because the engine never asks an arrangement whose
            // piles cannot hold its cards.
            // A scry or a surveil: what the policy would send away goes to
            // the second pile and the rest stays on top as it lay. With no
            // opinion — every level below the one that reads cards — nothing
            // moves, and for a surveil that is the point: a card put into a
            // graveyard does not come back, and deciding a card is bad
            // enough to bin needs to know what it is.
            Pending::Arrange {
                cards,
                piles,
                prompt: ArrangePrompt::Scry | ArrangePrompt::Surveil,
                ..
            } if piles.len() == 2 => {
                let away = self.send_away(view, &cards).unwrap_or_default();
                let top = cards
                    .iter()
                    .copied()
                    .filter(|c| !away.contains(c))
                    .collect();
                PlayerAction::Arrange {
                    piles: vec![top, away],
                }
            }
            // Library of Leng: a card on top of the library comes back as
            // the next draw, and one in the graveyard is gone for the game,
            // so every card this seat is losing goes on top, as it was
            // offered. A card worth throwing away needs the card reader
            // this agent does not have.
            Pending::Arrange {
                cards,
                piles,
                prompt: ArrangePrompt::DiscardToLibrary,
                ..
            } if piles.len() == 2 => PlayerAction::Arrange {
                piles: vec![Vec::new(), cards],
            },
            Pending::Arrange { cards, piles, .. } => PlayerAction::Arrange {
                piles: default_arrangement(&cards, &piles).unwrap_or_else(|| vec![cards.clone()]),
            },
            Pending::YesNo { prompt, source, .. } => match prompt {
                YesNoPrompt::PayLifeOrEnterTapped { amount } => {
                    PlayerAction::YesNo(
                        view.seat(player)
                            .is_some_and(|s| s.life > i32::from(amount) + 5),
                    )
                }
                // A Phyrexian symbol of this seat's own cast (CR 107.4f):
                // from generation 10 paid with the mana the planner made for
                // it where that mana pays (`policy::pays_phyrexian_with_life`).
                YesNoPrompt::PayLife { amount, .. }
                    if self.profile.plays(AIProfile::FULL_CASTS)
                        && amount == 2
                        && context.actor == Some(player)
                        && context.cost.is_some_and(|cost| cost.phyrexian_count() > 0) =>
                {
                    PlayerAction::YesNo(context.cost.is_some_and(|cost| {
                        policy::pays_phyrexian_with_life(view, &cost, amount)
                    }))
                }
                YesNoPrompt::PayLife { amount, .. }
                    if let Some(answer) = policy::digs_deeper(view, player, amount, context) =>
                {
                    PlayerAction::YesNo(answer)
                }
                YesNoPrompt::PayLife { amount, .. } => PlayerAction::YesNo(
                    view.seat(player)
                        .is_some_and(|seat| i64::from(seat.life) > i64::from(amount) + 5),
                ),
                YesNoPrompt::EnterTappedForCounters { kind, .. } => {
                    PlayerAction::YesNo(kind == baylee_cards_dsl::CounterKind::Energy)
                }
                YesNoPrompt::PayEnergy { amount } => PlayerAction::YesNo(view.seat(player).is_some_and(|seat| seat.energy >= amount)),
                YesNoPrompt::ProliferatePlayer { player: recipient } => {
                    PlayerAction::YesNo(self.proliferate_player(view, recipient) > 0)
                }
                YesNoPrompt::Miracle { card } => PlayerAction::YesNo(Self::miracle(view, card)),
                YesNoPrompt::Exert { attacker } => {
                    PlayerAction::YesNo(self.exert_attacker(view, attacker))
                }
                YesNoPrompt::RevealForMiracle { card } => {
                    PlayerAction::YesNo(Self::reveal_for_miracle(view, card))
                }
                YesNoPrompt::Madness { card } => PlayerAction::YesNo(Self::madness(view, card)),
                // What refusing a tax costs is not the same question for
                // every tax, so it is asked of the effect rather than of the
                // prompt: ward counters the spell this seat has just cast.
                YesNoPrompt::PayTax { mana } | YesNoPrompt::PayWaterbend { mana } => {
                    PlayerAction::YesNo(self.pays_optional_price(
                        view,
                        baylee_core::mana::ManaCost::ZERO.with_more_generic(u32::from(mana)),
                        context,
                    ))
                }
                YesNoPrompt::PayMana { cost } => {
                    PlayerAction::YesNo(self.pays_optional_price(view, cost, context))
                }
                YesNoPrompt::PayManaAndLife { cost, life } => PlayerAction::YesNo(
                    view.seat(player).is_some_and(|seat| i64::from(seat.life) > i64::from(life) + 5)
                        && self.pays_optional_price(view, cost, context),
                ),
                // Kicker and "you may waterbend" alike: paid when the pool
                // already covers it, because the engine pays from the pool
                // alone and a short one loses the whole cast.
                YesNoPrompt::Kicker => PlayerAction::YesNo(policy::kicks(view, context)),
                YesNoPrompt::Bargain => PlayerAction::YesNo(policy::bargains(view)),
                YesNoPrompt::Offspring { cost, parts } => {
                    PlayerAction::YesNo(policy::offsprings(view, context, cost, parts))
                }
                YesNoPrompt::Casualty { min_power } => {
                    PlayerAction::YesNo(policy::casualties(view, min_power))
                }
                YesNoPrompt::Conspire => {
                    PlayerAction::YesNo(policy::conspires(view, context))
                }
                YesNoPrompt::Tribute {
                    permanent,
                    counters,
                } => PlayerAction::YesNo(policy::pays_tribute(view, permanent, counters)),
                YesNoPrompt::Gift { kind } => {
                    PlayerAction::YesNo(policy::promises_gift(view, context, kind))
                }
                YesNoPrompt::Riot { .. } => PlayerAction::YesNo(
                    !(view.is_active(player) && matches!(view.phase, baylee_view::Phase::FirstMain)),
                ),
                YesNoPrompt::Unleash { .. } => {
                    PlayerAction::YesNo(view.seat(player).is_some_and(|seat| seat.life > 8))
                }
                YesNoPrompt::ChooseFirstCostBranch { index } => {
                    PlayerAction::YesNo(self.prefers_first_cost_branch(view, context, index))
                }
                YesNoPrompt::OpeningHandBattlefield
                | YesNoPrompt::OpeningHandReveal
                | YesNoPrompt::AdditionalVote
                | YesNoPrompt::SearchLibrary
                | YesNoPrompt::SearchAndShuffle => {
                    PlayerAction::YesNo(true)
                }
                YesNoPrompt::Endure(_) => {
                    PlayerAction::YesNo(self.endures_counters(view, context.source))
                }
                YesNoPrompt::AssignDamageAsThoughUnblocked { attacker } => {
                    let hit_defender = view
                        .combat
                        .attackers
                        .iter()
                        .find(|a| a.creature == attacker)
                        .is_none_or(|att| match att.defending {
                            Defender::Player(def_id) => {
                                let power = view
                                    .object(attacker)
                                    .and_then(|o| o.power)
                                    .unwrap_or(0);
                                let def_life =
                                    view.seat(def_id).map_or(20, |seat| seat.life);
                                i32::from(power) >= def_life
                                    || !view.combat.blockers.iter().any(|b| {
                                        b.attacker == attacker
                                            && view.object(b.blocker).is_some_and(|blk| {
                                                let bt = blk
                                                    .toughness
                                                    .unwrap_or(1)
                                                    .saturating_sub(blk.damage as i16);
                                                let bp = blk.power.unwrap_or(0);
                                                i32::from(power) >= i32::from(bt)
                                                    && bp >= 4
                                            })
                                    })
                            }
                            Defender::Planeswalker(id) | Defender::Battle(id) => {
                                view.battlefield.iter().any(|object| object.id == id)
                            }
                        });
                    PlayerAction::YesNo(hit_defender)
                }
                YesNoPrompt::KickerOption { index, cost, parts } => {
                    PlayerAction::YesNo(policy::kicks_option(view, context, index, cost, parts))
                }
                YesNoPrompt::Buyback { cost, .. } => {
                    PlayerAction::YesNo(policy::buys_back(view, context, cost))
                }
                // A draw is declined because the house AI has no match score
                // to protect, so accepting would only ever be a game given
                // away. Untapping at the price of a whole turn needs a
                // turn-trade evaluator, not the free optional-effect default.
                YesNoPrompt::DrawOffer { .. } | YesNoPrompt::SkipTurn { .. } => {
                    PlayerAction::YesNo(false)
                }
                // Liar's Pendulum's guess, on what this seat has seen of that
                // hand: yes for a card with that name in it (revealed or
                // shared), otherwise no, the likelier answer to a name chosen
                // to bluff.
                YesNoPrompt::GuessNamedCardInHand { holder, card, face } => PlayerAction::YesNo(
                    view.shared_hands
                        .iter()
                        .chain(&view.controlled_hands)
                        .filter(|hand| hand.player == holder)
                        .flat_map(|hand| &hand.cards)
                        .any(|held| held.card.index == card && held.card.face == face),
                ),
                // Liar's Pendulum's optional hand reveal: reveal only when the
                // guesser guessed wrong, so revealing draws a card instead of
                // giving away hidden information for nothing.
                YesNoPrompt::RevealHandForGuess {
                    card,
                    face,
                    guessed_in_hand,
                    ..
                } => PlayerAction::YesNo(
                    baylee_client_core::decision::hand(view)
                        .iter()
                        .any(|held| held.card.index == card && held.card.face == face)
                        != guessed_in_hand,
                ),
                // A "may" is weighed by what the yes does (`optional`).
                // The rest are yes, for reasons that happen to agree. A
                // commander goes home
                // (CR 903.9a) because the command zone is the one zone
                // nobody can reach into, and the {2} on the next cast is
                // cheaper than the deck's whole plan being milled or
                // exiled — a seat that would rather reanimate it needs the
                // evaluator this agent does not have yet. And the top of the
                // library for a card of this seat's that somebody else's
                // ability is sending away: on top it is the next draw, on
                // the bottom it is gone for the game. And a discovered card
                // (CR 701.57a): it is only offered when it can be cast, and a
                // spell for nothing is worth more than the card in hand.
                // A spell for nothing (cascade) is taken too. So is a card
                // this seat's own ability offered to cast (Conduit of
                // Worlds): the activation was the choice, and a window it
                // cannot fill casts nothing and costs nothing.
                YesNoPrompt::Assist
                | YesNoPrompt::UseRegenerationShield { .. }
                | YesNoPrompt::UseShieldCounter { .. } => PlayerAction::YesNo(false),
                // Only the damage goes where no card is named: the permanent
                // stays untapped and in combat, and what else would save it is
                // kept. A card that is named takes something for it, an Aura
                // or counters, and declining leaves the rest to save it: the
                // last one left applies unasked.
                YesNoPrompt::UseDamageClearingReplacement { .. } => {
                    PlayerAction::YesNo(source.is_none())
                }
                YesNoPrompt::MayDo => PlayerAction::YesNo(self.may_do(view, source, context)),
                YesNoPrompt::ClashBottom { card } => {
                    let lands = view
                        .battlefield
                        .iter()
                        .filter(|o| {
                            o.controller == view.seat
                                && o.types.contains(baylee_core::types::TypeSet::LAND)
                        })
                        .count();
                    let is_excess_land = lands >= 5
                        && view
                            .looking_at
                            .iter()
                            .find(|o| o.id == card)
                            .is_some_and(|o| {
                                o.types.contains(baylee_core::types::TypeSet::LAND)
                                    && !o.types.contains(baylee_core::types::TypeSet::CREATURE)
                            });
                    PlayerAction::YesNo(is_excess_land)
                }
                YesNoPrompt::Generic
                    if let Some(pays) = self.pays_any_player_cost(view, context) =>
                {
                    PlayerAction::YesNo(pays)
                }
                // The return finds nothing in the command zone (CR 400.7), and
                // the next cast costs the tax.
                YesNoPrompt::CommanderZone { card }
                    if self.profile.plays(crate::AIProfile::COMMANDER_COMES_BACK)
                        && view.object(card).is_some_and(|object| {
                            object.marks.has(baylee_view::PermanentMark::Returning)
                        }) =>
                {
                    PlayerAction::YesNo(false)
                }
                YesNoPrompt::SacrificeToEnter { .. }
                | YesNoPrompt::CommanderZone { .. }
                | YesNoPrompt::TopOfLibrary { .. }
                | YesNoPrompt::Discover { .. }
                | YesNoPrompt::CastWithoutPaying { .. }
                | YesNoPrompt::ManaAnyType
                | YesNoPrompt::CastPaying { .. }
                | YesNoPrompt::Generic
                // The prompt has no incoming counter kinds or other operators
                // to value. Pick a stable legal order; this is not an estimate
                // that additional counters always benefit the affected player.
                | YesNoPrompt::ApplyAdditionalCountersNext { .. }
                // Every kind is offered at most once. Continuing after an
                // unwanted kind merely skips it with the numeric zero choice.
                | YesNoPrompt::ContinueRemovingCounters { .. }
                // This selects one mandatory untap replacement; declining
                // only offers another replacement, never a free untap.
                | YesNoPrompt::RemoveCountersInsteadOfUntapping { .. }
                // A pact: attempt payment; the owed-mana planner handles the
                // window.
                | YesNoPrompt::PayPact { .. } => PlayerAction::YesNo(true),
                // CR 903.9b answers itself from the destination, which is
                // why the prompt carries it. A library is the same loss the
                // graveyard would have been, so it goes home. A *hand* is
                // strictly better than the command zone: the card is just
                // as castable and CR 903.8 taxes only the command zone, so
                // taking the redirect there would be paying {2} for
                // nothing.
                YesNoPrompt::CommanderReplace { to_library, .. } => PlayerAction::YesNo(to_library),
            },
            Pending::GameOver(_) => PlayerAction::PassPriority, // unreachable in the driver
        }
    }
}

/// The `n` costliest cards in the seat's own hand.
fn costliest(view: &PlayerView, n: usize) -> Vec<ObjectId> {
    let mut hand: Vec<(u32, ObjectId)> = baylee_client_core::decision::hand(view)
        .iter()
        .map(|card| (card.mana_value, card.id))
        .collect();
    hand.sort_by_key(|(mv, id)| (u32::MAX - mv, *id));
    hand.iter().take(n).map(|(_, id)| *id).collect()
}

/// How much a player's board threatens: a point per permanent plus its
/// power, which reads an army of small creatures and one huge one as
/// comparably dangerous.
fn board_pressure(view: &PlayerView, player: PlayerId) -> i32 {
    view.battlefield_of(player)
        .map(|o| 1 + i32::from(o.power.unwrap_or(0)))
        .sum()
}

/// Mana floating in the acting seat's pool (cmc units).
/// Which version of the policy-seed derivation this is.
///
/// Inside the hash rather than beside it, so a change to the recipe changes
/// every seed it produces: a seed is *recorded* — a replay has to reproduce
/// the chair as well as the shuffle — and two recipes agreeing on a value by
/// accident would be a replay that silently plays a different game.
pub const POLICY_SEED_VERSION: u64 = 1;

/// The randomness an AI chair plays with, derived from what the whole table
/// can already see.
///
/// Not the game's seed. That stream dealt the hands and shuffled the
/// libraries, and an agent drawing from it is correlated with the hidden
/// state it is supposed to be guessing at — a leak no seat boundary catches,
/// because nothing crosses one (#87). For a heuristic that only breaks ties
/// it is untidy; for anything that samples a belief it is the whole problem.
/// The invariant this exists to make true: with the same authorized
/// observations, the same policy seed and the same budget, changing the real
/// hidden state or the real RNG cannot change the answer.
///
/// `game` is the **public** identifier a host already tells every seat, so
/// two tables differ and two runs of one table do not. The seat goes in as a
/// fixed one-byte suffix, which is what makes `game ‖ seat` unambiguous
/// without a length or a separator: every byte before the last belongs to
/// the identifier, so no two pairs can write the same input. FNV-1a and not
/// `DefaultHasher`: the latter's algorithm is stable only within a process,
/// so a recorded seed would drift on a toolchain bump.
#[must_use]
pub fn policy_seed(game: &str, seat: u8) -> u64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    POLICY_SEED_VERSION
        .to_le_bytes()
        .iter()
        .chain(game.as_bytes())
        .chain(std::iter::once(&seat))
        .fold(OFFSET, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(PRIME)
        })
}

/// What the seat could make by tapping, as the house reads it: the offered,
/// simple, unrestricted mana taps, one source per permanent, free modes
/// before priced ones.
///
/// The reader the agent plans its own casts with, handed out so a seat that
/// is not the house can ask the same question — "could this hand be paid for
/// from what is untapped?" — without a second reader that disagrees with
/// this one (the seat bridge's standing orders, `baylee-seat`). What it
/// leaves out is left out for every caller alike: restricted mana, which
/// can pay only for some spells, and any ability whose price is more than a
/// tap it cannot plan.
///
/// Ranked for keeping by the colours the hand and the abilities on the board
/// still want ([`board_claims`]); the house itself ranks by its hand alone.
#[must_use]
pub fn mana_sources(
    view: &PlayerView,
    legal: &baylee_engine::choice::LegalActions,
) -> Vec<baylee_client_core::manaplan::Source> {
    policy::sources_keeping(view, legal, &board_claims(view, legal))
}

/// [`mana_sources`] for a human or LLM seat's menu: painlands whose 1 damage
/// equals the player's remaining life (Yavimaya Coast at 1 life, CR 601.2g,
/// 605.3b, 704.3) remain offered behind every painless tap instead of being
/// suppressed by the house's self-preservation filter.
#[must_use]
pub fn seat_mana_sources(
    view: &PlayerView,
    legal: &baylee_engine::choice::LegalActions,
) -> Vec<baylee_client_core::manaplan::Source> {
    policy::seat_sources_keeping(view, legal, &board_claims(view, legal))
}

/// The mana costs of the abilities the seat could activate on the
/// battlefield once their mana is made (`LegalActions::unpaid_abilities`),
/// mana abilities aside: what a land is kept back for beside the cards in
/// hand (`manaplan::prioritize`).
///
/// A plan that ranks lands by the hand alone keeps nothing for them: with
/// Sabertooth Nishoba (`{4}{W}{G}`) in hand, seven lands and Thornscape
/// Apprentice on the battlefield, the one plan the seat was offered tapped
/// the only Mountain, which alone pays the Apprentice's "`{R}`, `{T}`:
/// Target creature gains first strike", and left a Forest standing (Carbon
/// b6, segment 2, attempt 57, q262). The player chooses what pays (CR
/// 601.2g, 601.2h), and keeps the red.
///
/// A paid mana ability (a filter land's `{W/U}`, a Signet's `{1}`) is a
/// trade the planner makes itself (`manaplan/convert.rs`), not a use kept
/// for later, so it claims nothing.
#[must_use]
pub fn board_claims(
    view: &PlayerView,
    legal: &baylee_engine::choice::LegalActions,
) -> Vec<baylee_core::mana::ManaCost> {
    legal
        .unpaid_abilities
        .iter()
        .filter(|&&(source, index, _)| !is_mana_ability(view, source, index))
        .map(|&(_, _, cost)| cost)
        .collect()
}

/// [`mana_sources`] read off the view alone, for a question that carries no
/// offer: the permanents the deciding player could tap now (untapped, a
/// creature not summoning sick), as the house reads them for a miracle's
/// X. An estimate: the engine's offer is what a priority would list.
#[must_use]
pub fn mana_sources_in_view(view: &PlayerView) -> Vec<baylee_client_core::manaplan::Source> {
    policy::remaining_sources(view)
}

/// [`mana_sources_in_view`] for casting `spell`, with the restricted mana
/// abilities whose mana may pay for it beside them (CR 106.6), and those
/// restricted taps apart, for a planner to earmark for this cast
/// (`manaplan::Earmarked`: their mana pays the spell's own symbols, never a
/// paid mana ability's `{1}` on the way).
///
/// For the X of a cast being announced (CR 601.2b), a question that carries
/// no offer, so the engine's statement of what restricted mana may pay for
/// (`LegalActions::restricted_taps`) is not at hand, and the view is read
/// instead, as the house reads it (`HeuristicAgent::admits`): Vodalian
/// Arcanist's `{C}` ("spend this mana only to cast an instant or sorcery
/// spell") counts for Invoke the Firemind, and Ancient Ziggurat's (creature
/// spells only) does not. A restriction the view cannot read admits nothing,
/// which under-counts. Without its Arcanist the seat was asked X "from 0 to
/// 2" where 3 is paid (Carbon b7, segment 3, attempt 22, q214).
#[must_use]
pub fn mana_sources_in_view_for(
    view: &PlayerView,
    spell: ObjectId,
) -> (
    Vec<baylee_client_core::manaplan::Source>,
    Vec<(ObjectId, baylee_client_core::manaplan::Tap)>,
) {
    let (plain, restricted) = policy::remaining_sources_for(view, spell);
    let taps = restricted
        .iter()
        .map(|source| (source.id, source.tap))
        .collect();
    (spend::beside(&plain, restricted), taps)
}

/// The paid mana abilities the engine offers, as the planner reads them: a
/// filter land's, a Signet's. `mana_sources` carries them on its sources, and
/// this hands them to a planner with a reader of its own (the client's).
#[must_use]
pub fn mana_converters(
    view: &PlayerView,
    legal: &baylee_engine::choice::LegalActions,
) -> Vec<(ObjectId, baylee_client_core::manaplan::Converter)> {
    policy::converters(view, legal)
}

/// The life activating mana ability `index` of `id` costs the seat, damage
/// included (a painland's 1), as the seat's readers weigh it: a source the
/// seat's life could not survive is no source. `None` is a basic land's own
/// tap, which has no index.
#[must_use]
pub fn mana_ability_harm(view: &PlayerView, id: ObjectId, index: impl Into<Option<u32>>) -> i32 {
    policy::mana_ability_harm(view, id, index.into())
}

/// Whether `object` on the battlefield may match `filter`, a filter written on
/// `source` (an ability's cost: Ashnod's Altar's "Sacrifice a creature").
/// A filter the view cannot read counts as matching.
#[must_use]
pub fn battlefield_may_match(
    view: &PlayerView,
    filter: &baylee_cards_dsl::Filter,
    object: &baylee_view::PublicObject,
    source: ObjectId,
) -> bool {
    HeuristicAgent::new(AIProfile::default()).filter_matches(
        filter,
        view,
        object,
        baylee_cards_dsl::ZoneRef::Battlefield,
        Some(source),
    ) != Some(false)
}

/// Whether tapping `object` sets off a non-mana triggered ability on the
/// battlefield (City of Brass, Psychic Venom, Blight, Manabarbs, Lifetap).
#[must_use]
pub fn taps_set_off_a_trigger(view: &PlayerView, object: &baylee_view::PublicObject) -> bool {
    policy::taps_set_off_a_trigger(view, object)
}

/// Applies bonus mana from triggered mana abilities (CR 605.1b: Wild Growth,
/// Mana Flare, Vernal Bloom, Gauntlet of Might) when tapping `object`.
pub fn apply_triggered_mana_bonus(
    view: &PlayerView,
    object: &baylee_view::PublicObject,
    source: &mut baylee_client_core::manaplan::Source,
) {
    policy::apply_triggered_mana_bonus(view, object, source);
}

/// Plans mana taps for casting `spell` the way `way` says at `cost`, with
/// every restricted mana source and every restricted mana floating the
/// engine says may pay for that cast (CR 106.6; [`spend::plan_for`]), and
/// 2 life for a Phyrexian symbol the mana cannot pay while the seat has it
/// (CR 107.4f). A plan with several restricted taps is for a caller that
/// sends every tap and then casts, or casts first and pays in the window.
/// A counter-paid mana ability counts once per activation its counters pay
/// ([`spend::repeat_counter_sources`]). A land an ability on the board alone
/// pays for is kept as a scarce colour of the hand is ([`mana_sources`],
/// [`board_claims`]); the house never casts through here.
#[must_use]
pub fn plan_for_spell(
    cost: &baylee_core::mana::ManaCost,
    pool: &baylee_view::ManaPoolView,
    view: &PlayerView,
    legal: &baylee_engine::choice::LegalActions,
    spell: ObjectId,
    way: baylee_engine::choice::CastModeKind,
) -> Option<baylee_client_core::manaplan::Plan> {
    plan_for_spell_among(cost, pool, view, legal, spell, way, &|_| true)
}

/// [`plan_for_spell`] over only the permanents `admit` lets through: how the
/// Mana-AI's pick of permanents becomes taps ([`mana::Engine::decide`]). What
/// floats in the pool pays as before.
#[must_use]
pub fn plan_for_spell_among(
    cost: &baylee_core::mana::ManaCost,
    pool: &baylee_view::ManaPoolView,
    view: &PlayerView,
    legal: &baylee_engine::choice::LegalActions,
    spell: ObjectId,
    way: baylee_engine::choice::CastModeKind,
    admit: &dyn Fn(ObjectId) -> bool,
) -> Option<baylee_client_core::manaplan::Plan> {
    plan_for_spell_core(cost, pool, view, legal, spell, way, admit, false)
}

/// [`plan_for_spell_among`] for a seat that counts what convoke (CR 702.51a)
/// and improvise (CR 702.126a) pay beside its mana, as the engine does when
/// it asks which creatures and artifacts to tap: a creature of the spell's
/// colour pays one coloured symbol, any other creature or artifact one
/// generic. Those helpers are never in the plan, which is the taps of the
/// mana alone; the engine asks for them when the spell is cast. A spell
/// without either keyword is planned exactly as [`plan_for_spell_among`]
/// plans it: `None` here, for a caller that has asked it already.
///
/// Delve is not counted here: `cost` is already the price less what the
/// graveyard pays ([`less_delve`]).
#[must_use]
pub fn plan_for_spell_assisted(
    cost: &baylee_core::mana::ManaCost,
    pool: &baylee_view::ManaPoolView,
    view: &PlayerView,
    legal: &baylee_engine::choice::LegalActions,
    spell: ObjectId,
    way: baylee_engine::choice::CastModeKind,
    admit: &dyn Fn(ObjectId) -> bool,
) -> Option<baylee_client_core::manaplan::Plan> {
    plan_for_spell_core(cost, pool, view, legal, spell, way, admit, true)
}

#[allow(clippy::too_many_arguments)] // the public planners' arguments and the one switch
fn plan_for_spell_core(
    cost: &baylee_core::mana::ManaCost,
    pool: &baylee_view::ManaPoolView,
    view: &PlayerView,
    legal: &baylee_engine::choice::LegalActions,
    spell: ObjectId,
    way: baylee_engine::choice::CastModeKind,
    admit: &dyn Fn(ObjectId) -> bool,
    assisted: bool,
) -> Option<baylee_client_core::manaplan::Plan> {
    let (plan, shared) = plan_for_spell_help(cost, pool, view, legal, spell, way, admit, assisted)?;
    if !shared {
        return Some(plan);
    }
    // A permanent taps or is sacrificed once. The plan spends one for mana
    // (a sacrifice, a tap of another permanent) while the help counted the
    // same board for convoke or improvise, which the engine does not pay
    // twice: plan again with no help counted at all, the stricter reading.
    plan_for_spell_help(cost, pool, view, legal, spell, way, admit, false).map(|(plan, _)| plan)
}

/// [`plan_for_spell_core`] once: the plan, and whether it spends a permanent
/// for mana beside help that was counted off the same board.
#[allow(clippy::too_many_arguments)]
fn plan_for_spell_help(
    cost: &baylee_core::mana::ManaCost,
    pool: &baylee_view::ManaPoolView,
    view: &PlayerView,
    legal: &baylee_engine::choice::LegalActions,
    spell: ObjectId,
    way: baylee_engine::choice::CastModeKind,
    admit: &dyn Fn(ObjectId) -> bool,
    assisted: bool,
) -> Option<(baylee_client_core::manaplan::Plan, bool)> {
    // A spell with neither keyword has nothing for the helpers to pay, and
    // [`plan_for_spell_among`] is its planner.
    if assisted && !spell_face(view, spell, way).is_some_and(|face| face.convoke || face.improvise)
    {
        return None;
    }
    let mut plain = seat_mana_sources(view, legal);
    plain.retain(|source| admit(source.id));
    spend::repeat_counter_sources(view, &mut plain);
    // What convoke and improvise pay, as sources of the one mana each, and
    // the cost left for the mana to pay.
    let mut cost = *cost;
    let mut helpers: Vec<ObjectId> = Vec::new();
    let mut helped = false;
    if assisted
        && let Some(face) = spell_face(view, spell, way)
        && (face.convoke || face.improvise)
    {
        let caster = baylee_client_core::decision::resource_player(view);
        let assist = baylee_client_core::manaplan::Assist::read(view, caster, face, &plain);
        // `Assist::read` counts the graveyard for delve too, which the
        // caller's price has already taken off.
        let delved = if face.delve {
            view.graveyards
                .get(usize::from(caster.get()))
                .map_or(0, Vec::len)
        } else {
            0
        };
        let generic = assist
            .generic
            .saturating_sub(u32::try_from(delved).unwrap_or(u32::MAX));
        cost = cost.with_less_generic(generic.min(cost.generic_total()));
        helped = generic > 0 || !assist.convoke.is_empty();
        helpers.extend(assist.convoke.iter().map(|source| source.id));
        plain.extend(assist.convoke);
        // The colourless helpers and artifacts were counted as generic only;
        // they need not be named, the engine asks which to tap.
    }
    let cost = &cost;
    if let Some(x_colors) = spell_x_colors(view, spell, way) {
        plain.sort_by_key(|s| {
            let makes_x = s.colors.iter().chain(&s.bonus).any(|&c| {
                baylee_core::color::Color::ALL.into_iter().any(|col| {
                    x_colors.contains(col) && baylee_core::mana::ManaColor::from_color(col) == c
                })
            });
            (s.priced || s.dear.is_some(), makes_x)
        });
    }
    let mut restricted = policy::seat_restricted_sources(view, legal);
    restricted.retain(|source| admit(source.id));
    let spend = baylee_engine::choice::Spend::cast(spell, way);
    let life = view
        .seat(baylee_client_core::decision::resource_player(view))
        .map(|seat| seat.life.saturating_sub(1));
    let run = |plain_slice: &[baylee_client_core::manaplan::Source],
               restricted_slice: &[baylee_client_core::manaplan::Source]| {
        spend::plan_for(
            spend,
            cost,
            spend::Mana {
                pool,
                plain: plain_slice,
                restricted: restricted_slice,
            },
            legal,
            life,
            None,
        )
    };
    let plan_over = |plain: &[baylee_client_core::manaplan::Source]| {
        if let Some(guard) = spend::CostGuard::for_spell(view, spell, way) {
            guard.plan_with(view, plain, &restricted, run)
        } else {
            run(plain, &restricted)
        }
    };
    let mut plan = plan_over(&plain)?;
    // A convoking creature or an improvising artifact pays the spell as it
    // is cast and never a converter's cost: the converter is activated
    // before the cast, and the helper's step is not sent. A plan that has
    // both is planned again with no converter at all, the stricter reading
    // (a Signet fed by a creature whose `{1}` was then never paid).
    if converts(&plain, &plan) && plan.steps.iter().any(|step| helpers.contains(&step.source)) {
        plan = plan_over(&unconverted(&plain))?;
    }
    plan.steps.retain(|step| !helpers.contains(&step.source));
    let spends_a_permanent = plan.steps.iter().any(|step| {
        // A tap that asks for a permanent: one to sacrifice or to tap.
        matches!(
            step.tap,
            baylee_client_core::manaplan::Tap::Ability(index)
                if matches!(
                    activate::printed(view, step.source, index),
                    Some(
                        baylee_cards_dsl::AbilityDef::Activated { cost, .. }
                            | baylee_cards_dsl::AbilityDef::ActivatedConditional { cost, .. }
                    ) if cost
                        .parts
                        .iter()
                        .any(baylee_engine::choice::cost_part_needs_choice)
                )
        )
    });
    Some((plan, helped && spends_a_permanent))
}

/// Whether a step of `plan` activates a converter of `sources` (a Signet's
/// `{1}, {T}`), whose cost some other step's mana pays.
fn converts(
    sources: &[baylee_client_core::manaplan::Source],
    plan: &baylee_client_core::manaplan::Plan,
) -> bool {
    plan.steps.iter().any(|step| {
        sources.iter().any(|source| {
            source.id == step.source
                && source
                    .converter
                    .as_ref()
                    .is_some_and(|converter| converter.tap == step.tap)
        })
    })
}

/// `sources` with no converter: a permanent that makes mana only through one
/// is left out.
fn unconverted(
    sources: &[baylee_client_core::manaplan::Source],
) -> Vec<baylee_client_core::manaplan::Source> {
    sources
        .iter()
        .filter(|source| source.converter.is_none() || source.amount > 0)
        .cloned()
        .map(|mut source| {
            source.converter = None;
            source
        })
        .collect()
}

fn spell_face(
    view: &PlayerView,
    spell: ObjectId,
    way: baylee_engine::choice::CastModeKind,
) -> Option<&'static baylee_cards_dsl::FaceDef> {
    let card = baylee_client_core::decision::known_cards(view)
        .find(|c| c.id == spell)
        .map(|c| c.card)
        .or_else(|| view.object(spell).and_then(|o| o.card))?;
    let face_idx = match way {
        baylee_engine::choice::CastModeKind::Face(face)
        | baylee_engine::choice::CastModeKind::EscapeGranted { face, .. }
        | baylee_engine::choice::CastModeKind::LibraryTopLife { face, .. } => face,
        _ => usize::from(card.face),
    };
    baylee_cards::by_index(card.index)?.faces.get(face_idx)
}

fn spell_x_colors(
    view: &PlayerView,
    spell: ObjectId,
    way: baylee_engine::choice::CastModeKind,
) -> Option<baylee_core::color::ColorSet> {
    let face = spell_face(view, spell, way)?;
    face.x_mana_colors
        .or_else(|| face.x_mana_color.map(baylee_core::color::ColorSet::of))
}

/// Plans mana taps for activating an ability on `source` at `cost`: the
/// other sources first, `source` itself only where nothing else pays and
/// never when `taps_self` is true, with every restricted mana the engine
/// says may pay for an ability of `source` (CR 106.6; [`spend::plan_for`]).
/// Another permanent whose own tapping ability waits for mana is tapped
/// only where the rest cannot pay both ([`spend::plan_keeping`]: the second
/// Rishadan Port), and a counter-paid mana ability counts once per
/// activation its counters pay ([`spend::repeat_counter_sources`]).
#[must_use]
pub fn plan_for_activation(
    cost: &baylee_core::mana::ManaCost,
    pool: &baylee_view::ManaPoolView,
    view: &PlayerView,
    legal: &baylee_engine::choice::LegalActions,
    source: ObjectId,
    taps_self: bool,
) -> Option<baylee_client_core::manaplan::Plan> {
    let mut pool = *pool;
    pool.spending = view
        .object(source)
        .map_or(pool.spending, |o| o.ability_mana_spending);
    let spend = baylee_engine::choice::Spend::Activate(source);
    let mut all = policy::sources(view, legal);
    spend::repeat_counter_sources(view, &mut all);
    let others: Vec<baylee_client_core::manaplan::Source> =
        all.iter().filter(|s| s.id != source).cloned().collect();
    let restricted = policy::restricted_sources(view, legal);
    let mana = |plain| spend::Mana {
        pool: &pool,
        plain,
        restricted: &restricted,
    };
    let keep = spend::keepers(view, legal, Some(source));
    spend::plan_keeping(spend, cost, mana(&others), legal, None, Some(source), &keep).or_else(
        || {
            if taps_self {
                return None;
            }
            spend::plan_keeping(spend, cost, mana(&all), legal, None, None, &keep)
        },
    )
}

/// Seat-facing activation mana planner that includes lethal pain-land taps
/// behind painless alternatives while leaving [`HeuristicAgent`] generation
/// pins untouched.
#[must_use]
pub fn seat_plan_for_activation(
    cost: &baylee_core::mana::ManaCost,
    pool: &baylee_view::ManaPoolView,
    view: &PlayerView,
    legal: &baylee_engine::choice::LegalActions,
    source: ObjectId,
    taps_self: bool,
) -> Option<baylee_client_core::manaplan::Plan> {
    seat_plan_for_activation_inner(cost, pool, view, legal, source, None, taps_self)
}

/// [`seat_plan_for_activation`] with `ability_index` so permanent-consuming
/// or permanent-tapping non-mana costs on the ability (e.g. sacrificing an
/// artifact) are preserved by the mana plan (CR 602.2b).
#[must_use]
pub fn seat_plan_for_ability(
    cost: &baylee_core::mana::ManaCost,
    pool: &baylee_view::ManaPoolView,
    view: &PlayerView,
    legal: &baylee_engine::choice::LegalActions,
    source: ObjectId,
    ability_index: u32,
    taps_self: bool,
) -> Option<baylee_client_core::manaplan::Plan> {
    seat_plan_for_activation_inner(
        cost,
        pool,
        view,
        legal,
        source,
        Some(ability_index),
        taps_self,
    )
}

fn seat_plan_for_activation_inner(
    cost: &baylee_core::mana::ManaCost,
    pool: &baylee_view::ManaPoolView,
    view: &PlayerView,
    legal: &baylee_engine::choice::LegalActions,
    source: ObjectId,
    ability_index: Option<u32>,
    taps_self: bool,
) -> Option<baylee_client_core::manaplan::Plan> {
    let mut pool = *pool;
    pool.spending = view
        .object(source)
        .map_or(pool.spending, |o| o.ability_mana_spending);
    let spend = baylee_engine::choice::Spend::Activate(source);
    let mut all = policy::seat_sources_keeping(view, legal, &[]);
    spend::repeat_counter_sources(view, &mut all);
    let restricted = policy::seat_restricted_sources(view, legal);
    let keep = spend::keepers(view, legal, Some(source));
    let run = |all_slice: &[baylee_client_core::manaplan::Source],
               restricted_slice: &[baylee_client_core::manaplan::Source]| {
        let others: Vec<baylee_client_core::manaplan::Source> = all_slice
            .iter()
            .filter(|s| s.id != source)
            .cloned()
            .collect();
        let mana = |plain| spend::Mana {
            pool: &pool,
            plain,
            restricted: restricted_slice,
        };
        spend::plan_keeping(spend, cost, mana(&others), legal, None, Some(source), &keep).or_else(
            || {
                if taps_self {
                    return None;
                }
                spend::plan_keeping(spend, cost, mana(all_slice), legal, None, None, &keep)
            },
        )
    };
    if let Some(index) = ability_index
        && let Some(guard) = spend::CostGuard::for_ability(view, source, index)
    {
        guard.plan_with(view, &all, &restricted, run)
    } else {
        run(&all, &restricted)
    }
}

/// Every card of `legal.unpaid_suspend` whose suspend cost the seat's
/// untapped sources pay, with that cost and the taps (CR 116.2f, 702.62a).
/// Suspend is a special action and no spell, so the cost is planned as an
/// activation's is ([`plan_for_activation`] of the card): mana that may be
/// spent only on spells never pays it. None while a payment is owed, and
/// none whose plan taps nothing: that card's mana already floats, and the
/// engine offers it in `suspendable` instead.
///
/// The one reading of the hint for the language-model seat's reach and
/// `BayleeAI`'s menu; the client plans the same hint with its own sources.
#[must_use]
pub fn suspend_plans(
    view: &PlayerView,
    legal: &baylee_engine::choice::LegalActions,
) -> Vec<(
    ObjectId,
    baylee_core::mana::ManaCost,
    baylee_client_core::manaplan::Plan,
)> {
    if view.owed.is_some()
        || legal.unpaid_suspend.is_empty()
        || !spend::has_mana_to_plan(view, legal)
    {
        return Vec::new();
    }
    let Some(pool) = view
        .seat(baylee_client_core::decision::resource_player(view))
        .map(|seat| seat.mana_pool)
    else {
        return Vec::new();
    };
    legal
        .unpaid_suspend
        .iter()
        .filter(|(card, _)| !legal.suspendable.contains(card))
        .filter_map(|&(card, cost)| {
            let plan = plan_for_activation(&cost, &pool, view, legal, card, false)
                .filter(|plan| !plan.steps.is_empty())?;
            Some((card, cost, plan))
        })
        .collect()
}

/// What casting `id` (`card`) under `mode` costs, from the `cost` the caller
/// read — printed, flashback or alternative, a commander's tax included: the
/// engine's published increases added, coloured ones as pips
/// (`Modifier::SpellsCostMoreMana`, Derelor's `{B}`), and then its published
/// reductions (Goblin Warchief, affinity) taken off the generic part
/// (CR 601.2f, 118.7a).
///
/// Every planner prices a cast through here — the house, the seat's reach
/// and the client's — so the price they tap for is the price the engine
/// charges. `card` is `None` where the caller cannot name the card, which
/// loses only the colour of a coloured increase.
#[must_use]
pub fn spell_price(
    view: &PlayerView,
    id: ObjectId,
    card: Option<baylee_view::CardIdentity>,
    legal: &baylee_engine::choice::LegalActions,
    mode: baylee_engine::choice::CastModeKind,
    cost: baylee_core::mana::ManaCost,
) -> baylee_core::mana::ManaCost {
    policy::spell_price(view, id, card, legal, mode, cost)
}

/// Mandatory additional mana owed when `card`'s `behold_or_pay` or
/// `CostPart::Either` has no non-mana branch payable on `view` (CR 118.8,
/// 119.4).
#[must_use]
pub fn spell_mandatory_mana_floor(
    view: &PlayerView,
    id: ObjectId,
    card: baylee_view::CardIdentity,
) -> baylee_core::mana::ManaCost {
    baylee_cards::by_index(card.index)
        .and_then(|def| def.faces.get(usize::from(card.face)).or(def.faces.first()))
        .map_or(baylee_core::mana::ManaCost::ZERO, |face| {
            policy::mandatory_mana_floor(view, id, face)
        })
}

/// `cost` less what the graveyard pays, where `card` has delve (CR 702.66a).
/// Apart from [`spell_price`] because that price is `LegalActions`', and delve
/// is read off the card and the view.
#[must_use]
pub fn less_delve(
    view: &PlayerView,
    id: ObjectId,
    card: baylee_view::CardIdentity,
    cost: baylee_core::mana::ManaCost,
) -> baylee_core::mana::ManaCost {
    let delve = baylee_cards::by_index(card.index)
        .and_then(|def| def.faces.get(usize::from(card.face)).or(def.faces.first()))
        .is_some_and(|face| face.delve);
    if delve {
        policy::less_delve(view, id, cost)
    } else {
        cost
    }
}

/// Whether `id` (`card`) is worth tapping lands for right now: the engine
/// would cast it once paid (`LegalActions::castable_once_paid`, which is
/// where its mandatory targets are answered: Terror, Fear, Counterspell,
/// CR 601.2c), and the timing conditions (`Siren's Call`) and mandatory
/// additional costs (`Bone Splinters`) the view can read allow it.
#[must_use]
pub fn spell_can_be_cast_now(
    view: &PlayerView,
    legal: &baylee_engine::choice::LegalActions,
    id: ObjectId,
    card: baylee_view::CardIdentity,
) -> bool {
    policy::spell_can_be_cast_now(view, legal, id, card)
}

/// Whether an offered activation can do nothing but make mana: a mana
/// ability (CR 605.1a) whose price is its tap alone, or a mana ability a
/// permanent is granted, which costs its tap by construction. A mana ability
/// with mana in its price (Nykthos, Shrine to Nyx: `{2}, {T}`) is a choice
/// to spend mana and is offered: no list of plain taps ever reaches it.
///
/// The engine offers every mana ability at every priority (CR 605.3a), so
/// an offer of nothing else reads as something to do and is not: mana made
/// with nothing to spend it on empties as the step ends (CR 500.5). A mana
/// ability with a price beyond the tap (a sacrifice, life, a discard) is not
/// one of these, because selling a creature for mana in answer to a removal
/// spell is a decision. Read by the same lookup the agent activates with
/// (the object's printed list, a copy's by what it copies).
#[must_use]
pub fn only_makes_mana(view: &PlayerView, object: ObjectId, index: u32) -> bool {
    if let Some(slot) = baylee_engine::choice::granted_slot(index)
        && view
            .object(object)
            .and_then(|object| object.granted_mana_for(slot))
            .is_some()
    {
        return true;
    }
    match activate::printed(view, object, index) {
        Some(
            baylee_cards_dsl::AbilityDef::Activated {
                cost,
                effects,
                mana_ability: true,
                ..
            }
            | baylee_cards_dsl::AbilityDef::ActivatedConditional {
                cost,
                effects,
                mana_ability: true,
                ..
            },
        ) => {
            !policy::priced(cost)
                && cost.mana == baylee_core::mana::ManaCost::ZERO
                && effects_only_make_mana(effects)
        }
        Some(baylee_cards_dsl::AbilityDef::ModalActivated {
            cost,
            modes,
            mana_ability: true,
            ..
        }) => {
            !policy::priced(cost)
                && cost.mana == baylee_core::mana::ManaCost::ZERO
                && modes.iter().all(|m| effects_only_make_mana(m.effects))
        }
        _ => false,
    }
}

/// Whether `effects` do nothing beneficial beyond adding mana (allowing pure
/// self-drawback riders such as painland self-damage or depletion counters,
/// while rejecting life gain, card draw, scry, or beneficial counters).
fn effects_only_make_mana(effects: &[baylee_cards_dsl::Effect]) -> bool {
    use baylee_cards_dsl::{Effect, PlayerRel, TargetSpec};
    effects.iter().all(|effect| match effect {
        Effect::AddMana { .. }
        | Effect::AddCombatMana { .. }
        | Effect::Firebend(_)
        | Effect::AddManaUnlessAnyPlayerPays { .. }
        | Effect::AddManaFor {
            who: PlayerRel::You,
            ..
        }
        | Effect::AddManaAmountFor {
            who: PlayerRel::You,
            ..
        }
        | Effect::AddManaLikeEvent { .. }
        | Effect::ManaForColorsAmong(_)
        | Effect::DealDamage {
            target: TargetSpec::Player(PlayerRel::You),
            ..
        }
        | Effect::LoseLife {
            target: PlayerRel::You,
            ..
        }
        | Effect::GainLifeFor {
            who: PlayerRel::Opponent | PlayerRel::EachOpponent,
            ..
        }
        | Effect::Poison {
            who: PlayerRel::You,
            ..
        }
        | Effect::CreateContinuousEffect {
            modifier: baylee_cards_dsl::Modifier::DoesNotUntap,
            ..
        }
        | Effect::ReturnSelfDuringNextUntap => true,
        Effect::AddCounter { kind, .. } => *kind == baylee_cards_dsl::counters::DEPLETION,
        Effect::IfNoCountersOnSelf { then, .. } => {
            then.iter().all(|e| matches!(e, Effect::SacrificeSelf))
        }
        Effect::IfCondition {
            then, otherwise, ..
        } => effects_only_make_mana(then) && effects_only_make_mana(otherwise),
        _ => false,
    })
}

/// Whether ability `index` of `source` is a mana ability (CR 605.1a), as its
/// card or its grant says; `false` where the view cannot say.
#[must_use]
pub fn is_mana_ability(view: &PlayerView, source: ObjectId, index: u32) -> bool {
    use baylee_cards_dsl::AbilityDef;
    if let Some(slot) = baylee_engine::choice::granted_slot(index) {
        return view
            .object(source)
            .and_then(|object| object.grant(slot))
            .is_some_and(|grant| grant.mana_ability);
    }
    matches!(
        activate::printed(view, source, index),
        Some(
            AbilityDef::Activated {
                mana_ability: true,
                ..
            } | AbilityDef::ActivatedConditional {
                mana_ability: true,
                ..
            } | AbilityDef::ModalActivated {
                mana_ability: true,
                ..
            }
        )
    )
}

/// Whether ability `index` of `source` taps `source` as part of its cost,
/// whose mana then pays none of it. A granted ability's cost is on no card
/// it has, so the view says ([`baylee_view::GrantSource::taps`]).
#[must_use]
pub fn ability_taps_its_source(view: &PlayerView, source: ObjectId, index: u32) -> bool {
    use baylee_cards_dsl::AbilityDef;
    if let Some(slot) = baylee_engine::choice::granted_slot(index) {
        return view
            .object(source)
            .and_then(|object| object.grant(slot))
            .is_some_and(|grant| grant.taps);
    }
    match activate::printed(view, source, index) {
        Some(
            AbilityDef::Activated { cost, .. }
            | AbilityDef::ActivatedConditional { cost, .. }
            | AbilityDef::ModalActivated { cost, .. }
            | AbilityDef::Unearth { cost },
        ) => cost.parts.iter().any(|part| {
            matches!(
                part,
                baylee_cards_dsl::CostPart::TapSelf
                    | baylee_cards_dsl::CostPart::UntapSelf
                    | baylee_cards_dsl::CostPart::ExertSelf
                    | baylee_cards_dsl::CostPart::SacrificeSelf
                    | baylee_cards_dsl::CostPart::ExileSelf
                    | baylee_cards_dsl::CostPart::PutSelfOnLibraryBottom
                    | baylee_cards_dsl::CostPart::ReturnSelfToHand
                    | baylee_cards_dsl::CostPart::RevealChosenPlayer
            )
        }),
        Some(AbilityDef::Encore { .. }) => true,
        _ => false,
    }
}

/// The player who must answer a pending choice.
#[must_use]
pub fn pending_player(pending: &Pending) -> Option<PlayerId> {
    match pending {
        Pending::ChooseManaAbility { player, .. }
        | Pending::Mulligan { player, .. }
        | Pending::MulliganBottom { player, .. }
        | Pending::Priority { player, .. }
        | Pending::ChooseAttackers { player, .. }
        | Pending::ChooseBlockers { player, .. }
        | Pending::DiscardChoice { player, .. }
        | Pending::LegendChoice { player, .. }
        | Pending::ChooseCards { player, .. }
        | Pending::ChooseTargets { player, .. }
        | Pending::ChooseSubtype { player, .. }
        | Pending::ChooseCardType { player, .. }
        | Pending::ChooseCounterKind { player, .. }
        | Pending::ChooseCardName { player, .. }
        | Pending::ChooseColor { player, .. }
        | Pending::ChooseDamageSource { player, .. }
        | Pending::ChooseDamageEffect { player, .. }
        | Pending::AllocatePrevention { player, .. }
        | Pending::ChooseNumber { player, .. }
        | Pending::ChoosePlayer { player, .. }
        | Pending::ChooseCastMode { player, .. }
        | Pending::ChoosePile { player, .. }
        | Pending::Arrange { player, .. }
        | Pending::YesNo { player, .. } => Some(*player),
        Pending::GameOver(_) => None,
    }
}

fn enlist_choice(view: &PlayerView, options: &[ObjectId]) -> Vec<ObjectId> {
    let has_payoff = view.battlefield_of(view.seat).any(|o| {
        activate::printed_list(o).iter().any(|ab| {
            matches!(
                ab,
                baylee_cards_dsl::AbilityDef::Triggered {
                    trigger: baylee_cards_dsl::Trigger::Enlisted(_),
                    ..
                } | baylee_cards_dsl::AbilityDef::ModalTriggered {
                    trigger: baylee_cards_dsl::Trigger::Enlisted(_),
                    ..
                }
            )
        })
    });
    let best = options
        .iter()
        .copied()
        .filter_map(|id| {
            let o = view.object(id)?;
            Some((id, o.power.unwrap_or(0), o.mana_value))
        })
        .max_by_key(|&(_, power, mv)| (power, std::cmp::Reverse(mv)));
    match best {
        Some((id, power, _)) if power > 0 || has_payoff => vec![id],
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests;
