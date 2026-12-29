//! Colour or 2 life, at the table (CR 107.4f; the arithmetic is
//! [`baylee_client_core::phyrexian`]'s).
//!
//! A deed whose price has Phyrexian symbols is always armed as a payment
//! draft, also where the engine would take it at once for life alone. Every
//! symbol starts as its mana; the player switches one to 2 life on the pay
//! row, and Pay sends nothing while a symbol is paid by neither
//! ([`Duel::settled`]).
//!
//! The engine asks about each symbol itself, but only where both ways are
//! open, and takes the only open one in silence. So right before the deed is
//! sent, [`settle`] works out from the mana that floats then which questions
//! will come and that no symbol would be taken another way than chosen; the
//! questions are answered from the draft ([`take_the_chosen_life`]), which
//! the player has just seen and confirmed. A question that was not expected
//! is left to the player.
//!
//! All of it stands on the price, and an offered ability names none: a
//! Suppression Field makes `{R/P}` cost `{2}{R/P}`, the red that floats goes
//! into the tax and the symbol into the life total. So a deed is priced at
//! the **most** the engine may be charging ([`price_now`]), and where that is
//! not known, or the board has changed since, nothing is sent
//! ([`Duel::refuses_unsettled`]).

#[allow(clippy::wildcard_imports)] // the crate root's own vocabulary
use super::*;
use baylee_client_core::manaplan::Plan;
use baylee_client_core::paystage::Staging;
use baylee_client_core::phyrexian::{self as choice, Readout};
use baylee_core::ids::AbilityRef;
use baylee_core::mana::ManaCost;
use baylee_engine::choice::{LegalActions, YesNoPrompt};

/// How the player pays the Phyrexian symbols of a deed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settled {
    /// The deed's price, those symbols still in it.
    pub cost: ManaCost,
    /// The symbols paid with 2 life each ([`choice::bit`]).
    pub by_life: u32,
    /// The board the price was read off ([`board_of`]).
    board: u64,
}

/// The answers owed to the engine's questions about the deed just sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LifeAnswers {
    /// The spell the questions name, or `None` for an activation, whose
    /// questions all come before anything else can be asked.
    spell: Option<AbilityRef>,
    /// Yes is 2 life, in the order the symbols are asked about.
    queue: std::collections::VecDeque<bool>,
    /// The first of them is on its way out. It leaves the queue once the
    /// question after it is asked, so an answer that never left
    /// ([`Self::not_sent`]) is still the first one.
    out: bool,
}

impl LifeAnswers {
    /// What was queued for the host was dropped with the link: the question
    /// still stands and its answer is still owed.
    pub(crate) const fn not_sent(&mut self) {
        self.out = false;
    }

    /// Whether an answer was given that the engine has not been seen to take.
    pub(crate) const fn is_out(&self) -> bool {
        self.out
    }

    /// The answers `queue` to the questions about an ability just sent.
    #[cfg(test)]
    pub(crate) fn of_an_ability(queue: &[bool]) -> Self {
        Self {
            spell: None,
            queue: queue.iter().copied().collect(),
            out: false,
        }
    }
}

impl Duel {
    /// The price of the armed deed being drafted, where it has Phyrexian
    /// symbols the player settles on the pay row. An open window's are
    /// settled before it opens.
    #[must_use]
    pub fn phyrexian_cost(&self) -> Option<ManaCost> {
        match self.draft_owner()? {
            PayFor::Armed(_, RunEnd::Cast | RunEnd::Ability(_)) => {
                self.draft_cost().filter(|cost| cost.phyrexian_count() > 0)
            }
            _ => None,
        }
    }

    /// The life total the symbols would be paid from.
    fn life_total(&self) -> Option<i32> {
        let view = self.view.as_ref()?;
        view.seat(baylee_client_core::decision::resource_player(view))
            .map(|seat| seat.life)
    }

    /// The life total now and once the draft is paid, the switched symbols
    /// and what its taps cost, while it has symbols to switch.
    #[must_use]
    pub fn life_readout(&self) -> Option<Readout> {
        self.phyrexian_cost()?;
        Some(Readout::of(
            self.life_total()?,
            self.pay_staged.by_life(),
            self.life_of_the_taps(),
        ))
    }

    /// The life the drafted taps take: paid for the mana (Mana Confluence),
    /// or lost to it (a painland, a City of Brass).
    fn life_of_the_taps(&self) -> i32 {
        use baylee_client_core::manaplan::Tap;
        let Some(view) = self.view.as_ref() else {
            return 0;
        };
        self.drafted_steps()
            .iter()
            .map(|step| {
                let index = match step.tap {
                    Tap::Intrinsic => None,
                    Tap::Ability(index) => Some(index),
                };
                baylee_ai::mana_ability_harm(view, step.source, index).max(0)
            })
            .fold(0, i32::saturating_add)
    }

    /// Whether the draft takes more life than there is for the symbols
    /// switched to it. 2 life can only be paid by a player who has them.
    fn life_is_short(&self) -> bool {
        self.pay_staged.by_life() != 0 && self.life_readout().is_none_or(|life| life.after < 0)
    }

    /// Switches the draft's `symbol`-th Phyrexian symbol between its mana
    /// and 2 life. Nothing is sent. Returns whether the draft has it; life
    /// that is not there is refused in words.
    pub fn switch_life(&mut self, symbol: u32) -> bool {
        self.pay_with_life(|by_life, symbols, _| {
            (symbol < symbols).then_some(by_life ^ choice::bit(symbol))
        })
    }

    /// The key's half of [`Self::switch_life`]: one more symbol by life,
    /// then all of them back to mana ([`choice::stepped`]).
    pub fn step_life(&mut self) -> bool {
        let taps = self.life_of_the_taps();
        self.pay_with_life(|by_life, symbols, life| {
            let next = choice::stepped(by_life, symbols, life - taps);
            // Nothing to step to: said as the switch says it.
            Some(if next == by_life {
                by_life | choice::bit(0)
            } else {
                next
            })
        })
    }

    fn pay_with_life(&mut self, next: impl Fn(u32, u32, i32) -> Option<u32>) -> bool {
        if self.mana_run.is_some() {
            return false;
        }
        let (Some(cost), Some(life)) = (self.phyrexian_cost(), self.life_total()) else {
            return false;
        };
        self.draft_this_payment();
        let by_life = self.pay_staged.by_life();
        let Some(next) = next(by_life, cost.phyrexian_count(), life) else {
            return false;
        };
        if choice::life_of(next) > life && next & !by_life != 0 {
            self.last_error = Some(Refusal::Said(Phrase::PhyrexianNoLife));
            return true;
        }
        self.pay_staged.pay_by_life(next);
        self.draft_changed();
        // The taps are planned afresh around the switch, so what they take is
        // known only now.
        if next & !by_life != 0 && self.life_is_short() {
            self.pay_staged.pay_by_life(by_life);
            self.draft_changed();
            self.last_error = Some(Refusal::Said(Phrase::PhyrexianNoLife));
        }
        true
    }

    /// Plans the draft afresh where the one kept is another payment's: a
    /// deed armed a moment ago, before anything refreshed it.
    fn draft_this_payment(&mut self) {
        if self.pay_for != self.draft_owner() {
            self.refresh_owed_plan();
        }
    }

    /// How the draft settles its Phyrexian symbols, for the Pay that sends
    /// it: `Ok(None)` where it has none, and the sentence to show where a
    /// symbol is paid neither by mana nor by life the player chose. That
    /// deed is not sent: the engine would take the life unasked. One whose
    /// price is no longer the one on the row is put down.
    pub(crate) fn settled(&mut self) -> Result<Option<Settled>, Phrase> {
        let Some(cost) = self.phyrexian_cost() else {
            return Ok(None);
        };
        self.draft_this_payment();
        let by_life = self.pay_staged.by_life();
        if self.life_is_short() {
            return Err(Phrase::PhyrexianNoLife);
        }
        if self.draft_remaining().is_none_or(|open| !open.is_empty()) {
            return Err(Phrase::PhyrexianShort);
        }
        let Some(board) = self.board_the_price_stands_on(&cost) else {
            self.armed = None;
            self.cast_answer = None;
            self.forget_draft();
            return Err(Phrase::PhyrexianUnclear);
        };
        Ok(Some(Settled {
            cost,
            by_life,
            board,
        }))
    }

    /// The board, where the armed deed still costs no more than the `cost`
    /// it was armed at.
    fn board_the_price_stands_on(&self, cost: &ManaCost) -> Option<u64> {
        let PayFor::Armed(object, then) = self.draft_owner()? else {
            return None;
        };
        let legal = self.interaction.as_ref()?.legal_actions()?;
        (paid_in_its_window(legal, object, then)
            || price_now(self, object, then).is_some_and(|now| choice::at_most(&now, cost)))
        .then(|| self.view.as_ref().map(board_of))
        .flatten()
    }

    /// Whether `action` would let the engine charge a Phyrexian symbol
    /// nobody settled on the pay row, and says so. The last look at a deed
    /// on its way out: whatever path it took, it is not sent.
    pub(crate) fn refuses_unsettled(
        &mut self,
        action: &baylee_engine::choice::PlayerAction,
    ) -> bool {
        use baylee_engine::choice::PlayerAction;
        // Good for the very next thing sent and for nothing after it.
        let settled = self.settled_deed.take();
        let (object, then) = match *action {
            PlayerAction::CastSpell { card } => (card, RunEnd::Cast),
            PlayerAction::ActivateAbility {
                source,
                ability_index,
            } => (source, RunEnd::Ability(ability_index)),
            _ => return false,
        };
        let symbols = listed_price(self, object, then).map_or(0, |cost| cost.phyrexian_count());
        if symbols == 0 || settled == Some((object, then)) {
            return false;
        }
        self.last_error = Some(Refusal::Said(Phrase::PhyrexianUnclear));
        true
    }

    /// Forgets an armed deed's draft: what was struck, chosen or switched to
    /// life was said about that arming, and the next one of the same card
    /// starts from its suggestion.
    pub(crate) fn forget_draft(&mut self) {
        if matches!(self.pay_for, Some(PayFor::Armed(..))) {
            self.note_mana_left();
            self.pay_for = None;
            self.pay_staged.clear();
            self.pay_colours = None;
        }
    }

    /// The taps the pool leaves a settled deed to make: `plan`'s, or none
    /// where what floats already pays it.
    pub(crate) fn taps_for(
        &self,
        object: ObjectId,
        then: RunEnd,
        settled: Settled,
        plan: Plan,
    ) -> Plan {
        let price = settled.cost.with_phyrexian_settled(settled.by_life);
        let floats = self
            .spend_window(object, then)
            .is_some_and(|window| Staging::default().covers_in(&price, &window));
        if floats {
            Plan {
                steps: Vec::new(),
                cost: plan.cost,
            }
        } else {
            plan
        }
    }
}

/// The draft a click on a castable `card` arms when its price has Phyrexian
/// symbols: every symbol as its mana, the taps that pay as much of it as the
/// board does. `None` for any other card, and for one the engine offers at a
/// price this side does not read (cast without paying), which is armed as it
/// always was.
#[must_use]
pub fn draft_for_spell(duel: &Duel, card: ObjectId) -> Option<Plan> {
    let view = duel.view.as_ref()?;
    let legal = duel.interaction.as_ref()?.legal_actions()?;
    if !legal.castable.contains(&card) {
        return None;
    }
    let cost = reach::least_x(spell_cost(view, legal, card)?);
    let (cost, life) = on_offer(duel, card, RunEnd::Cast, &cost)?;
    let pool = view
        .seat(baylee_client_core::decision::resource_player(view))?
        .mana_pool;
    Some(
        manasources::plan_with_life_for_spell(
            &cost,
            &pool,
            view,
            legal,
            card,
            baylee_engine::choice::CastModeKind::Normal,
            life,
        )
        .unwrap_or(Plan {
            steps: Vec::new(),
            cost,
        }),
    )
}

/// [`draft_for_spell`] for an ability the engine offers against the pool as
/// it stands, life alone included. One that waits for mana has its price
/// named by the engine (`LegalActions::unpaid_abilities`) and is planned by
/// [`abilities::mana_for`].
#[must_use]
pub fn draft_for_ability(duel: &Duel, source: ObjectId, index: u32) -> Option<Plan> {
    let view = duel.view.as_ref()?;
    let legal = duel.interaction.as_ref()?.legal_actions()?;
    if !legal.abilities.contains(&(source, index)) {
        return None;
    }
    let cost = price_of_ability(duel, source, index)?;
    let pool = abilities::pool_for(view, source)?;
    Some(
        manasources::plan_for_activation(&cost, &pool, view, legal, source, index).unwrap_or(
            Plan {
                steps: Vec::new(),
                cost,
            },
        ),
    )
}

/// The mana cost ability `index` of `source` prints.
fn printed_price(view: &PlayerView, source: ObjectId, index: u32) -> Option<ManaCost> {
    use baylee_cards_dsl::AbilityDef;
    let (AbilityDef::Activated { cost, .. }
    | AbilityDef::ActivatedConditional { cost, .. }
    | AbilityDef::ModalActivated { cost, .. }) = manasources::ability_at(view, source, index)?
    else {
        return None;
    };
    Some(reach::least_x(cost.mana))
}

/// The most the engine may be charging for an ability with Phyrexian symbols
/// (CR 601.2f by 602.2b): its own word where the ability waits for mana. An
/// offered one names no price. With nothing floating it is offered for life
/// alone, so it costs its symbols and nothing else; with mana floating it is
/// what it prints and every tax there is, less what the offer rules out.
/// `None` without such symbols, or where no price explains the offer.
fn price_of_ability(duel: &Duel, source: ObjectId, index: u32) -> Option<ManaCost> {
    let view = duel.view.as_ref()?;
    let legal = duel.interaction.as_ref()?.legal_actions()?;
    if let Some((_, _, cost)) = legal
        .unpaid_abilities
        .iter()
        .find(|(s, i, _)| *s == source && *i == index)
    {
        return Some(reach::least_x(*cost)).filter(|cost| cost.phyrexian_count() > 0);
    }
    let then = RunEnd::Ability(index);
    let window = duel.spend_window(source, then)?;
    let printed = printed_price(view, source, index)?;
    let one = ManaCost::ZERO.with_more_generic(1);
    let most = if Staging::default().covers_in(&one, &window) {
        printed.with_more_generic(legal.activation_increase(source).saturating_add(taxes_of(
            view,
            source,
            rules_in_sight(view),
        )))
    } else {
        printed.with_less_generic(u32::MAX)
    };
    on_offer(duel, source, then, &most).map(|(cost, _)| cost)
}

/// The static abilities `object` has: those its own or its copied card
/// prints, or the list the view composes for a merged permanent and a copy
/// with exceptions ([`baylee_view::AbilitySource`]).
fn statics_of(
    object: &baylee_view::PublicObject,
) -> impl Iterator<Item = &'static baylee_cards_dsl::StaticAbility> {
    use baylee_cards_dsl::AbilityDef;
    let printed = if object.ability_sources.is_empty() {
        manasources::printed_abilities(object)
    } else {
        &[]
    };
    let composed = object.ability_sources.iter().filter_map(|source| {
        if let Some(rules) = source.rules {
            baylee_cards::by_index(rules.card)?
                .abilities_for_face(usize::from(rules.face))
                .get(usize::try_from(source.ability).ok()?)
        } else {
            let token = source.token?;
            baylee_cards::tokens::by_token_id(token.token)?
                .abilities
                .get(usize::try_from(token.index).ok()?)
        }
    });
    printed.iter().chain(composed).filter_map(|ability| {
        if let AbilityDef::Static(rule) = ability {
            Some(rule)
        } else {
            None
        }
    })
}

/// A rule about the game and the permanent whose ability it is.
type Carried<'a> = (
    &'a baylee_view::PublicObject,
    &'static baylee_cards_dsl::Modifier,
);

/// What `rule` of `object` changes, and for which permanent: `object`
/// itself, or each one it grants its ability to, whose ability it then is.
fn carried<'a>(
    view: &'a PlayerView,
    object: &'a baylee_view::PublicObject,
    rule: &'static baylee_cards_dsl::StaticAbility,
) -> Vec<Carried<'a>> {
    use baylee_cards_dsl::{Condition, Modifier};
    if rule.condition == Some(Condition::YourTurn) && view.active != object.controller {
        return Vec::new();
    }
    if let Modifier::GrantStatic { modifier, .. } = rule.modifier {
        view.battlefield
            .iter()
            .filter(|held| baylee_ai::battlefield_may_match(view, &rule.filter, held, object.id))
            .map(|held| (held, modifier))
            .collect()
    } else {
        vec![(object, &rule.modifier)]
    }
}

/// [`carried`] for every static ability in sight.
fn rules_in_sight(view: &PlayerView) -> impl Iterator<Item = Carried<'_>> {
    view.battlefield.iter().flat_map(move |object| {
        statics_of(object).flat_map(move |rule| carried(view, object, rule))
    })
}

/// Whether a rule of `carrier` about abilities `who` activates of permanents
/// matching `filter` means this seat's of `source`. What the view does not
/// tell counts as meant.
fn means(
    view: &PlayerView,
    source: ObjectId,
    carrier: &baylee_view::PublicObject,
    who: baylee_cards_dsl::PlayerRel,
    filter: &baylee_cards_dsl::Filter,
) -> bool {
    let payer = baylee_client_core::decision::resource_player(view);
    !(who == baylee_cards_dsl::PlayerRel::EachOpponent && carrier.controller == payer)
        && view
            .battlefield
            .iter()
            .find(|object| object.id == source)
            .is_none_or(|taxed| baylee_ai::battlefield_may_match(view, filter, taxed, carrier.id))
}

/// The generic mana `rules` add to what abilities of `source` cost
/// (Suppression Field, Tithe Taker, Anointed Peacekeeper), which
/// `LegalActions::activation_increases` leaves out. Never too little.
fn taxes_of<'a>(
    view: &PlayerView,
    source: ObjectId,
    rules: impl IntoIterator<Item = Carried<'a>>,
) -> u32 {
    use baylee_cards_dsl::Modifier;
    rules
        .into_iter()
        .filter_map(|(carrier, modifier)| match modifier {
            Modifier::NonManaAbilitiesCostMore {
                who,
                filter,
                amount,
            } if means(view, source, carrier, *who, filter) => Some(*amount),
            _ => None,
        })
        .fold(0, u32::saturating_add)
}

/// What the target of an ability may add to its price before its symbols are
/// settled (Kopala, Warden of Waves), though it is chosen after them. The
/// engine counts a raise there only where every legal target brings it, so
/// one permanent of this seat that can be chosen and brings none rules it
/// out. A spell's symbols are settled without any of it.
fn raises_by_target(duel: &Duel, source: ObjectId, then: RunEnd) -> Vec<ManaCost> {
    use baylee_cards_dsl::{AbilityDef, Filter, KeywordSet, Modifier, TargetSpec};
    let (RunEnd::Ability(index), Some(view)) = (then, duel.view.as_ref()) else {
        return Vec::new();
    };
    let wanted = match manasources::ability_at(view, source, index) {
        Some(
            AbilityDef::Activated { targets, .. }
            | AbilityDef::ActivatedConditional { targets, .. },
        ) => match targets {
            None => return Vec::new(),
            Some(req) => match req.spec {
                TargetSpec::Object(filter) => Some(filter),
                _ => None,
            },
        },
        _ => None,
    };
    let payer = baylee_client_core::decision::resource_player(view);
    let spared = |carrier: ObjectId, raised: &'static Filter| {
        wanted.is_some_and(|wanted| {
            view.battlefield.iter().any(|target| {
                target.controller == payer
                    && target.keywords & KeywordSet::SHROUD.bits() == 0
                    && !baylee_ai::battlefield_may_match(view, &Filter::Not(wanted), target, source)
                    && !baylee_ai::battlefield_may_match(view, raised, target, carrier)
            })
        })
    };
    rules_in_sight(view)
        .filter_map(|(carrier, modifier)| match modifier {
            Modifier::RaiseCostIfTargets {
                who,
                spell_filter,
                target_filter,
                extra_mana,
                abilities: true,
                ..
            } if means(view, source, carrier, *who, spell_filter)
                && !spared(carrier.id, target_filter) =>
            {
                Some(*extra_mana)
            }
            _ => None,
        })
        .collect()
}

/// What `then` of `object` costs as the offer standing now has it, at most,
/// its Phyrexian symbols still in it; `None` where that is not known.
fn price_now(duel: &Duel, object: ObjectId, then: RunEnd) -> Option<ManaCost> {
    let legal = duel.interaction.as_ref()?.legal_actions()?;
    match then {
        RunEnd::Ability(index) => price_of_ability(duel, object, index),
        RunEnd::Cast => {
            let cost = listed_price(duel, object, then)?;
            // The way the player picked is priced as it is; the ordinary one
            // is what the pool is offered for.
            if chosen_way(duel, object).is_none() && legal.castable.contains(&object) {
                on_offer(duel, object, then, &cost).map(|(cost, _)| cost)
            } else {
                Some(cost)
            }
        }
        RunEnd::Suspend | RunEnd::Foretell | RunEnd::Float => None,
    }
}

/// The way of casting `card` the player picked, if they picked one.
fn chosen_way(duel: &Duel, card: ObjectId) -> Option<baylee_engine::choice::CastModeKind> {
    duel.cast_answer
        .filter(|(chosen, _)| *chosen == card)
        .map(|(_, kind)| kind)
}

/// The price `then` of `object` is listed at, before the offer is asked what
/// it makes of it: the chosen way's, a card's as the engine's increases and
/// reductions have it, an ability's as the engine names or the card prints
/// it.
fn listed_price(duel: &Duel, object: ObjectId, then: RunEnd) -> Option<ManaCost> {
    let view = duel.view.as_ref()?;
    let legal = duel.interaction.as_ref()?.legal_actions()?;
    match then {
        RunEnd::Cast => chosen_way(duel, object)
            .and_then(|kind| {
                castmodes::reachable_modes(view, legal, object)
                    .into_iter()
                    .find(|mode| mode.kind == kind)
                    .map(|mode| mode.cost)
            })
            .or_else(|| spell_cost(view, legal, object))
            .map(reach::least_x),
        RunEnd::Ability(index) => legal
            .unpaid_abilities
            .iter()
            .find(|(s, i, _)| *s == object && *i == index)
            .map(|(_, _, cost)| *cost)
            .or_else(|| printed_price(view, object, index)),
        RunEnd::Suspend | RunEnd::Foretell | RunEnd::Float => None,
    }
}

/// What a price is read off: whose turn and which step it is, the stack, and
/// every permanent with its controller and size. The taps of a payment leave
/// all of it as it was, unless one of them is a sacrifice.
fn board_of(view: &PlayerView) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hash = std::hash::DefaultHasher::new();
    (view.turn, view.active.get()).hash(&mut hash);
    std::mem::discriminant(&view.step).hash(&mut hash);
    for object in &view.stack {
        object.id.hash(&mut hash);
    }
    for object in &view.battlefield {
        (object.id, object.controller.get(), object.power).hash(&mut hash);
    }
    hash.finish()
}

/// Whether `then` of `object` is a cast paid in its own window, which makes
/// its mana after the questions: every symbol's mana counts as open there
/// (CR 601.2g), so each is asked about at any price.
fn paid_in_its_window(legal: &LegalActions, object: ObjectId, then: RunEnd) -> bool {
    then == RunEnd::Cast && legal.payable.contains(&object)
}

/// The most the engine can be charging for a deed it offers now, where
/// `cost` is the most it could charge at all, and the life there is; `None`
/// without Phyrexian symbols, or where no reading of the price explains the
/// offer.
fn on_offer(
    duel: &Duel,
    object: ObjectId,
    then: RunEnd,
    cost: &ManaCost,
) -> Option<(ManaCost, i32)> {
    if cost.phyrexian_count() == 0 {
        return None;
    }
    let life = duel.life_total()?;
    let window = duel.spend_window(object, then)?;
    let pays = |price: &ManaCost| Staging::default().covers_in(price, &window);
    let price = choice::price_on_offer(cost, life, pays);
    choice::payable(&price, life, pays).then_some((price, life))
}

/// Whether the engine takes `then` of `object` against the mana that floats.
pub(crate) fn offered(legal: &LegalActions, object: ObjectId, then: RunEnd) -> bool {
    match then {
        RunEnd::Cast => legal.castable.contains(&object),
        RunEnd::Ability(index) => legal.abilities.contains(&(object, index)),
        RunEnd::Suspend | RunEnd::Foretell | RunEnd::Float => false,
    }
}

/// Readies the answers for a deed about to be sent with its symbols
/// `settled`. Returns whether it may go: with the mana that floats now the
/// engine settles every symbol the way the player did, asking where it asks.
pub(crate) fn settle(
    duel: &mut Duel,
    legal: &LegalActions,
    object: ObjectId,
    then: RunEnd,
    settled: Settled,
) -> bool {
    let Some(life) = duel.life_total() else {
        return false;
    };
    let later = paid_in_its_window(legal, object, then);
    // The price the player confirmed, while the board it was read off
    // stands; what the offer allows now where a tap changed it.
    let price = if later || duel.view.as_ref().map(board_of) == Some(settled.board) {
        Some(settled.cost)
    } else {
        price_now(duel, object, then)
            .filter(|now| now.phyrexian_count() == settled.cost.phyrexian_count())
    };
    let Some(cost) = price else {
        return false;
    };
    let window = duel.spend_window(object, then).unwrap_or_default();
    let raises = raises_by_target(duel, object, then);
    let answers = choice::answers_if_raised(&cost, &raises, settled.by_life, life, |price| {
        later || Staging::default().covers_in(price, &window)
    });
    let Some(queue) = answers else {
        return false;
    };
    let spell = (then == RunEnd::Cast)
        .then(|| {
            let view = duel.view.as_ref()?;
            let card = baylee_client_core::decision::known_cards(view)
                .find(|held| held.id == object)
                .map(|held| held.card)
                .or_else(|| view.object(object)?.card)?;
            Some(AbilityRef::new(card.index, AbilityRef::SPELL))
        })
        .flatten();
    duel.life_answers =
        (!queue.is_empty() && (spell.is_some() || then != RunEnd::Cast)).then(|| LifeAnswers {
            spell,
            queue: queue.into(),
            out: false,
        });
    duel.settled_deed = (later || offered(legal, object, then)).then_some((object, then));
    true
}

/// Asked before the duel is borrowed, as `run_mana_plan` is.
pub(super) fn answer_the_chosen_life(mut duel: ResMut<Duel>) {
    if duel.life_answers.is_some() {
        take_the_chosen_life(&mut duel);
    }
}

/// Answers the engine's "pay 2 life?" about the deed just sent with the way
/// the player settled that symbol on the pay row, `pub` for the reason
/// [`advance_mana_run`] is.
///
/// Only that question, from that deed: the answers go when the deed is sent
/// or refused and this seat has priority again, and any other question is
/// the player's.
pub fn take_the_chosen_life(duel: &mut Duel) {
    // The deed itself is still on its way out, or nothing leaves at all.
    if !duel.outbox.is_empty() || duel.link_note.is_some() {
        return;
    }
    let seat = duel.actor().unwrap_or(PlayerId::new(0));
    let (Some(answers), Some(interaction)) =
        (duel.life_answers.as_mut(), duel.interaction.as_ref())
    else {
        return;
    };
    match interaction.pending() {
        Pending::Priority { .. } | Pending::GameOver(_) => duel.life_answers = None,
        Pending::YesNo {
            player,
            prompt:
                YesNoPrompt::PayLife {
                    amount: 2,
                    permanent: None,
                },
            source: Some(source),
        } if *player == seat
            && answers
                .spell
                .map_or(source.index != AbilityRef::SPELL, |spell| spell == *source) =>
        {
            if std::mem::take(&mut answers.out) {
                answers.queue.pop_front();
            }
            let answer = answers
                .queue
                .front()
                .and_then(|&by_life| interaction.answer_yes_no(by_life));
            answers.out = answer.is_some();
            if !answer.is_some_and(|answer| duel.submit_quietly(answer)) {
                // One more than was foreseen, or not to be answered now: the
                // player's.
                duel.life_answers = None;
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_cards_dsl::{
        AbilityDef, Filter, Modifier, PlayerRel, StaticAbility, static_ability,
    };
    use baylee_client_core::test_support::ViewBuilder;
    use baylee_view::{AbilitySource, PublicObject, RulesFace};

    fn souleater() -> PublicObject {
        crate::registry_printed(55, 0, "Immolating Souleater")
    }

    fn rule(ability: &'static AbilityDef) -> &'static StaticAbility {
        let AbilityDef::Static(rule) = ability else {
            panic!("a static ability");
        };
        rule
    }

    /// No card grants a tax on abilities yet. One that did would tax what
    /// the ability it grants says, read from the permanent that has it.
    #[test]
    fn a_granted_tax_counts_for_the_permanent_that_has_it() {
        static GRANTS: AbilityDef = static_ability!(
            Filter::CREATURE,
            Modifier::GrantStatic {
                filter: &Filter::Any,
                modifier: &Modifier::NonManaAbilitiesCostMore {
                    who: PlayerRel::EachPlayer,
                    filter: &Filter::This,
                    amount: 3,
                },
            }
        );
        let taxed = souleater();
        let bears = crate::registry_printed(56, 0, "Grizzly Bears");
        let forest = crate::registry_printed(57, 0, "Forest");
        let (id, land) = (taxed.id, forest.id);
        let grantor = crate::registry_printed(58, 1, "Grizzly Bears");
        let view = ViewBuilder::new(2)
            .with_battlefield(0, [taxed, bears, forest])
            .with_battlefield(1, [grantor.clone()])
            .build();
        let taxes = |source| taxes_of(&view, source, carried(&view, &grantor, rule(&GRANTS)));
        assert_eq!(taxes(id), 3, "its own, once");
        assert_eq!(taxes(land), 0, "no creature has it");
    }

    /// A merged permanent has the abilities of every card in it (mutate, CR 702.140),
    /// and the card on top names none of the others.
    #[test]
    fn a_tax_under_a_merged_permanent_counts() {
        let field = baylee_cards::decks::by_name("Suppression Field").expect("in the pool");
        let taxed = souleater();
        let id = taxed.id;
        let mut merged = crate::registry_printed(58, 1, "Grizzly Bears");
        let alone = ViewBuilder::new(2)
            .with_battlefield(0, [taxed.clone()])
            .with_battlefield(1, [merged.clone()])
            .build();
        assert_eq!(taxes_of(&alone, id, rules_in_sight(&alone)), 0);
        merged.ability_sources = vec![AbilitySource {
            index: 0,
            rules: Some(RulesFace {
                card: field,
                face: 0,
            }),
            ability: 0,
            token: None,
            copy_modifier: None,
        }];
        let view = ViewBuilder::new(2)
            .with_battlefield(0, [taxed])
            .with_battlefield(1, [merged])
            .build();
        assert_eq!(taxes_of(&view, id, rules_in_sight(&view)), 2);
    }
}
