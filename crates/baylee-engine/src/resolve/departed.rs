//! A question a resolution asked of a player who has left the game since.
//!
//! What it asked of them is neither chosen nor paid (CR 800.4f), and the
//! resolution goes on (CR 608.2m). How it goes on depends on the question, so
//! [`Skip::of`] names every one: a new [`AwaitingOp`] does not compile until
//! somebody has said what becomes of it when its player concedes.

use super::{AwaitingOp, Flow, Resolution};
use crate::choice::{Pending, YesNoPrompt};
use crate::state::GameState;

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
    /// Cards or targets: none.
    Nothing,
    /// A vote for a named option: the next voter.
    Vote,
    /// Cards to put in order, which stay where they are.
    Arranged,
    /// A source of damage: none.
    Source,
    /// A color, a number, a player, a name, a pile: there is no empty answer,
    /// and nobody else can give one. The resolution ends there.
    Ends,
}

impl Skip {
    #[allow(clippy::too_many_lines)] // every question by name, so that none is forgotten
    fn of(op: &AwaitingOp) -> Self {
        match op {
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
            | AwaitingOp::SacrificeChosen { .. }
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
            | AwaitingOp::SearchLibrary { .. }
            | AwaitingOp::PutOntoBattlefield { .. }
            | AwaitingOp::ReturnChosenLinked { .. }
            | AwaitingOp::DiscardThenDraw
            | AwaitingOp::TakeMilled
            | AwaitingOp::FirstPile { .. }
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
            | AwaitingOp::SplitToGraveyard { .. }
            | AwaitingOp::Equalize(_)
            | AwaitingOp::KeepOneOfEach(_)
            | AwaitingOp::DiscardChain { .. }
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
            | AwaitingOp::TwoPilesFirstPile(_)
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
            | AwaitingOp::ChooseCardExArrangeBottom(_) => Skip::Arranged,
            AwaitingOp::DamageShieldSource { .. }
            | AwaitingOp::ShieldFromChosenSource { .. }
            | AwaitingOp::RedirectFromChosenSource { .. }
            | AwaitingOp::ShieldFromChosenSourceWithLifeCondition { .. }
            | AwaitingOp::RedirectNextToChosenSource { .. }
            | AwaitingOp::ShieldNextWithThenFromChosenSource { .. } => Skip::Source,
            AwaitingOp::SourceColor { .. }
            | AwaitingOp::TappedMana { .. }
            | AwaitingOp::ChooseColor
            | AwaitingOp::ChooseCoinRepeatPlayer(_)
            | AwaitingOp::DungeonPlay(_)
            | AwaitingOp::Dungeon { .. }
            | AwaitingOp::MutatePosition
            | AwaitingOp::LinkedPlay { .. }
            | AwaitingOp::ChooseCardName { .. }
            | AwaitingOp::ChooseNumber
            | AwaitingOp::MoveCounter { .. }
            | AwaitingOp::MoveCounters(_)
            | AwaitingOp::PutCounterChoice { .. }
            | AwaitingOp::Colors { .. }
            | AwaitingOp::LandwalkChoice { .. }
            | AwaitingOp::ChooseCreatureType { .. }
            | AwaitingOp::ChooseBasicLandType
            | AwaitingOp::ControlRecipient { .. }
            | AwaitingOp::ChooseEffect { .. }
            | AwaitingOp::ChoosePayCostOrDecline { .. }
            | AwaitingOp::PlayersChooseMode { .. }
            | AwaitingOp::RemoveCountersSelfCreateTokens { .. }
            | AwaitingOp::MaskedCast
            | AwaitingOp::BattleDefeatCast { .. }
            | AwaitingOp::ControlledCard { .. }
            | AwaitingOp::LandMana { .. }
            | AwaitingOp::TextReplacement { .. }
            | AwaitingOp::Damage(_)
            | AwaitingOp::ManaForDamage { .. }
            | AwaitingOp::ManaForNumber { .. }
            | AwaitingOp::DamagePayment { .. }
            | AwaitingOp::SacrificeOpponent { .. }
            | AwaitingOp::RemoveUpToCountersTarget { .. }
            | AwaitingOp::Counters { .. }
            | AwaitingOp::ControlRotation { .. }
            | AwaitingOp::PickSeparator { .. }
            | AwaitingOp::TakePile { .. }
            | AwaitingOp::PickSplitter { .. }
            | AwaitingOp::ChoosePlayerFrom
            | AwaitingOp::ChoosePlayerEx { .. }
            | AwaitingOp::SecretNumbers { .. }
            | AwaitingOp::SecretGuessPickGuesser { .. }
            | AwaitingOp::SecretGuessChoose { .. }
            | AwaitingOp::SecretGuessAnswer { .. }
            | AwaitingOp::RepeatPayUntilNone { .. }
            | AwaitingOp::ManaChoiceFor { .. }
            | AwaitingOp::ClashOpponent { .. }
            | AwaitingOp::ManaUnlessPaidColor { .. }
            | AwaitingOp::ManaChoice { .. }
            | AwaitingOp::ProtectionColor { .. }
            | AwaitingOp::LabelAttacker { .. }
            | AwaitingOp::ChoosePhaseToSkipThisTurn
            | AwaitingOp::TwoPilesPickSeparator(_)
            | AwaitingOp::TwoPilesPickChooser(_)
            | AwaitingOp::TwoPilesChoosePile(_)
            | AwaitingOp::GainControlExRecipient { .. }
            | AwaitingOp::ChooseEffectRestricted { .. }
            | AwaitingOp::ChooseNumberEx { .. }
            | AwaitingOp::PutAttachedHostPlayer(_)
            | AwaitingOp::CreateTokenAttachedPlayer { .. }
            | AwaitingOp::DemonstrateOpponent
            | AwaitingOp::SetTeamLife(_)
            | AwaitingOp::ChooseCardType { .. }
            | AwaitingOp::ProliferatePoison(..) => Skip::Ends,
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
    match (Skip::of(op), pending) {
        (Skip::Board, _) => {
            res.awaiting = None;
            super::run(state, res)
        }
        (Skip::Mana, _) => super::unspent::answer(state, res, None).unwrap_or(Flow::Complete),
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
        _ => Flow::Complete,
    }
}
