//! Taps of the option the seat chose, checked against each new offer.
use super::{
    Act, ObjectId, Pending, PlayerAction, PlayerId, PlayerView, Request, Seat, Stop, Table,
    VecDeque, decision, narrator,
};
use baylee_client_core::manaplan;
use baylee_core::mana::ManaColor;
use baylee_engine::choice::{ChoicePrompt, LegalActions};

/// Taps still to send, and what they pay for.
#[derive(Clone, Debug)]
pub(crate) struct Plan {
    steps: VecDeque<manaplan::Step>,
    then: PlayerAction,
    /// The option, in words.
    pub(super) label: String,
    /// The step it was chosen in: a plan never runs into another.
    at: (u32, baylee_view::Phase, baylee_view::Step),
    /// The player whose lands it taps (module docs).
    player: PlayerId,
    /// The colour the last tap makes, for the question it may ask.
    color: Option<ManaColor>,
    /// The colour for that tap's second question, when it asks two.
    second: Option<ManaColor>,
    /// The permanent whose tap went out last, for what its cost asks.
    tapping: Option<ObjectId>,
    /// Why the taps wait for the mind: a tap's cost asked a question with a
    /// choice in it (a sacrifice of one of two creatures), told to the mind
    /// with it. The mind's answer to it keeps the taps going.
    pub(super) paused: Option<String>,
}

impl Seat {
    /// The first action of `act`: the action itself, or the first of its
    /// taps, the rest kept to answer the priorities that follow.
    pub(super) fn start(&mut self, act: Act, label: String, view: &PlayerView) -> PlayerAction {
        match act {
            Act::Now(action) => {
                // The answer to a cost an option's tap asked: the taps go on
                // after it (`follow_plan`).
                let resumed = self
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
                let first = steps.pop_front();
                self.plan = Some(Plan {
                    steps,
                    then: then.clone(),
                    label,
                    at: (view.turn, view.phase, view.step),
                    player: decision::resource_player(view),
                    color: first.and_then(|s| s.color),
                    second: first.and_then(|s| s.second),
                    tapping: first.map(|s| s.source),
                    paused: None,
                });
                if let Some(step) = first {
                    narrator::tap(&step)
                } else {
                    self.plan = None;
                    then
                }
            }
        }
    }

    /// The answer an option's taps give this question: the next tap, its
    /// colour, the cost a tap asks where it has one answer, and at the end
    /// what the taps were for. A cost a tap asks with a choice in it is the
    /// mind's, and the taps wait for its answer ([`Plan::paused`]); anything
    /// else ends them, and the mind is told.
    pub(super) fn follow_plan(&mut self, request: &Request) -> Option<PlayerAction> {
        let table = Table::new(&request.view, &request.context);
        let plan = self.plan.as_mut()?;
        let view = &request.view;
        let same = (view.turn, view.phase, view.step) == plan.at
            && decision::resource_player(view) == plan.player;
        match &request.pending {
            Pending::ChooseColor { options, .. } if same => match plan.color.take() {
                Some(color) if options.contains(&color) => {
                    plan.color = plan.second.take();
                    return Some(PlayerAction::ChooseColor(color));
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
                        return Some(PlayerAction::ChooseColor(color));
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
                    return Some(PlayerAction::ChooseObjects {
                        objects: options.clone(),
                    });
                }
                let tapped = plan
                    .tapping
                    .map_or_else(|| "a tap".to_string(), |source| table.named(source));
                plan.paused = Some(format!(
                    "The taps of your option \"{}\" are under way: {tapped} asks this as part \
                     of what its tap costs. Answer it; the rest of the taps and what they are \
                     for follow without another question.",
                    plan.label
                ));
                return None;
            }
            Pending::Priority { legal, .. } if same => {
                if let Some(step) = plan.steps.front().copied() {
                    let action = narrator::tap(&step);
                    if offered(legal, &action) {
                        plan.steps.pop_front();
                        plan.color = step.color;
                        plan.second = step.second;
                        plan.tapping = Some(step.source);
                        return Some(action);
                    }
                } else if offered(legal, &plan.then) {
                    let then = plan.then.clone();
                    self.plan = None;
                    return Some(then);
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
                    return Some(PlayerAction::PassPriority);
                }
            }
            _ => {}
        }
        let plan = self.plan.take()?;
        if self.queue.is_some() {
            self.stop(&Stop::TapsStopped);
        } else {
            self.notes.push(format!(
                "The taps of your option \"{}\" stopped before it was taken: the table asked \
                 something else first. The mana they made is in your pool and what it was for \
                 has not happened; take it again, or spend the mana before it empties at the \
                 end of this step.",
                plan.label
            ));
        }
        None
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
