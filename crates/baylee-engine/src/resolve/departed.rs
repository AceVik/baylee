//! A question a resolution asked of a player who has left the game since.
//!
//! What they were to pay is not paid (CR 800.4f), a choice an effect wanted of
//! them is somebody else's (CR 800.4g), and the resolution goes on with its
//! next instruction (CR 608.2c), also one of their own that left the stack
//! with them (CR 608.2m). How it goes on depends on the question, so
//! [`Skip::of`] names every one: a new [`AwaitingOp`] does not compile until
//! somebody has said what becomes of it when its player concedes.

use super::{AwaitingOp, Flow, Resolution, subjects};
use crate::choice::{Pending, YesNoPrompt};
use crate::state::GameState;
use baylee_core::ids::PlayerId;

/// How a resolution goes on without the player its question was for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Skip {
    /// The state asks this, whatever is resolving: what waits there drops the
    /// player by itself, and the rest of it is asked next.
    Board,
    /// What unspent mana becomes: the next player loses theirs.
    Mana,
    /// "You may": they do not.
    Clause,
    /// A price in mana, which is not paid.
    Price,
    /// Yes or no: no.
    No,
    /// Yes or no first and cards after it: no, or none.
    NoOrNothing,
    /// Other tokens than those about to be created: the offer goes with its
    /// player, and a no would be taken for that of the next one who is asked.
    Offer,
    /// Cards or targets: none.
    Nothing,
    /// A vote for a named option: the next voter.
    Vote,
    /// Cards to put in order, which stay where they are.
    Arranged,
    /// A source of damage: none.
    Source,
    /// A choice about something that is not the leaver's own, and no price:
    /// the controller names another player, who makes it (CR 800.4g).
    Another,
    /// One player after another makes it for themselves: the next one does.
    Next,
    /// How much is paid, or with what: nothing is.
    Unpaid,
    /// A color, a number, a kind of counter, which the leaver chose for what
    /// their own spell or ability does: the instruction is left undone, and
    /// the resolution goes on behind it.
    Undone,
}

impl Skip {
    #[allow(clippy::too_many_lines)] // every question by name, so that none is forgotten
    fn of(op: &AwaitingOp) -> Self {
        match op {
            AwaitingOp::JointPayment(payments) => {
                if payments.selected.is_some() {
                    Skip::Nothing
                } else {
                    Skip::Unpaid
                }
            }
            AwaitingOp::CounterPlacementChoice
            | AwaitingOp::ShieldCounterChoice
            | AwaitingOp::DamageClearingChoice
            | AwaitingOp::RegenerationChoice => Skip::Board,
            AwaitingOp::UnspentMana { .. } => Skip::Mana,
            AwaitingOp::MayDo { .. } => Skip::Clause,
            AwaitingOp::PlayerMayPay { .. } => Skip::Price,
            AwaitingOp::RepeatCoinLifeStake(_)
            | AwaitingOp::CoinFlipIgnore { .. }
            | AwaitingOp::SetStateOptionalTurnFaceUp { .. }
            | AwaitingOp::GuessNamedCardInHand { .. }
            | AwaitingOp::AttachSlot { .. }
            | AwaitingOp::PayEnergy { .. }
            | AwaitingOp::SelectedCommander { .. }
            | AwaitingOp::ChosenGraveyardCommander { .. }
            | AwaitingOp::ContinueRemovingCounters { .. }
            | AwaitingOp::MaySearchBasicLand { .. }
            | AwaitingOp::PlayerMayGetPoison { .. }
            | AwaitingOp::CascadeCast { .. }
            | AwaitingOp::CastTarget { .. }
            | AwaitingOp::ConfirmLibrarySearch { .. }
            | AwaitingOp::ConfirmOptionalSearch { .. }
            | AwaitingOp::TopOrBottom { .. }
            | AwaitingOp::PlayerMayPayLife { .. }
            | AwaitingOp::ClashBottom { .. }
            | AwaitingOp::PayLifeOrTapSelf { .. }
            | AwaitingOp::CommanderReplace { .. }
            | AwaitingOp::Cleansing { .. }
            | AwaitingOp::PlayerMayMill { .. }
            | AwaitingOp::FlipCoinsUntilLossOrStopCumulative { .. }
            | AwaitingOp::RevealTopPlayerMayPut { .. }
            | AwaitingOp::Madness { .. }
            | AwaitingOp::SoulbondConfirmPair { .. }
            | AwaitingOp::PlayerMayPayDamageToYou { .. }
            | AwaitingOp::ConfirmPriceTogether { .. }
            | AwaitingOp::ConfirmCountedCost { .. }
            | AwaitingOp::Endure { .. }
            | AwaitingOp::RepeatProcess { .. }
            | AwaitingOp::DemonstrateConfirm
            | AwaitingOp::RippleReveal { .. }
            | AwaitingOp::MayPayEnergyThen { .. }
            | AwaitingOp::PlayerMayWaterbendConfirm { .. }
            | AwaitingOp::AskPlayers { .. }
            | AwaitingOp::Miracle { .. } => Skip::No,
            AwaitingOp::Vote(_)
            | AwaitingOp::Proliferate(_)
            | AwaitingOp::ChosenGraveyard { .. }
            | AwaitingOp::MayExileFromGraveyardThen { .. }
            | AwaitingOp::SacrificePayment { .. }
            | AwaitingOp::SkipDraw { .. }
            | AwaitingOp::AnyPlayerSacrificeOrDamage { .. }
            | AwaitingOp::AnyPlayerPayCost { .. }
            | AwaitingOp::AnyPlayersPay(_)
            | AwaitingOp::Myriad(_) => Skip::NoOrNothing,
            AwaitingOp::TokenOffer(_) => Skip::Offer,
            AwaitingOp::ControlChoice(_)
            | AwaitingOp::RevealLibrarySearch
            | AwaitingOp::MeldPartner
            | AwaitingOp::DungeonTax(_)
            | AwaitingOp::DiscardAny(_)
            | AwaitingOp::TapGroup(_)
            | AwaitingOp::Hideaway { .. }
            | AwaitingOp::ManifestDread { .. }
            | AwaitingOp::ExileFromHandWithSource { .. }
            | AwaitingOp::ReturnLinkedExile { .. }
            | AwaitingOp::NamedTop { .. }
            | AwaitingOp::GraveyardToTopOrdered { .. }
            | AwaitingOp::Amass { .. }
            | AwaitingOp::EmpowerJace { .. }
            | AwaitingOp::TapEnergy(_)
            | AwaitingOp::RemoveCountersChoice(_)
            | AwaitingOp::Loot(_)
            | AwaitingOp::Fabricate { .. }
            | AwaitingOp::AttachCreated { .. }
            | AwaitingOp::TakeTop { .. }
            | AwaitingOp::RestTop { .. }
            | AwaitingOp::CommanderToHand
            | AwaitingOp::PlayerMayPayChosenCost { .. }
            | AwaitingOp::CreepingDread { .. }
            | AwaitingOp::PhyrexianGrimoire { .. }
            | AwaitingOp::TaintedPact { .. }
            | AwaitingOp::SearchLibraryAttachedToEvent { .. }
            | AwaitingOp::ExchangeGreatest(_)
            | AwaitingOp::DestroyWeakest { .. }
            | AwaitingOp::RemoveCountersFromChosenExile { .. }
            | AwaitingOp::ExileTokensCreatedWithThisForCounters { .. }
            | AwaitingOp::Eureka { .. }
            | AwaitingOp::Behold { .. }
            | AwaitingOp::AttachAura { .. }
            | AwaitingOp::TakklemaggotAttach { .. }
            | AwaitingOp::ChooseRingBearer
            | AwaitingOp::InspectHand
            | AwaitingOp::PrivateTopPick { .. }
            | AwaitingOp::HandToTopChoice { .. }
            | AwaitingOp::HandToTopPlace { .. }
            | AwaitingOp::DirectedSearch(_)
            | AwaitingOp::RepeatedGraveyardChoice(_)
            | AwaitingOp::PrivateHandDiscard { .. }
            | AwaitingOp::LinkedCounterCleanup { .. }
            | AwaitingOp::SharedLandSearch(_)
            | AwaitingOp::SearchLibraryEach(_)
            | AwaitingOp::SearchUpgrade { .. }
            | AwaitingOp::SearchGroup(_)
            | AwaitingOp::SearchRevealed(_)
            | AwaitingOp::SearchLibrary { .. }
            | AwaitingOp::PutOntoBattlefield { .. }
            | AwaitingOp::ReturnChosenLinked { .. }
            | AwaitingOp::DiscardThenDraw
            | AwaitingOp::MoveTogether { .. }
            | AwaitingOp::TakeMilled
            | AwaitingOp::GraveyardFind { .. }
            | AwaitingOp::MayPutTop { .. }
            | AwaitingOp::OnePerType { .. }
            | AwaitingOp::SacrificeAndIf { .. }
            | AwaitingOp::PlayerMayPayCost { .. }
            | AwaitingOp::BottomFromHand { .. }
            | AwaitingOp::NewTargets(_)
            | AwaitingOp::WishToHand
            | AwaitingOp::LearnWish
            | AwaitingOp::SearchTakeover { .. }
            | AwaitingOp::Equalize(_)
            | AwaitingOp::KeepOneOfEach(_)
            | AwaitingOp::DiscardChain { .. }
            | AwaitingOp::ExileHands { .. }
            | AwaitingOp::JointChoice(_)
            | AwaitingOp::AlsoChooseLand { .. }
            | AwaitingOp::DestroyChosen { .. }
            | AwaitingOp::SacrificeFilter { .. }
            | AwaitingOp::PutCountersOnChosenControlled { .. }
            | AwaitingOp::SacrificeOneThen { .. }
            | AwaitingOp::SacrificeAllChosen
            | AwaitingOp::ReturnChosen { .. }
            | AwaitingOp::UntapChosen
            | AwaitingOp::ChooseYoursThen { .. }
            | AwaitingOp::Populate
            | AwaitingOp::DigRest { .. }
            | AwaitingOp::KeepThenBottom { .. }
            | AwaitingOp::BottomThenPlay { .. }
            | AwaitingOp::ChooseDrawn { .. }
            | AwaitingOp::PayOrPutBack { .. }
            | AwaitingOp::GrantPlay { .. }
            | AwaitingOp::PutBackOnTop
            | AwaitingOp::HandToBottom
            | AwaitingOp::MoveAura { .. }
            | AwaitingOp::HalfSpell(_)
            | AwaitingOp::AttackingTokens(_)
            | AwaitingOp::UntapPayingEach { .. }
            | AwaitingOp::BlockedReturns(_)
            | AwaitingOp::ReturnFromGraveyardOf
            | AwaitingOp::RevealPut(_)
            | AwaitingOp::DestroyAllExcept { .. }
            | AwaitingOp::DivideLeftRight { .. }
            | AwaitingOp::BlockAttacker { .. }
            | AwaitingOp::RevealDiscard(_)
            | AwaitingOp::LifeGainReplacement
            | AwaitingOp::DiscardUpToForPlayers { .. }
            | AwaitingOp::RaidingParty { .. }
            | AwaitingOp::HeldSacrifice { .. }
            | AwaitingOp::LookedCardToExile { .. }
            | AwaitingOp::ChooseTokenCopy { .. }
            | AwaitingOp::ChooseCardOp { .. }
            | AwaitingOp::PeekAndRevealOp { .. }
            | AwaitingOp::RevealFromHandOp { .. }
            | AwaitingOp::Bolster { .. }
            | AwaitingOp::SoulbondChoosePartner { .. }
            | AwaitingOp::ForageRemainingGraveyard { .. }
            | AwaitingOp::PlayerMayPayCountedCost { .. }
            | AwaitingOp::PriceTogether { .. }
            | AwaitingOp::Exploit
            | AwaitingOp::CipherEncode
            | AwaitingOp::ChampionExile
            | AwaitingOp::PlayCards(_)
            | AwaitingOp::UndercityThrone
            | AwaitingOp::ChooseCardExOp(_)
            | AwaitingOp::SacrificeAnyNumber { .. }
            | AwaitingOp::MoveAttachment { .. }
            | AwaitingOp::PutAttachedHost(_)
            | AwaitingOp::CreateTokenAttached { .. }
            | AwaitingOp::ChooseCardConstrained(_)
            | AwaitingOp::ChooseDistinctPowers(_)
            | AwaitingOp::AttachChosen { .. }
            | AwaitingOp::MoveAllAttachments { .. }
            | AwaitingOp::AttachChosenThen { .. }
            | AwaitingOp::RelocateAttachment { .. }
            | AwaitingOp::RippleBottom { .. }
            | AwaitingOp::ReselectAttacked(_)
            | AwaitingOp::TimeTravel(_)
            | AwaitingOp::PickEach(_)
            | AwaitingOp::OutsideTheGame { .. }
            | AwaitingOp::TwoFromOutside { .. }
            | AwaitingOp::ExileNamed { .. }
            | AwaitingOp::PlayerMayWaterbendTaps { .. } => Skip::Nothing,
            AwaitingOp::OptionVote(_) => Skip::Vote,
            AwaitingOp::GraveyardToTopOrder { .. }
            | AwaitingOp::Entry { .. }
            | AwaitingOp::GraveyardOrder { .. }
            | AwaitingOp::HandToTop { .. }
            | AwaitingOp::ExploreScry { .. }
            | AwaitingOp::Scry { .. }
            | AwaitingOp::Surveil { .. }
            | AwaitingOp::Explore { .. }
            | AwaitingOp::ReorderTopLibrary { .. }
            | AwaitingOp::DigBottom
            | AwaitingOp::DiscardDestination { .. }
            | AwaitingOp::PeekBottom { .. }
            | AwaitingOp::PutTargetsInLibraryOrder { .. }
            | AwaitingOp::LibraryEnds(_)
            | AwaitingOp::ChooseCardExArrangeBottom(_) => Skip::Arranged,
            AwaitingOp::DamageShieldSource { .. }
            | AwaitingOp::ShieldFromChosenSource { .. }
            | AwaitingOp::RedirectFromChosenSource { .. }
            | AwaitingOp::ShieldFromChosenSourceWithLifeCondition { .. }
            | AwaitingOp::RedirectNextToChosenSource { .. }
            | AwaitingOp::ShieldNextWithThenFromChosenSource { .. } => Skip::Source,
            AwaitingOp::ChooseCardName { .. }
            | AwaitingOp::ChooseBasicLandType
            | AwaitingOp::ChooseNonbasicLandType
            | AwaitingOp::SecretGuessAnswer { .. }
            | AwaitingOp::ChoosePlayerEx { .. }
            | AwaitingOp::ChooseNumberEx { pay_cost: None, .. }
            | AwaitingOp::TwoPilesChoosePile(_)
            | AwaitingOp::TwoPilesFirstPile(_)
            | AwaitingOp::FirstPile { .. }
            | AwaitingOp::SplitToGraveyard { .. }
            | AwaitingOp::SacrificeChosen { .. } => Skip::Another,
            AwaitingOp::PlayersChooseMode { .. }
            | AwaitingOp::SecretNumbers { .. }
            | AwaitingOp::ManaChoiceFor { .. }
            | AwaitingOp::SetTeamLife(_)
            | AwaitingOp::TappedMana { .. } => Skip::Next,
            // How much they pay is nobody else's to say (CR 800.4f).
            AwaitingOp::ChooseNumberEx {
                pay_cost: Some(_), ..
            }
            | AwaitingOp::DamagePayment { .. }
            | AwaitingOp::RepeatPayUntilNone { .. }
            | AwaitingOp::RemoveCountersSelfCreateTokens { .. }
            | AwaitingOp::ChoosePayCostOrDecline { .. } => Skip::Unpaid,
            AwaitingOp::SourceColor { .. }
            | AwaitingOp::ChooseColor
            | AwaitingOp::ChooseCoinRepeatPlayer(_)
            | AwaitingOp::DungeonPlay(_)
            | AwaitingOp::Dungeon { .. }
            | AwaitingOp::MutatePosition
            | AwaitingOp::LinkedPlay { .. }
            | AwaitingOp::ChooseNumber
            | AwaitingOp::MoveCounter { .. }
            | AwaitingOp::MoveCounters(_)
            | AwaitingOp::PutCounterChoice { .. }
            | AwaitingOp::Colors { .. }
            | AwaitingOp::LandwalkChoice { .. }
            | AwaitingOp::ChooseCreatureType { .. }
            | AwaitingOp::ControlRecipient { .. }
            | AwaitingOp::ChooseEffect { .. }
            | AwaitingOp::MaskedCast
            | AwaitingOp::BattleDefeatCast { .. }
            | AwaitingOp::ControlledCard { .. }
            | AwaitingOp::LandMana { .. }
            | AwaitingOp::TextReplacement { .. }
            | AwaitingOp::Damage(_)
            | AwaitingOp::ManaForDamage { .. }
            | AwaitingOp::ManaForNumber { .. }
            | AwaitingOp::SacrificeOpponent { .. }
            | AwaitingOp::RemoveUpToCountersTarget { .. }
            | AwaitingOp::Counters { .. }
            | AwaitingOp::ControlRotation { .. }
            | AwaitingOp::PickSeparator { .. }
            | AwaitingOp::TakePile { .. }
            | AwaitingOp::PickSplitter { .. }
            | AwaitingOp::ChoosePlayerFrom
            | AwaitingOp::SecretGuessPickGuesser { .. }
            | AwaitingOp::SecretGuessChoose { .. }
            | AwaitingOp::ClashOpponent { .. }
            | AwaitingOp::ManaUnlessPaidColor { .. }
            | AwaitingOp::ManaChoice { .. }
            | AwaitingOp::ProtectionColor { .. }
            | AwaitingOp::LabelAttacker { .. }
            | AwaitingOp::ChoosePhaseToSkipThisTurn
            | AwaitingOp::TwoPilesPickSeparator(_)
            | AwaitingOp::TwoPilesPickChooser(_)
            | AwaitingOp::GainControlExRecipient { .. }
            | AwaitingOp::ChooseEffectRestricted { .. }
            | AwaitingOp::PutAttachedHostPlayer(_)
            | AwaitingOp::CreateTokenAttachedPlayer { .. }
            | AwaitingOp::DemonstrateOpponent
            | AwaitingOp::ChooseCardType { .. }
            | AwaitingOp::ProliferatePoison(..)
            | AwaitingOp::StandIn(_) => Skip::Undone,
        }
    }
}

/// Whether the state asks this question and not the instruction resolving, so
/// that it can be asked again from the board a departure left.
pub(crate) fn asked_by_the_board(res: &Resolution, pending: &Pending) -> bool {
    res.awaiting.as_ref().is_some_and(|op| {
        matches!(Skip::of(op), Skip::Board | Skip::Mana) || asked_while_entering(op, pending)
    })
}

/// Whether the resolution waits for what enters, and the question on the table
/// is the order of counters, which the entry queue asks before anything else.
fn asked_while_entering(op: &AwaitingOp, pending: &Pending) -> bool {
    matches!(op, AwaitingOp::Entry { .. })
        && matches!(
            pending,
            Pending::YesNo {
                prompt: YesNoPrompt::ApplyAdditionalCountersNext { .. },
                ..
            }
        )
}

/// Resumes `res` past `pending`, which was for a player who has left, as if
/// they had chosen nothing and paid nothing.
pub(crate) fn go_on_without(
    state: &mut GameState,
    res: &mut Resolution,
    pending: &Pending,
) -> Flow {
    let Some(op) = &res.awaiting else {
        return Flow::Complete;
    };
    // The queue asks whoever is left, and resumes the resolution itself.
    if asked_while_entering(op, pending) {
        return Flow::Enter;
    }
    let class = Skip::of(op);
    // COMPAT(rules_revision 6): below it a question with no empty answer ended
    // the whole resolution, and nobody else separated the piles.
    let old = state.rules_revision < 6;
    match (class, pending) {
        (Skip::Board, _) => {
            res.awaiting = None;
            super::run(state, res)
        }
        (Skip::Mana, _) => super::unspent::answer(state, res, None).unwrap_or(Flow::Complete),
        (Skip::Offer, _) => {
            super::token_offer::resume_without(state, res).unwrap_or(Flow::Complete)
        }
        (Skip::Clause, Pending::YesNo { .. }) => super::resume_may_do(state, res, false),
        (Skip::Price, Pending::YesNo { .. }) => super::resume_tax_choice(state, res, false),
        (Skip::No | Skip::NoOrNothing | Skip::Vote, Pending::YesNo { .. }) => {
            super::resume_yes_no(state, res, false)
        }
        (Skip::Nothing | Skip::NoOrNothing, Pending::ChooseCards { .. }) => {
            super::resume(state, res, &[])
        }
        (Skip::Nothing | Skip::NoOrNothing, Pending::ChooseTargets { .. }) => {
            super::resume_targets(state, res, &[], &[])
        }
        (Skip::Vote, Pending::ChooseCastMode { .. }) => {
            super::vote::skip_departed_option_voter(state, res)
        }
        (Skip::Arranged, Pending::Arrange { piles, .. }) => {
            super::resume_arranged(state, res, &vec![Vec::new(); piles.len()])
        }
        (Skip::Source, _) => super::resume_source(state, res, None),
        (Skip::Another, Pending::ChooseCards { .. }) if old => super::resume(state, res, &[]),
        _ if old => Flow::Complete,
        (Skip::Another, _) => another(state, res, pending),
        (Skip::Next, _) => next(state, res),
        (Skip::Unpaid, Pending::ChooseNumber { .. }) => super::resume_with_number(state, res, 0),
        (Skip::Unpaid, Pending::ChooseCastMode { .. }) => {
            super::resume_effect_choice(state, res, usize::MAX)
        }
        _ => undone(state, res),
    }
}

/// A question that waits for the controller to say who answers it.
#[derive(Clone, Debug)]
pub struct StandIn {
    /// What the resolution waits for once somebody does.
    pub(super) op: AwaitingOp,
    /// What the player who left was asked.
    pub(super) question: Pending,
}

/// The instruction is left as it is, and the next one follows.
fn undone(state: &mut GameState, res: &mut Resolution) -> Flow {
    subjects::begin_resume(state, res);
    let since = state.journal.last_seq();
    if matches!(
        res.awaiting,
        Some(AwaitingOp::ChoosePlayerFrom | AwaitingOp::ChoosePlayerEx { .. })
    ) {
        // Nobody was chosen, and what follows does not mean an earlier one.
        res.chosen_player = None;
    }
    res.awaiting = None;
    let flow = super::finish_choice(state, res, since);
    subjects::flush(state, res);
    flow
}

/// The next player is asked for theirs, or what the others said is done.
fn next(state: &mut GameState, res: &mut Resolution) -> Flow {
    if matches!(res.awaiting, Some(AwaitingOp::SecretNumbers { .. })) {
        // It leaves out the number of a player who is no longer there.
        return super::resume_with_number(state, res, 0);
    }
    subjects::begin_resume(state, res);
    let since = state.journal.last_seq();
    let asked = match res.awaiting.take() {
        Some(AwaitingOp::PlayersChooseMode {
            spec,
            remaining,
            chosen,
            ..
        }) => {
            let flow = super::answers::next_mode_chooser(state, res, spec, remaining, chosen);
            subjects::flush(state, res);
            return flow;
        }
        // The instruction has been counted, and the mana of the others is
        // still held.
        Some(AwaitingOp::TappedMana { .. }) => {
            let flow = super::run(state, res);
            subjects::flush(state, res);
            return flow;
        }
        Some(AwaitingOp::ManaChoiceFor {
            next_recipients,
            source,
            amount,
            distribution,
            restriction,
            ..
        }) => super::mana::add_mana_choice_for_queue(
            state,
            res,
            next_recipients,
            source,
            amount,
            distribution,
            restriction,
        ),
        Some(AwaitingOp::SetTeamLife(mut changes)) => {
            changes.retain(|(player, _)| !state.has_left(*player));
            super::life::set_totals(state, res, changes)
        }
        _ => None,
    };
    let flow = match asked {
        Some(pending) => super::next_choice(state, res, since, pending),
        None => super::finish_choice(state, res, since),
    };
    subjects::flush(state, res);
    flow
}

/// Somebody else makes the choice (CR 800.4g). With nobody to make it, no
/// card is chosen, and anything else is left undone.
fn another(state: &mut GameState, res: &mut Resolution, pending: &Pending) -> Flow {
    let (names, options) = stand_ins(state, res, pending);
    match options.as_slice() {
        [] => nobody(state, res, pending),
        [only] => asked_instead(state, res, pending.clone(), *only),
        _ => {
            let op = res.awaiting.take().expect("the question waits");
            res.awaiting = Some(AwaitingOp::StandIn(Box::new(StandIn {
                op,
                question: pending.clone(),
            })));
            Flow::Wait(Pending::ChoosePlayer {
                player: names,
                options,
            })
        }
    }
}

fn nobody(state: &mut GameState, res: &mut Resolution, pending: &Pending) -> Flow {
    if matches!(pending, Pending::ChooseCards { .. }) {
        super::resume(state, res, &[])
    } else {
        undone(state, res)
    }
}

/// The controller of what is resolving, and whom they can name.
///
/// Nobody where the controller has left too: their spell or ability is not in
/// the game any more, and the rule is about one that is. Nobody either where
/// each player does the same in turn, for the leaver is none of them.
fn stand_ins(state: &GameState, res: &Resolution, pending: &Pending) -> (PlayerId, Vec<PlayerId>) {
    let controller = (res.subject.acting_frames.first()).map_or(res.controller, |f| f.controller);
    let Some(asked) = pending.asked() else {
        return (controller, Vec::new());
    };
    let in_turn =
        !res.subject.repeat_frames.is_empty() && res.subject.event_player() == Some(asked);
    if state.has_left(controller) || in_turn {
        return (controller, Vec::new());
    }
    let mut players: Vec<PlayerId> = (state.players.iter())
        .map(|player| player.id)
        .filter(|&player| !state.has_left(player))
        .collect();
    // "If possible": in a game of teams nobody else may be one.
    if state.is_opponent(asked, controller)
        && (players.iter()).any(|&player| state.is_opponent(player, controller))
    {
        players.retain(|&player| state.is_opponent(player, controller));
    }
    (controller, players)
}

/// The controller has named `player`.
pub(super) fn stood_in(
    state: &mut GameState,
    res: &mut Resolution,
    waiting: StandIn,
    player: PlayerId,
) -> Flow {
    res.awaiting = Some(waiting.op);
    asked_instead(state, res, waiting.question, player)
}

/// The same question, put to `player`, about what is still in the game.
fn asked_instead(
    state: &mut GameState,
    res: &mut Resolution,
    mut question: Pending,
    player: PlayerId,
) -> Flow {
    let here = |id: &baylee_core::ids::ObjectId| state.object(*id).is_some();
    let answerable = match &mut question {
        Pending::ChooseCards {
            player: asked,
            options,
            ..
        } => {
            options.retain(here);
            *asked = player;
            !options.is_empty()
        }
        Pending::ChoosePile {
            player: asked,
            piles,
            ..
        } => {
            for pile in piles {
                pile.retain(|id| id.is_face_down_in_pile() || here(id));
            }
            *asked = player;
            true
        }
        Pending::ChoosePlayer {
            player: asked,
            options,
        } => {
            options.retain(|option| !state.has_left(*option));
            *asked = player;
            !options.is_empty()
        }
        Pending::ChooseSubtype { player: asked, .. }
        | Pending::ChooseCardName { player: asked, .. }
        | Pending::ChooseNumber { player: asked, .. } => {
            *asked = player;
            true
        }
        _ => false,
    };
    if !answerable || !question.fit_to_options() {
        return nobody(state, res, &question);
    }
    if let Some(
        AwaitingOp::ChooseNumberEx { chooser: who, .. }
        | AwaitingOp::SecretGuessAnswer { guesser: who, .. },
    ) = &mut res.awaiting
    {
        *who = player;
    }
    Flow::Wait(question)
}
