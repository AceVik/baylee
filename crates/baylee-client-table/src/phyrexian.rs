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
}

/// The answers owed to the engine's questions about the deed just sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LifeAnswers {
    /// The spell the questions name, or `None` for an activation, whose
    /// questions all come before anything else can be asked.
    spell: Option<AbilityRef>,
    /// Yes is 2 life, in the order the symbols are asked about.
    queue: std::collections::VecDeque<bool>,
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

    /// The life total now and once the switched symbols are paid, while the
    /// draft has symbols to switch.
    #[must_use]
    pub fn life_readout(&self) -> Option<Readout> {
        self.phyrexian_cost()?;
        Some(Readout::of(self.life_total()?, self.pay_staged.by_life()))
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
        self.pay_with_life(|by_life, symbols, life| {
            let next = choice::stepped(by_life, symbols, life);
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
    /// deed is not sent: the engine would take the life unasked.
    pub(crate) fn settled(&mut self) -> Result<Option<Settled>, Phrase> {
        let Some(cost) = self.phyrexian_cost() else {
            return Ok(None);
        };
        self.draft_this_payment();
        let by_life = self.pay_staged.by_life();
        if self
            .life_total()
            .is_none_or(|life| choice::life_of(by_life) > life)
        {
            return Err(Phrase::PhyrexianNoLife);
        }
        if self.draft_remaining().is_none_or(|open| !open.is_empty()) {
            return Err(Phrase::PhyrexianShort);
        }
        Ok(Some(Settled { cost, by_life }))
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
    use baylee_cards_dsl::AbilityDef;
    let view = duel.view.as_ref()?;
    let legal = duel.interaction.as_ref()?.legal_actions()?;
    if !legal.abilities.contains(&(source, index)) {
        return None;
    }
    let (AbilityDef::Activated { cost, .. }
    | AbilityDef::ActivatedConditional { cost, .. }
    | AbilityDef::ModalActivated { cost, .. }) = manasources::ability_at(view, source, index)?
    else {
        return None;
    };
    let cost = reach::least_x(cost.mana);
    let (cost, _) = on_offer(duel, source, RunEnd::Ability(index), &cost)?;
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

/// The price the engine must be charging for a deed it offers now, and the
/// life there is; `None` without Phyrexian symbols, or where no reading of
/// the price explains the offer.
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
    // A cast paid in its own window makes its mana after the questions, so
    // every symbol's mana counts as open there (CR 601.2g).
    let later = then == RunEnd::Cast && legal.payable.contains(&object);
    let window = duel.spend_window(object, then).unwrap_or_default();
    let answers = choice::answers(&settled.cost, settled.by_life, life, |price| {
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
        });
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
    // The deed itself is still on its way out.
    if !duel.outbox.is_empty() {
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
            let answer = answers
                .queue
                .pop_front()
                .and_then(|by_life| interaction.answer_yes_no(by_life));
            if answers.queue.is_empty() {
                duel.life_answers = None;
            }
            if let Some(answer) = answer {
                duel.submit(answer);
            }
        }
        _ => {}
    }
}
