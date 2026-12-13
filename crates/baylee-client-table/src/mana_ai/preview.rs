//! A read-only payment preview. Never reused to submit a decision.
use crate::{Duel, ObjectId, Proposing, manasources};
use baylee_ai::mana::Payment;
use baylee_client_core::{
    decision,
    manaplan::{self, Plan},
};
use baylee_core::mana::ManaColor;
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Key {
    card: ObjectId,
    seq: u64,
    perspective: u32,
    mode: Payment,
    format: Option<u8>,
}

/// A proposal tied to one snapshot and one card. Colors are options on
/// independent, unused sources, never a promise of floating mana.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preview {
    key: Key,
    pub(crate) plan: Plan,
    pub(crate) free: usize,
    pub(crate) colors: [bool; 6],
    pub(crate) follow: Vec<ObjectId>,
}

impl Key {
    fn for_duel(duel: &Duel) -> Option<Self> {
        let card = duel.hovered?;
        if !duel.reachable.contains(&card)
            || duel.armed.is_some()
            || duel.drafting()
            || duel.mana_run.is_some()
            || duel.cast_menu.is_some()
            || duel.ability_menu.is_some()
            || duel.game_menu
            || duel.hovered_log.is_some()
        {
            return None;
        }
        let view = duel.view.as_ref()?;
        duel.interaction.as_ref()?.legal_actions()?;
        Some(Self {
            card,
            seq: view.seq,
            perspective: duel.perspective_epoch,
            mode: duel.mana_payment,
            format: duel.mana_format,
        })
    }
}

impl Preview {
    fn build(duel: &Duel, key: Key) -> Option<Self> {
        let view = duel.view.as_ref()?;
        let hand = decision::hand(view);
        if !hand.iter().any(|o| o.id == key.card)
            || crate::input::cast_menu_for(duel, key.card).is_some()
        {
            return None;
        }
        let legal = duel.interaction.as_ref()?.legal_actions()?;
        let plan = super::with(|engine| super::plan_for(engine, duel, key.card, false))?;
        let mut sources = manasources::sources(view, legal);
        // A converter may still need a payment. Don't count it as free.
        sources.retain(|s| {
            s.converter.is_none()
                && !s.priced
                && s.fodder.is_none()
                && !plan.steps.iter().any(|step| step.source == s.id)
        });
        let mut colors = [false; 6];
        for source in &sources {
            for color in source.colors.iter().chain(&source.bonus) {
                colors[color.index()] = true;
            }
        }
        manaplan::keep_one_per_permanent(&mut sources);
        // A bounded affordability hint for normal costs under the current
        // permissions. Do not spend the original floating pool twice.
        let follow = hand
            .iter()
            .filter(|o| o.id != key.card && duel.reachable.contains(&o.id))
            .take(32)
            .filter_map(|o| {
                let cost = crate::mana_run::spell_cost(view, legal, o.id)?;
                manaplan::plan(&cost, &baylee_view::ManaPoolView::default(), &sources).map(|_| o.id)
            })
            .collect();
        Some(Self {
            key,
            plan,
            free: sources.len(),
            colors,
            follow,
        })
    }

    pub(crate) fn for_card(&self, id: Option<ObjectId>) -> bool {
        Some(self.key.card) == id
    }
    pub(crate) fn options(&self) -> impl Iterator<Item = ManaColor> + '_ {
        ManaColor::ALL
            .into_iter()
            .filter(|c| self.colors[c.index()])
    }
}

#[derive(Default)]
pub(crate) struct Last(Option<Key>);

pub(crate) fn refresh(mut duel: ResMut<Duel>, mut last: Local<Last>) {
    let next = Key::for_duel(&duel);
    // Cache misses too, without suppressing a valid preview after a reset.
    if duel.mana_preview.as_ref().map(|p| p.key).or(last.0) == next {
        return;
    }
    let proposal = next.and_then(|key| Preview::build(&duel, key));
    last.0 = next.filter(|_| proposal.is_none());
    if duel.mana_preview != proposal {
        duel.mana_preview = proposal;
    }
}

impl Duel {
    /// A preview can split and light a pile. It cannot change the payment
    /// being edited or give a tap on a land any new meaning.
    pub(crate) fn lighting(&self) -> Proposing<'_> {
        match (self.proposing(), self.mana_preview.as_ref()) {
            (Proposing::Nothing, Some(preview)) if Some(preview.key) == Key::for_duel(self) => {
                Proposing::Paying {
                    armed: None,
                    plan: Some(&preview.plan),
                    staged: &[],
                    struck: &[],
                }
            }
            (other, _) => other,
        }
    }
}
