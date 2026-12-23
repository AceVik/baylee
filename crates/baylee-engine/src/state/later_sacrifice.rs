//! "Sacrifice them at the beginning of the next end step", said of tokens as
//! they are made: one delayed triggered ability about all of them, like any
//! other (CR 603.7), so a player can respond to it or counter it.
//!
//! `COMPAT(rules_revision 6)`: below it each token was sacrificed as the step
//! began and no ability went on the stack.

use super::{DelayedAction, DelayedTrigger, DelayedTriggerSpec, DelayedWhen, GameState};
use crate::text_changes::TextChangeMap;
use baylee_cards_dsl::Effect;
use baylee_core::ids::{DamageSourceRef, PlayerId};

const REVISION: u16 = 6;

static SACRIFICE_THEM: &[Effect] = &[Effect::SacrificeDelayedObjects];

impl GameState {
    /// `controller` sacrifices `tokens` when `when` comes, as an ability of
    /// `source` worded as `text`.
    pub(crate) fn sacrifice_later(
        &mut self,
        controller: PlayerId,
        when: DelayedWhen,
        source: DamageSourceRef,
        text: TextChangeMap,
        tokens: Vec<DamageSourceRef>,
    ) {
        if self.rules_revision < REVISION {
            self.delayed
                .extend(tokens.into_iter().map(|token| DelayedTrigger {
                    controller,
                    when,
                    action: DelayedAction::Sacrifice {
                        card: token.object,
                        version: token.version,
                    },
                }));
        } else if !tokens.is_empty() {
            self.delayed.push(DelayedTrigger {
                controller,
                when,
                action: DelayedAction::GeneralTrigger(Box::new(DelayedTriggerSpec {
                    source: source.object,
                    source_version: source.version,
                    effects: SACRIFICE_THEM,
                    text,
                    condition: None,
                    targets: None,
                    remembered: None,
                    related_objects: tokens,
                })),
            });
        }
    }
}
