//! Where the table tells its mana stream what happens to a payment (#574,
//! [`crate::mana_stream`]): the suggestion as the draft shows it, the
//! player's edits and Pay, every action as it leaves for the engine, the
//! record lines the engine tells back and its refusals.

#[allow(clippy::wildcard_imports)] // the crate root's own vocabulary
use super::*;

use baylee_client_core::manaplan;
use baylee_protocol::mana::{self, Happened};

use crate::mana_stream::{self as stream, Opening};

/// The planner whose suggestions the stream records, and its revision: a
/// change to `manaplan` that changes what it suggests moves the revision,
/// so a suggestion is read against the planner that made it.
pub const PLANNER: &str = "manaplan";

/// The planner's name while the Mana AI (the net) proposes the payment.
pub const PLANNER_NET: &str = "mana-net";

/// [`PLANNER`]'s revision.
pub const PLANNER_REVISION: u32 = 1;

impl Duel {
    /// Milliseconds since the mana stream began, on this client's clock.
    pub(crate) fn mana_now(&mut self) -> u64 {
        let began = *self.mana_clock.get_or_insert_with(web_time::Instant::now);
        u64::try_from(began.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    /// A card as the rules know it, read off this seat's view.
    fn mana_card(&self, id: ObjectId) -> Option<mana::Card> {
        let view = self.view.as_ref()?;
        let card = view
            .object(id)
            .and_then(|o| o.card)
            .or_else(|| view.hand.iter().find(|h| h.id == id).map(|h| h.card))?;
        Some(mana::Card {
            index: card.index.get(),
            face: card.face,
        })
    }

    /// The payment being drafted, as the stream opens it: what it pays for,
    /// what is owed, the mana floating, the sources and the hand as this
    /// client reads them, and the suggestion. `None` while nothing is
    /// drafted, and for a pour, which pays for nothing.
    fn mana_opening(&self) -> Option<Opening> {
        let owner = self.draft_owner()?;
        let view = self.view.as_ref()?;
        let (cost, window) = self.payment_inputs()?;
        let payer = baylee_client_core::decision::resource_player(view);
        let seat = view.seat(payer)?;
        let legal = self
            .interaction
            .as_ref()
            .and_then(Interaction::legal_actions);
        let (what, object, ability, route) = match owner {
            PayFor::Armed(object, RunEnd::Cast) => {
                (mana::Paid::Spell, Some(object), None, mana::Route::TapFirst)
            }
            PayFor::Armed(object, RunEnd::Ability(index)) => (
                mana::Paid::Ability,
                Some(object),
                Some(index),
                mana::Route::TapFirst,
            ),
            PayFor::Armed(object, RunEnd::Suspend | RunEnd::Foretell) => (
                mana::Paid::Ability,
                Some(object),
                None,
                mana::Route::TapFirst,
            ),
            PayFor::Armed(_, RunEnd::Float) => return None,
            PayFor::Window(_) => match view.casting {
                Some(spell) => (mana::Paid::Spell, Some(spell), None, mana::Route::CastFirst),
                None => (mana::Paid::Window, None, None, mana::Route::Window),
            },
        };
        let offered = match (object, legal) {
            (Some(o), Some(l)) if l.payable.contains(&o) && !l.castable.contains(&o) => {
                mana::Offered::Payable
            }
            _ => mana::Offered::Castable,
        };
        let mode = object
            .and_then(|o| self.cast_answer.filter(|(card, _)| *card == o))
            .map(|(_, kind)| format!("{kind:?}"))
            .filter(|m| m.len() <= mana::MAX_COST && m != "Normal");
        let pool = window.pool;
        let pool = [
            pool.white,
            pool.blue,
            pool.black,
            pool.red,
            pool.green,
            pool.colorless,
        ]
        .map(|n| u8::try_from(n).unwrap_or(u8::MAX));
        let suggestion = self
            .owed_plan
            .as_ref()
            .map_or_else(Vec::new, |plan| plan.steps.clone());
        Some(Opening {
            paying: mana::Paying {
                what,
                object: object.map(stream::wire_id),
                card: object.and_then(|o| self.mana_card(o)),
                mode,
                ability,
            },
            object,
            route,
            offered,
            // With its Phyrexian symbols, whichever way each is paid.
            cost: stream::notation(&self.draft_cost().unwrap_or(cost)),
            pool,
            life: seat.life,
            own_turn: view.is_active(payer),
            suggestion,
            sources: window
                .sources
                .iter()
                .map(|s| stream::source(s, self.mana_card(s.id)))
                .collect(),
            hand: view
                .hand
                .iter()
                .filter(|h| Some(h.id) != object)
                .map(|h| mana::Card {
                    index: h.card.index.get(),
                    face: h.card.face,
                })
                .collect(),
        })
    }

    /// The draft shows a suggestion (`refresh_owed_plan`): the stream opens
    /// the payment, or takes the suggestion the player sees now while they
    /// have not touched it.
    pub(crate) fn note_mana_shown(&mut self) {
        if !self.mana_stream.writes() {
            return;
        }
        let Some(opening) = self.mana_opening() else {
            return;
        };
        let now = self.mana_now();
        self.mana_stream.shown(opening, now);
    }

    /// The draft went without being paid: another deed armed, the window
    /// closed.
    pub(crate) fn note_mana_left(&mut self) {
        if self.mana_stream.paying() {
            let now = self.mana_now();
            self.mana_stream.left(now);
        }
    }

    /// The player edited the draft.
    pub(crate) fn note_mana_edit(&mut self, what: Happened) {
        if self.mana_stream.paying() {
            let now = self.mana_now();
            self.mana_stream.edited(what, now);
        }
    }

    /// The player said Pay, with the taps they had chosen themselves.
    pub(crate) fn note_mana_pay(&mut self, chosen: &[manaplan::Step]) {
        if self.mana_stream.paying() {
            let now = self.mana_now();
            self.mana_stream.pay(chosen, now);
        }
    }

    /// An action leaves for the engine (`flush_outbox`): every one, because
    /// the engine tells a record line for each.
    pub(crate) fn note_mana_sent(&mut self, action: &PlayerAction) {
        let mana_tap = match action {
            PlayerAction::ActivateAbility {
                source,
                ability_index,
            } => self.is_mana_tap(*source, *ability_index),
            _ => false,
        };
        let now = self.mana_now();
        self.mana_stream.sent(action, mana_tap, now);
    }

    /// Whether `source`'s printed ability `index` is one of the ways this
    /// client reads to make mana.
    fn is_mana_tap(&self, source: ObjectId, index: u32) -> bool {
        let (Some(view), Some(legal)) = (
            self.view.as_ref(),
            self.interaction
                .as_ref()
                .and_then(Interaction::legal_actions),
        ) else {
            return false;
        };
        crate::manasources::sources(view, legal)
            .iter()
            .any(|s| s.id == source && s.tap == manaplan::Tap::Ability(index))
    }

    /// What the client says of itself in its mana stream.
    #[must_use]
    pub fn mana_client(&self) -> mana::Client {
        mana::Client {
            build: baylee_build::short().to_owned(),
            planner: match self.mana_payment {
                baylee_ai::mana::Payment::Net => PLANNER_NET,
                baylee_ai::mana::Payment::Heuristic => PLANNER,
            }
            .to_owned(),
            planner_revision: PLANNER_REVISION,
            input: None,
            autopay_default: None,
            rating: None,
        }
    }
}
