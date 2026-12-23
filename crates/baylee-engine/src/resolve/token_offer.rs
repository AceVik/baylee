//! "If you would create one or more tokens, you may create that many Clue
//! tokens instead" ([`ReplacementRule::MayCreateTokensInstead`], CR 614.1a).
//!
//! Many instructions create tokens and none can stop halfway. So an
//! instruction that meets the offer runs to its end, is taken back whole, and
//! runs again once its player has answered. Nobody sees the run that was taken
//! back: the question is about the state before the instruction.
//!
//! Tokens are created outside an instruction as well: a creature that dies in
//! combat is exiled and a Zombie created instead, a draw step makes a Bear.
//! What does that has long begun when the offer comes, and cannot be taken
//! back. Its tokens are owed ([`GameState::owed_tokens`]) and created, with
//! the offer, before anything else happens. An instruction that creates no
//! token of its own leaves them to the same place.

use super::{AwaitingOp, Flow, Resolution};
use crate::choice::{Pending, TargetPrompt, YesNoPrompt};
use crate::copiable_abilities::AbilityProvenance;
use crate::state::GameState;
use baylee_cards_dsl::parts::{Part, Parts};
use baylee_cards_dsl::{AbilityDef, Amount, Effect, ReplacementRule, TokenDef, TokensInstead};
use baylee_core::ids::{ObjectId, PlayerId};

/// What the player said to one offer.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum Answer {
    /// The tokens are created as they would be.
    No,
    /// The rule's own tokens, or copies of what its source is attached to.
    Yes,
    /// Copies of this permanent.
    CopyOf(ObjectId),
}

/// The question an instruction has run into.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct Asked {
    player: PlayerId,
    source: ObjectId,
    /// The permanents one of which would be copied; empty for a yes or no.
    copyable: Vec<ObjectId>,
}

/// The offers of the instruction being carried out.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default)]
pub struct TokenOffer {
    /// The answers so far, in the order the instruction meets the offers.
    answers: Vec<Answer>,
    /// How many of them this run has used.
    used: usize,
    asked: Option<Asked>,
    /// An instruction is running with it, rather than waiting for an answer.
    running: bool,
}

/// Whether a permanent on the battlefield makes the offer at all.
pub(super) fn may_come(state: &GameState) -> bool {
    state
        .replacement_rules
        .iter()
        .any(|entry| matches!(entry.rule, ReplacementRule::MayCreateTokensInstead { .. }))
}

/// Tokens an event outside an instruction creates, not created yet.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct OwedTokens {
    player: PlayerId,
    /// The instruction that would create them, which is what their player is
    /// told they are.
    create: [Effect; 1],
}

/// Whether `effect`, or anything in it, creates a token.
pub(super) fn creates_a_token(effect: &Effect) -> bool {
    effect.any_part(&mut |part| matches!(part, Part::Effect(effect) if effect.creates_a_token()))
}

/// Creates `count` tokens for an event that is no instruction: at once if
/// nobody makes the offer, and otherwise as soon as it can be made.
pub(crate) fn create_or_owe(
    state: &mut GameState,
    player: PlayerId,
    token: &'static TokenDef,
    count: u32,
) {
    let running = state.token_offer.as_ref().is_some_and(|o| o.running);
    if running || !may_come(state) {
        super::tokens::create_tokens(state, player, token, None, count);
        return;
    }
    let amount = Amount::Fixed(count);
    state.owed_tokens.push_back(OwedTokens {
        player,
        create: [Effect::CreateTokenN { token, amount }],
    });
}

impl GameState {
    /// Whether tokens wait for an offer before they are created.
    pub(crate) fn owes_tokens(&self) -> bool {
        !self.owed_tokens.is_empty()
    }
}

/// Creates the tokens that are owed, up to the first offer that has no answer:
/// `Some` is its question.
pub(crate) fn settle_owed(state: &mut GameState) -> Option<Pending> {
    while let Some(owed) = state.owed_tokens.front().cloned() {
        let before = state.clone();
        state.owed_tokens.pop_front();
        if state.has_left(owed.player) {
            continue;
        }
        let outer = begin(state);
        if let [
            Effect::CreateTokenN {
                token,
                amount: Amount::Fixed(count),
            },
        ] = owed.create
        {
            super::tokens::create_tokens(state, owed.player, token, None, count);
        }
        if let Some(question) = end(state, before, outer) {
            return Some(question);
        }
    }
    None
}

/// The answer to the question of [`settle_owed`]; it has to be called again.
pub(crate) fn answered(state: &mut GameState, answer: Answer) {
    state
        .token_offer
        .get_or_insert_default()
        .answers
        .push(answer);
}

/// Forgets the question of [`settle_owed`], whose player has left the game.
pub(crate) fn asked_player_left(state: &mut GameState) {
    state.token_offer = None;
}

/// Begins a run of an instruction, with the answers given before it. Returns
/// the run of the instruction it is a part of, for [`end`].
pub(super) fn begin(state: &mut GameState) -> Option<Box<TokenOffer>> {
    let (outer, answers) = match state.token_offer.take() {
        Some(outer) if outer.running => (Some(outer), Vec::new()),
        waiting => (None, waiting.map_or_else(Vec::new, |offer| offer.answers)),
    };
    state.token_offer = Some(Box::new(TokenOffer {
        answers,
        running: true,
        ..TokenOffer::default()
    }));
    outer
}

/// Ends a run. `Some` when it met an offer nobody has answered: `before` is
/// put back, and the question is asked there.
fn end(
    state: &mut GameState,
    before: GameState,
    outer: Option<Box<TokenOffer>>,
) -> Option<Pending> {
    if state
        .token_offer
        .as_ref()
        .is_none_or(|offer| !offer.running)
    {
        // A part of this instruction waits for its own answer.
        return None;
    }
    let mut offer = std::mem::replace(&mut state.token_offer, outer)?;
    let asked = offer.asked.take()?;
    if state
        .token_offer
        .as_ref()
        .is_some_and(|o| o.asked.is_some())
    {
        // The whole instruction is taken back already.
        return None;
    }
    *state = before;
    offer.running = false;
    offer.used = 0;
    let question = if asked.copyable.is_empty() {
        Pending::YesNo {
            player: asked.player,
            prompt: YesNoPrompt::MayDo,
            source: ability(state, asked.source).and_then(AbilityProvenance::ability_ref),
        }
    } else {
        Pending::ChooseTargets {
            player: asked.player,
            options: asked.copyable.clone(),
            player_options: Vec::new(),
            min: 0,
            max: 1,
            reason: TargetPrompt::CopyOf,
        }
    };
    offer.asked = Some(asked);
    state.token_offer = Some(offer);
    Some(question)
}

/// Carries out one instruction, and takes it back whole if it meets an offer
/// nobody has answered.
pub(super) fn carry_out(
    state: &mut GameState,
    res: &mut Resolution,
    op: Effect,
    instruction: impl FnOnce(&mut GameState, &mut Resolution, Effect) -> Option<Pending>,
) -> Option<Pending> {
    // A mana ability asks nothing it does not print.
    if res.mana_ability || !may_come(state) {
        return instruction(state, res, op);
    }
    if !creates_a_token(&op) {
        // What an answer is carried out with is not taken back for this one:
        // the tokens it causes are owed.
        let outer = state.token_offer.take_if(|offer| offer.running);
        let pending = instruction(state, res, op);
        if outer.is_some() {
            state.token_offer = outer;
        }
        return pending;
    }
    let (before, resolving) = (state.clone(), res.clone());
    let outer = begin(state);
    let pending = instruction(state, res, op);
    let Some(question) = end(state, before, outer) else {
        return pending;
    };
    *res = resolving;
    res.awaiting = Some(AwaitingOp::TokenOffer(None));
    Some(question)
}

/// Asks about the tokens that are owed before the next instruction.
pub(super) fn ask_owed(state: &mut GameState, res: &mut Resolution) -> Option<Pending> {
    if res.awaiting.is_some() || res.mana_ability || !state.owes_tokens() {
        return None;
    }
    let question = settle_owed(state)?;
    res.awaiting = Some(AwaitingOp::TokenOffer(None));
    Some(question)
}

/// Where the offer of `source` is printed.
fn ability(state: &GameState, source: ObjectId) -> Option<AbilityProvenance> {
    let list = state.printed_ability_list(source)?;
    let index = list.abilities.iter().position(|ability| {
        matches!(
            ability,
            AbilityDef::Replacement(ReplacementRule::MayCreateTokensInstead { .. })
        )
    })?;
    Some(list.entry(index)?.provenance)
}

/// The player an offer has been made to, the permanent that makes it and where
/// it says so, if they choose what is copied or if the tokens are owed: no
/// ability resolves then that would explain the question.
pub(crate) fn asking(state: &GameState) -> Option<(PlayerId, ObjectId, Option<AbilityProvenance>)> {
    let offer = state.token_offer.as_ref().filter(|offer| !offer.running)?;
    let asked = offer
        .asked
        .as_ref()
        .filter(|asked| !asked.copyable.is_empty() || !state.owed_tokens.is_empty())?;
    Some((asked.player, asked.source, ability(state, asked.source)))
}

/// An answer an instruction was given before it met the offer, to be given
/// again.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Given {
    Number(u32),
    YesNo(bool),
    Objects(Vec<ObjectId>),
    Player(PlayerId),
}

/// Carries out the rest of an instruction after `given`, which may create
/// tokens as well.
pub(super) fn after_answer(
    state: &mut GameState,
    res: &mut Resolution,
    given: impl FnOnce() -> Given,
    rest: impl FnOnce(&mut GameState, &mut Resolution) -> Flow,
) -> Flow {
    if res.mana_ability
        || !may_come(state)
        || matches!(res.awaiting, Some(AwaitingOp::TokenOffer(_)))
        || !res.effects.iter().any(creates_a_token)
    {
        return rest(state, res);
    }
    let (before, resolving) = (state.clone(), res.clone());
    let awaiting = res.awaiting.clone();
    let outer = begin(state);
    let flow = rest(state, res);
    let Some(pending) = end(state, before, outer) else {
        return flow;
    };
    *res = resolving;
    res.awaiting = Some(AwaitingOp::TokenOffer(
        awaiting.map(|awaiting| Box::new((awaiting, given()))),
    ));
    Flow::Wait(pending)
}

/// The answer; the instruction runs again from where it was taken back to.
pub(super) fn resume(state: &mut GameState, res: &mut Resolution, answer: Answer) -> Option<Flow> {
    let Some(AwaitingOp::TokenOffer(rest)) = &mut res.awaiting else {
        return None;
    };
    let rest = rest.take();
    res.awaiting = None;
    answered(state, answer);
    let Some((awaiting, given)) = rest.map(|rest| *rest) else {
        return Some(super::run(state, res));
    };
    res.awaiting = Some(awaiting);
    Some(match given {
        Given::Number(number) => super::resume_with_number(state, res, number),
        Given::YesNo(answer) => super::resume_yes_no(state, res, answer),
        Given::Objects(chosen) => super::resume(state, res, &chosen),
        Given::Player(player) => super::resume_chosen_player(state, res, player),
    })
}

/// The tokens that are owed to a question asked now, as what creates them.
pub(crate) fn owed(state: &GameState) -> &[Effect] {
    state
        .owed_tokens
        .front()
        .map_or(&[], |owed| owed.create.as_slice())
}

/// The permanents `player` may choose one of to be copied by the offer of
/// `source`.
pub(super) fn copyable(
    state: &GameState,
    player: PlayerId,
    source: ObjectId,
    filter: &baylee_cards_dsl::Filter,
) -> Vec<ObjectId> {
    state
        .battlefield_seen()
        .filter(|id| {
            state
                .object(*id)
                .is_some_and(|o| crate::eval::matches(filter, state, o, player, source))
        })
        .collect()
}

/// What `player` said to this offer of `source`, or `No` while the question is
/// still to be asked. Outside an instruction there is nothing to take back, and
/// nothing is offered.
pub(super) fn answer(
    state: &mut GameState,
    player: PlayerId,
    source: ObjectId,
    instead: TokensInstead,
) -> Answer {
    let copyable = match instead {
        TokensInstead::CopiesOfChosen(filter) => {
            let copyable = copyable(state, player, source, filter);
            if copyable.is_empty() {
                return Answer::No;
            }
            copyable
        }
        TokensInstead::Token(_) | TokensInstead::CopiesOfAttached => Vec::new(),
    };
    let Some(offer) = state.token_offer.as_mut().filter(|offer| offer.running) else {
        return Answer::No;
    };
    if let Some(answer) = offer.answers.get(offer.used) {
        offer.used += 1;
        return *answer;
    }
    offer.asked.get_or_insert(Asked {
        player,
        source,
        copyable,
    });
    Answer::No
}
