//! A mana run: the taps of a plan, sent one by one, and then the cast or
//! activation they pay for; with the plans a click works out.

#[allow(clippy::wildcard_imports)] // the crate root's own vocabulary
use super::*;

/// Tapping permanents for mana, one action at a time.
///
/// The plan is decided in one go (`manaplan::plan`) and then spent one step
/// per engine round trip, because that is how the engine works: every
/// activation is an action, and each one comes back as a fresh `Pending` with
/// a fresh `LegalActions`. That round trip is also the safety property — each
/// step is re-checked against what the engine is offering *now*, so a plan
/// that has gone stale stops instead of guessing.
///
/// Usually the mana is *for* something and [`RunEnd`] says what. It is not
/// always: [`RunEnd::Float`] is a run of one tap made because the player
/// asked for that mana and nothing else, which is what a mana bubble sends.
#[derive(Debug)]
pub struct ManaRun {
    /// Taps still to make.
    pub(super) steps: std::collections::VecDeque<baylee_client_core::manaplan::Step>,
    /// The colour to answer with while an ability is asking for one.
    asking: Option<baylee_core::mana::ManaColor>,
    /// The colour for the same ability's second question, when it asks two.
    asking_next: Option<baylee_core::mana::ManaColor>,
    /// Whether the tap just sent is one whose cost asks the player something
    /// (a creature to sacrifice, a permanent to tap): the run waits for the
    /// answer rather than ending, and goes on when priority returns.
    asked: bool,
    /// The card all of this is for — the spell being paid for, or, under
    /// [`RunEnd::Float`], the permanent whose own mana was asked for.
    card: ObjectId,
    /// What the mana is spent on once every tap is made.
    then: RunEnd,
    /// Set for a cast made before its mana (CR 601.2g): the card was
    /// `LegalActions::payable`, so the cast is sent first, its own questions
    /// are answered as they come, and the plan is worked out against the
    /// payment window it opens (`PlayerView::owed`). Its mana's triggers
    /// then wait until the spell is cast (CR 601.2i). `None` for a run that
    /// taps first.
    cast_first: Option<CastFirst>,
    /// The draft the player said Pay to before a cast-first cast was sent,
    /// carried to the window the cast opens (`Duel::take_confirmed`).
    carried: Option<Confirmed>,
    /// The plan the cast was armed with, handed to the payment window the
    /// cast opens (`Duel::carried_plan`, #614).
    plan: Option<baylee_client_core::manaplan::Plan>,
    /// How the player pays the deed's Phyrexian symbols, if it has any: the
    /// deed goes out only where the engine will settle them so
    /// ([`phyrexian::settle`]).
    settled: Option<phyrexian::Settled>,
}

/// A payment's draft as the player confirmed it: what it would tap and what
/// the player struck. Read off the duel before the armed deed is taken
/// (`Duel::confirmed_draft`), because the draft belongs to that deed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Confirmed {
    /// The taps the player chose, in the order chosen.
    pub chosen: Vec<baylee_client_core::manaplan::Step>,
    /// The suggestion's taps the player saw beside them.
    pub suggested: Vec<baylee_client_core::manaplan::Step>,
    /// The sources the player struck from the payment.
    pub struck: Vec<ObjectId>,
    /// Whether the player touched the draft at all. An untouched one is the
    /// plan the deed was armed with, and is paid as it always was.
    pub edited: bool,
    /// The price the draft was made for.
    pub cost: baylee_core::mana::ManaCost,
    /// The suggestion as the player saw it before touching the draft
    /// ([`Duel::first_suggestion`]): the window the cast opens keeps it as
    /// its own.
    pub first: Vec<baylee_client_core::manaplan::Step>,
}

impl Confirmed {
    /// The taps as one plan: the chosen ones, then the suggestion's.
    #[must_use]
    pub fn plan(&self) -> baylee_client_core::manaplan::Plan {
        baylee_client_core::manaplan::Plan {
            steps: self.chosen.iter().chain(&self.suggested).copied().collect(),
            cost: self.cost,
        }
    }
}

/// Where a cast-first run stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum CastFirst {
    /// The cast is still to be sent.
    Unsent,
    /// The cast was sent; the run waits for its payment window.
    Sent,
}

impl ManaRun {
    /// Starts a run for `card`.
    #[must_use]
    pub fn new(plan: baylee_client_core::manaplan::Plan, card: ObjectId, then: RunEnd) -> Self {
        Self {
            steps: plan.steps.into(),
            asking: None,
            asking_next: None,
            asked: false,
            card,
            then,
            cast_first: None,
            carried: None,
            plan: None,
            settled: None,
        }
    }

    /// Starts a run that casts `card` first and pays for it in the window
    /// the cast opens (CR 601.2g), for a card in `LegalActions::payable`,
    /// with the draft the player confirmed, if there was one.
    #[must_use]
    pub fn cast_first(card: ObjectId, carried: Option<Confirmed>) -> Self {
        Self {
            steps: std::collections::VecDeque::new(),
            asking: None,
            asking_next: None,
            asked: false,
            card,
            then: RunEnd::Cast,
            cast_first: Some(CastFirst::Unsent),
            carried,
            plan: None,
            settled: None,
        }
    }

    /// The plan the cast was armed with, for the payment window it opens to
    /// suggest while the player leaves the draft alone (#614).
    #[must_use]
    pub fn carrying(mut self, plan: baylee_client_core::manaplan::Plan) -> Self {
        self.plan = Some(plan);
        self
    }

    /// Has the run pay the deed's Phyrexian symbols as the player settled
    /// them.
    #[must_use]
    pub const fn settling(mut self, settled: phyrexian::Settled) -> Self {
        self.settled = Some(settled);
        self
    }

    /// Rewrites every tap still to make that `to` names another action for,
    /// and the ability the run is for with it: a granted ability whose
    /// grantor left while an equal grant stays.
    pub(super) fn retap(
        &mut self,
        to: &impl Fn(
            ObjectId,
            baylee_client_core::manaplan::Tap,
        ) -> Option<baylee_client_core::manaplan::Tap>,
    ) {
        use baylee_client_core::manaplan::Tap;
        let carried = self
            .carried
            .iter_mut()
            .flat_map(|carried| carried.chosen.iter_mut().chain(&mut carried.suggested));
        let plan = self.plan.iter_mut().flat_map(|plan| &mut plan.steps);
        for step in self.steps.iter_mut().chain(carried).chain(plan) {
            if let Some(tap) = to(step.source, step.tap) {
                step.tap = tap;
            }
        }
        if let RunEnd::Ability(index) = self.then
            && let Some(Tap::Ability(now)) = to(self.card, Tap::Ability(index))
        {
            self.then = RunEnd::Ability(now);
        }
    }

    /// The action a completed plan is paying for.
    #[cfg(test)]
    #[must_use]
    pub const fn then(&self) -> RunEnd {
        self.then
    }

    /// The spell being paid for — the HUD says so while it happens.
    #[must_use]
    pub const fn card(&self) -> ObjectId {
        self.card
    }

    /// The spell a cast-first run has sent and is answering the questions
    /// of before it pays (CR 601.2c–g): the decision sheet says the cast and
    /// the question in one sentence, and that the mana comes after.
    #[must_use]
    pub fn casting_first(&self) -> Option<ObjectId> {
        (self.cast_first == Some(CastFirst::Sent)).then_some(self.card)
    }

    /// The same run once its cast has been sent, for a test that stands in
    /// that moment.
    #[cfg(test)]
    #[must_use]
    pub const fn sent(mut self) -> Self {
        self.cast_first = Some(CastFirst::Sent);
        self
    }
}

/// Spends a mana plan, one action per frame the engine asks us something.
///
/// Aborting is a first-class outcome and not an error path: anything the
/// engine offers that is not the next step of the plan ends the run and hands
/// the player back their turn, with whatever was already tapped left tapped.
/// That is the honest failure — mana in the pool is a thing the player can
/// see and spend — and it is much better than the alternative of pushing an
/// action the engine will refuse.
///
/// Asked before the duel is borrowed: `&mut duel` through the `ResMut` is a
/// write, and with no run under way this would mark the duel changed on
/// every frame.
pub(super) fn run_mana_plan(mut duel: ResMut<Duel>) {
    if duel.mana_run.is_some() {
        advance_mana_run(&mut duel);
    }
}

/// One step of a run, against whatever the engine is asking right now.
///
/// The system above is the wiring; this is the decision, and it is `pub` so a
/// test can drive a whole run against a real `LocalHost` the way the frame
/// loop does — press, send, take the answer, press again. A run asserted on
/// through its `ManaRun` alone would prove the plan and not the spending, and
/// spending is where every one of this function's failure modes lives.
#[allow(clippy::too_many_lines)] // one arm per question the engine may ask mid-run
pub fn advance_mana_run(duel: &mut Duel) {
    if duel.mana_run.is_none() {
        return;
    }
    // Between sending and the next snapshot there is nothing to decide; the
    // run is not stale, it is simply waiting.
    let Some(interaction) = duel.interaction.as_ref() else {
        return;
    };
    // The player this seat taps and casts for: itself, or the player it
    // controls (CR 724.5a), whose priority the run is spent in.
    let seat = duel.actor().unwrap_or(PlayerId::new(0));
    let pending = interaction.pending().clone();
    if let Some(phase) = duel.mana_run.as_ref().and_then(|r| r.cast_first)
        && advance_cast_first(duel, phase, &pending, seat)
    {
        return;
    }
    let mut action = None;
    let mut finished = false;
    let mut abort = None;

    match &pending {
        Pending::ChooseColor { player, options } if *player == seat => {
            let asked = duel.mana_run.as_ref().and_then(|r| r.asking);
            match asked.filter(|c| options.contains(c)) {
                Some(color) => {
                    action = Some(PlayerAction::ChooseColor(color));
                    if let Some(run) = duel.mana_run.as_mut() {
                        run.asking = run.asking_next.take();
                    }
                }
                None => abort = Some(Phrase::PlanColourGone),
            }
        }
        Pending::Priority { player, legal } if *player == seat => {
            let step = duel.mana_run.as_mut().and_then(|r| r.steps.pop_front());
            let asks = step.as_ref().is_some_and(|step| {
                crate::manasources::plan_asks(
                    duel.view.as_ref(),
                    &baylee_client_core::manaplan::Plan {
                        steps: vec![*step],
                        ..Default::default()
                    },
                )
            });
            if let Some(run) = duel.mana_run.as_mut() {
                run.asked = false;
            }
            if let Some(step) = step {
                action = tap_action(&step, legal);
                if action.is_none() {
                    abort = Some(Phrase::PlanLandGone);
                } else if let Some(run) = duel.mana_run.as_mut() {
                    run.asking = step.color;
                    run.asking_next = step.second;
                    run.asked = asks;
                }
            } else {
                // Every tap is made; the mana is floating and the engine is
                // offering the thing it was floated for. Which list to look
                // in was decided when the run was armed, not here — a card
                // that is castable *and* suspendable is two different deeds
                // and neither is undoable.
                let run = duel.mana_run.as_ref().map(|r| (r.card, r.then));
                let settled = duel.mana_run.as_ref().and_then(|r| r.settled);
                match run {
                    // A Phyrexian symbol whose mana did not come up would be
                    // taken from the life total without a question.
                    Some((object, then))
                        if settled.is_some_and(|settled| {
                            phyrexian::offered(legal, object, then)
                                && !phyrexian::settle(duel, legal, object, then, settled)
                        }) =>
                    {
                        abort = Some(Phrase::PhyrexianUnclear);
                    }
                    Some((source, RunEnd::Ability(ability_index))) => {
                        if legal.abilities.contains(&(source, ability_index)) {
                            action = Some(PlayerAction::ActivateAbility {
                                source,
                                ability_index,
                            });
                        } else {
                            abort = Some(Phrase::DeedWithdrawn);
                        }
                    }
                    Some((card, RunEnd::Cast)) if legal.castable.contains(&card) => {
                        action = Some(PlayerAction::CastSpell { card });
                    }
                    Some((card, RunEnd::Suspend)) if legal.suspendable.contains(&card) => {
                        action = Some(PlayerAction::Suspend { card });
                    }
                    Some((card, RunEnd::Foretell)) if legal.foretellable.contains(&card) => {
                        action = Some(PlayerAction::Foretell { card });
                    }
                    // Nothing is owed at the end of a pour, and there is
                    // nothing to check either: the mana is in the pool, which
                    // is a thing the player can see and spend.
                    Some((_, RunEnd::Float)) => {}
                    Some((_, RunEnd::Cast)) => {
                        abort = Some(Phrase::PlanSpellRefused);
                    }
                    Some((_, RunEnd::Suspend)) => {
                        abort = Some(Phrase::PlanSuspendRefused);
                    }
                    Some((_, RunEnd::Foretell)) => {
                        abort = Some(Phrase::PlanForetellRefused);
                    }
                    None => abort = Some(Phrase::PlanCardGone),
                }
                finished = true;
            }
        }
        // The question the tap just sent asks: which creature to sacrifice,
        // which permanent to tap. It is the player's; the run waits and goes
        // on from the priority that follows the answer.
        Pending::ChooseCards { player, .. } | Pending::ChooseTargets { player, .. }
            if *player == seat && duel.mana_run.as_ref().is_some_and(|r| r.asked) => {}
        // And what that answer set off: a creature sacrificed for mana dies,
        // and another player's trigger on its death (their Blood Artist) asks
        // that player for its target before this seat has priority again.
        // Not the game moving on: the run goes on from the priority after it.
        other
            if !matches!(other, Pending::Priority { .. })
                && other.asked().is_some_and(|asked| asked != seat)
                && duel.mana_run.as_ref().is_some_and(|r| r.asked) => {}
        // Mana abilities do not use the stack, so priority never leaves the
        // seat in the middle of a plan. Anything else means the game moved on
        // without us and the plan is void.
        _ => abort = Some(Phrase::PlanQuestionChanged),
    }

    if let Some(reason) = abort {
        duel.last_error = Some(Refusal::Said(reason));
        duel.mana_run = None;
        return;
    }
    if finished {
        duel.mana_run = None;
    }
    if let Some(action) = action
        && !duel.submit(action)
    {
        duel.mana_run = None;
    }
}

/// The cast-first half of a run (CR 601.2g); returns whether it handled this
/// question.
///
/// The cast goes out on this seat's priority. Every question after it that
/// is not the window is the cast's own (its mode, X, targets) and is the
/// player's to answer: the run waits. When the window opens, the press that
/// said Pay to the armed card's draft is the Go for what that draft lit,
/// corrected or not ([`Confirmed`], [`Duel::take_confirmed`]), staged and
/// sent as one `PlayerAction::PayWindow` where it pays the window
/// ([`Duel::pays_what_was_shown`]). A window that owes more than that gets
/// its own plan, lit, and stays open for the player's Pay: the Go was never
/// for taps nobody saw. A plan the engine refuses comes back as one
/// sentence with the window and the staging standing, and a window nothing
/// plans stays open for the player — never passed on their behalf, which
/// would reverse the cast in silence. A priority that is not a window means
/// the cast is over: on the stack, or reversed.
fn advance_cast_first(
    duel: &mut Duel,
    phase: CastFirst,
    pending: &Pending,
    seat: PlayerId,
) -> bool {
    let Some(card) = duel.mana_run.as_ref().map(|r| r.card) else {
        return true;
    };
    let Pending::Priority { player, legal } = pending else {
        // The cast's own questions, answered by the player (or the cast
        // chooser's answer, `take_the_chosen_cast_mode`).
        if phase == CastFirst::Unsent {
            duel.last_error = Some(Refusal::Said(Phrase::PlanQuestionChanged));
            duel.mana_run = None;
        }
        return true;
    };
    if *player != seat {
        return true;
    }
    if phase == CastFirst::Unsent {
        let settled = duel.mana_run.as_ref().and_then(|r| r.settled);
        if settled
            .is_some_and(|settled| !phyrexian::settle(duel, legal, card, RunEnd::Cast, settled))
        {
            duel.last_error = Some(Refusal::Said(Phrase::PhyrexianUnclear));
            duel.mana_run = None;
        } else if legal.castable.contains(&card) || legal.payable.contains(&card) {
            if let Some(run) = duel.mana_run.as_mut() {
                run.cast_first = Some(CastFirst::Sent);
            }
            if !duel.submit(PlayerAction::CastSpell { card }) {
                duel.mana_run = None;
            }
        } else {
            duel.last_error = Some(Refusal::Said(Phrase::DeedWithdrawn));
            duel.mana_run = None;
        }
        return true;
    }
    if !duel.paying() {
        let cast = duel
            .view
            .as_ref()
            .is_some_and(|v| v.stack.iter().any(|o| o.id == card));
        duel.mana_run = None;
        if !cast {
            duel.last_error = Some(Refusal::Said(Phrase::PlanSpellRefused));
        }
        return true;
    }
    let (carried, plan) = duel
        .mana_run
        .take()
        .map_or((None, None), |run| (run.carried, run.plan));
    // The window's untouched draft suggests the plan the cast was armed with,
    // not the heuristic's own (#614).
    duel.carried_plan = plan;
    duel.refresh_owed_plan();
    // The taps the player corrected before the cast are this window's
    // draft: what they chose, then what they saw suggested beside it while
    // the window still owes anything, then the window's own suggestion for
    // the rest, lit for their Pay — never a source they struck. What the
    // client suggested before they touched it is this payment's first
    // suggestion; an untouched draft keeps the armed plan.
    if let Some(carried) = carried.filter(|c| c.edited) {
        duel.take_confirmed(&carried);
        duel.carry_first_suggestion(&carried.first);
    }
    // The press that said Pay paid what was lit then, and nothing else: the
    // corrected draft, or the armed plan (all of it at the same price, its
    // first taps at a lower one). A window that owes more than that (an X
    // announced after the click, a kicker said yes to) gets a new plan, the
    // taps the player saw and the rest beside them; it is lit and waits for
    // their Pay. Before, the window planned anew and sent it in the same
    // breath, so other lands were tapped than the ones the click had lit.
    if duel.pays_what_was_shown() {
        if !duel.staged_covers() {
            duel.stage_owed_plan();
        }
        duel.send_payment();
    } else if duel
        .owed_plan
        .as_ref()
        .is_none_or(baylee_client_core::manaplan::Plan::is_empty)
    {
        duel.last_error = Some(Refusal::Said(Phrase::CardCostsUnavailable));
    }
    true
}

use baylee_client_core::paystage::tap_action;

/// Answers the engine's `ChooseCastMode` with the way the player already
/// chose, when they chose one.
///
/// Asked before the duel is borrowed, as [`run_mana_plan`] is.
pub(super) fn answer_the_chosen_cast_mode(mut duel: ResMut<Duel>) {
    if duel.cast_answer.is_some() {
        take_the_chosen_cast_mode(&mut duel);
    }
}

/// The decision behind that system, `pub` for the same reason
/// [`advance_mana_run`] is: a test drives the whole cast through the same
/// door the frame loop does.
///
/// It is the far end of [`CastMenu`]. The player answered this client's
/// question before any mana was floated; the engine asks its own once the
/// mana is up, and this is where the two are joined. The match is on
/// [`baylee_engine::choice::CastModeKind`] and never on an index, because the
/// engine's indices are positions in a list it builds against the pool at the
/// instant it asks — and the run that just finished is what changed that pool.
///
/// A way the engine does not offer is reported rather than substituted. It is
/// reachable: the pitch card this client counted can have left the hand
/// between the chooser and the cast (a Force of Will countering the very
/// spell), and casting the *other* way instead would be the silence this
/// whole repair exists to end.
pub fn take_the_chosen_cast_mode(duel: &mut Duel) {
    let Some((card, kind)) = duel.cast_answer else {
        return;
    };
    let seat = duel.actor().unwrap_or(PlayerId::new(0));
    let Some(interaction) = duel.interaction.as_ref() else {
        return;
    };
    let Pending::ChooseCastMode {
        player,
        object,
        options,
        ..
    } = interaction.pending()
    else {
        return;
    };
    if *player != seat || *object != card {
        return;
    }
    let at = castmodes::way_at_price(
        options.iter().map(|option| (option.kind, option.cost)),
        kind,
        duel.cast_price,
    );
    duel.cast_answer = None;
    let Some(at) = at else {
        duel.last_error = Some(Refusal::Said(Phrase::CastModeWithdrawn));
        return;
    };
    // Through `choose_index` and `confirm` rather than building the action
    // here, so this answers the question the same way a press on the row
    // would — one door, and a client that cannot express an answer fails
    // rather than sending one nothing on screen could have produced.
    let action = duel
        .interaction
        .as_mut()
        .and_then(|i| i.choose_index(at).then(|| i.confirm())?);
    if let Some(action) = action {
        duel.submit(action);
    }
}

/// The taps that would make `card` castable, if any.
///
/// `None` both when the spell needs no help and when nothing here can pay for
/// it — the caller has already asked the engine the first question.
#[must_use]
pub fn mana_for(duel: &Duel, card: ObjectId) -> Option<baylee_client_core::manaplan::Plan> {
    let view = duel.view.as_ref()?;
    let legal = duel.interaction.as_ref()?.legal_actions()?;
    // A hand card, a card in the seat's own graveyard or in exile it may cast
    // from there, or a commander standing in the command zone. These are the
    // only places this client offers to tap lands *for*, and they have to be
    // the ones [`reachable`] admits — a card in one set and not the other is
    // a card that lights up and then does nothing when it is clicked.
    let hand_card = baylee_client_core::decision::hand(view)
        .iter()
        .find(|c| c.id == card);
    if hand_card.is_some_and(|c| {
        baylee_cards::by_index(c.card.index)
            .is_some_and(|def| def.faces[0].kicked_targets.is_some())
    }) {
        return castmodes::reachable_modes(view, legal, card)
            .first()
            .map(|mode| mode.plan.clone());
    }
    let seat = view.seat(baylee_client_core::decision::resource_player(view))?;
    let plan = |cost: baylee_core::mana::ManaCost, way: baylee_engine::choice::CastModeKind| {
        let cost = reach::least_x(cost);
        if legal.castable.contains(&card) {
            manasources::plan_for_spell(&cost, &seat.mana_pool, view, legal, card, way)
        } else {
            manasources::plan_with_life_for_spell(
                &cost,
                &seat.mana_pool,
                view,
                legal,
                card,
                way,
                seat.life,
            )
        }
    };
    // Out of a graveyard or exile the price is the one the engine names for
    // each way it may be cast there (`LegalActions::cast_ways`), less what
    // the graveyard pays for a delve card (CR 702.66a, which the named price
    // leaves out, as `spell_price` does), and the run taps for the cheapest
    // the lands pay.
    if from_a_pile(view, card) {
        let named = named_ways(legal, card);
        if !named.is_empty() {
            let identity = view.object(card).and_then(|o| o.card);
            return named
                .into_iter()
                .filter_map(|(way, cost)| {
                    plan(
                        identity.map_or(cost, |c| baylee_ai::less_delve(view, card, c, cost)),
                        way,
                    )
                })
                .min_by_key(baylee_client_core::manaplan::Plan::taps);
        }
    }
    // Less what the graveyard pays for a delve card (CR 702.66a), as the
    // reach that lit it reckons (`reach::reachable`): a Dig Through Time lit
    // over seven cards in the yard and two Islands planned its whole `{6}`
    // here, found nothing, and the click said nothing at all (QA
    // 06.12.2026, #24). The engine asks which cards to exile once it is cast.
    let identity = hand_card
        .map(|c| c.card)
        .or_else(|| view.object(card).and_then(|o| o.card));
    let printed = spell_cost(view, legal, card)?;
    plan(
        identity.map_or(printed, |c| baylee_ai::less_delve(view, card, c, printed)),
        baylee_engine::choice::CastModeKind::Normal,
    )
    .or_else(|| {
        // A hand card whose own cost is out of reach may still be cast
        // another way, at that way's price: as its other face (an Adventure,
        // CR 716.3, at the price the engine names for it), for an
        // alternative cost (spectacle, CR 702.137a: report 01a263cb), as a
        // mode with a price of its own. The first the chooser lists; a click
        // arms the way itself (`input::sole_way`), and this is what the
        // card's hover shows.
        hand_card?;
        castmodes::reachable_modes(view, legal, card)
            .into_iter()
            .find(|mode| {
                !matches!(
                    mode.kind,
                    baylee_engine::choice::CastModeKind::Normal
                        | baylee_engine::choice::CastModeKind::PlayLandFace(_)
                        | baylee_engine::choice::CastModeKind::Foretell
                )
            })
            .map(|mode| mode.plan)
    })
}

/// Whether `card` lies in the deciding player's graveyard, exile or visible
/// library top, or is shown to them from outside the game: where a card is
/// cast at a price the engine names rather than one printed on it.
pub(super) fn from_a_pile(view: &PlayerView, card: ObjectId) -> bool {
    let caster = baylee_client_core::decision::resource_player(view);
    view.graveyards
        .get(caster.get() as usize)
        .is_some_and(|zone| zone.iter().any(|o| o.id == card))
        || view.exile.iter().flatten().any(|o| o.id == card)
        || view
            .library_tops
            .iter()
            .any(|top| top.id == card && top.owner == caster)
        // From outside the game: shown while it may be played (The Holodeck).
        || view.looking_at.iter().any(|o| o.id == card)
}

/// The ways the engine names for casting `card`, each at its whole price
/// (`LegalActions::cast_ways`): every increase and reduction the engine
/// applies is in it, so nothing here prices it again. A zero-mana remainder
/// is a real way too: Gwenom's life payment and free alternative costs need
/// no mana symbols to have a valid, empty plan.
pub(super) fn named_ways(
    legal: &baylee_engine::choice::LegalActions,
    card: ObjectId,
) -> Vec<(
    baylee_engine::choice::CastModeKind,
    baylee_core::mana::ManaCost,
)> {
    legal
        .cast_ways
        .iter()
        .filter(|(id, _)| *id == card)
        .map(|(_, way)| (way.kind, way.cost))
        .collect()
}

/// What casting `card` the ordinary way costs this seat: a hand card's
/// printed cost, a graveyard or exiled card's price as the engine names it
/// (the cheapest of its ways; before an engine named them, a graveyard
/// card's flashback cost and an exiled card's printed cost), or a
/// commander's cost plus its tax, each priced as the engine charges it: what
/// effects add, less what they take off (`baylee_ai::spell_price`, CR
/// 601.2f). The hand, graveyard and command zone are the deciding player's:
/// the controlled player's while this seat casts for them (CR 724.5a).
pub(super) fn spell_cost(
    view: &PlayerView,
    legal: &baylee_engine::choice::LegalActions,
    card: ObjectId,
) -> Option<baylee_core::mana::ManaCost> {
    let caster = baylee_client_core::decision::resource_player(view);
    if from_a_pile(view, card)
        && let Some((_, cost)) = named_ways(legal, card)
            .into_iter()
            .min_by_key(|(_, cost)| cost.cmc())
    {
        return Some(cost);
    }
    let (cost, identity, before_the_cast) = if let Some(hand_card) =
        baylee_client_core::decision::hand(view)
            .iter()
            .find(|c| c.id == card)
    {
        (
            manasources::hand_cost(hand_card)?,
            Some(hand_card.card),
            true,
        )
    } else if let Some(buried) = view
        .graveyards
        .get(caster.get() as usize)
        .and_then(|zone| zone.iter().find(|o| o.id == card))
    {
        let cost = buried.flashback.or_else(|| {
            legal
                .payable
                .contains(&card)
                .then(|| {
                    buried
                        .card
                        .and_then(reach::printed_face)
                        .map(|f| f.mana_cost)
                })
                .flatten()
        })?;
        (cost, buried.card, false)
    } else if let Some(exiled) = view.exile.iter().flatten().find(|o| o.id == card) {
        (
            reach::printed_face(exiled.card?)?.mana_cost,
            exiled.card,
            false,
        )
    } else if let Some(commander) = view
        .seat(caster)?
        .commanders
        .iter()
        .find(|c| c.object == card)
    {
        (
            commander_cost(commander)?.with_more_generic(2 * commander.casts),
            commander.card,
            true,
        )
    } else {
        // A spell being cast stands on the stack from its announcement on
        // (CR 601.2a), and its X is asked there (CR 601.2b): its printed
        // cost is what the X question is capped by. Without this the cap
        // gave up, and Heliod's Intervention asked for a number from 0 to
        // 4294967295 (QA 06.12.2026, #5).
        let cast = view.stack.iter().find(|o| o.id == card)?;
        (reach::printed_face(cast.card?)?.mana_cost, cast.card, false)
    };
    // A mandatory additional cost with no other branch this seat can pay
    // is owed in mana (CR 118.8, 601.2f): Eaten Alive with no creature to
    // sacrifice costs `{3}{B}` more. The house and the seat priced it so;
    // the client planned the bare `{B}`, lit the card, and its window then
    // owed a price nobody had seen.
    let cost = match identity.filter(|_| before_the_cast) {
        Some(identity) => {
            let floor = baylee_ai::spell_mandatory_mana_floor(view, card, identity);
            if floor == baylee_core::mana::ManaCost::ZERO {
                cost
            } else {
                cost.combine(&floor)
            }
        }
        None => cost,
    };
    Some(baylee_ai::spell_price(
        view,
        card,
        identity,
        legal,
        baylee_engine::choice::CastModeKind::Normal,
        cost,
    ))
}

/// The taps that would make `card` suspendable, if any.
///
/// [`mana_for`] for the suspend cost. Separate rather than a flag on it,
/// because the two costs are different numbers on the same card — Ancestral
/// Vision prints no mana cost at all and suspends for `{U}` — and a caller
/// that took the wrong one would tap the wrong lands.
///
/// The cost is the one the engine names with the card
/// (`LegalActions::unpaid_suspend`), and it is planned as an activation's:
/// suspend is a special action, no spell (CR 116.2f), so mana that may be
/// spent only on spells never pays it. `None` for a card the engine names no
/// such cost for, and for a plan with nothing to tap.
#[must_use]
pub fn suspend_mana_for(duel: &Duel, card: ObjectId) -> Option<baylee_client_core::manaplan::Plan> {
    let view = duel.view.as_ref()?;
    let legal = duel.interaction.as_ref()?.legal_actions()?;
    let (_, cost) = legal.unpaid_suspend.iter().find(|(id, _)| *id == card)?;
    let pool = view
        .seat(baylee_client_core::decision::resource_player(view))?
        .mana_pool;
    manasources::plan_for_special(cost, &pool, view, legal, manasources::Paying::Suspend(card))
        .filter(|plan| !plan.steps.is_empty())
}

/// The taps for foretell's fixed {2} special action, never its later cast cost.
#[must_use]
pub fn foretell_mana_for(
    duel: &Duel,
    card: ObjectId,
) -> Option<baylee_client_core::manaplan::Plan> {
    let view = duel.view.as_ref()?;
    let legal = duel.interaction.as_ref()?.legal_actions()?;
    let plan = crate::castmodes::foretell_mode(view, legal, card)?.plan;
    (!plan.steps.is_empty()).then_some(plan)
}
