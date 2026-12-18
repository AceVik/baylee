//! Taps of the option the seat chose, checked against each new offer.
use super::{
    Act, ObjectId, Pending, PlayerAction, PlayerId, PlayerView, Request, Table, VecDeque, decision,
    narrator,
};
use baylee_client_core::manaplan;
use baylee_core::mana::{ManaColor, ManaPayment};
use baylee_engine::choice::{ChoicePrompt, LegalActions};

/// Taps still to send, and what they pay for.
#[derive(Clone, Debug)]
struct Plan {
    steps: VecDeque<manaplan::Step>,
    then: PlayerAction,
    /// The option, in words.
    label: String,
    /// The step it was chosen in: a plan never runs into another.
    at: (u32, baylee_view::Phase, baylee_view::Step),
    /// A pass meant to pay one cost cannot settle a different window.
    owed: Option<ManaPayment>,
    /// The player whose lands it taps (module docs).
    player: PlayerId,
    /// The colour the last tap makes, for the question it may ask.
    color: Option<ManaColor>,
    /// The colour for that tap's second question, when it asks two.
    second: Option<ManaColor>,
    /// The permanent whose tap went out last, for what its cost asks.
    tapping: ObjectId,
    /// Why the taps wait for the mind: a tap's cost asked a question with a
    /// choice in it (a sacrifice of one of two creatures), told to the mind
    /// with it. The mind's answer to it keeps the taps going.
    paused: Option<String>,
}

/// The payment chosen with one menu option. The seat sends one action at
/// a time, and advances only after the table accepted the previous action.
/// Drop the payment on refusal or loss of the seat.
#[derive(Default)]
pub struct Payment {
    plan: Option<Plan>,
}

impl Payment {
    /// Whether there are still taps or the action they pay for to send.
    #[must_use]
    pub fn active(&self) -> bool {
        self.plan.is_some()
    }

    pub(super) fn label(&self) -> Option<&str> {
        self.plan.as_ref().map(|plan| plan.label.as_str())
    }

    /// The cost the model must answer before this payment can continue.
    #[must_use]
    pub fn paused(&self) -> Option<&str> {
        self.plan.as_ref()?.paused.as_deref()
    }

    /// The first action of `act`: the action itself, or the first of its
    /// taps, the rest kept to answer the priorities that follow.
    #[must_use]
    pub fn start(&mut self, act: Act, label: String, view: &PlayerView) -> PlayerAction {
        match act {
            Act::Now(action) => {
                // The answer to a cost an option's tap asked: the taps go on
                // after it (`advance`).
                let resumed = matches!(action, PlayerAction::ChooseObjects { .. })
                    && self
                        .plan
                        .as_mut()
                        .is_some_and(|plan| plan.paused.take().is_some());
                if !resumed {
                    self.plan = None;
                }
                action
            }
            Act::Taps { steps, then } => {
                let mut steps: VecDeque<manaplan::Step> = steps.into();
                let Some(first) = steps.pop_front() else {
                    self.plan = None;
                    return then;
                };
                self.plan = Some(Plan {
                    steps,
                    then,
                    label,
                    at: (view.turn, view.phase, view.step),
                    owed: view.owed,
                    player: decision::resource_player(view),
                    color: first.color,
                    second: first.second,
                    tapping: first.source,
                    paused: None,
                });
                narrator::tap(&first)
            }
        }
    }

    /// The answer an option's taps give this question: the next tap, its
    /// colour, the cost a tap asks where it has one answer, and at the end
    /// what the taps were for. A cost a tap asks with a choice in it is the
    /// mind's, and the taps wait for its answer ([`Self::paused`]).
    ///
    /// # Errors
    /// An unexpected question or missing action cancels the payment and
    /// returns an explanation for the next prompt.
    pub fn advance(&mut self, request: &Request) -> Result<Option<PlayerAction>, String> {
        let Some(plan) = self.plan.as_mut() else {
            return Ok(None);
        };
        let view = &request.view;
        let same = (view.turn, view.phase, view.step) == plan.at
            && decision::resource_player(view) == plan.player
            && request.pending.asked() == Some(plan.player);
        match &request.pending {
            Pending::ChooseColor { options, .. } if same => match plan.color.take() {
                Some(color) if options.contains(&color) => {
                    plan.color = plan.second.take();
                    return Ok(Some(PlayerAction::ChooseColor(color)));
                }
                // A colour the plan answered and the table does not offer:
                // the plan drifted, and the taps end (`manaplan`'s first rule).
                Some(_) => {}
                // A colour the plan has no answer for: a trigger the tap set
                // off asks it (Kinnan, Bonder Prodigy's "one mana of any type
                // that permanent produced" after Bloom Tender's two colours,
                // CR 605.1b). Dropping the taps here left the mana floating
                // and the ability they were for never activated (Faerie
                // Mastermind, report 01a2340a). The planner booked that mana
                // as the first colour the tap makes
                // (`baylee_ai::policy::mana_effects::apply_triggered_mana_bonus`),
                // and the engine lists the colours in the same order, so its
                // first is the plan's answer.
                None => {
                    if let Some(&color) = options.first() {
                        return Ok(Some(PlayerAction::ChooseColor(color)));
                    }
                }
            },
            // What the tap in flight costs beyond the tap (CR 605.3a,
            // 601.2h): Lazotep Quarry's sacrifice. One answer is given; a
            // choice is the mind's, and the taps go on after it.
            Pending::ChooseCards {
                options,
                min,
                prompt,
                ..
            } if same && pays_a_cost(prompt) => {
                if options.len() <= usize::from(*min) {
                    return Ok(Some(PlayerAction::ChooseObjects {
                        objects: options.clone(),
                    }));
                }
                let table = Table::new(view, &request.context);
                let tapped = table.named(plan.tapping);
                plan.paused = Some(format!(
                    "The taps of your option \"{}\" are under way: {tapped} asks this as part \
                     of what its tap costs. Answer it; the rest of the taps and what they are \
                     for follow without another question.",
                    plan.label
                ));
                return Ok(None);
            }
            Pending::Priority { legal, .. } if same && view.owed == plan.owed => {
                if let Some(step) = plan.steps.front().copied() {
                    let action = narrator::tap(&step);
                    if offered(legal, &action) {
                        plan.steps.pop_front();
                        plan.color = step.color;
                        plan.second = step.second;
                        plan.tapping = step.source;
                        return Ok(Some(action));
                    }
                } else if offered(legal, &plan.then) {
                    let then = plan.then.clone();
                    self.plan = None;
                    return Ok(Some(then));
                } else if crate::wake::only_abilities_on_stack(view)
                    // A pass in a payment window settles it (CR 605.3a):
                    // only a plan that pays may pass there, as its `then`.
                    && view.owed.is_none()
                    && legal.can_pass
                {
                    // A trigger the taps set off (Manabarbs) resolves
                    // first; the standing orders keep the payment under way
                    // through this pass (`WakeFilter::heard`), so the
                    // windows after it come back here and the cast follows.
                    return Ok(Some(PlayerAction::PassPriority));
                }
            }
            _ => {}
        }
        let note = format!(
            "The taps of your option \"{}\" stopped before it was taken: the table asked \
             something else first. Check your current mana pool and available options.",
            plan.label
        );
        self.plan = None;
        Err(note)
    }
}

/// Whether `legal` offers `action` now.
///
/// Every action an option's taps may end in is here, the special actions
/// with an action of their own included (CR 116.2): a foretell (116.2h), a
/// suspend (116.2f), a land (116.2a), a granted action (116.2c). Turning a
/// card face up and unlocking a door (116.2b, 116.2m) and a prepared cast
/// are abilities of `abilities` at their own indices; plot (116.2k) is no
/// action this engine offers. A foretell's taps went out and the
/// foretell itself was dropped, because it answered `false` here (Carbon
/// self-play b1-2).
fn offered(legal: &LegalActions, action: &PlayerAction) -> bool {
    match action {
        PlayerAction::ActivateManaAbility { source } => legal.mana_abilities.contains(source),
        PlayerAction::ActivateAbility {
            source,
            ability_index,
        } => legal.abilities.contains(&(*source, *ability_index)),
        PlayerAction::CastSpell { card } => legal.castable.contains(card),
        PlayerAction::Foretell { card } => legal.foretellable.contains(card),
        PlayerAction::Suspend { card } => legal.suspendable.contains(card),
        PlayerAction::PlayLand { card } => legal.lands.contains(card),
        PlayerAction::TakeGrantedAction { id } => {
            legal.granted_actions.iter().any(|offer| offer.id == *id)
        }
        PlayerAction::PassPriority => legal.can_pass,
        _ => false,
    }
}

/// Whether a question of cards is part of a cost being paid (CR 601.2h,
/// 602.2b): the permanent sacrificed, the card discarded, tapped, returned
/// or exiled for it.
const fn pays_a_cost(prompt: &ChoicePrompt) -> bool {
    matches!(
        prompt,
        ChoicePrompt::CostSacrifice
            | ChoicePrompt::CostDiscard
            | ChoicePrompt::CostTap
            | ChoicePrompt::CostReturn
            | ChoicePrompt::CostExile
            | ChoicePrompt::CostRemoveCounter
    )
}
