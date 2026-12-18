//! Targets named by the model ahead of a cast.
use super::{Hint, Pending, PlayerAction, PlayerId, PlayerView, Request, TargetPrompt, decision};

const ILLEGAL: &str = "The targets you named ahead are not legal now: choose them here.";

/// Targets named in a menu answer, bound to the player making the cast.
#[derive(Default)]
pub struct NamedTargets {
    hint: Option<(Hint, PlayerId)>,
}

impl NamedTargets {
    /// Record the targets as read against the original menu.
    #[must_use]
    pub fn new(hint: Option<Hint>, view: &PlayerView) -> Self {
        Self {
            hint: hint.map(|h| (h, decision::resource_player(view))),
        }
    }

    /// Whether a target question may still be answered.
    #[must_use]
    pub fn active(&self) -> bool {
        self.hint.is_some()
    }

    /// Answer only a matching question with targets the engine still offers.
    ///
    /// # Errors
    /// An invalid target drops the hint and returns a note for the next prompt.
    #[allow(clippy::too_many_lines)]
    pub fn advance(&mut self, request: &Request) -> Result<Option<PlayerAction>, &'static str> {
        let Some((hint, player)) = self.hint.take() else {
            return Ok(None);
        };
        if decision::resource_player(&request.view) != player {
            // Named for the other player's cast: it waits for that one's
            // questions (module docs).
            self.hint = Some((hint, player));
            return Ok(None);
        }
        if let Pending::ChoosePlayer { options, .. } = &request.pending
            && let Some(note) = &request.note
            && (note.printed.map(|(c, _)| c) == Some(hint.card)
                || note
                    .source
                    .and_then(|s| request.view.object(s))
                    .and_then(|o| o.rules.map(|r| r.card).or_else(|| o.card.map(|c| c.index)))
                    == Some(hint.card))
        {
            if hint.objects.is_empty()
                && let [chosen] = hint.players.as_slice()
                && options.contains(chosen)
            {
                return Ok(Some(PlayerAction::ChoosePlayer(*chosen)));
            }
            return Err(ILLEGAL);
        }
        let Pending::ChooseTargets {
            options,
            player_options,
            min,
            max,
            reason: TargetPrompt::Targets,
            ..
        } = &request.pending
        else {
            // A cast mode, an X or a colour may come before the targets.
            if !matches!(request.pending, Pending::Priority { .. }) {
                self.hint = Some((hint, player));
            }
            return Ok(None);
        };
        let Some(targeting) = request.view.targeting.as_ref() else {
            return Ok(None);
        };
        let card = targeting
            .source
            .rules
            .map(|r| r.card)
            .or_else(|| targeting.source.card.map(|c| c.index));
        let mut ordered = hint.ordered;
        if ordered.is_empty() && (!hint.objects.is_empty() || !hint.players.is_empty()) {
            ordered.extend(
                hint.objects
                    .iter()
                    .copied()
                    .map(crate::narrator::TargetHint::Object),
            );
            ordered.extend(
                hint.players
                    .iter()
                    .copied()
                    .map(crate::narrator::TargetHint::Player),
            );
        }
        let min_n = usize::try_from(*min).unwrap_or(usize::MAX);
        let max_n = usize::try_from(*max).unwrap_or(usize::MAX);
        let is_legal = |t: crate::narrator::TargetHint| match t {
            crate::narrator::TargetHint::Object(o) => options.contains(&o),
            crate::narrator::TargetHint::Player(p) => player_options.contains(&p),
        };
        let multi_clause = targeting.second || card.is_some_and(card_has_multi_target_clauses);
        let take_count = if card != Some(hint.card) {
            None
        } else if (min_n..=max_n).contains(&ordered.len()) && ordered.iter().all(|&t| is_legal(t)) {
            Some(ordered.len())
        } else if multi_clause {
            let prefix = ordered
                .iter()
                .take(max_n)
                .take_while(|&&t| is_legal(t))
                .count();
            (prefix >= min_n && prefix > 0 && prefix < ordered.len()).then_some(prefix)
        } else {
            None
        };
        let take_count = take_count.ok_or(ILLEGAL)?;
        let mut chosen_objects = Vec::new();
        let mut chosen_players = Vec::new();
        for _ in 0..take_count {
            match ordered.pop_front() {
                Some(crate::narrator::TargetHint::Object(o)) => chosen_objects.push(o),
                Some(crate::narrator::TargetHint::Player(p)) => chosen_players.push(p),
                None => break,
            }
        }
        if !ordered.is_empty() {
            let rem_objects = ordered
                .iter()
                .filter_map(|t| match *t {
                    crate::narrator::TargetHint::Object(o) => Some(o),
                    crate::narrator::TargetHint::Player(_) => None,
                })
                .collect();
            let rem_players = ordered
                .iter()
                .filter_map(|t| match *t {
                    crate::narrator::TargetHint::Player(p) => Some(p),
                    crate::narrator::TargetHint::Object(_) => None,
                })
                .collect();
            self.hint = Some((
                crate::narrator::Hint {
                    card: hint.card,
                    objects: rem_objects,
                    players: rem_players,
                    ordered,
                },
                player,
            ));
        }
        Ok(Some(PlayerAction::ChooseTargets {
            objects: chosen_objects,
            players: chosen_players,
        }))
    }
}

/// Whether `card` has any spell, mode, or ability with a second or third target
/// clause (`second_targets` / `third_targets`), so pre-named hints can split
/// cleanly across sequential `Pending::ChooseTargets` prompts.
fn card_has_multi_target_clauses(card: baylee_core::ids::CardIndex) -> bool {
    use baylee_cards_dsl::AbilityDef;
    let Some(def) = baylee_cards::by_index(card) else {
        return false;
    };
    def.abilities.iter().any(|ab| match ab {
        AbilityDef::Spell {
            second_targets,
            third_targets,
            ..
        }
        | AbilityDef::Activated {
            second_targets,
            third_targets,
            ..
        }
        | AbilityDef::ActivatedConditional {
            second_targets,
            third_targets,
            ..
        }
        | AbilityDef::Triggered {
            second_targets,
            third_targets,
            ..
        }
        | AbilityDef::Loyalty {
            second_targets,
            third_targets,
            ..
        } => second_targets.is_some() || third_targets.is_some(),
        AbilityDef::ModalSpell { modes, .. }
        | AbilityDef::ModalActivated { modes, .. }
        | AbilityDef::ModalTriggered { modes, .. } => {
            modes.iter().any(|m| m.second_targets.is_some())
        }
        _ => false,
    })
}
