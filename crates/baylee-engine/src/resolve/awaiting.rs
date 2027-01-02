//! What a suspended resolution waits for: [`AwaitingOp`].

#[allow(clippy::wildcard_imports)] // the parent's vocabulary
use super::*;

/// What a replaced coin flip continues with once one result remains.
#[derive(Clone, Debug, Hash)]
pub enum CoinContinuation {
    /// The two branches of `Effect::FlipCoin`.
    FlipBranches {
        /// Effects on a win.
        won: &'static [Effect],
        /// Effects on a loss.
        lost: &'static [Effect],
    },
    /// Fiery Gambit's optional next flip at a higher cumulative win count.
    UntilLossOrStop {
        /// Wins already made, including the result just kept.
        wins: u8,
    },
    /// The multi-stage life-exchange coin contest.
    LifeExchange,
    /// Two players' contest with damage on every losing result.
    DamageContest {
        /// Damage dealt to each loser.
        damage: Amount,
        /// The controller's result once known.
        you_heads: Option<bool>,
        /// The opponent's result once known.
        opponent_heads: Option<bool>,
    },
    /// Sequential `Effect::FlipCoins` continuation.
    MultiFlip {
        /// Flips remaining in this batch (including the flip just resolved).
        remaining: u32,
        /// Whether to stop immediately on a loss.
        stop_on_loss: bool,
        /// Instructions run for each won flip.
        per_win: &'static [Effect],
        /// Instructions run after the final flip if none were lost.
        if_won_all: &'static [Effect],
    },
    /// Sequential `Effect::FlipUntilLose` continuation.
    UntilLose {
        /// Optional remaining flip bound (including the flip just resolved).
        max_flips: Option<u8>,
        /// Instructions run for each won flip.
        per_win: &'static [Effect],
        /// Instructions run once flipping stops.
        after: &'static [Effect],
    },
}

/// An operation suspended on a player choice.
#[derive(Clone, Debug)]
pub enum AwaitingOp {
    /// Record a color on the exact source incarnation without changing its colors.
    SourceColor {
        /// The permanent that was present when the question was asked.
        source: baylee_core::ids::DamageSourceRef,
    },
    /// Record a color on the resolution's `SubjectContext` (CR 105.4).
    ChooseColor,
    /// An optional nontargeting choice of a permanent to gain control of.
    ControlChoice(super::control_choice::ControlChoice),
    /// The latest coin flip's winner chooses whether to repeat at a higher stake.
    RepeatCoinLifeStake(super::coin_stakes::CoinDecision),
    /// The controller selects a substitute for a departed coin winner (CR 800.4g).
    ChooseCoinRepeatPlayer(super::coin_stakes::CoinDecision),
    /// A coin-flip replacement asks which result to ignore before continuing.
    CoinFlipIgnore {
        /// The player choosing which results to ignore.
        player: PlayerId,
        /// Remaining results; one is removed per answer until one remains.
        outcomes: Vec<bool>,
        /// The instruction to continue with the remaining result.
        continuation: CoinContinuation,
    },
    /// A library search has found a card to reveal without moving it.
    RevealLibrarySearch,
    /// A vote gathered from each player before its jointly decided effect.
    Vote(super::vote::Vote),
    /// Choose among multiple eligible physical meld partners.
    MeldPartner,
    /// Optional turn-face-up after revealing in `Effect::SetState`.
    SetStateOptionalTurnFaceUp {
        /// Revealed face-down permanent offered to turn face up.
        current: ObjectId,
        /// Remaining candidates in the same `SetState` batch.
        remaining: Vec<ObjectId>,
        /// Candidates that failed to transition so far (fed to `if_cant`).
        failed: Vec<ObjectId>,
    },
    /// Immediate plays offered by a dungeon room.
    DungeonPlay(super::dungeon::Play),
    /// Simultaneous discard or sacrifice payments for a dungeon room.
    DungeonTax(Box<super::dungeon::Tax>),
    /// Resolving venture: choices are dungeon/room pairs, in menu order.
    Dungeon {
        /// Legal dungeon and room destinations.
        choices: Vec<(baylee_core::dungeon::Dungeon, u8)>,
    },
    /// A resolving mutate spell chooses its position in the permanent.
    MutatePosition,

    /// Counter replacement order must finish before the next instruction.
    CounterPlacementChoice,
    /// Competing shield-counter and regeneration replacements.
    ShieldCounterChoice,
    /// Destruction is waiting for its controller to order a damage-clearing replacement.
    DamageClearingChoice,
    /// A damage source chosen for a redirection or reflection shield.
    DamageShieldSource {
        /// The exact recipients and operation waiting for the choice.
        kind: crate::resolve::life::batch57::ChosenShield,
    },
    /// Hand selection accumulated before any cards are discarded.
    DiscardAny(Box<super::discard_any::Selection>),
    /// Exact simultaneous non-symbol tap payment.
    TapGroup(Box<super::tap_group::Selection>),
    /// Choose which regeneration replacement applies before continuing the program.
    RegenerationChoice,
    /// All cards privately inspected by hideaway.
    Hideaway {
        /// Top cards, in their inspection order.
        looked: Vec<ObjectId>,
    },
    /// Manifest dread (CR 701.62a): look at the top two cards of your library,
    /// manifest one of them, and put the rest into your graveyard.
    ManifestDread {
        /// Top cards of the library inspected privately.
        looked: Vec<ObjectId>,
    },
    /// A matching hand card chosen for exile with the resolving source.
    ExileFromHandWithSource {
        /// Also let its controller cast that exact exile incarnation indefinitely.
        cast: bool,
    },
    /// Remaining linked cards that may each be played during this resolution.
    LinkedPlay {
        /// Exact exile incarnations; a later exile never inherits the permission.
        cards: Vec<baylee_core::ids::DamageSourceRef>,
        /// Whether each play creates and casts a copy instead of moving the original.
        copy: bool,
    },
    /// Linked cards returning after their owners answer command-zone replacements.
    ReturnLinkedExile {
        /// Owners' destination zone.
        to: baylee_cards_dsl::ZoneRef,
    },
    /// Card-name choice during a resolving instruction.
    ChooseCardName {
        /// Retain this choice on the originating permanent.
        remember: bool,
    },
    /// An opponent guesses whether the chosen name is in the controller's hand.
    GuessNamedCardInHand {
        /// Who makes the guess.
        guesser: PlayerId,
        /// Card index of the chosen name.
        card: baylee_core::ids::CardIndex,
        /// Face of `card` whose name was chosen.
        face: u8,
        /// The fact hidden from the guesser.
        actual: bool,
    },
    /// Revealed top card waiting for its command-zone replacement.
    NamedTop {
        /// Revealed library card.
        card: ObjectId,
        /// Player receiving the card.
        player: PlayerId,
        /// Destination selected by the name comparison.
        destination: SearchDest,
    },
    /// Ordered graveyard cards, waiting for command-zone replacement decisions.
    GraveyardToTopOrdered {
        /// Library receiving the cards.
        player: PlayerId,
        /// Top-to-bottom order, chosen by the spell's controller.
        cards: Vec<ObjectId>,
    },
    /// Legal graveyard targets waiting for their top-to-bottom order.
    GraveyardToTopOrder {
        /// Targeted library owner.
        player: PlayerId,
    },
    /// A bounded number retained by this exact source permanent.
    ChooseNumber,
    /// Entry replacements interrupt an instruction before its next decision or effect.
    Entry {
        /// Original instruction's suspended operation and question, if any.
        next: Option<Box<(AwaitingOp, Pending)>>,
        /// Work that needs the newly entered permanents before completing this instruction.
        after: Option<super::after_entry::AfterEntry>,
    },
    /// A non-targeted Army choice during amass.
    Amass {
        /// Subtype added in addition to the chosen Army's other types.
        subtype: baylee_core::ids::SubtypeId,
        /// Evaluated number of +1/+1 counters.
        amount: u16,
    },
    /// Non-targeted choice among controlled Jace planeswalker tokens.
    EmpowerJace {
        /// Loyalty counters to put on the chosen Jace token.
        amount: u16,
    },
    /// Actual tapped objects awaiting an energy payment and counter selections.
    TapEnergy(Box<super::tap_energy::Selection>),
    /// A selected pair of permanents waiting for the counter kind to move.
    MoveCounter {
        /// Exact source of the counter.
        from: baylee_core::ids::DamageSourceRef,
        /// Exact destination.
        to: baylee_core::ids::DamageSourceRef,
        /// Kinds that could legally be moved when asked.
        kinds: Vec<baylee_cards_dsl::CounterKind>,
    },
    /// Multi-step or filtered counter move (`Effect::MoveCounters`, CR 122.5).
    MoveCounters(Box<super::counter_move::MoveCountersPlan>),
    /// Generalized counter removal choice (`Effect::RemoveCounters`, CR 122).
    RemoveCountersChoice(Box<super::counter_removal::RemoveCountersPlan>),
    /// Recipients waiting for the controller to pick one counter kind
    /// (`Effect::PutCounterChoice`, CR 122.1).
    PutCounterChoice {
        /// Exact permanent/object incarnations receiving counters.
        objects: Vec<baylee_core::ids::DamageSourceRef>,
        /// Players receiving counters, if any.
        players: Vec<PlayerId>,
        /// Evaluated counter count to place of the chosen kind.
        amount: u16,
    },
    /// Optional attachment confirmation (`Effect::AttachSlot { optional: true }`,
    /// CR 701.3).
    AttachSlot {
        /// Exact attachment permanent incarnations to move onto `host`.
        objects: Vec<baylee_core::ids::DamageSourceRef>,
        /// Exact recipient permanent incarnation or player.
        host: baylee_core::ids::TargetRef,
    },
    /// Counter-bearing permanent and player selections, committed together.
    Proliferate(Box<super::proliferate::Selection>),
    /// Optional energy payment, with unpaid fallback.
    PayEnergy {
        /// Counters to pay.
        amount: u16,
        /// Consequence of declining.
        effect: &'static Effect,
    },
    /// Discard choices for connive or recruit, including replacement resumes.
    Loot(Box<loot::Loot>),
    /// The recipient and offered color combinations are frozen at this instruction.
    Colors {
        /// Exact recipient incarnation.
        target: baylee_core::ids::DamageSourceRef,
        /// Combination selected by the indexed answer.
        options: Vec<baylee_core::color::ColorSet>,
        /// Lifetime of the color replacement.
        duration: baylee_cards_dsl::Duration,
    },
    /// A resolving choice, independent of any as-enters chosen subtype.
    LandwalkChoice {
        /// Additional properties of the matching land.
        lands: &'static baylee_cards_dsl::Filter,
        /// Exact recipients captured before the choice.
        targets: Vec<baylee_core::ids::DamageSourceRef>,
        /// The granted keyword's lifetime.
        duration: baylee_cards_dsl::Duration,
    },
    /// A resolution-time creature-type choice (`Effect::ChooseCreatureType`,
    /// CR 205.3m, CR 608.2d).
    ChooseCreatureType {
        /// One forbidden creature subtype (such as `Wall`), if any.
        exclude: Option<baylee_core::ids::SubtypeId>,
    },
    /// A resolution-time basic land type choice (`Effect::ChooseBasicLandType`).
    ChooseBasicLandType,
    /// The same for a nonbasic one (`Effect::ChooseNonbasicLandType`).
    ChooseNonbasicLandType,
    /// Optional selection of this permanent for fabricate's counters.
    Fabricate {
        /// Exact source before the choice.
        source: baylee_core::ids::DamageSourceRef,
        /// Counters or tokens to produce.
        count: u16,
        /// Servo token definition.
        token: &'static baylee_cards_dsl::TokenDef,
    },
    /// Choose one token created by the preceding instruction for this Equipment.
    AttachCreated {
        /// Exact Equipment incarnation, never a later returning copy.
        source: baylee_core::ids::DamageSourceRef,
    },
    /// Private inspection of one card before choosing whether to reveal it.
    TakeTop {
        /// Card inspected; one element also exposes it to the entitled viewer.
        looked: [ObjectId; 1],
        /// The unchosen card's treatment.
        rest: baylee_cards_dsl::LookRest,
        /// Reveal only once, including across command-zone replacements.
        reveal: bool,
        /// Instructions after a successful move into hand.
        then: &'static [Effect],
    },
    /// Optional disposition after declining the matching inspected card.
    RestTop {
        /// Inspected card, retained for the viewer.
        looked: [ObjectId; 1],
        /// Destination if selected.
        rest: baylee_cards_dsl::LookRest,
    },
    /// A commander selected from its owner's command zone.
    CommanderToHand,
    /// Preserve an object selection while its owners answer zone replacements.
    SelectedCommander {
        /// The choice to resume after every replacement answer.
        operation: Box<AwaitingOp>,
        /// Already selected objects, without asking the selection again.
        chosen: Vec<ObjectId>,
        /// Commander whose owner is answering now.
        asked: ObjectId,
        /// Further owners to ask before moving any selected card.
        remaining: Vec<(PlayerId, ObjectId, bool)>,
    },
    /// The chosen new controller of one remembered permanent.
    ControlRecipient {
        /// Permanent incarnation affected by the pending instruction.
        subject: baylee_core::ids::DamageSourceRef,
    },
    /// The public graveyard card is selected during resolution.
    ChosenGraveyard {
        /// Where it goes.
        destination: SearchDest,
        /// Tapped battlefield arrival.
        tapped: bool,
    },
    /// Retain the selected card across the command-zone replacement question;
    /// neither the selection nor the preceding mill is performed again.
    ChosenGraveyardCommander {
        /// Selected card.
        card: ObjectId,
        /// Selected incarnation.
        version: u32,
        /// Intended destination before the replacement.
        destination: SearchDest,
        /// Tapped battlefield arrival.
        tapped: bool,
    },
    /// An inline choice asked by the resolving instruction.
    ChooseEffect {
        /// The still-available branches, in displayed order.
        choices: Vec<&'static Effect>,
    },
    /// Choose one of several candidate costs to pay or decline to pay any
    /// ([`Effect::PlayerMayPayOneOfCostsOr`]).
    ChoosePayCostOrDecline {
        /// The player deciding.
        player: PlayerId,
        /// Payable non-mana cost options in presented order (`0..costs.len()`);
        /// `index >= costs.len()` means decline.
        costs: Vec<&'static CostPart>,
        /// Fallback effects run if the player declines or fails to pay.
        otherwise: &'static [Effect],
    },
    /// Selected single-part cost from [`Effect::PlayerMayPayOneOfCostsOr`]
    /// waiting on `Pending::ChooseCards` (`min: 0, max: 1`).
    PlayerMayPayChosenCost {
        /// The player paying.
        player: PlayerId,
        /// The chosen non-mana cost part.
        cost: &'static CostPart,
        /// Fallback effects run if no card/permanent is chosen or payment fails.
        otherwise: &'static [Effect],
    },
    /// Sequential per-player modal choice (`Effect::PlayersChooseMode`).
    PlayersChooseMode {
        /// Specification of players, labels, branches, secret flag, and aggregate.
        spec: baylee_cards_dsl::MultiPlayerChoice,
        /// Player currently answering.
        current: PlayerId,
        /// Remaining players in reverse APNAP order (`pop()` yields next).
        remaining: Vec<PlayerId>,
        /// Choices collected so far in APNAP order `(player, mode_index)`.
        chosen: Vec<(PlayerId, u8)>,
    },
    /// Sequential discard for `Effect::CreepingDread`.
    CreepingDread {
        /// Remaining players in reverse APNAP order (`pop()` yields next).
        remaining_players: Vec<PlayerId>,
        /// Card types discarded so far by each player.
        discarded: Vec<(PlayerId, baylee_core::types::TypeSet)>,
        /// Life lost by each qualifying opponent.
        damage: u16,
    },
    /// Target opponent choosing one of the top two cards of your graveyard (`Effect::PhyrexianGrimoire`).
    PhyrexianGrimoire {
        /// Candidate graveyard card IDs.
        cards: Vec<ObjectId>,
    },
    /// Exiled card from `Effect::TaintedPact` waiting for player decision to keep in hand or continue.
    TaintedPact {
        /// Just-exiled card.
        card: ObjectId,
        /// Names exiled so far during this resolution.
        seen_names: Vec<baylee_core::ids::NameRef>,
    },
    /// Searching library for an Aura/attachment that can attach to `host`.
    SearchLibraryAttachedToEvent {
        /// Target permanent incarnation to attach to.
        host: baylee_core::ids::DamageSourceRef,
        /// Library owner whose deck is shuffled on finish.
        library: PlayerId,
    },
    /// Each controller selects a tied maximum before one atomic exchange.
    ExchangeGreatest(Box<super::greatest_exchange::Selection>),
    /// A minimum-power creature chosen without targeting.
    DestroyWeakest {
        /// Ignore regeneration shields.
        no_regen: bool,
    },
    /// Remove a chosen number of counters from `source` and create that many
    /// `token` tokens stamped with `Rider::CreatedBy(source)` (Tetravus).
    RemoveCountersSelfCreateTokens {
        /// The permanent incarnation the counters are removed from.
        source: baylee_core::ids::DamageSourceRef,
        /// Which counter kind to remove.
        kind: baylee_cards_dsl::CounterKind,
        /// Which token to create for each counter removed.
        token: &'static baylee_cards_dsl::TokenDef,
    },
    /// A chosen exiled card is waiting for its counters to be removed.
    RemoveCountersFromChosenExile {
        /// Relation the chosen card's owner must satisfy.
        owner: PlayerRel,
        /// Which counter kind to remove.
        kind: baylee_cards_dsl::CounterKind,
        /// Exact number of counters to remove.
        n: u16,
    },
    /// Exile any number of tokens created by `source` and put that many `kind`
    /// counters on `source` (Tetravus).
    ExileTokensCreatedWithThisForCounters {
        /// The permanent incarnation that created the tokens.
        source: baylee_core::ids::DamageSourceRef,
        /// Which counter kind to put on `source`.
        kind: baylee_cards_dsl::CounterKind,
    },
    /// One player's turn in Eureka's repeating APNAP loop.
    Eureka {
        /// The player currently choosing a permanent card from hand (or none).
        player: PlayerId,
        /// Players still to be asked in the current round.
        remaining_in_round: Vec<PlayerId>,
        /// Whether any player has put a permanent onto the battlefield in the current round.
        any_put_this_round: bool,
        /// Which cards in hand may be put onto the battlefield.
        filter: &'static baylee_cards_dsl::Filter,
    },
    /// A non-targeted, optional behold from hand or battlefield.
    Behold {
        /// Instructions following a successful behold.
        then: &'static [Effect],
    },
    /// Optional face-down cast from the resolving ability controller's hand.
    MaskedCast,
    /// Optional transformed-face cast from this exact exile incarnation.
    BattleDefeatCast {
        /// The physical card exiled by the defeat instruction.
        card: baylee_core::ids::DamageSourceRef,
    },
    /// An untargeted, optional new host for an Aura on the battlefield
    /// (`Effect::DestroyEventThenMayReattach`): none chosen leaves it where
    /// it is.
    AttachAura {
        /// The exact Aura incarnation the choice is about.
        aura: baylee_core::ids::DamageSourceRef,
    },
    /// Mandatory host choice for Takklemaggot returning from the graveyard
    /// under its owner's control (`Effect::TakklemaggotDeath`).
    TakklemaggotAttach {
        /// The exact graveyard Aura incarnation returning to the battlefield.
        aura: baylee_core::ids::DamageSourceRef,
    },
    /// The controller chooses a card before taking control of its player.
    ControlledCard {
        /// Player whose card will be played.
        player: PlayerId,
    },
    /// Hand a mandatory sequence of land mana activations to the driver.
    LandMana {
        /// Player instructed to activate their lands.
        player: PlayerId,
        /// Receiver of the unspent mana afterward.
        beneficiary: PlayerId,
    },
    /// A directed replacement of one printed color or basic-land-type word.
    TextReplacement {
        /// Exact target incarnation.
        target: baylee_core::ids::DamageSourceRef,
        /// Word family being replaced.
        kind: baylee_cards_dsl::TextWordKind,
        /// Whether the change ends with the turn.
        this_turn: bool,
    },
    /// Damage waiting for replacement ordering or simultaneous prevention.
    Damage(Box<life::DamageResolution>),
    /// Mana may be generated before choosing the amount to spend.
    ManaForDamage {
        /// Player who may generate and spend mana.
        player: PlayerId,
        /// Damage before prevention.
        amount: u32,
    },
    /// Mana generation before choosing a number to pay.
    ManaForNumber {
        /// Player who will choose and pay.
        player: PlayerId,
        /// Minimum permitted payment.
        min: u32,
        /// Maximum permitted payment before affordability.
        max: u32,
        /// Effects to run after payment.
        then: &'static [Effect],
    },
    /// Mana generation has ended; the player chooses the actual payment.
    DamagePayment {
        /// Player paying from their floating pool.
        player: PlayerId,
        /// Damage before prevention.
        amount: u32,
    },
    /// Choose which opponent selects this player's sacrificed permanent.
    SacrificeOpponent {
        /// The player sacrificing and choosing an opponent.
        player: PlayerId,
        /// Their permanents the opponent may select.
        options: Vec<ObjectId>,
    },
    /// An opponent chooses one of the sacrificing player's permanents.
    SacrificeChosen {
        /// Player sacrificing the opponent's selection.
        player: PlayerId,
    },
    /// A bounded counter removal distributes its maximum over the kinds present.
    RemoveUpToCountersTarget {
        /// Exact targeted permanent, not a later incarnation.
        target: baylee_core::ids::DamageSourceRef,
        /// Kind this numeric question concerns.
        kind: baylee_cards_dsl::CounterKind,
        /// Kinds not asked about yet.
        remaining: Vec<baylee_cards_dsl::CounterKind>,
        /// Overall printed maximum.
        maximum: u16,
        /// Counters already removed by this instruction.
        removed: u16,
    },
    /// Whether a bounded removal continues with another kind of counter.
    ContinueRemovingCounters {
        /// Exact targeted permanent, not a later incarnation.
        target: baylee_core::ids::DamageSourceRef,
        /// Kinds not asked about yet.
        remaining: Vec<baylee_cards_dsl::CounterKind>,
        /// Overall printed maximum.
        maximum: u16,
        /// Counters already removed by this instruction.
        removed: u16,
    },
    /// Choosing a number of counters while resolving a bounded placement.
    Counters {
        /// Incarnation receiving the counters.
        target: ObjectId,
        /// Its zone-change version.
        version: u32,
        /// Counter kind.
        kind: baylee_cards_dsl::CounterKind,
        /// Maximum total after placement and replacement effects.
        maximum: u16,
    },
    /// Choose a creature you control to become your Ring-bearer (`CR 701.54a`).
    ChooseRingBearer,
    /// An owner orders simultaneous graveyard arrivals before the next
    /// instruction or a choice that instruction produced.
    GraveyardOrder {
        /// The interrupted choice, if the instruction also asked one.
        next: Option<Box<(AwaitingOp, Pending)>>,
    },

    /// A private inspection; the empty acknowledgement changes no cards.
    InspectHand,
    /// A private top-card selection whose remainder stays on top.
    PrivateTopPick {
        /// Complete inspected subset.
        looked: Vec<ObjectId>,
    },
    /// Choosing cards from this player's own hand to put on top.
    HandToTopChoice {
        /// Hand owner and chooser.
        player: PlayerId,
        /// Subsequent players in APNAP order (empty for single-player effects).
        remaining: Vec<PlayerId>,
        /// Number of cards each remaining player must put on top.
        count: u8,
    },
    /// Ordering the selected hand cards on top of this player's library.
    HandToTop {
        /// Hand owner and chooser.
        player: PlayerId,
        /// Subsequent players in APNAP order (empty for single-player effects).
        remaining: Vec<PlayerId>,
        /// `Some(n)` for `PutFromHandOnTopFor`, `None` for `PutHandOnTop`.
        count: Option<u8>,
    },
    /// Ordered hand-to-library movement after a commander replacement decision.
    HandToTopPlace {
        /// Owner of the hand and library.
        player: PlayerId,
        /// Subsequent players in APNAP order (empty for single-player effects).
        remaining: Vec<PlayerId>,
        /// `Some(n)` for `PutFromHandOnTopFor`, `None` for `PutHandOnTop`.
        count: Option<u8>,
    },
    /// A dynamic search that gathers all choices before moving cards.
    DirectedSearch(Box<super::directed_search::Selection>),
    /// Another player's repeatable graveyard selection.
    RepeatedGraveyardChoice(Box<super::repeated_graveyard_choice::Selection>),
    /// The controller chooses from a filtered hand while privately seeing all of it.
    PrivateHandDiscard {
        /// Entire inspected hand, including unselectable cards.
        inspected: Vec<ObjectId>,
        /// Player who discards the selected cards.
        player: PlayerId,
        /// Still selectable matching cards.
        options: Vec<ObjectId>,
        /// Number still required across bounded answer batches.
        remaining: u32,
        /// Choices held until the complete discard is selected.
        selected: Vec<ObjectId>,
    },
    /// Optional search consent, before revealing any private library cards.
    MaySearchBasicLand {
        /// The player permitted to search their own library.
        player: PlayerId,
        /// Maximum number of basic lands to find, tapped on the battlefield.
        count: u8,
    },
    /// A land whose linked counters this source has not yet removed.
    LinkedCounterCleanup {
        /// Source incarnation.
        version: u32,
        /// Counter kind.
        kind: baylee_cards_dsl::CounterKind,
    },
    /// Rotation direction, chosen by the neighbour to receive from.
    ControlRotation {
        /// Living seats in table order at the time of the choice.
        seats: Vec<PlayerId>,
    },
    /// A search whose second find must share a land subtype with its first.
    SharedLandSearch(Box<super::shared_land::Selection>),
    /// Multi-bucket library search sharing one inspection, shuffle, and takeover.
    SearchLibraryEach(Box<super::each_search::Selection>),
    /// A search whose finds stay where they are (`Effect::SearchAndReveal`).
    SearchRevealed(Box<super::search_revealed::Selection>),
    /// Search result awaiting a comparison with a captured mana value.
    SearchUpgrade {
        /// Normal search, or Opposition Agent's replacement.
        operation: Box<AwaitingOp>,
        /// Amount evaluated before searching.
        value: u32,
    },
    /// All players finish searching before any finds are moved.
    SearchGroup(Box<super::search_group::Selection>),
    /// A library search: chosen cards go to `finds`, positionally.
    ///
    /// The library is always shuffled afterwards. Of the 1014 printed cards
    /// that search your library, three do not say "then shuffle", and all
    /// three empty the library instead — so a flag here could only ever be a
    /// way to leak the library order by accident.
    SearchLibrary {
        /// Exact library segment visible while this search is pending.
        inspected: Vec<ObjectId>,
        /// Where each found card goes, in order.
        finds: &'static [baylee_cards_dsl::effect::Find],
        /// Whether the found cards are shown to everyone first.
        ///
        /// Derived, not declared: a search narrower than "a card" that
        /// ends somewhere hidden reveals what it found. Every printed
        /// card that reveals matches that rule, and none that keeps its
        /// find secret does — so a card cannot get it wrong.
        reveal: bool,
        /// **Whose library was searched**, which is the one shuffled —
        /// not always the controller's, for the reason
        /// [`AwaitingOp::Scry`]'s `player` gives: Path to Exile's victim
        /// searches their own library, and shuffling the caster's instead
        /// left the searched library in the order its owner had just seen.
        library: PlayerId,
        /// Who the finds are for: the hand a find goes to and the player
        /// who controls one put onto the battlefield. The searcher, except
        /// that Bribery's caster searches an opponent's library and takes
        /// the creature.
        receiver: PlayerId,
        /// `Some(n)` when the finds are not placed by `finds` at all: an
        /// opponent chooses `n` of them for the graveyard and the rest go to
        /// the hand (`Effect::SearchOpponentSplits`).
        split: Option<u8>,
    },
    /// After `PutFromHandOntoBattlefield`: the chosen card goes onto the
    /// battlefield under the resolving controller's control.
    PutOntoBattlefield {
        /// Entry state captured by the effect.
        tapped: bool,
        /// Attach to the source permanent if the put card is an Equipment (Tony Stark).
        attach_to_source_if_equipment: bool,
    },
    /// After `PlayerMayGetPoisonOr`: the player chooses whether to get poison counters.
    PlayerMayGetPoison {
        /// The player deciding.
        player: PlayerId,
        /// Number of poison counters.
        amount: u32,
        /// The fallback effect when they decline.
        effect: &'static Effect,
    },
    /// After `MayExileFromYourGraveyardThen`: the player decides whether to exile cards from their graveyard, then chooses them.
    MayExileFromGraveyardThen {
        /// Eligible cards in the controller's graveyard.
        options: Vec<ObjectId>,
        /// How many cards must be exiled.
        count: u8,
        /// Effects to run if they do.
        then: &'static [Effect],
    },
    /// Scry 1 preceding an explore (Twists and Turns).
    ExploreScry {
        /// Controller of the exploring creature.
        player: PlayerId,
        /// The exploring creature spec.
        target: TargetSpec,
        /// Remaining scry-1 steps before the explore itself.
        remaining: u8,
    },
    /// After `ReturnChosenLinkedToBattlefield`: the chosen card returns to
    /// the battlefield under your control, and optionally every other card
    /// exiled with the source returns to its owner's hand.
    ReturnChosenLinked {
        /// All cards in exile linked to the source at resolution time.
        all_linked: Vec<ObjectId>,
        /// Whether every other linked card goes to its owner's hand.
        other_to_hand: bool,
    },
    /// After `DiscardUpToThenDraw`: the chosen cards are discarded and as
    /// many are drawn.
    DiscardThenDraw,
    /// After `MillMayTakeOne`: the card named goes to its owner's hand.
    TakeMilled,
    /// `RevealAndSeparate` at a table with several opponents: the
    /// controller names the one who separates.
    PickSeparator {
        /// The revealed cards, still in the library.
        cards: Vec<ObjectId>,
    },
    /// After the opponent named the first pile: the controller chooses one.
    FirstPile {
        /// The revealed cards, still in the library.
        cards: Vec<ObjectId>,
    },
    /// After the controller chose a pile: it goes into the hand, the other
    /// into the graveyard.
    TakePile {
        /// The two piles, in the order they were offered.
        piles: Vec<Vec<ObjectId>>,
    },
    /// After `Cascade` exiled its hit and asked whether to cast it: the
    /// rest of what it exiled goes to the bottom either way, the hit with
    /// them unless the answer was yes.
    CascadeCast {
        /// The nonland card that stopped the exiling.
        hit: ObjectId,
        /// Every other card exiled on the way.
        rest: Vec<ObjectId>,
    },
    /// After `MayCastTarget` asked whether to cast its target: a yes is a
    /// cast made as this resolution ends (CR 608.2g).
    CastTarget {
        /// The card.
        card: ObjectId,
        /// Its identity when asked (CR 400.7).
        version: u32,
        /// "If you do, you can't cast additional spells this turn."
        then_no_more_spells: bool,
        /// "Mana of any type can be spent to cast that spell."
        any_mana: bool,
    },
    /// A graveyard-only search must find a match when one exists.
    GraveyardFind {
        /// Where the card goes.
        find: &'static baylee_cards_dsl::effect::Find,
    },
    /// Whether to include the library in the choice of search zones.
    ConfirmLibrarySearch {
        /// What may be found in the library.
        filter: &'static baylee_cards_dsl::Filter,
        /// Where the card goes.
        find: &'static baylee_cards_dsl::effect::Find,
    },
    /// Whether to search at all, asked of the searching player before an
    /// opponent's Opposition Agent takes the search over
    /// (`search::begin_optional_search_under_takeover`).
    ConfirmOptionalSearch {
        /// What may be found.
        filter: &'static baylee_cards_dsl::Filter,
        /// Where each find goes.
        finds: &'static [baylee_cards_dsl::effect::Find],
    },
    /// After `LookAtTopMayPut` asked about a matching top card: named, it
    /// goes where `matched` says; not named, `otherwise`.
    MayPutTop {
        /// The card that was looked at.
        card: ObjectId,
        /// Where it goes when the player puts it there.
        matched: baylee_cards_dsl::effect::Find,
        /// Where it goes when they don't.
        otherwise: SearchDest,
    },
    /// Scry: chosen cards go to the bottom, the rest stays on top.
    Scry {
        /// **Whose library the cards came out of**, which is not always the
        /// controller's: Jace, the Mind Sculptor's +2 looks at the top card
        /// of *target player's* library and bottoms it into *that player's*
        /// library, while the controller is the one deciding. Reading
        /// `res.controller` here moved the card from one player's library
        /// into another's.
        player: PlayerId,
        /// `Some(n)` for a true `Effect::Scry` (`CR 701.22a–d`) so finishing
        /// the arrangement emits `GameEvent::PlayerScried { player, count: n }`;
        /// `None` for `Effect::ScryFor` ("look at the top card of target
        /// player's library; you may put it on the bottom"), which is not a
        /// scry keyword action.
        scried_count: Option<u8>,
    },
    /// Surveil: chosen cards go to the graveyard, the rest stays on top
    /// (CR 701.25a).
    ///
    /// No `player` field beside [`Self::Scry`]'s: a surveil is always the
    /// controller's own library, and the graveyard the cards land in is the
    /// owner's whatever a card might say. See [`Effect::Surveil`] for why
    /// there is no version of this that names somebody else.
    Surveil {
        /// Requested surveil count (`>= 1`) for `GameEvent::PlayerSurveilled`.
        surveilled_count: u8,
    },
    /// Optional graveyard placement after a nonland was revealed by explore.
    Explore {
        /// The exploring creature's controller.
        player: PlayerId,
    },
    /// The controller decides whether to take an optional clause
    /// ([`Effect::MayDo`]).
    MayDo {
        /// What runs on a yes.
        effects: &'static [Effect],
        /// "Do this only once each turn" ([`Effect::MayDoOnceEachTurn`]):
        /// the source and ability index a yes writes into
        /// `GameState::ability_fires`, the per-turn tally that is cleared as
        /// each turn begins. `None` for a plain "you may".
        once_each_turn: Option<(baylee_core::ids::DamageSourceRef, u32)>,
    },
    /// A card's owner picks the end of their library it goes to
    /// ([`Effect::OwnerPutsOnTopOrBottom`]).
    TopOrBottom {
        /// The card that is going.
        card: ObjectId,
        /// Its owner, whose library it is.
        owner: PlayerId,
    },
    /// After one of `RevealTopOnePerType`'s questions: the chosen card goes
    /// into the hand, and the next card type is asked.
    OnePerType {
        /// The revealed cards, in the order they were on top.
        revealed: Vec<ObjectId>,
        /// The position in [`CARD_TYPES`] to ask from next.
        next: usize,
    },
    /// A player decides whether to pay mana: a tax
    /// (`Effect::PlayerMayPayOr`, `Effect::PlayerMayPayManaOr`, whose effect
    /// runs on a refusal) or a price (`Effect::PlayerMayPayThen`,
    /// `Effect::PlayerMayPayManaThen`, whose effects run on a payment).
    PlayerMayPay {
        /// The player deciding.
        player: PlayerId,
        /// The mana to pay: generic for the first two, as printed for the
        /// other two.
        cost: baylee_core::mana::ManaCost,
        /// Consequence of the payment or its refusal.
        outcome: ManaPaymentOutcome,
    },
    /// Optional life payment, distinct from mana payment windows.
    PlayerMayPayLife {
        /// Paying player.
        player: PlayerId,
        /// Resolved life amount.
        amount: u32,
        /// What follows payment or refusal.
        outcome: LifePaymentOutcome,
    },
    /// Optional fixed-count sacrifice, before the yes/no or object answer.
    SacrificePayment {
        /// Player deciding.
        player: PlayerId,
        /// Eligible objects, captured before payment.
        options: Vec<ObjectId>,
        /// Exact count to pay together.
        count: u8,
        /// Consequence of paying (`on_payment: true`) or not paying (`false`).
        effect: &'static Effect,
        /// Whether `effect` runs when paid (`true`) or when declined (`false`).
        on_payment: bool,
    },
    /// A mandatory sacrifice followed by a test of its departing characteristics.
    SacrificeAndIf {
        /// Filter evaluated immediately before the sacrifice.
        check: &'static baylee_cards_dsl::Filter,
        /// Conditional follow-up.
        effect: &'static Effect,
    },
    /// A player decides whether to pay a non-mana cost by naming what pays
    /// it ([`Effect::PlayerMayPayCostOr`]). Naming nothing is declining.
    PlayerMayPayCost {
        /// Run the effect on successful payment instead of refusal.
        on_payment: bool,
        /// The player deciding.
        player: PlayerId,
        /// The one part they may pay.
        cost: &'static CostPart,
        /// The effect to run when they don't pay.
        effect: &'static Effect,
    },
    /// Top-of-library reorder (Sensei's Divining Top), of `player`'s
    /// library (Natural Selection looks at another player's).
    ReorderTopLibrary {
        /// Whose library.
        player: PlayerId,
    },
    /// A relative player bottoms a card from their hand (Vendilion Clique).
    BottomFromHand {
        /// Whose hand.
        player: PlayerId,
        /// What "if you do" adds, run only once a card was bottomed.
        then: &'static [Effect],
    },
    /// After `ChangeTarget` or `ChooseNewTargets`: the next target of the
    /// spell being changed is asked about (CR 115.7, `retarget`). Boxed, as
    /// the change carries two lists.
    NewTargets(Box<retarget::Retarget>),
    /// After `WishToHand`: the chosen card, if any, goes to its owner's hand.
    WishToHand,
    /// First branch of `Effect::Learn` (`CR 701.46a–b`): if a Lesson card was
    /// chosen from outside the game, reveal it and put it into hand; otherwise
    /// offer the optional rummage ("discard a card to draw a card").
    LearnWish,
    /// After `DigRest`: the unpicked cards go to the bottom in the
    /// player's chosen order.
    DigBottom,
    /// After a taken-over search: the found card goes to exile playable
    /// by the agent (Opposition Agent).
    SearchTakeover {
        /// Exact library segment visible while this search is pending.
        inspected: Vec<ObjectId>,
        /// The player taking the search over.
        agent: PlayerId,
        /// The search's own [`AwaitingOp::SearchLibrary`] fields, for the
        /// searching player to finish it with if the agent leaves the game
        /// before choosing (CR 800.4a).
        finds: &'static [baylee_cards_dsl::effect::Find],
        /// See [`AwaitingOp::SearchLibrary`].
        reveal: bool,
        /// The searching player, whose own library it is — the one the
        /// agent is controlling while they search (a takeover reaches only
        /// a player searching their own library).
        library: PlayerId,
        /// See [`AwaitingOp::SearchLibrary`].
        split: Option<u8>,
    },
    /// After a split search found more cards than the opponent chooses, at a
    /// table with several opponents: the controller names the one who
    /// chooses (CR 700.2e's rule for a mode another player chooses).
    PickSplitter {
        /// The cards found, still in the library.
        found: Vec<ObjectId>,
        /// How many the opponent sends to the graveyard.
        count: u8,
        /// The library searched, shuffled at the end.
        library: PlayerId,
        /// Whose hand the rest go to.
        receiver: PlayerId,
    },
    /// After the opponent chose which found cards go to the graveyard: the
    /// chosen ones do, the rest go to the hand, and the library is shuffled.
    SplitToGraveyard {
        /// The cards found, still in the library.
        found: Vec<ObjectId>,
        /// The library searched.
        library: PlayerId,
        /// Whose hand the rest go to.
        receiver: PlayerId,
    },
    /// Collect all keep choices before sacrificing or discarding together.
    Equalize(Box<equalize::Selection>),
    /// Choose one permanent per listed kind before sacrificing the rest together.
    KeepOneOfEach(Box<keep_one_of_each::Selection>),
    /// After `DiscardForPlayers`: discard the chosen cards, then ask the
    /// next remaining player.
    DiscardChain {
        /// The player currently discarding.
        player: PlayerId,
        /// Cards each player must discard.
        count: u8,
        /// Players still to choose.
        remaining: Vec<PlayerId>,
        /// Private choices accumulated before any card moves.
        selected: Vec<(ObjectId, PlayerId)>,
        /// Cards the resolving controller draws for players unable to discard.
        draws: u32,
    },
    /// After `DestroyChosenForPlayers`: record the chosen permanent, ask the
    /// next remaining player in APNAP order, and destroy every choice together
    /// once all have answered (CR 101.4, CR 603.10a).
    DestroyChosen {
        /// Player answering the open choice.
        asked: PlayerId,
        /// What may be destroyed.
        filter: &'static baylee_cards_dsl::Filter,
        /// Players still to choose, in APNAP order.
        remaining: Vec<PlayerId>,
        /// Choices already made and held until every player has answered.
        chosen: Vec<(PlayerId, baylee_core::ids::DamageSourceRef)>,
    },
    /// After `SacrificeFilter`: record the chosen permanent, ask the next
    /// remaining player in APNAP order, and sacrifice every choice together
    /// once all have answered (CR 101.4, CR 603.10a).
    SacrificeFilter {
        /// Player answering the open choice.
        asked: PlayerId,
        /// What may be sacrificed.
        filter: &'static baylee_cards_dsl::Filter,
        /// Players still to choose, in APNAP order.
        remaining: Vec<PlayerId>,
        /// Choices already made and held until every player has answered.
        chosen: Vec<(PlayerId, baylee_core::ids::DamageSourceRef)>,
    },
    /// After `PutCountersOnChosenControlled` (`DB$ Blight`): record the chosen
    /// permanent, ask the next remaining player in APNAP order, and place the
    /// counters once all have answered (`CR 101.4`, `CR 701.68`).
    PutCountersOnChosenControlled {
        /// Player answering the open choice.
        asked: PlayerId,
        /// Matching permanent filter.
        filter: &'static baylee_cards_dsl::Filter,
        /// Counter kind placed on each chosen permanent.
        kind: baylee_cards_dsl::CounterKind,
        /// Number of counters placed on each chosen permanent.
        count: u16,
        /// Players still to choose, in APNAP order.
        remaining: Vec<PlayerId>,
        /// Choices already made and held until every player has answered.
        chosen: Vec<(PlayerId, baylee_core::ids::DamageSourceRef)>,
    },
    /// After `SacrificeOneThen`: sacrifice the chosen permanent, and `then`
    /// if it matched `if_it_was` as it last was on the battlefield.
    SacrificeOneThen {
        /// What it must have been.
        if_it_was: &'static baylee_cards_dsl::Filter,
        /// What happens if it was.
        then: &'static [baylee_cards_dsl::Effect],
    },
    /// After `SacrificeAmountOrLose`: sacrifice every chosen permanent in
    /// one event (Lich).
    SacrificeAllChosen,
    /// After `ReturnChosenToHand`: record the chosen permanent, ask the next
    /// remaining player in APNAP order, and put every choice into its owner's
    /// hand together once all have answered (CR 101.4, CR 603.10a).
    ReturnChosen {
        /// Player answering the open choice.
        asked: PlayerId,
        /// What may be returned.
        filter: &'static baylee_cards_dsl::Filter,
        /// Players still to choose, in APNAP order.
        remaining: Vec<PlayerId>,
        /// Choices already made and held until every player has answered.
        chosen: Vec<(PlayerId, baylee_core::ids::DamageSourceRef)>,
    },
    /// After `UntapChosen`: untap what was chosen.
    UntapChosen,
    /// After `ChooseYoursThen`: `then` happens to the chosen permanent.
    ChooseYoursThen {
        /// What happens to it.
        then: &'static [Effect],
    },
    /// After `PreventNextFromChosenSource` / `PreventFromChosenSource`: the
    /// shield(s) wait for the chosen source.
    ShieldFromChosenSource {
        /// Recipients protected by the created shield(s).
        protects: Vec<crate::prevention::Shielded>,
        /// Consume after the next matching damage event (`true`) or last until
        /// cleanup (`false`).
        next_only: bool,
        /// What the source had to be, and must still be.
        sources: &'static baylee_cards_dsl::Filter,
        /// Only its combat damage.
        combat_only: bool,
        /// How much of the instance is still dealt.
        all_but: u8,
        /// The controller gains what it prevents.
        gain_life: bool,
    },
    /// After `RedirectNextFromChosenSource`: the shield on the creature
    /// waits for the chosen source.
    RedirectFromChosenSource {
        /// The creature, as the object it was when the ability resolved.
        protects: crate::prevention::Shielded,
    },
    /// After `Populate`: copy the chosen creature token.
    Populate,
    /// After a top-card choice: move the selected cards, then their remainder.
    DigRest {
        /// Destination of the selected cards.
        found: baylee_cards_dsl::Find,
        /// The looked-at cards not chosen.
        rest: Vec<ObjectId>,
        /// The selected card is public before it changes zones.
        reveal: bool,
        /// Where the unselected cards go, including any library ordering.
        destination: dig::RestDestination,
    },
    /// After `LookAtTopKeepBottomPlay`'s first question: the chosen card
    /// goes to the hand, and the bottom card is asked of the rest.
    KeepThenBottom {
        /// The looked-at cards.
        looked: Vec<ObjectId>,
    },
    /// After its second question: the chosen card goes to the bottom, and
    /// the rest are exiled and may be played this turn.
    BottomThenPlay {
        /// The looked-at cards still in the library.
        rest: Vec<ObjectId>,
    },
    /// After `PayLifeOrPutBackDrawn`'s choice of drawn cards: ask which of
    /// them go back.
    ChooseDrawn {
        /// The life each one kept costs.
        life: u16,
    },
    /// After its second question: the chosen go on top in the order named,
    /// and each of the rest costs `life`.
    PayOrPutBack {
        /// The drawn cards chosen.
        cards: Vec<ObjectId>,
        /// The life each one kept costs.
        life: u16,
    },
    /// After `ChooseExiledToPlay`: the chosen card may be played this turn.
    GrantPlay {
        /// "Without paying its mana cost".
        free: bool,
    },
    /// Chosen hand cards go on top of the library in chosen order.
    PutBackOnTop,
    /// "Put any number of cards from your hand on the bottom of your
    /// library" (`Effect::PutAnyFromHandOnBottom`).
    HandToBottom,
    /// The player `Effect::ChoosePlayerFrom` asked for.
    ChoosePlayerFrom,
    /// Filtered player choice with remember & follow-up (`Effect::ChoosePlayerEx`).
    ChoosePlayerEx {
        /// Whether the chosen seat is appended to `SubjectContext::remembered_players`.
        remember: bool,
        /// Follow-up effects run with `PlayerRel::Chosen` bound to the chosen player.
        then: &'static [Effect],
    },
    /// Simultaneous secret number choices (`Effect::SecretChooseNumbers`).
    SecretNumbers {
        /// Player currently choosing their secret number.
        current: PlayerId,
        /// Remaining players yet to choose in APNAP order.
        remaining: std::collections::VecDeque<PlayerId>,
        /// Secret choices already collected from earlier seats.
        chosen: Vec<(PlayerId, u32)>,
        /// Inclusive lower bound of the offered choice range.
        min: u32,
        /// Inclusive upper bound of the offered choice range.
        max: u32,
        /// Outcome branches and memory settings.
        spec: baylee_cards_dsl::SecretNumberChoice,
        /// Original instruction re-queued while draining follow-up steps.
        op: Effect,
    },
    /// Choosing which opponent guesses (`Effect::SecretNumberGuess`).
    SecretGuessPickGuesser {
        /// Inclusive lower bound of the secret range.
        min: u8,
        /// Inclusive upper bound of the secret range.
        max: u8,
        /// Whether chosen numbers are recorded on the source permanent.
        track_used_on_source: bool,
        /// Effects run if the guess matches.
        on_correct: &'static [Effect],
        /// Effects run if the guess does not match.
        on_wrong: &'static [Effect],
    },
    /// Controller secretly chooses an unused number (`Effect::SecretNumberGuess`).
    SecretGuessChoose {
        /// Opponent who will guess the chosen number.
        guesser: PlayerId,
        /// Inclusive lower bound of the guesser's range.
        min: u8,
        /// Inclusive upper bound of the guesser's range.
        max: u8,
        /// Unused numbers available for the controller to pick.
        allowed: Vec<u8>,
        /// Whether chosen numbers are recorded on the source permanent.
        track_used_on_source: bool,
        /// Effects run if the guess matches.
        on_correct: &'static [Effect],
        /// Effects run if the guess does not match.
        on_wrong: &'static [Effect],
    },
    /// Guesser guesses the secretly chosen number (`Effect::SecretNumberGuess`).
    SecretGuessAnswer {
        /// Opponent guessing the secret number.
        guesser: PlayerId,
        /// Secret number chosen by the controller.
        secret: u8,
        /// Effects run if the guess matches.
        on_correct: &'static [Effect],
        /// Effects run if the guess does not match.
        on_wrong: &'static [Effect],
    },
    /// Cyclic repeat-pay-until-none (`Effect::RepeatEachPlayerPayUntilNone`, *Plague of Vermin*).
    RepeatPayUntilNone {
        /// Player currently choosing an amount to pay.
        current: PlayerId,
        /// Whether any player has paid a nonzero amount in the current full cycle.
        paid_any_in_cycle: bool,
        /// Remaining seats in the current cycle.
        remaining_in_cycle: std::collections::VecDeque<PlayerId>,
        /// Cumulative amounts paid by each seat across all cycles.
        totals: Vec<(PlayerId, u32)>,
        /// Resource kind paid on each turn of the loop.
        kind: baylee_cards_dsl::VariablePayKind,
        /// Optional per-choice ceiling evaluated per player.
        max_per_player: Option<Amount>,
        /// Effects executed once per player who paid a positive total.
        then_per_player: &'static [Effect],
        /// Original instruction re-queued while draining follow-up steps.
        op: Effect,
    },
    /// Multi-recipient mana color choice (`Effect::AddManaChoiceFor`), continuing
    /// through remaining living recipients in APNAP order once the current
    /// recipient finishes their picks.
    ManaChoiceFor {
        /// Player currently choosing color(s) and receiving mana.
        recipient: PlayerId,
        /// Remaining colors available for the current recipient's picks.
        colors: Vec<ManaColor>,
        /// Whether each pick for the current recipient must be a distinct color.
        distinct: bool,
        /// Picks remaining for the current recipient (including the one pending).
        remaining: u16,
        /// Mana added per pick when `by_color` is `None`.
        per_pick: u16,
        /// Per-color devotion totals when `amount` is `Amount::DevotionToManaColor`.
        by_color: Option<[u16; 6]>,
        /// Optional spending restriction on the produced mana.
        restriction: Option<baylee_cards_dsl::effect::ManaRestriction>,
        /// Subsequent living recipients to process in APNAP order.
        next_recipients: std::collections::VecDeque<PlayerId>,
        /// Mana source definition for subsequent recipients.
        source: baylee_cards_dsl::effect::ManaSource,
        /// Amount expression re-evaluated per subsequent recipient.
        amount: Amount,
        /// Mana distribution rule for subsequent recipients.
        distribution: baylee_cards_dsl::effect::ManaDistribution,
    },
    /// Choosing an opponent to clash with (`Effect::Clash`, CR 701.30a).
    ClashOpponent {
        /// Instructions executed when the resolving controller wins the clash.
        on_win: &'static [baylee_cards_dsl::Effect],
        /// Instructions executed when the resolving controller does not win.
        on_loss: &'static [baylee_cards_dsl::Effect],
    },
    /// Deciding in APNAP order whether to put each revealed clash card on the
    /// bottom of its owner's library (`Effect::Clash`, CR 701.30c).
    ClashBottom {
        /// Clashing players and their revealed top cards in APNAP order.
        entries: Vec<super::clash::ClashEntry>,
        /// Index in `entries` currently deciding.
        index: usize,
        /// Instructions executed when the resolving controller wins the clash.
        on_win: &'static [baylee_cards_dsl::Effect],
        /// Instructions executed when the resolving controller does not win.
        on_loss: &'static [baylee_cards_dsl::Effect],
    },
    /// Where `Effect::MoveTargetAuraToAnother` attaches the Aura.
    MoveAura {
        /// The targeted Aura.
        aura: ObjectId,
    },
    /// Which spell `Effect::DealHalfOfSpellDamage` reads.
    HalfSpell(Box<super::half_damage::Spells>),
    /// Where the tokens of `Effect::CreateTokenAttacking` attack.
    AttackingTokens(Box<super::attacking_tokens::Tokens>),
    /// What the creatures of `Effect::ReselectAttacked` attack from now on.
    ReselectAttacked(Box<super::reselect_attacked::Reselection>),
    /// Which time counters `Effect::TimeTravel` adds and which it removes.
    TimeTravel(Box<super::time_travel::Journey>),
    /// Who does what `Effect::AnyPlayerMayPayCost` offers.
    AnyPlayersPay(Box<super::any_player_pays::Offer>),
    /// Which card type `Effect::ChooseCardType` goes on with.
    ChooseCardType {
        /// The types offered.
        types: &'static [baylee_core::types::TypeSet],
        /// What each of them does.
        choices: &'static [Effect],
    },
    /// Which tapped permanents `Effect::UntapChosenPayingEach` pays for.
    UntapPayingEach {
        /// Who chooses and pays.
        player: PlayerId,
        /// The price per permanent.
        each: baylee_core::mana::ManaCost,
    },
    /// One graveyard's picks of `Effect::ReturnPerBlockedDeath`.
    BlockedReturns(Box<super::blocked_returns::Returns>),
    /// The card `Effect::ReturnFromGraveyardOf` returns.
    ReturnFromGraveyardOf,
    /// One pick of `Effect::RevealTopPutOntoBattlefield`.
    RevealPut(Box<super::reveal_put::Reveal>),
    /// The permanents kept from `Effect::DestroyAllExceptChosen`; every
    /// other one the filter matches is destroyed.
    DestroyAllExcept {
        /// What is destroyed.
        filter: &'static baylee_cards_dsl::Filter,
    },
    /// Color chosen before opponents can prevent mana production.
    ManaUnlessPaidColor {
        /// Mana produced if nobody pays.
        amount: u32,
        /// Payment preventing production.
        cost: baylee_core::mana::ManaCost,
    },
    /// A mana color choice with already resolved production options.
    ManaChoice {
        /// Player receiving and choosing the mana.
        recipient: PlayerId,
        /// Colors offered.
        colors: Vec<ManaColor>,
        /// Remove each chosen color before the next pick.
        distinct: bool,
        /// Picks still to make (a combination picks once per mana).
        remaining: u16,
        /// Mana added per pick (1 for combination, all of it otherwise).
        per_pick: u16,
        /// Color-dependent production, in mana-color order, if the amount asks for devotion.
        by_color: Option<[u16; 6]>,
        /// What the mana may be spent on, if restricted.
        restriction: Option<baylee_cards_dsl::effect::ManaRestriction>,
    },
    /// The color a protection grant is from, asked as the effect resolves
    /// (Sejiri Steppe): the answer registers the grant on `target`.
    ProtectionColor {
        /// The creature that gains protection.
        target: ObjectId,
        /// How long.
        duration: baylee_cards_dsl::Duration,
    },
    /// "You may pay N life; if you don't, this enters tapped".
    PayLifeOrTapSelf {
        /// Life to pay.
        amount: u16,
    },
    /// A defending player divides their creatures without flying for
    /// Raging River (`resolve::river`): the answer is their left pile.
    DivideLeftRight {
        /// The player dividing now.
        asked: PlayerId,
        /// The defending players still to divide, in turn order.
        rest: Vec<PlayerId>,
        /// The left piles so far, every defending player's together.
        left: Vec<ObjectId>,
        /// The right piles so far.
        right: Vec<ObjectId>,
    },
    /// The controller labels an attacking creature "left" or "right" for
    /// Raging River: the chosen pile alone (with fliers) may block it.
    LabelAttacker {
        /// The attacker labelled now.
        attacker: ObjectId,
        /// The attackers still to label, in declaration order.
        rest: Vec<ObjectId>,
        /// Every left pile.
        left: Vec<ObjectId>,
        /// Every right pile.
        right: Vec<ObjectId>,
    },
    /// The attacking creature `blocker` will block, or none
    /// ([`Effect::TargetMayBlockAttackerOfChoice`]).
    BlockAttacker {
        /// The creature that will block.
        blocker: ObjectId,
    },
    /// A player with a Library of Leng arranges cards an effect is about to
    /// make them discard (`resolve::discard`): what is discarded, by whom,
    /// and what runs once every such player has answered.
    /// Choose which top-of-library discards Academy reveals when Leng also applies.
    RevealDiscard(Box<super::DiscardReveal>),
    /// Arrange the destination of discards before they move.
    DiscardDestination {
        /// Every card the instruction discards, with its discarding player.
        discards: Vec<(ObjectId, PlayerId)>,
        /// What the instruction does once answered.
        then: super::DiscardThen,
    },
    /// The drawing player answers a question about the first waiting draw
    /// (`GameState::draws_to_offer`): a skip, a dredge, which replacement
    /// applies next, a discard or a Lamp's bottom. The instruction that
    /// drew has already run, so the answer advances nothing: it settles
    /// that card and the resolution goes on where it was. What the draw has
    /// been through is `GameState::draw_front`.
    SkipDraw {
        /// The question asked.
        source: crate::state::DrawReplacement,
    },
    /// The affected player chooses a complete replacement for the front life
    /// gain. The instruction that caused it has already run.
    LifeGainReplacement,
    /// Commanders whose owners have still to answer CR 903.9b for the
    /// operation at `res.pc`, which has not run yet.
    ///
    /// One entry per commander, because the rule "may apply more than once
    /// to the same event" and a wrath that bounces two of them is two
    /// questions to two players. The last answer resumes the operation
    /// *without* advancing the program counter: the effect was suspended
    /// before it touched anything, so it runs once, with every answer in
    /// hand.
    CommanderReplace {
        /// The commander the question on the table is about. It lives here
        /// rather than on [`Resolution`] because the answer arrives as a
        /// bare yes and has to find its card again — and a struct with
        /// seven literals in three crates is not the place to put a field
        /// only one operation reads.
        asked: ObjectId,
        /// Owners still to be asked, with the commander each is asked
        /// about and whether the library is the destination in question.
        remaining: Vec<(PlayerId, ObjectId, bool)>,
    },
    /// Cleansing's per-permanent APNAP life-payment loop.
    Cleansing {
        /// Player currently asked to pay `life` life for `permanents[current_idx]`.
        asked: PlayerId,
        /// All matching permanents on the battlefield when Cleansing began.
        permanents: Vec<ObjectId>,
        /// Index of the permanent currently being offered for saving.
        current_idx: usize,
        /// Remaining players in APNAP order for `permanents[current_idx]`.
        remaining_players: Vec<PlayerId>,
        /// Permanents for which no player paid life.
        to_destroy: Vec<ObjectId>,
        /// Life payment per permanent.
        life: u16,
    },
    /// Per-player up-to-`max` discard selection (`Effect::DiscardUpToForPlayers`).
    DiscardUpToForPlayers {
        /// Player currently choosing cards to discard.
        asked: PlayerId,
        /// Remaining players in order.
        remaining: Vec<PlayerId>,
        /// Accumulated `(card, player)` discards.
        discards: Vec<(ObjectId, PlayerId)>,
        /// Maximum cards each player may discard.
        max: u8,
    },
    /// APNAP sacrifice-or-damage loop (`Effect::AnyPlayerMaySacrificeOrTakeDamageThen`).
    AnyPlayerSacrificeOrDamage {
        /// Player currently answering.
        asked: PlayerId,
        /// Remaining players in APNAP order.
        remaining: Vec<PlayerId>,
        /// Step for `asked`: `0` = ask whether to sacrifice `count` permanents,
        /// `1` = choosing `count` permanents, `2` = ask whether to take `damage`.
        step: u8,
        /// Filter for permanents that may be sacrificed.
        filter: &'static baylee_cards_dsl::Filter,
        /// Number of permanents to sacrifice.
        count: u8,
        /// Damage to take as the alternative.
        damage: u16,
        /// Effects to run if a player does either.
        effects: &'static [Effect],
    },
    /// APNAP non-mana unless-cost loop (`Effect::AnyPlayerMayPayCost`).
    AnyPlayerPayCost {
        /// Player currently answering.
        asked: PlayerId,
        /// Remaining players in APNAP order.
        remaining: Vec<PlayerId>,
        /// `0` = `YesNo` question, `1` = choosing object(s) to pay `cost`.
        step: u8,
        /// Cost part offered to each player in turn.
        cost: baylee_cards_dsl::effect::AnyPlayerCost,
        /// Run `effects` when paid (`true`) or when no player pays (`false`).
        on_payment: bool,
        /// Conditional branch.
        effects: &'static [Effect],
    },
    /// Player may mill `count` cards; otherwise `effect` runs (`Effect::PlayerMayMillOr`).
    PlayerMayMill {
        /// Player offered the mill option.
        player: PlayerId,
        /// Number of cards to mill if accepted.
        count: u8,
        /// Fallback effect if declined.
        effect: &'static Effect,
    },
    /// Raiding Party APNAP tap-and-protect loop (`Effect::RaidingParty`).
    RaidingParty {
        /// Player currently choosing.
        asked: PlayerId,
        /// Remaining players in APNAP order.
        remaining: Vec<PlayerId>,
        /// `0` = choosing untapped white creatures to tap, `1` = choosing Plains to keep.
        step: u8,
        /// Number of white creatures tapped in step 0 by `asked`.
        tap_count: u8,
        /// Plains protected from destruction so far.
        protected: Vec<ObjectId>,
    },
    /// Fatespinner's choice of which phase/step to skip (`0` = draw step,
    /// `1` = main phases, `2` = combat phases).
    ChoosePhaseToSkipThisTurn,
    /// Fiery Gambit's coin-flip continuation (`wins` flips won so far).
    FlipCoinsUntilLossOrStopCumulative {
        /// Number of coin flips won so far.
        wins: u8,
    },
    /// Gate to the Aether's optional put onto the battlefield.
    RevealTopPlayerMayPut {
        /// Player who revealed and may put `card` onto the battlefield.
        player: PlayerId,
        /// The revealed top card.
        card: ObjectId,
    },
    /// Madness's owner chooses whether to cast this exact exile incarnation.
    Madness {
        /// The card exiled instead of discarded to the graveyard.
        card: ObjectId,
        /// Its identity in exile (CR 400.7).
        version: u32,
    },
    /// A permanent `player` owes in a `ForEachMatching` count, chosen now
    /// and sacrificed once every player has chosen (`resolve::for_each`).
    HeldSacrifice {
        /// Who gives the chosen permanent up.
        player: PlayerId,
    },
    /// One privately inspected library card chosen for face-down exile.
    LookedCardToExile {
        /// Inspected cards, top first.
        looked: Vec<ObjectId>,
        /// Prospective spell types the exact exile incarnation may be cast as.
        cast_types: baylee_core::types::TypeSet,
    },
    /// Untargeted permanent choice for `Effect::ChooseAndCreateTokenCopy`.
    ChooseTokenCopy {
        /// Number of token copies to create.
        count: u32,
        /// Copy modifiers, entry flags, and cleanup.
        spec: super::tokens::copy_tokens::TokenCopySpec,
    },
    /// Untargeted selection for `Effect::ChooseCard`.
    ChooseCardOp {
        /// Battlefield or graveyard source zone.
        zone: baylee_cards_dsl::ChooseZone,
        /// Optional zone movement applied to each chosen object.
        movement: baylee_cards_dsl::ChooseMove,
        /// Optional follow-up instructions executed per chosen object.
        then: &'static [Effect],
    },
    /// Selection step of `Effect::PeekAndReveal`.
    PeekAndRevealOp {
        /// Owner of the inspected library.
        lib_owner: PlayerId,
        /// Inspected top cards, top first.
        looked: Vec<ObjectId>,
        /// Whether chosen cards are publicly revealed on selection.
        reveal_chosen: bool,
        /// Destination for selected cards.
        picked: baylee_cards_dsl::PeekPickDest,
        /// Destination for unselected inspected cards.
        rest: baylee_cards_dsl::PeekRestDest,
        /// Follow-up instructions run when at least one card was selected.
        if_picked: &'static [Effect],
    },
    /// Hand selection step of `Effect::RevealFromHand`.
    RevealFromHandOp {
        /// Player currently choosing from their hand.
        player: PlayerId,
        /// Remaining players in reverse APNAP order.
        remaining_players: Vec<PlayerId>,
        /// Filter selectable hand cards must match.
        filter: &'static baylee_cards_dsl::Filter,
        /// Printed minimum cards to reveal.
        min: u8,
        /// Maximum cards to reveal.
        max: u8,
        /// Whether any player has revealed at least one card so far.
        any_revealed: bool,
        /// First card revealed across players, bound to `EventObject` at completion.
        first_revealed: Option<ObjectId>,
        /// Follow-up instructions run if `any_revealed` is `true`.
        if_revealed: &'static [Effect],
    },
    /// Bottom-ordering step of `Effect::PeekAndReveal` for `player`'s library.
    PeekBottom {
        /// Library owner whose bottom cards are ordered.
        player: PlayerId,
    },
    /// Per-opponent optional copy & planeswalker choice for `Effect::Myriad`.
    Myriad(Box<super::wave4_combat::MyriadPlan>),
    /// Tie-breaker creature selection for `Effect::Bolster` (CR 701.39a).
    Bolster {
        /// Number of +1/+1 counters to place on the chosen creature.
        count: u16,
    },
    /// Soulbond self-ETB (`Effect::SoulbondPair { with_event_object: false }`):
    /// choose up to one other unpaired creature you control to pair with `source`.
    SoulbondChoosePartner {
        /// Soulbond permanent incarnation.
        source: ObjectId,
        /// Captured source version.
        source_version: Option<u32>,
    },
    /// Soulbond other-ETB (`Effect::SoulbondPair { with_event_object: true }`):
    /// confirm whether to pair `source` with the entering `partner`.
    SoulbondConfirmPair {
        /// Soulbond permanent incarnation.
        source: ObjectId,
        /// Captured source version.
        source_version: Option<u32>,
        /// Entering unpaired creature.
        partner: ObjectId,
        /// Captured entering creature version.
        partner_version: Option<u32>,
    },
    /// Optional `CostPart::DealDamageToYou` inside `PlayerMayPayCostOr`/`Then`.
    PlayerMayPayDamageToYou {
        /// Run `effect` on payment (`true`) or refusal (`false`).
        on_payment: bool,
        /// Deciding player.
        player: PlayerId,
        /// Damage dealt by the source to `player`.
        damage: u16,
        /// Contingent branch effect.
        effect: &'static Effect,
    },
    /// Second step of `CostPart::Forage` inside `PlayerMayPayCostOr`/`Then`
    /// after choosing a graveyard card: select the remaining two graveyard cards.
    ForageRemainingGraveyard {
        /// Run `effect` on payment (`true`) or refusal (`false`).
        on_payment: bool,
        /// Deciding player.
        player: PlayerId,
        /// First graveyard card already selected.
        first: ObjectId,
        /// Contingent branch effect.
        effect: &'static Effect,
    },
    /// Card selection for `SacrificeX` / `TapX` / `DiscardX` / `ExileFromGraveyardX`
    /// inside `PlayerMayPayCostOr`/`Then`, binding `res.x` when `required` is `None`.
    PlayerMayPayCountedCost {
        /// Run `effect` on payment (`true`) or refusal (`false`).
        on_payment: bool,
        /// Deciding player.
        player: PlayerId,
        /// Variable cost part.
        cost: &'static CostPart,
        /// Exact required count when `res.x` was already announced, or `None`.
        required: Option<u8>,
        /// Contingent branch effect.
        effect: &'static Effect,
    },
    /// Whether the price of [`Effect::PlayerMayPayTogether`] is paid.
    ConfirmPriceTogether {
        /// Who decides and pays.
        player: PlayerId,
        /// The whole price.
        price: &'static baylee_cards_dsl::PriceTogether,
    },
    /// The objects that pay [`Effect::PlayerMayPayTogether`], one question
    /// after the other.
    PriceTogether {
        /// Who pays.
        player: PlayerId,
        /// The whole price.
        price: &'static baylee_cards_dsl::PriceTogether,
        /// What answered the questions so far.
        chosen: Vec<Vec<ObjectId>>,
    },
    /// Which mana a tapped permanent makes, where the order of what happens
    /// instead decides it (`super::tapped_mana`).
    TappedMana {
        /// Who makes the mana.
        player: PlayerId,
        /// How much of each type there would be.
        options: Vec<(ManaColor, u32)>,
        /// What it may be spent on.
        restriction: Option<baylee_cards_dsl::ManaRestriction>,
    },
    /// What `player`'s unspent mana becomes instead of being lost
    /// (`super::unspent`), and who loses theirs after them.
    UnspentMana {
        /// Whose mana it is.
        player: PlayerId,
        /// The type they are asked about.
        color: baylee_core::mana::ManaColor,
        /// What has been answered before.
        said: crate::state::ManaTurns,
        /// Those asked after them.
        others: Vec<PlayerId>,
    },
    /// Initial yes/no confirmation when `res.x` was already announced for a
    /// counted `PlayerMayPayCostOr`/`Then` (`required >= 1`).
    ConfirmCountedCost {
        /// Run `effect` on payment (`true`) or refusal (`false`).
        on_payment: bool,
        /// Deciding player.
        player: PlayerId,
        /// Variable cost part.
        cost: &'static CostPart,
        /// Exact required object count.
        required: u8,
        /// Contingent branch effect.
        effect: &'static Effect,
    },
    /// Optional controlled-creature sacrifice for `Effect::Exploit` (CR 702.110a–b).
    Exploit,
    /// Endure N choice (`CR 701.63a`): put `count` +1/+1 counters on `source`
    /// or create a `count`/`count` white Spirit creature token under `controller`.
    Endure {
        /// Permanent instructed to endure.
        source: baylee_core::ids::DamageSourceRef,
        /// Controller answering and receiving the counters or Spirit token.
        controller: PlayerId,
        /// Evaluated endure magnitude (`N >= 1`).
        count: u16,
    },
    /// Optional controlled-creature choice to encode a resolving cipher spell card
    /// (`Effect::Cipher`, CR 702.99b).
    CipherEncode,
    /// Optional controlled-permanent exile choice for `Effect::Champion`
    /// (CR 702.72a).
    ChampionExile,
    /// Owner-by-owner arrangement of 2+ cards put on the top or bottom of a
    /// library simultaneously (CR 401.4; Plow Under).
    PutTargetsInLibraryOrder {
        /// `true` for top of library, `false` for bottom of library.
        top: bool,
        /// Owner currently ordering their library-bound cards.
        current_owner: PlayerId,
        /// Remaining owners and their cards in APNAP order.
        pending_owners: Vec<(PlayerId, Vec<ObjectId>)>,
        /// Already-ordered `(owner, cards)` groups.
        ordered: Vec<(PlayerId, Vec<ObjectId>)>,
        /// Commanders whose owners already chose command-zone redirection.
        redirected: Vec<(ObjectId, crate::zone::ZoneLocation)>,
        /// Deferred CR 903.9b redirect answers restored right before moving.
        saved_redirects: Vec<(ObjectId, bool)>,
    },
    /// Optional `"you may repeat this process"` prompt for `Effect::RepeatProcess`
    /// or `Effect::RepeatProcessFor`.
    RepeatProcess {
        /// Player choosing whether to repeat.
        decider: PlayerId,
        /// Number of passes already completed.
        completed: u32,
        /// Evaluated maximum passes (`None` = bounded only by engine safety cap).
        max_times: Option<u32>,
    },
    /// Named-option APNAP vote (`Effect::Vote`, `CR 701.38a–d`).
    OptionVote(super::vote::OptionVote),
    /// Composable mid-resolution play/cast offer (`Effect::Play`, `CR 608.2g`).
    PlayCards(Box<super::play_cards::PlayOffer>),
    /// Mandatory creature-card choice from the revealed top ten library cards
    /// in Undercity's "Throne of the Dead Three".
    UndercityThrone,
    /// Selection step of `Effect::ChooseCardEx`.
    ChooseCardExOp(Box<super::wave13a::ChooseCardExState>),
    /// Bottom-of-library ordering step of `Effect::ChooseCardEx`.
    ChooseCardExArrangeBottom(Box<super::wave13a::ChooseCardExBottomState>),
    /// Multiplayer separator selection for `Effect::SeparateIntoTwoPiles`.
    TwoPilesPickSeparator(Box<super::wave13a::TwoPilesState>),
    /// First-pile selection (`ChoicePrompt::FirstPile`) for `Effect::SeparateIntoTwoPiles`.
    TwoPilesFirstPile(Box<super::wave13a::TwoPilesState>),
    /// Multiplayer pile-chooser selection for `Effect::SeparateIntoTwoPiles`.
    TwoPilesPickChooser(Box<super::wave13a::TwoPilesSplitState>),
    /// Pile choice (`Pending::ChoosePile`) for `Effect::SeparateIntoTwoPiles`.
    TwoPilesChoosePile(Box<super::wave13a::TwoPilesSplitState>),
    /// Multiplayer recipient choice for `Effect::GainControlEx` / `Effect::GainControlAllEx`.
    GainControlExRecipient {
        /// Exact permanent incarnations that will change control.
        subjects: Vec<baylee_core::ids::DamageSourceRef>,
        /// How long the control change lasts.
        duration: baylee_cards_dsl::Duration,
        /// Untap the affected permanents after control changes.
        untap: bool,
        /// Grant haste until end of turn.
        haste_until_eot: bool,
    },
    /// After `SacrificeAnyNumber`: record every chosen permanent (0 or more),
    /// ask the next remaining player in APNAP order, and sacrifice all chosen
    /// permanents simultaneously once all have answered (`CR 101.4`, `CR 603.10a`).
    SacrificeAnyNumber {
        /// Player answering the open choice.
        asked: PlayerId,
        /// Permanent filter evaluated from the resolving ability's controller.
        filter: &'static baylee_cards_dsl::Filter,
        /// Players still to ask in APNAP order.
        remaining: Vec<PlayerId>,
        /// Permanents already chosen by earlier players.
        chosen: Vec<(PlayerId, baylee_core::ids::DamageSourceRef)>,
    },
    /// Inline restricted modal choice (`Effect::ChooseOneRestricted`, `CR 700.2i`).
    ChooseEffectRestricted {
        /// Still-available `(original_mode_index, effect)` pairs in displayed order.
        choices: Vec<(u8, &'static Effect)>,
        /// Repeat-selection restriction recorded when a mode is selected.
        restriction: baylee_cards_dsl::ModalRestriction,
        /// Source permanent incarnation to record the chosen mode under.
        source: Option<baylee_core::ids::DamageSourceRef>,
        /// Ability index on the source permanent.
        ability_index: u32,
    },
    /// Dynamic numeric choice / variable payment (`Effect::ChooseNumberEx`).
    ChooseNumberEx {
        /// Choosing (and paying) player seat.
        chooser: PlayerId,
        /// Optional variable resource cost paid equal to the chosen number.
        pay_cost: Option<baylee_cards_dsl::VariablePayKind>,
        /// Follow-up instructions spliced once chosen (and paid).
        then: &'static [Effect],
    },
    /// Recipient selection for `Effect::MoveAttachment` (`CR 701.3a–b`).
    MoveAttachment {
        /// Exact Aura, Equipment, or Fortification incarnation moving.
        attachment: baylee_core::ids::DamageSourceRef,
        /// Follow-up instructions executed only if `attachment` actually attached.
        then_if_moved: &'static [Effect],
    },
    /// Host permanent selection for `Effect::PutOntoBattlefieldAttached` (CR 303.4f).
    PutAttachedHost(Box<super::wave15b::PutAttachedState>),
    /// Host player selection for `Effect::PutOntoBattlefieldAttached` (CR 303.4f).
    PutAttachedHostPlayer(Box<super::wave15b::PutAttachedState>),
    /// Host permanent selection for `Effect::CreateTokenAttached` (CR 303.4f).
    CreateTokenAttached {
        /// Token definition to create.
        token: &'static baylee_cards_dsl::TokenDef,
        /// Number of tokens to create.
        count: u32,
        /// Whether the token is an Aura (cannot be created without a legal host).
        is_aura: bool,
    },
    /// Host player selection for `Effect::CreateTokenAttached` (CR 303.4f).
    CreateTokenAttachedPlayer {
        /// Token definition to create.
        token: &'static baylee_cards_dsl::TokenDef,
        /// Number of tokens to create.
        count: u32,
        /// Whether the token is an Aura (cannot be created without a legal host).
        is_aura: bool,
    },
    /// Card selection for `Effect::ChooseCardConstrained` (distinct-name or single-step).
    ChooseCardConstrained(Box<super::wave15b::ChooseConstrainedState>),
    /// Permanent selection for `Effect::ChooseDistinctPowersOnBattlefield`.
    ChooseDistinctPowers(Box<super::wave15b::ChooseDistinctPowersState>),
    /// Attachment selection for `Effect::AttachChosen` (CR 701.3a–b).
    AttachChosen {
        /// Recipient permanent or player to attach chosen permanents to.
        host: baylee_core::ids::TargetRef,
    },
    /// Recipient selection for `Effect::MoveAllAttachments` (Glamer Spinners).
    MoveAllAttachments {
        /// Permanent whose matching attachments are moving.
        from: baylee_core::ids::DamageSourceRef,
        /// Filter selecting which attachments on `from` move.
        attachments: &'static baylee_cards_dsl::Filter,
    },
    /// Attachment selection for `Effect::AttachChosenThen` (CR 701.3b).
    AttachChosenThen {
        /// Recipient permanent or player to attach chosen permanents to.
        host: baylee_core::ids::TargetRef,
        /// Follow-up effects spliced if at least one attachment changed host.
        then_if_attached: &'static [Effect],
    },
    /// Recipient selection for `Effect::RelocateAttachment` (Steam Vines / Nettlevine Blight).
    RelocateAttachment {
        /// Exact attachment incarnation being relocated.
        attachment: baylee_core::ids::DamageSourceRef,
        /// Follow-up effects spliced if the attachment changed host.
        then_if_moved: &'static [Effect],
    },
    /// After `PreventFromChosenSourceWithLifeCondition`: the turn-long shield
    /// waits for the chosen source and its conditional life-gain filter.
    ShieldFromChosenSourceWithLifeCondition {
        /// Recipients protected by the created shield(s).
        protects: Vec<crate::prevention::Shielded>,
        /// What the source had to be, and must still be.
        sources: &'static baylee_cards_dsl::Filter,
        /// Additional source criterion for gaining the prevented amount as life.
        gain_life_sources: &'static baylee_cards_dsl::Filter,
    },
    /// Optional "you may copy this spell" decision for `Effect::Demonstrate` (`CR 702.148a`).
    DemonstrateConfirm,
    /// Choosing an opponent to copy the spell during `Effect::Demonstrate` (`CR 702.148a`).
    DemonstrateOpponent,
    /// Optional "you may reveal top N cards" decision for `Effect::Ripple` (`CR 702.63a`).
    RippleReveal {
        /// Number of top cards revealed when confirmed.
        n: u8,
    },
    /// Putting uncast cards revealed by `Effect::Ripple` on the bottom in any order.
    RippleBottom {
        /// Remaining cards in the controller's library to place on the bottom.
        rest: Vec<ObjectId>,
    },
    /// Optional energy payment equal to target card's mana value (`Effect::MayPayEnergyEqualToTargetCmcThen`).
    MayPayEnergyThen {
        /// Energy required (`{E}`).
        amount: u16,
        /// Follow-up effects run when the energy is paid.
        then: &'static [Effect],
    },
    /// Confirming whether `player` attempts to pay a resolving Waterbend tax (`CR 701.67a`).
    PlayerMayWaterbendConfirm {
        /// Player deciding.
        player: PlayerId,
        /// Generic waterbend mana owed.
        mana: u16,
        /// Fallback effect run if declined or unpaid.
        effect: &'static Effect,
    },
    /// Choosing 0..=`mana` untapped artifacts/creatures to tap for Waterbend (`CR 701.67a`).
    PlayerMayWaterbendTaps {
        /// Player tapping.
        player: PlayerId,
        /// Total generic waterbend mana owed before taps.
        mana: u16,
        /// Fallback effect run if unpaid.
        effect: &'static Effect,
    },
    /// After `RedirectNextDamageTo` with `choose_source`: finite redirection shield
    /// waits for the chosen source (*Harm's Way*).
    RedirectNextToChosenSource {
        /// Recipients protected by the created shield(s).
        protects: Vec<crate::prevention::Shielded>,
        /// Source filter offered to the controller.
        sources: &'static baylee_cards_dsl::Filter,
        /// Finite damage redirected before expiring.
        remaining: u32,
        /// New recipient (permanent or player).
        to: crate::event::DamageTarget,
        /// Required incarnation version when `to` is an object.
        to_version: Option<u32>,
    },
    /// After `PreventNextFromChosenSourceWithThen`: one-shot prevention-with-rider
    /// shield waits for the chosen source (*Deflecting Palm*, *New Way Forward*).
    ShieldNextWithThenFromChosenSource {
        /// Recipients protected by the created shield(s).
        protects: Vec<crate::prevention::Shielded>,
        /// Source filter offered to the controller.
        sources: &'static baylee_cards_dsl::Filter,
        /// Restrict to combat damage only.
        combat_only: bool,
        /// Immediate follow-up rider executed when prevented > 0.
        then: baylee_cards_dsl::DamageRider,
    },
    /// A revealed miracle's trigger resolving asks whether to cast the card
    /// for its miracle cost (CR 702.94a, rules revision 1).
    Miracle {
        /// The revealed card.
        card: ObjectId,
        /// The hand incarnation that was revealed (CR 400.7).
        version: u32,
    },
    /// CR 810.9d: computed changes still awaiting a team's choice of head.
    SetTeamLife(Vec<(PlayerId, i32)>),
    /// Who makes the choice of a player who has left the game (CR 800.4g).
    StandIn(Box<super::departed::StandIn>),
    /// CR 701.34b: choose one head per team to get the shared poison counter.
    ProliferatePoison(
        Box<super::proliferate::Selection>,
        baylee_core::ids::SeatSet,
    ),
    // Lane "zones", 22.12.2026.
    /// One pick of `Effect::PickEach`.
    PickEach(Box<super::pick_each::Picking>),
    /// One answer of `Effect::AskPlayers`.
    AskPlayers {
        /// Who is asked now.
        asked: PlayerId,
        /// Who is asked after them, in reverse turn order.
        left: Vec<PlayerId>,
    },
    /// After `Effect::WishFromOutside`: the chosen card, if any, goes to its
    /// owner's hand.
    OutsideTheGame {
        /// Whether every player sees it.
        reveal: bool,
    },
    /// One of the two cards of `Effect::RevealTwoFromOutside`.
    TwoFromOutside {
        /// Which cards qualify.
        filter: &'static baylee_cards_dsl::Filter,
        /// The one chosen already.
        first: Option<ObjectId>,
    },
    /// After `Effect::ExileNamed`: the cards chosen are exiled.
    ExileNamed {
        /// Whose zones were searched.
        player: PlayerId,
        /// The cards exiled without a choice.
        buried: Vec<ObjectId>,
        /// Whether only what leaves the hand is remembered.
        from_hand: bool,
    },
    /// A commander's owner answers before the cards one instruction moves
    /// leave together (`Effect::MoveRemembered`).
    MoveTogether {
        /// The cards, as the objects they were then.
        cards: Vec<baylee_core::ids::DamageSourceRef>,
        /// Where they go.
        to: baylee_cards_dsl::ChooseMove,
        /// The instruction that moves them.
        op: Effect,
    },
    // --- lane "newsets" ---
    /// Whether the tokens the current instruction creates are replaced
    /// (`GameState::token_offer`), and the answer it was given before, if it
    /// had asked something itself.
    TokenOffer(Option<Box<(AwaitingOp, super::token_offer::Given)>>),
    /// Cards to exile from hands together once everyone has chosen.
    ExileHands {
        /// The seat choosing now.
        player: PlayerId,
        /// How many cards each player must exile if able.
        count: u8,
        /// Seats yet to choose, last is next.
        remaining: Vec<PlayerId>,
        /// Private selections, including their hand incarnations.
        selected: Vec<(PlayerId, baylee_core::ids::DamageSourceRef)>,
    },
    /// Gather a choice from every player before applying a joint instruction.
    JointChoice(super::joint_choice::Selection),
    /// Gather a mode and its payment from each player before any card moves.
    JointPayment(Box<super::joint_payment::Payments>),
    /// The two ordered piles each owner returns to their library.
    LibraryEnds(Box<super::library_ends::Ends>),
    /// The creature already chosen before the optional land (CR 608.2d).
    AlsoChooseLand {
        /// The creature that has yet to move.
        creature: baylee_core::ids::DamageSourceRef,
        /// Where both cards start.
        zone: baylee_cards_dsl::ChooseZone,
        /// Where they go together.
        movement: baylee_cards_dsl::ChooseMove,
    },
}

/// Work to resume after an optional life payment.
#[derive(Clone, Copy, Debug, Hash)]
pub enum LifePaymentOutcome {
    /// Run this effect only when payment is declined or impossible.
    Or(&'static Effect),
    /// Run these effects only after the life was actually paid.
    Then(&'static [Effect]),
}

/// Work to resume after a resolution-time mana payment.
#[derive(Clone, Debug, Hash)]
pub enum ManaPaymentOutcome {
    /// Both parts of one optional price must be payable before either is spent.
    ManaAndLife {
        /// Life paid together with the mana.
        life: u32,
        /// Branch after complete payment.
        paid: &'static [Effect],
        /// Branch after refusal or failed payment.
        unpaid: &'static [Effect],
    },
    /// Continue an APNAP payment sequence until one player pays.
    AnyPlayer {
        /// Life paid instead of mana, or zero for a mana-only price.
        life: u32,
        /// Consequence if every player declines.
        unpaid: &'static [Effect],
        /// Next APNAP offset.
        next: usize,
    },
    /// Continue or finish a graveyard-selection loop after a real mana payment.
    RepeatGraveyardChoice(Box<super::repeated_graveyard_choice::Selection>),
    /// Untap these permanents, each as the object it was when chosen, once
    /// the price is paid (`Effect::UntapChosenPayingEach`).
    Untap {
        /// The chosen permanents.
        chosen: Vec<(ObjectId, u32)>,
    },
    /// Both outcomes of one optional payment, selected only after payment finishes.
    Branches {
        /// Printed successful-payment branch.
        paid: &'static [Effect],
        /// Printed refusal or unsuccessful-payment branch.
        unpaid: &'static [Effect],
    },
    /// Continue an APNAP sequence; any payment prevents the chosen mana.
    PreventMana {
        /// Already chosen mana color.
        color: ManaColor,
        /// Mana quantity to produce.
        amount: u32,
        /// Next APNAP offset, skipping players who have left.
        next: usize,
    },
    /// A printed effect branch conditioned on either payment or refusal.
    Effects {
        /// Printed branch.
        effects: &'static [Effect],
        /// Which answer runs the branch.
        on_payment: bool,
    },
    /// A found card enters if paid, or goes to its owner's graveyard otherwise.
    Upgrade {
        /// Exact found library incarnation.
        card: baylee_core::ids::DamageSourceRef,
        /// Library's owner and receiver of the permanent.
        player: PlayerId,
    },
    /// Any player may pay a dynamic mana amount (`Effect::AnyPlayerMayPayManaAmount`).
    AnyPlayerAmount {
        /// Run `effects` if paid (`true`) or if no player pays (`false`).
        on_payment: bool,
        /// Conditional branch.
        effects: &'static [Effect],
        /// Next seat index in APNAP order.
        next: usize,
    },
    /// Waterbend payment (`CR 701.67a`): tap `taps` atomically with paying remaining mana,
    /// or run `effect` if declined or unpaid.
    WaterbendEffects {
        /// Unpaid consequence.
        effect: &'static Effect,
        /// Permanents chosen to tap for `{1}` each.
        taps: Vec<ObjectId>,
    },
    /// The mana of a price with other parts ([`Effect::PlayerMayPayTogether`],
    /// lane "faults"): the objects named for it are paid with it.
    Together {
        /// The whole price.
        price: &'static baylee_cards_dsl::PriceTogether,
        /// What pays its other parts.
        chosen: Vec<Vec<ObjectId>>,
    },
    /// Offer the same price again (`Effect::PayAnyNumberOfTimes`).
    Again {
        /// How often it was paid before.
        times: u32,
        /// How often it may be paid.
        most: Option<u8>,
        /// What the payments buy together.
        then: &'static [Effect],
    },
    /// "Unless an opponent pays": stop at the first payment.
    AnyOpponent {
        /// Generic mana in each offer.
        mana: u16,
        /// Consequence if every opponent declines.
        unpaid: &'static Effect,
        /// Next APNAP offset, including departed seats.
        next: usize,
    },
}

impl AwaitingOp {
    /// Captured choices distinguish a search even while its cards have not moved.
    #[allow(
        clippy::too_many_lines,
        reason = "one structural fingerprint arm per suspended choice"
    )]
    pub(crate) fn search_fingerprint(&self) -> u64 {
        match self {
            Self::Vote(vote) => crate::state::structural_fingerprint(&(82_u8, vote)),
            Self::SourceColor { source } => crate::state::structural_fingerprint(&(40_u8, source)),
            Self::ControlChoice(choice) => {
                crate::state::structural_fingerprint(&("control-choice", choice))
            }
            Self::DiscardDestination { discards, then } => match then {
                DiscardThen::Cards => crate::state::structural_fingerprint(&(36_u8, discards)),
                DiscardThen::Choice { op, chosen } => crate::state::structural_fingerprint(&(
                    37_u8,
                    discards,
                    op.search_fingerprint(),
                    chosen,
                )),
            },
            Self::Loot(loot) => crate::state::structural_fingerprint(&(34_u8, loot)),
            Self::SkipDraw { source } => crate::state::structural_fingerprint(&(35_u8, source)),
            Self::LifeGainReplacement => {
                crate::state::structural_fingerprint(&"life-gain-replacement")
            }
            Self::RepeatCoinLifeStake(decision) => {
                crate::state::structural_fingerprint(&(61_u8, decision))
            }
            Self::ChooseCoinRepeatPlayer(decision) => {
                crate::state::structural_fingerprint(&(62_u8, decision))
            }
            Self::CoinFlipIgnore {
                player,
                outcomes,
                continuation,
            } => crate::state::structural_fingerprint(&(63_u8, player, outcomes, continuation)),
            Self::RevealLibrarySearch => 66,
            Self::ConfirmLibrarySearch { filter, find } => {
                crate::state::structural_fingerprint(&("confirm-library-search", filter, find))
            }
            Self::ConfirmOptionalSearch { filter, finds } => {
                crate::state::structural_fingerprint(&("confirm-optional-search", filter, finds))
            }
            Self::GraveyardFind { find } => {
                crate::state::structural_fingerprint(&("graveyard-find", find))
            }
            Self::GuessNamedCardInHand {
                guesser,
                card,
                face,
                actual,
            } => crate::state::structural_fingerprint(&(64_u8, guesser, card, face, actual)),
            Self::MeldPartner => 29,
            Self::SetStateOptionalTurnFaceUp {
                current,
                remaining,
                failed,
            } => crate::state::structural_fingerprint(&(527_u16, current, remaining, failed)),
            Self::Dungeon { choices } => crate::state::structural_fingerprint(&(25_u8, choices)),
            Self::MutatePosition => 26,
            Self::DungeonPlay(play) => crate::state::structural_fingerprint(&(27_u8, play)),
            Self::DungeonTax(tax) => crate::state::structural_fingerprint(&(28_u8, tax)),
            Self::Eureka {
                player,
                remaining_in_round,
                any_put_this_round,
                filter,
            } => crate::state::structural_fingerprint(&(
                24_u8,
                player,
                remaining_in_round,
                any_put_this_round,
                filter,
            )),
            Self::BattleDefeatCast { card } => crate::state::structural_fingerprint(&(23_u8, card)),
            Self::DamageShieldSource { kind } => {
                crate::state::structural_fingerprint(&(21_u8, kind))
            }
            Self::NewTargets(selection) => {
                crate::state::structural_fingerprint(&(20_u8, selection))
            }
            Self::ExchangeGreatest(selection) => {
                crate::state::structural_fingerprint(&(19_u8, selection.fingerprint()))
            }
            Self::PrivateTopPick { looked } => {
                crate::state::structural_fingerprint(&(31u8, looked))
            }
            Self::HandToTopChoice {
                player,
                remaining,
                count,
            } => {
                if remaining.is_empty() {
                    crate::state::structural_fingerprint(&(32u8, player))
                } else {
                    crate::state::structural_fingerprint(&(32u8, player, remaining, count))
                }
            }
            Self::HandToTop {
                player,
                remaining,
                count,
            } => {
                if remaining.is_empty() {
                    crate::state::structural_fingerprint(&(33u8, player))
                } else {
                    crate::state::structural_fingerprint(&(33u8, player, remaining, count))
                }
            }
            Self::HandToTopPlace {
                player,
                remaining,
                count,
            } => {
                if remaining.is_empty() {
                    crate::state::structural_fingerprint(&(70u8, player))
                } else {
                    crate::state::structural_fingerprint(&(70u8, player, remaining, count))
                }
            }
            Self::DirectedSearch(selection) => {
                crate::state::structural_fingerprint(&(71u8, selection.fingerprint()))
            }
            Self::KeepOneOfEach(selection) => {
                crate::state::structural_fingerprint(&(83u8, selection))
            }
            Self::RepeatedGraveyardChoice(selection) => {
                crate::state::structural_fingerprint(&(72u8, selection))
            }
            Self::PrivateHandDiscard {
                inspected,
                player,
                options,
                remaining,
                selected,
            } => crate::state::structural_fingerprint(&(
                30u8, inspected, player, options, remaining, selected,
            )),
            Self::DiscardAny(selection) => crate::state::structural_fingerprint(&(12u8, selection)),
            Self::TapGroup(selection) => crate::state::structural_fingerprint(&(13u8, selection)),
            Self::EmpowerJace { amount } => crate::state::structural_fingerprint(&(11u8, amount)),
            Self::Hideaway { looked } => crate::state::structural_fingerprint(&(7u8, looked)),
            Self::LookedCardToExile { looked, cast_types } => {
                crate::state::structural_fingerprint(&(84u8, looked, cast_types))
            }
            Self::RemoveCountersFromChosenExile { owner, kind, n } => {
                crate::state::structural_fingerprint(&(85u8, owner, kind, n))
            }
            Self::RemoveUpToCountersTarget {
                target,
                kind,
                remaining,
                maximum,
                removed,
            } => crate::state::structural_fingerprint(&(
                86u8, target, kind, remaining, maximum, removed,
            )),
            Self::ContinueRemovingCounters {
                target,
                remaining,
                maximum,
                removed,
            } => crate::state::structural_fingerprint(&(87u8, target, remaining, maximum, removed)),
            // The plain exile keeps the value a written record holds.
            Self::ExileFromHandWithSource { cast: false } => {
                crate::state::structural_fingerprint(&81u8)
            }
            Self::ExileFromHandWithSource { cast: true } => {
                crate::state::structural_fingerprint(&(81u8, true))
            }
            Self::LinkedPlay { cards, copy } => {
                crate::state::structural_fingerprint(&(8u8, cards, copy))
            }
            Self::ReturnLinkedExile { to } => crate::state::structural_fingerprint(&(9u8, to)),
            Self::SharedLandSearch(selection) => {
                selection.fingerprint().wrapping_mul(31).wrapping_add(1)
            }
            Self::SearchLibraryEach(selection) => {
                selection.fingerprint().wrapping_mul(31).wrapping_add(3)
            }
            Self::SearchGroup(selection) => {
                selection.fingerprint().wrapping_mul(31).wrapping_add(2)
            }
            Self::SearchRevealed(selection) => {
                crate::state::structural_fingerprint(&((255_u8, 900_u16), selection.fingerprint()))
            }
            Self::SearchUpgrade { operation, value } => {
                crate::state::structural_fingerprint(&(5u8, operation.search_fingerprint(), value))
            }
            Self::PlayerMayPay {
                player,
                cost,
                outcome,
            } => crate::state::structural_fingerprint(&(6u8, player, cost, outcome)),
            Self::SearchLibrary {
                inspected,
                finds,
                reveal,
                library,
                receiver,
                split,
            } => crate::state::structural_fingerprint(&(
                3u8, inspected, finds, reveal, library, receiver, split,
            )),
            Self::SearchTakeover {
                inspected,
                agent,
                finds,
                reveal,
                library,
                split,
            } => crate::state::structural_fingerprint(&(
                4u8, inspected, agent, finds, reveal, library, split,
            )),
            Self::SelectedCommander {
                operation,
                chosen,
                asked,
                remaining,
            } => crate::state::structural_fingerprint(&(
                10u8,
                operation.search_fingerprint(),
                chosen,
                asked,
                remaining,
            )),
            Self::Entry { next, after } => crate::state::structural_fingerprint(&(
                22_u8,
                next.as_ref().map(|next| next.0.search_fingerprint()),
                after,
            )),
            Self::DestroyChosen {
                asked,
                filter,
                remaining,
                chosen,
            } if !chosen.is_empty() => {
                crate::state::structural_fingerprint(&(88_u8, asked, filter, remaining, chosen))
                    .max(1)
            }
            Self::SacrificeFilter {
                asked,
                filter,
                remaining,
                chosen,
            } if !chosen.is_empty() => {
                crate::state::structural_fingerprint(&(89_u8, asked, filter, remaining, chosen))
                    .max(1)
            }
            Self::ReturnChosen {
                asked,
                filter,
                remaining,
                chosen,
            } if !chosen.is_empty() => {
                crate::state::structural_fingerprint(&(90_u8, asked, filter, remaining, chosen))
                    .max(1)
            }
            Self::ChooseCreatureType { exclude } => {
                crate::state::structural_fingerprint(&(92_u8, exclude))
            }
            Self::ChooseBasicLandType => crate::state::structural_fingerprint(&(255_u8, 515_u16)),
            Self::ChooseNonbasicLandType => {
                crate::state::structural_fingerprint(&"choose-nonbasic-land-type")
            }
            Self::ChooseColor => crate::state::structural_fingerprint(&93_u8),
            Self::ChooseTokenCopy { count, spec } => {
                crate::state::structural_fingerprint(&(96_u8, count, spec))
            }
            Self::ChooseCardOp {
                zone,
                movement,
                then,
            } => crate::state::structural_fingerprint(&(98_u8, zone, movement, then)),
            Self::PeekAndRevealOp {
                lib_owner,
                looked,
                reveal_chosen,
                picked,
                rest,
                if_picked,
            } => crate::state::structural_fingerprint(&(
                99_u8,
                lib_owner,
                looked,
                reveal_chosen,
                picked,
                rest,
                if_picked,
            )),
            Self::RevealFromHandOp {
                player,
                remaining_players,
                filter,
                min,
                max,
                any_revealed,
                first_revealed,
                if_revealed,
            } => crate::state::structural_fingerprint(&(
                100_u8,
                player,
                remaining_players,
                filter,
                min,
                max,
                any_revealed,
                first_revealed,
                if_revealed,
            )),
            Self::PeekBottom { player } => crate::state::structural_fingerprint(&(101_u8, player)),
            Self::Myriad(plan) => crate::state::structural_fingerprint(&(102_u8, plan)),
            Self::ManifestDread { looked } => {
                crate::state::structural_fingerprint(&(114_u8, looked))
            }
            Self::Bolster { count } => crate::state::structural_fingerprint(&(116_u8, count)),
            Self::SoulbondChoosePartner {
                source,
                source_version,
            } => crate::state::structural_fingerprint(&(121_u8, source, source_version)),
            Self::SoulbondConfirmPair {
                source,
                source_version,
                partner,
                partner_version,
            } => crate::state::structural_fingerprint(&(
                122_u8,
                source,
                source_version,
                partner,
                partner_version,
            )),
            Self::PlayerMayPayDamageToYou {
                on_payment,
                player,
                damage,
                effect,
            } => {
                crate::state::structural_fingerprint(&(123_u8, on_payment, player, damage, effect))
            }
            Self::ForageRemainingGraveyard {
                on_payment,
                player,
                first,
                effect,
            } => crate::state::structural_fingerprint(&(124_u8, on_payment, player, first, effect)),
            Self::PlayerMayPayCountedCost {
                on_payment,
                player,
                cost,
                required,
                effect,
            } => crate::state::structural_fingerprint(&(
                125_u8, on_payment, player, cost, required, effect,
            )),
            Self::ConfirmPriceTogether { player, price } => {
                crate::state::structural_fingerprint(&(742_u16, player, price))
            }
            Self::PriceTogether {
                player,
                price,
                chosen,
            } => crate::state::structural_fingerprint(&(743_u16, player, price, chosen)),
            Self::TappedMana {
                player,
                options,
                restriction,
            } => crate::state::structural_fingerprint(&(746_u16, player, options, restriction)),
            Self::UnspentMana {
                player,
                color,
                said,
                others,
            } => crate::state::structural_fingerprint(&(750_u16, player, color, said, others)),
            Self::ConfirmCountedCost {
                on_payment,
                player,
                cost,
                required,
                effect,
            } => crate::state::structural_fingerprint(&(
                126_u8, on_payment, player, cost, required, effect,
            )),
            Self::Exploit => crate::state::structural_fingerprint(&151_u8),
            Self::ChooseRingBearer => crate::state::structural_fingerprint(&191_u8),
            Self::Endure {
                source,
                controller,
                count,
            } => crate::state::structural_fingerprint(&(199_u8, source, controller, count)),
            Self::ClashOpponent { on_win, on_loss } => {
                crate::state::structural_fingerprint(&(183_u8, on_win, on_loss))
            }
            Self::ClashBottom {
                entries,
                index,
                on_win,
                on_loss,
            } => crate::state::structural_fingerprint(&(184_u8, entries, index, on_win, on_loss)),
            Self::CipherEncode => crate::state::structural_fingerprint(&207_u8),
            Self::ChampionExile => crate::state::structural_fingerprint(&209_u8),
            Self::PutTargetsInLibraryOrder {
                top,
                current_owner,
                pending_owners,
                ordered,
                redirected,
                saved_redirects,
            } => crate::state::structural_fingerprint(&(
                211_u8,
                top,
                current_owner,
                pending_owners,
                ordered,
                redirected,
                saved_redirects,
            )),
            Self::RepeatProcess {
                decider,
                completed,
                max_times,
            } => crate::state::structural_fingerprint(&(212_u8, decider, completed, max_times)),
            Self::OptionVote(vote) => crate::state::structural_fingerprint(&(215_u8, vote)),
            Self::PlayCards(offer) => crate::state::structural_fingerprint(&(216_u8, offer)),
            Self::UndercityThrone => crate::state::structural_fingerprint(&217_u8),
            Self::ChooseCardExOp(spec) => crate::state::structural_fingerprint(&(218_u8, spec)),
            Self::ChooseCardExArrangeBottom(spec) => {
                crate::state::structural_fingerprint(&(219_u8, spec))
            }
            Self::TwoPilesPickSeparator(spec) => {
                crate::state::structural_fingerprint(&(220_u8, spec))
            }
            Self::TwoPilesFirstPile(spec) => crate::state::structural_fingerprint(&(221_u8, spec)),
            Self::TwoPilesPickChooser(spec) => {
                crate::state::structural_fingerprint(&(222_u8, spec))
            }
            Self::TwoPilesChoosePile(spec) => crate::state::structural_fingerprint(&(223_u8, spec)),
            Self::PutCounterChoice {
                objects,
                players,
                amount,
            } => crate::state::structural_fingerprint(&(224_u8, objects, players, amount)),
            Self::AttachSlot { objects, host } => {
                crate::state::structural_fingerprint(&(231_u8, objects, host))
            }
            Self::GainControlExRecipient {
                subjects,
                duration,
                untap,
                haste_until_eot,
            } => crate::state::structural_fingerprint(&(
                235_u8,
                subjects,
                duration,
                untap,
                haste_until_eot,
            )),
            Self::SacrificeAnyNumber {
                asked,
                filter,
                remaining,
                chosen,
            } => crate::state::structural_fingerprint(&(240_u8, asked, filter, remaining, chosen)),
            Self::ChooseEffectRestricted {
                choices,
                restriction,
                source,
                ability_index,
            } => crate::state::structural_fingerprint(&(
                241_u8,
                choices,
                restriction,
                source,
                ability_index,
            )),
            Self::ChooseNumberEx {
                chooser,
                pay_cost,
                then,
            } => crate::state::structural_fingerprint(&(245_u8, chooser, pay_cost, then)),
            Self::MoveAttachment {
                attachment,
                then_if_moved,
            } => crate::state::structural_fingerprint(&(246_u8, attachment, then_if_moved)),
            Self::PutAttachedHost(spec) => crate::state::structural_fingerprint(&(247_u8, spec)),
            Self::PutAttachedHostPlayer(spec) => {
                crate::state::structural_fingerprint(&(248_u8, spec))
            }
            Self::CreateTokenAttached {
                token,
                count,
                is_aura,
            } => crate::state::structural_fingerprint(&(249_u8, token, count, is_aura)),
            Self::CreateTokenAttachedPlayer {
                token,
                count,
                is_aura,
            } => crate::state::structural_fingerprint(&(250_u8, token, count, is_aura)),
            Self::ChooseCardConstrained(spec) => {
                crate::state::structural_fingerprint(&(251_u8, spec))
            }
            Self::ChooseDistinctPowers(spec) => {
                crate::state::structural_fingerprint(&(255_u8, 1_u16, spec))
            }
            Self::AttachChosen { host } => crate::state::structural_fingerprint(&(252_u8, host)),
            Self::MoveAllAttachments { from, attachments } => {
                crate::state::structural_fingerprint(&((255_u8, 537_u16), from, attachments))
            }
            Self::AttachChosenThen {
                host,
                then_if_attached,
            } => crate::state::structural_fingerprint(&((255_u8, 538_u16), host, then_if_attached)),
            Self::RelocateAttachment {
                attachment,
                then_if_moved,
            } => crate::state::structural_fingerprint(&(
                (255_u8, 539_u16),
                attachment,
                then_if_moved,
            )),
            Self::ShieldFromChosenSourceWithLifeCondition {
                protects,
                sources,
                gain_life_sources,
            } => crate::state::structural_fingerprint(&(
                253_u8,
                protects,
                sources,
                gain_life_sources,
            )),
            Self::PutCountersOnChosenControlled {
                asked,
                filter,
                kind,
                count,
                remaining,
                chosen,
            } if !chosen.is_empty() => crate::state::structural_fingerprint(&(
                254_u8, asked, filter, kind, count, remaining, chosen,
            ))
            .max(1),
            Self::AnyPlayersPay(offer) => {
                crate::state::structural_fingerprint(&(255_u8, 785_u16, offer)).max(1)
            }
            Self::TimeTravel(journey) => {
                crate::state::structural_fingerprint(&(255_u8, 787_u16, journey)).max(1)
            }
            Self::ReselectAttacked(asked) => {
                crate::state::structural_fingerprint(&(255_u8, 789_u16, asked)).max(1)
            }
            Self::AttackingTokens(tokens) => tokens.fingerprint(),
            Self::ChooseCardType { types, choices } => {
                crate::state::structural_fingerprint(&(255_u8, 788_u16, types, choices)).max(1)
            }
            Self::AnyPlayerPayCost {
                asked,
                remaining,
                step,
                cost,
                on_payment,
                effects,
            } => crate::state::structural_fingerprint(&(
                (255_u8, 516_u16),
                asked,
                remaining,
                step,
                cost,
                on_payment,
                effects,
            )),
            Self::DemonstrateConfirm => {
                crate::state::structural_fingerprint(&(255_u8, 495_u16)).max(1)
            }
            Self::DemonstrateOpponent => {
                crate::state::structural_fingerprint(&(255_u8, 496_u16)).max(1)
            }
            Self::StandIn(waiting) => crate::state::structural_fingerprint(&(
                753_u16,
                waiting.op.search_fingerprint(),
                waiting.question.asked(),
            ))
            .max(1),
            Self::SetTeamLife(changes) => {
                crate::state::structural_fingerprint(&("set-team-life", changes))
            }
            Self::ProliferatePoison(selection, skip) => {
                crate::state::structural_fingerprint(&("proliferate-poison", selection, skip))
            }
            Self::RippleReveal { n } => {
                crate::state::structural_fingerprint(&(255_u8, 497_u16, n)).max(1)
            }
            Self::RippleBottom { rest } => {
                crate::state::structural_fingerprint(&(255_u8, 498_u16, rest)).max(1)
            }
            Self::MayPayEnergyThen { amount, then } => {
                crate::state::structural_fingerprint(&(255_u8, 499_u16, amount, then)).max(1)
            }
            Self::ChoosePayCostOrDecline {
                player,
                costs,
                otherwise,
            } => crate::state::structural_fingerprint(&(
                255_u8, 505_u16, 1_u8, player, costs, otherwise,
            ))
            .max(1),
            Self::PlayerMayPayChosenCost {
                player,
                cost,
                otherwise,
            } => crate::state::structural_fingerprint(&(
                255_u8, 505_u16, 2_u8, player, cost, otherwise,
            ))
            .max(1),
            Self::PlayersChooseMode {
                spec,
                current,
                remaining,
                chosen,
            } => crate::state::structural_fingerprint(&(
                255_u8, 505_u16, 3_u8, spec, current, remaining, chosen,
            ))
            .max(1),
            Self::CreepingDread {
                remaining_players,
                discarded,
                damage,
            } => {
                let bits: Vec<(PlayerId, u16)> =
                    discarded.iter().map(|(p, t)| (*p, t.bits())).collect();
                crate::state::structural_fingerprint(&(
                    255_u8,
                    505_u16,
                    4_u8,
                    remaining_players,
                    bits,
                    damage,
                ))
                .max(1)
            }
            Self::PhyrexianGrimoire { cards } => {
                crate::state::structural_fingerprint(&(255_u8, 505_u16, 5_u8, cards)).max(1)
            }
            Self::TaintedPact { card, seen_names } => {
                crate::state::structural_fingerprint(&(255_u8, 505_u16, 6_u8, card, seen_names))
                    .max(1)
            }
            Self::SearchLibraryAttachedToEvent { host, library } => {
                crate::state::structural_fingerprint(&(255_u8, 505_u16, 7_u8, host, library)).max(1)
            }
            Self::PlayerMayWaterbendConfirm {
                player,
                mana,
                effect,
            } => {
                crate::state::structural_fingerprint(&(255_u8, 505_u16, 8_u8, player, mana, effect))
                    .max(1)
            }
            Self::PlayerMayWaterbendTaps {
                player,
                mana,
                effect,
            } => {
                crate::state::structural_fingerprint(&(255_u8, 505_u16, 9_u8, player, mana, effect))
                    .max(1)
            }
            Self::RedirectNextToChosenSource {
                protects,
                sources,
                remaining,
                to,
                to_version,
            } => crate::state::structural_fingerprint(&(
                255_u8, 586_u16, 1_u8, protects, sources, remaining, to, to_version,
            ))
            .max(1),
            Self::ShieldNextWithThenFromChosenSource {
                protects,
                sources,
                combat_only,
                then,
            } => crate::state::structural_fingerprint(&(
                255_u8,
                586_u16,
                2_u8,
                protects,
                sources,
                combat_only,
                then,
            ))
            .max(1),
            Self::ChoosePlayerEx { remember, then } => {
                crate::state::structural_fingerprint(&(255_u8, 550_u16, 1_u8, remember, then))
                    .max(1)
            }
            Self::SecretNumbers {
                current,
                remaining,
                chosen,
                min,
                max,
                spec,
                op,
            } => crate::state::structural_fingerprint(&(
                255_u8, 550_u16, 2_u8, current, remaining, chosen, min, max, spec, op,
            ))
            .max(1),
            Self::SecretGuessPickGuesser {
                min,
                max,
                track_used_on_source,
                on_correct,
                on_wrong,
            } => crate::state::structural_fingerprint(&(
                255_u8,
                550_u16,
                3_u8,
                min,
                max,
                track_used_on_source,
                on_correct,
                on_wrong,
            ))
            .max(1),
            Self::SecretGuessChoose {
                guesser,
                min,
                max,
                allowed,
                track_used_on_source,
                on_correct,
                on_wrong,
            } => crate::state::structural_fingerprint(&(
                255_u8,
                550_u16,
                4_u8,
                guesser,
                min,
                max,
                allowed,
                track_used_on_source,
                on_correct,
                on_wrong,
            ))
            .max(1),
            Self::SecretGuessAnswer {
                guesser,
                secret,
                on_correct,
                on_wrong,
            } => crate::state::structural_fingerprint(&(
                255_u8, 550_u16, 5_u8, guesser, secret, on_correct, on_wrong,
            ))
            .max(1),
            Self::RepeatPayUntilNone {
                current,
                paid_any_in_cycle,
                remaining_in_cycle,
                totals,
                kind,
                max_per_player,
                then_per_player,
                op,
            } => crate::state::structural_fingerprint(&(
                255_u8,
                550_u16,
                6_u8,
                current,
                paid_any_in_cycle,
                remaining_in_cycle,
                totals,
                kind,
                max_per_player,
                then_per_player,
                op,
            ))
            .max(1),
            Self::ManaChoiceFor {
                recipient,
                colors,
                distinct,
                remaining,
                per_pick,
                by_color,
                restriction,
                next_recipients,
                source,
                amount,
                distribution,
            } => crate::state::structural_fingerprint(&(
                255_u8,
                550_u16,
                7_u8,
                (
                    recipient,
                    colors,
                    distinct,
                    remaining,
                    per_pick,
                    by_color,
                    restriction,
                ),
                (next_recipients, source, amount, distribution),
            ))
            .max(1),
            Self::MoveCounters(plan) => {
                crate::state::structural_fingerprint(&(255_u8, 599_u16, plan)).max(1)
            }
            Self::RemoveCountersChoice(plan) => {
                crate::state::structural_fingerprint(&(255_u8, 600_u16, plan)).max(1)
            }
            Self::PickEach(picking) => {
                crate::state::structural_fingerprint(&(255_u8, 860_u16, picking)).max(1)
            }
            Self::MoveTogether { cards, to, op } => {
                crate::state::structural_fingerprint(&(255_u8, 874_u16, cards, to, op)).max(1)
            }
            Self::AskPlayers { asked, left } => {
                crate::state::structural_fingerprint(&(255_u8, 861_u16, asked, left)).max(1)
            }
            Self::OutsideTheGame { reveal } => {
                crate::state::structural_fingerprint(&(255_u8, 866_u16, reveal)).max(1)
            }
            Self::TwoFromOutside { filter, first } => {
                crate::state::structural_fingerprint(&(255_u8, 867_u16, filter, first)).max(1)
            }
            Self::ExileNamed {
                player,
                buried,
                from_hand,
            } => {
                crate::state::structural_fingerprint(&(255_u8, 868_u16, player, buried, from_hand))
                    .max(1)
            }
            Self::TokenOffer(rest) => {
                let rest = rest
                    .as_ref()
                    .map(|rest| (rest.0.search_fingerprint(), &rest.1));
                crate::state::structural_fingerprint(&(255_u8, 1381_u16, rest)).max(1)
            }
            Self::ExileHands {
                player,
                count,
                remaining,
                selected,
            } => crate::state::structural_fingerprint(&(
                255_u8, 1382_u16, player, count, remaining, selected,
            ))
            .max(1),
            Self::JointChoice(selection) => {
                crate::state::structural_fingerprint(&(255_u8, 1383_u16, selection)).max(1)
            }
            Self::JointPayment(payments) => {
                crate::state::structural_fingerprint(&(255_u8, 1384_u16, payments)).max(1)
            }
            Self::LibraryEnds(ends) => {
                crate::state::structural_fingerprint(&(255_u8, 1385_u16, ends)).max(1)
            }
            Self::AlsoChooseLand {
                creature,
                zone,
                movement,
            } => {
                crate::state::structural_fingerprint(&(255_u8, 1386_u16, creature, zone, movement))
                    .max(1)
            }
            _ => 0,
        }
    }

    /// Permanents chosen by earlier players in an APNAP chain that waits for
    /// every player to choose before acting (CR 101.4).
    #[must_use]
    pub fn held_choices(&self) -> &[(PlayerId, baylee_core::ids::DamageSourceRef)] {
        match self {
            Self::JointChoice(selection) => selection.battlefield_picks(),
            Self::JointPayment(payments) => &payments.sacrifices,
            Self::DestroyChosen { chosen, .. }
            | Self::SacrificeFilter { chosen, .. }
            | Self::PutCountersOnChosenControlled { chosen, .. }
            | Self::SacrificeAnyNumber { chosen, .. }
            | Self::ReturnChosen { chosen, .. } => chosen,
            _ => &[],
        }
    }

    /// Search state beneath a constraint that gathers several choices.
    pub(crate) fn search_operation(&self) -> &Self {
        match self {
            Self::DirectedSearch(selection) => selection.operation.search_operation(),
            Self::SharedLandSearch(selection) => selection.operation.search_operation(),
            Self::SearchLibraryEach(selection) => selection.operation.search_operation(),
            Self::SearchGroup(selection) => selection.operation.search_operation(),
            Self::SearchRevealed(selection) => selection.operation.search_operation(),
            Self::SearchUpgrade { operation, .. } => operation.search_operation(),
            _ => self,
        }
    }

    /// Mutable counterpart, used when control of a search ends on concession.
    pub(crate) fn search_operation_mut(&mut self) -> &mut Self {
        match self {
            Self::DirectedSearch(selection) => selection.operation.search_operation_mut(),
            Self::SharedLandSearch(selection) => selection.operation.search_operation_mut(),
            Self::SearchLibraryEach(selection) => selection.operation.search_operation_mut(),
            Self::SearchGroup(selection) => selection.operation.search_operation_mut(),
            Self::SearchRevealed(selection) => selection.operation.search_operation_mut(),
            Self::SearchUpgrade { operation, .. } => operation.search_operation_mut(),
            _ => self,
        }
    }
}
