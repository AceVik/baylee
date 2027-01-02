//! What stands between the numbers a trigger prints and what will happen.
//!
//! [`facts`](super::facts) reads what a trigger says. Something else in play
//! may have the last word on it: a player who cannot lose, damage that is
//! doubled or prevented, life that cannot change. Where one stands the
//! numbers it touches are taken back and the row is open. And some triggers
//! take life without saying how much, or set off one that does. No answer may
//! be given for the player then, because nobody can say it costs them nothing.
//!
//! What a resolved spell or an emblem left behind is not in the view. Where a
//! card that leaves such a thing lies in a graveyard or in exile, or an emblem
//! stands, the numbers are shown and nothing is claimed for certain.

use super::facts::{self, Reading, Total};
use super::{Table, Waiting};
use baylee_cards::dsl::{
    AbilityDef, Modifier,
    effect::{Amount, Effect, PlayerRel, TargetSpec},
};
use baylee_cards_dsl::static_ability::{DeedInstead, LifeGainOp, ReplacementRule};
use baylee_core::ids::PlayerId;
use baylee_view::{PlayerView, PublicObject};

/// What is not to be relied on in one question.
#[derive(Default)]
pub(super) struct Doubt {
    /// By place: its numbers may come out otherwise, and are taken back.
    pub(super) shaky: Vec<bool>,
    /// Nothing is certain.
    pub(super) any: bool,
    /// Something may stand that the view does not tell, so any number could
    /// come out larger.
    pub(super) unseen: bool,
    /// The player's side may lose life, or the game, in a way that is not
    /// counted.
    pub(super) harm: bool,
}

/// Who stands where, for one question.
pub(super) struct Sides {
    /// The player whose triggers these are, and everybody on their side.
    pub(super) mine: Vec<PlayerId>,
    /// Everybody else.
    pub(super) theirs: Vec<PlayerId>,
}

impl Sides {
    pub(super) fn of(table: &Table) -> Self {
        let (mine, theirs) = table.players.iter().partition::<Vec<_>, _>(|p| p.ally);
        let seats = |side: Vec<&super::Standing>| side.iter().map(|p| p.seat).collect();
        Self {
            mine: seats(mine),
            theirs: seats(theirs),
        }
    }

    /// How a permanent of this controller reads its own abilities.
    fn reading(&self, controller: PlayerId) -> Reading<'_> {
        let own = self.mine.contains(&controller);
        Reading {
            me: controller,
            allies: if own { &self.mine } else { &[] },
            opponents: if own { &self.theirs } else { &self.mine },
            event_player: None,
            event_amount: None,
        }
    }
}

/// One waiting trigger, as it is printed and as it is read.
pub(super) struct Row<'a> {
    pub(super) ability: Option<&'static AbilityDef>,
    pub(super) reading: Reading<'a>,
    /// What it comes from, as it lies on the table.
    pub(super) source: Option<&'a PublicObject>,
}

/// What a thing in play does to the totals.
#[allow(clippy::struct_excessive_bools)] // independent of each other
#[derive(Clone, Copy, Default)]
struct Bends {
    /// How life or poison comes and goes.
    life: bool,
    /// Gaining life costs life.
    gains_hurt: bool,
    /// How cards are drawn.
    cards: bool,
    /// Who may lose or win.
    end: bool,
}

impl Bends {
    const NOTHING: Self = Self {
        life: false,
        gains_hurt: false,
        cards: false,
        end: false,
    };
    const LIFE: Self = Self {
        life: true,
        ..Self::NOTHING
    };
    const CARDS: Self = Self {
        cards: true,
        ..Self::NOTHING
    };
    const END: Self = Self {
        end: true,
        ..Self::NOTHING
    };

    const fn with(self, other: Self) -> Self {
        Self {
            life: self.life || other.life,
            gains_hurt: self.gains_hurt || other.gains_hurt,
            cards: self.cards || other.cards,
            end: self.end || other.end,
        }
    }

    const fn any(self) -> bool {
        self.life || self.cards || self.end
    }
}

/// Reads the table for everything that makes the numbers of these triggers
/// doubtful.
pub(super) fn read(
    view: &PlayerView,
    sides: &Sides,
    waiting: &[Waiting],
    rows: &[Row<'_>],
) -> Doubt {
    let moves = |what: fn(&Total) -> bool| {
        let has = |one: &Waiting| one.facts.changes.iter().any(|change| what(&change.what));
        waiting.iter().map(has).collect::<Vec<bool>>()
    };
    let life = moves(|what| !matches!(what, Total::Draws(_)));
    let cards = moves(|what| matches!(what, Total::Draws(_)));
    let moving = waiting.iter().any(|one| {
        let deeds = one.facts.deeds;
        !one.facts.changes.is_empty()
            || deeds.has(facts::Deeds::HURTS_ME)
            || deeds.has(facts::Deeds::HURTS_OPPONENT)
            || deeds.has(facts::Deeds::HEALS_ME)
            || deeds.has(facts::Deeds::DRAWS)
    });

    // Two heads have one life between them, which no plate adds up.
    let mut bent = Bends {
        life: view.two_headed_giant(),
        ..Bends::NOTHING
    };
    let mut doubt = Doubt {
        any: view.two_headed_giant(),
        ..Doubt::default()
    };
    for object in &view.battlefield {
        let Some(abilities) = printed(object) else {
            doubt.any |= !object.ability_sources.is_empty();
            continue;
        };
        let reading = sides.reading(object.controller);
        for ability in abilities {
            bent = bent.with(bends(ability));
            doubt.any |= facts::minds_totals(ability);
            doubt.unseen |= leaves_a_doubt(ability);
            if let Some((watches, effects)) = granted(ability) {
                doubt.any |= watches;
                let own = sides.mine.contains(&reading.me);
                doubt.harm |=
                    moving && watches && uncounted(effects, false, own, &reading, &sides.mine);
            }
            let woken = || {
                facts::follower(ability, &reading).is_some_and(|follower| {
                    waiting.iter().any(|one| follower.is_woken_by(&one.facts))
                })
            };
            if (moving && facts::minds_totals(ability)) || woken() {
                doubt.harm |= costs(ability, &reading, &sides.mine);
            }
        }
    }
    // An emblem has no card, and nothing says what it does.
    doubt.unseen |= view.command.iter().flatten().any(is_emblem);
    doubt.unseen |= [&view.graveyards, &view.exile]
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(printed)
        .flatten()
        .any(leaves_a_doubt);
    doubt.any |= bent.any() || doubt.unseen;

    for (at, row) in rows.iter().enumerate() {
        let damage = row.ability.is_some_and(deals_damage);
        let twisted = damage
            && row
                .source
                .is_some_and(|source| source.keywords & KEYWORDS_THAT_CHANGE_DAMAGE != 0);
        let shaky = (bent.life && life[at]) || (bent.cards && cards[at]) || twisted;
        doubt.any |= shaky;
        doubt.shaky.push(shaky);
        let hurts = |what: &Total| match what {
            Total::Life(by) => *by < 0 || bent.gains_hurt,
            Total::Poison(_) | Total::Draws(_) | Total::Loses => true,
            Total::Wins => false,
        };
        let mine = |change: &facts::Change| sides.mine.contains(&change.who);
        doubt.harm |= shaky
            && waiting[at]
                .facts
                .changes
                .iter()
                .any(|change| mine(change) && hurts(&change.what));
        if let Some(AbilityDef::Triggered { effects, .. }) = row.ability {
            doubt.harm |= uncounted(effects, true, true, &row.reading, &sides.mine);
        }
        if let Some(AbilityDef::ModalTriggered { modes, .. }) = row.ability {
            doubt.harm |= modes
                .iter()
                .any(|mode| uncounted(mode.effects, false, true, &row.reading, &sides.mine));
        }
    }
    doubt
}

/// The same triggers with every loss as large as two things that double it
/// would make it: what nobody may fall by where one could stand unseen.
pub(super) fn at_their_worst(waiting: &[Waiting]) -> Vec<Waiting> {
    const TIMES: i32 = 4;
    let mut waiting = waiting.to_vec();
    for one in &mut waiting {
        for change in &mut one.facts.changes {
            if let Total::Life(by) = &mut change.what
                && *by < 0
            {
                *by = by.saturating_mul(TIMES);
            }
        }
    }
    waiting
}

/// With one of these on its source, damage does something else as well, or
/// instead.
const KEYWORDS_THAT_CHANGE_DAMAGE: u128 = {
    use baylee_cards::dsl::KeywordSet as K;
    K::INFECT.union(K::LIFELINK).bits()
};

/// The abilities an object has by the card or the token it is.
fn printed(object: &PublicObject) -> Option<&'static [AbilityDef]> {
    let card = object
        .rules
        .map(|rules| rules.card)
        .or_else(|| object.card.map(|card| card.index))
        .and_then(baylee_cards::by_index)
        .map(|card| card.abilities);
    card.or_else(|| {
        let token = baylee_cards::tokens::by_token_id(object.token?)?;
        Some(token.abilities)
    })
}

const fn is_emblem(object: &PublicObject) -> bool {
    object.card.is_none() && object.rules.is_none() && object.token.is_none()
}

fn bends(ability: &AbilityDef) -> Bends {
    match ability {
        AbilityDef::Static(fixed) => bends_by(&fixed.modifier),
        AbilityDef::Replacement(rule) => replaces(rule),
        _ => Bends::NOTHING,
    }
}

/// What a change for as long as its source stands does to the totals. The
/// test below holds every modifier the cards use against its name.
fn bends_by(modifier: &Modifier) -> Bends {
    match modifier {
        Modifier::PlayersCantLose
        | Modifier::NamedPlayersCantLose(_)
        | Modifier::PlayersCantWin(_)
        | Modifier::NoLossForZeroLife { .. }
        | Modifier::ReplaceNextGameLoss { .. }
        | Modifier::InsteadOfLosing(_) => Bends::END,
        Modifier::LifeTotalCantChange { .. }
        | Modifier::CantLoseLife { .. }
        | Modifier::PlayersCantGainLife(_)
        | Modifier::LifeGainNoLifeInstead { .. }
        | Modifier::DoesInstead(
            DeedInstead::LoseTwiceTheLife { .. } | DeedInstead::DamageCostsNoLife { .. },
        )
        | Modifier::DamageLifeLossFloor { .. }
        | Modifier::ReplacePlayerDamage { .. }
        | Modifier::PlayerProtectionFromEverything { .. }
        | Modifier::PlayerProtectionFrom { .. }
        | Modifier::PlayerProtectionFromOpponents { .. }
        | Modifier::PreventDamageFromIt
        | Modifier::PreventDamageFrom(_)
        | Modifier::PreventAllDamageFromIt
        | Modifier::PreventDamageToYouFrom(_)
        | Modifier::PreventDamagePerSource { .. }
        | Modifier::PreventNoncombatDamageFrom(_)
        | Modifier::PreventNoncombatDamageToPlayers { .. }
        | Modifier::PreventAllButOneDamage { .. }
        | Modifier::RedirectDamageToYou(_)
        | Modifier::MayRedirectDamageToYou
        | Modifier::RedirectDamageToAffected { .. }
        | Modifier::RedirectDamageToAffectedController
        | Modifier::MultiplyDamageFrom { .. }
        | Modifier::AddDamageFrom { .. }
        | Modifier::AddDamageDynamic { .. }
        | Modifier::ReplaceDamage { .. }
        | Modifier::ReplaceOrPreventDamageWithThen { .. }
        | Modifier::ReplaceOrPreventDamageScopedWithThen { .. } => Bends::LIFE,
        Modifier::ModifyLifeGain { op, .. } => Bends {
            gains_hurt: matches!(op, LifeGainOp::Lose),
            ..Bends::LIFE
        },
        Modifier::LifeGainDrawsInstead { .. } => Bends::LIFE.with(Bends::CARDS),
        Modifier::DrawLimitPerTurn { .. }
        | Modifier::NextDrawWish
        | Modifier::NextDrawFromTop { .. }
        | Modifier::NextDrawReplace(_) => Bends::CARDS,
        Modifier::GrantStatic { modifier, .. } => bends_by(modifier),
        Modifier::GrantTriggeredDefinition(ability) => bends(ability),
        _ => Bends::NOTHING,
    }
}

const fn replaces(rule: &ReplacementRule) -> Bends {
    match rule {
        ReplacementRule::ModifyPlayerCounterPlacement { .. } => Bends::LIFE,
        ReplacementRule::DrawInstead { .. }
        | ReplacementRule::WinOnEmptyLibraryDraw
        | ReplacementRule::SkipDrawInstead { .. }
        | ReplacementRule::Dredge(_)
        | ReplacementRule::DiscardInsteadOfLaterDraws
        | ReplacementRule::OpponentsExtraDrawsYouDraw
        | ReplacementRule::OpponentsExtraDrawsCreateToken(_)
        | ReplacementRule::RevealDrawPutMatchingInGraveyard(_)
        | ReplacementRule::RevealDrawOthersMayPayLife(_)
        | ReplacementRule::ReplaceMultiDraw { .. }
        | ReplacementRule::ReplaceDrawWithDraws { .. }
        | ReplacementRule::ReplaceDrawWithDrawsThen { .. }
        | ReplacementRule::ReplaceDrawLookTop { .. }
        | ReplacementRule::ReplaceDrawExileTop { .. }
        | ReplacementRule::ReplaceDrawExileTopN { .. }
        | ReplacementRule::ReplaceDrawRevealAllMatching { .. }
        | ReplacementRule::ReplaceDrawEmptyLibraryWithCounters { .. }
        | ReplacementRule::ReplaceDrawEmptyLibraryReanimateOrLose { .. }
        | ReplacementRule::ReplaceDrawMaySearchToHand { .. } => Bends::CARDS,
        _ => Bends::NOTHING,
    }
}

/// The trigger an ability gives to others: whether it watches the totals, and
/// what it does then.
fn granted(ability: &AbilityDef) -> Option<(bool, &'static [Effect])> {
    let AbilityDef::Static(fixed) = ability else {
        return None;
    };
    match fixed.modifier {
        Modifier::GrantTriggered {
            trigger, effects, ..
        }
        | Modifier::GrantTriggeredUpToOne {
            trigger, effects, ..
        } => Some((facts::watches_totals(&trigger), effects)),
        Modifier::GrantTriggeredDefinition(given @ AbilityDef::Triggered { effects, .. }) => {
            Some((facts::minds_totals(given), effects))
        }
        _ => None,
    }
}

/// Whether what this ability did may still change the totals: what a spell or
/// an ability left behind until the turn ends, or longer, is not in the view.
fn leaves_a_doubt(ability: &AbilityDef) -> bool {
    match ability {
        AbilityDef::Spell { effects, .. }
        | AbilityDef::Activated { effects, .. }
        | AbilityDef::ActivatedConditional { effects, .. }
        | AbilityDef::Triggered { effects, .. }
        | AbilityDef::SagaChapter { effects, .. }
        | AbilityDef::Loyalty { effects, .. } => lasting(effects),
        AbilityDef::ModalSpell { modes, .. }
        | AbilityDef::ModalActivated { modes, .. }
        | AbilityDef::ModalTriggered { modes, .. } => {
            modes.iter().any(|mode| lasting(mode.effects))
        }
        _ => false,
    }
}

fn lasting(effects: &[Effect]) -> bool {
    effects.iter().any(|effect| {
        let here = match effect {
            Effect::CreateContinuousEffect { modifier, .. } => bends_by(modifier).any(),
            Effect::PreventNextDamage { .. }
            | Effect::PreventNextDamageWithThen { .. }
            | Effect::PreventNextAmountWithThen { .. }
            | Effect::PreventDamageDivided { .. }
            | Effect::PreventNextDamageFromSource { .. }
            | Effect::PreventNextDamageFromTarget { .. }
            | Effect::PreventDamageFromTargetingCausesThisTurn { .. }
            | Effect::ChooseDamageSourcePreventAllThisTurn
            | Effect::ChooseDamageSourcePreventAllThisTurnMatching(_)
            | Effect::PreventNextFromChosenSource { .. }
            | Effect::PreventNextFromChosenSourceWithThen { .. }
            | Effect::PreventNextFromMatchingSources { .. }
            | Effect::PreventAllDamageFromMatchingThisTurn { .. }
            | Effect::PreventFromChosenSource { .. }
            | Effect::PreventFromChosenSourceWithLifeCondition { .. }
            | Effect::RedirectNextDamage { .. }
            | Effect::RedirectNextDamageTo { .. }
            | Effect::RedirectNextFromChosenSource { .. }
            | Effect::RedirectTargetSourceDamageThisTurn { .. }
            | Effect::RedirectNextChosenSourceDamageToTarget { .. }
            | Effect::ReflectNextChosenSourceDamage => true,
            _ => false,
        };
        let (then, otherwise) = effect.branches();
        here || lasting(then) || lasting(otherwise)
    })
}

/// Whether this ability of a thing in play takes life from one of `mine`.
fn costs(ability: &AbilityDef, reading: &Reading<'_>, mine: &[PlayerId]) -> bool {
    let own = mine.contains(&reading.me);
    match ability {
        AbilityDef::Triggered { effects, .. } => uncounted(effects, false, own, reading, mine),
        AbilityDef::ModalTriggered { modes, .. } => modes
            .iter()
            .any(|mode| uncounted(mode.effects, false, own, reading, mine)),
        _ => false,
    }
}

/// Whether a list takes life from one of `mine` that the totals do not have:
/// by an amount only its resolving names, or not for `certain`. What `own`
/// player chooses, a target or a yes, they will not turn on themselves.
fn uncounted(
    effects: &[Effect],
    certain: bool,
    own: bool,
    reading: &Reading<'_>,
    mine: &[PlayerId],
) -> bool {
    effects.iter().any(|effect| {
        let open = |amount: Amount| !certain || reading.fixed(amount).is_none();
        let hits = |relation: PlayerRel| {
            let struck = reading.players(relation);
            if struck.is_empty() {
                !(own && chosen(relation))
            } else {
                struck.iter().any(|player| mine.contains(player))
            }
        };
        let strikes = |target: TargetSpec| match target {
            TargetSpec::Player(relation) => hits(relation),
            TargetSpec::AnyOpponent
            | TargetSpec::AnyPlayer
            | TargetSpec::PlayerWho(_)
            | TargetSpec::AnyTarget
            | TargetSpec::OpponentOrObject(_)
            | TargetSpec::PlayerOrObject(_) => !own,
            _ => false,
        };
        let here = match *effect {
            Effect::LoseLife { amount, target } => open(amount) && hits(target),
            Effect::Poison { amount, who } => open(amount) && hits(who),
            Effect::DealDamage { amount, target }
            | Effect::GrantorDealsDamage { amount, target } => open(amount) && strikes(target),
            Effect::EventObjectDealsDamage { target, .. }
            | Effect::EventObjectDealsDamageEqualToPower { target } => strikes(target),
            Effect::EventObjectDealsDamageEach {
                players: Some(who), ..
            } => hits(who),
            Effect::LoseGame => !certain && own,
            Effect::LoseHalfLife { .. }
            | Effect::SetLifeTotal { .. }
            | Effect::ExchangeLifeTotals { .. }
            | Effect::ExchangeLifeWithSource { .. }
            | Effect::TargetPlayersExchangeLifeTotals
            | Effect::FlipCoinLifeExchangeRepeat { .. }
            | Effect::FlipCoinsDamageTailsRepeatUntilBothHeads { .. }
            | Effect::DamagePermanentAndController { .. }
            | Effect::DealDamageToEventSourceOrController { .. }
            | Effect::PlayersWhoCastRevealedNameThisTurnLoseLife { .. }
            | Effect::SacrificeAmountOrLose { .. }
            | Effect::PayManaOrLose { .. }
            | Effect::DrawGame => true,
            _ => false,
        };
        let certain = certain && matches!(effect, Effect::Sequence(_));
        let (then, otherwise) = effect.branches();
        let may = own
            && matches!(
                effect,
                Effect::MayDo { .. } | Effect::MayDoOnceEachTurn { .. } | Effect::MayDoElse { .. }
            );
        here || (!may && uncounted(then, certain, own, reading, mine))
            || uncounted(otherwise, certain, own, reading, mine)
    })
}

/// Players named by a choice still to come.
const fn chosen(relation: PlayerRel) -> bool {
    matches!(
        relation,
        PlayerRel::Chosen
            | PlayerRel::ChosenBySource
            | PlayerRel::SecondChosenBySource
            | PlayerRel::ControllerOfTarget
            | PlayerRel::OwnerOfTarget
            | PlayerRel::TargetPlayerOrController
            | PlayerRel::FirstTargetPlayerOrController
            | PlayerRel::SecondTargetPlayerOrController
            | PlayerRel::ThirdTargetPlayerOrController
    )
}

fn deals_damage(ability: &AbilityDef) -> bool {
    fn any(effects: &[Effect]) -> bool {
        effects.iter().any(|effect| {
            let (then, otherwise) = effect.branches();
            matches!(
                effect,
                Effect::DealDamage { .. } | Effect::GrantorDealsDamage { .. }
            ) || any(then)
                || any(otherwise)
        })
    }
    match ability {
        AbilityDef::Triggered { effects, .. } => any(effects),
        AbilityDef::ModalTriggered { modes, .. } => modes.iter().any(|mode| any(mode.effects)),
        _ => false,
    }
}

#[cfg(test)]
mod tests;
