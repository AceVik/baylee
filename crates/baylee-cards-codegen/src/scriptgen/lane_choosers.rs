//! Targets somebody else than the controller chooses: "target creature of an
//! opponent's choice", "of defending player's choice".
//!
//! Who chooses rides beside a chain's target where a constraint would, since a
//! requirement has one of the two (`TargetReq::chooser`): a reader that takes
//! no constrained target takes none of these either, and one that copies the
//! constraint copies the chooser.

use super::{Chain, Params, Tx};

/// What [`Chain::target_constraint`] says of a chooser: this mark, the call
/// that names them, and what becomes of the target's kind.
const MARK: &str = "chosen: ";

const EVENT_PLAYER: &str = "chosen: chosen_by_event_player";
const OPPONENT: &str = "chosen: chosen_by_opponent";
const OPPONENT_THEIRS: &str =
    "chosen: chosen_by_opponent; TargetSpec::Object => TargetSpec::ObjectOfEventPlayer";
const DEFENDING_PLAYER: &str = "chosen: chosen_by_defending_player";
const FIRST_CONTROLLER: &str = "chosen: chosen_by_first_targets_controller";

/// "That player or that planeswalker's controller controls", of a second
/// target: nobody else chooses, and what the target may be depends on the
/// first.
const FIRSTS_PLAYER: &str =
    "chosen: ; TargetSpec::Object => TargetSpec::ObjectOfFirstTargetsPlayer";
const FIRSTS_PLAYER_WORDS: &[&str] = &["ControlledBy TargetedOrController"];

/// "Target player who … and is their opponent", chosen by the player whose
/// step it is.
const STANDINGS: &[(&str, &str)] = &[
    (
        "Player.OpponentOf TriggeredPlayer+hasMoreLifeThanTriggeredPlayer",
        "chosen: chosen_by_event_player; TargetSpec::AnyOpponent => \
         TargetSpec::OpponentAgainst(Standing::MoreLife, None)",
    ),
    (
        "Player.OpponentOf TriggeredPlayer+hasMoreCardsInHandThanTriggeredPlayer",
        "chosen: chosen_by_event_player; TargetSpec::AnyOpponent => \
         TargetSpec::OpponentAgainst(Standing::MoreCardsInHand, None)",
    ),
    (
        "Player.OpponentOf TriggeredPlayer+hasFewerCreaturesInYardThanTriggeredPlayer",
        "chosen: chosen_by_event_player; TargetSpec::AnyOpponent => \
         TargetSpec::OpponentAgainst(Standing::FewerInGraveyard(&Filter::CREATURE), None)",
    ),
];

/// The requirement `base` with the chooser that stands in for its constraint.
/// `None` where the constraint is one.
pub(super) fn chosen_req(base: &str, constraint: &str) -> Option<String> {
    let chosen = constraint.strip_prefix(MARK)?;
    Some(match chosen.split_once("; ") {
        None => format!("{base}.{chosen}()"),
        Some((by, kind)) => {
            let (from, to) = kind.split_once(" => ")?;
            let base = base.replacen(from, to, 1);
            if by.is_empty() {
                base
            } else {
                format!("{base}.{by}()")
            }
        }
    })
}

impl Tx<'_> {
    /// Reads a line's target together with who chooses it. `Some(false)`
    /// leaves a line whose targets its controller chooses to the ordinary
    /// reader.
    pub(super) fn lane_choosers_target(
        &mut self,
        api: &str,
        p: &mut Params,
        valid: &str,
        chain: &mut Chain,
        graveyard_description: Option<&str>,
    ) -> Option<bool> {
        let firsts = Self::of_the_firsts_player(valid)
            .filter(|_| chain.target.is_some() && !p.has("TargetingPlayer"));
        let chooser = match &firsts {
            Some(_) => Some(FIRSTS_PLAYER),
            None => self.lane_choosers_player(p, valid, chain),
        };
        let Some(chooser) = chooser.filter(|_| !self.on_a_spell) else {
            // Named by the reader that finds it unclaimed.
            return Some(false);
        };
        p.take("TargetingPlayer");
        if chooser == OPPONENT_THEIRS {
            p.take("TargetingPlayerControls");
        }
        let valid = STANDINGS
            .iter()
            .find(|(_, against)| *against == chooser)
            .map_or(firsts.as_deref().unwrap_or(valid), |_| "Opponent");
        let second = chain.target.is_some();
        if chain.second_target.is_some() {
            return self.deny("`TargetingPlayer$` on a third target".to_string());
        }
        self.chain_target(api, p, valid, chain, graveyard_description)?;
        let (target, constraint) = if second {
            (&chain.second_target, &mut chain.second_target_constraint)
        } else {
            (&chain.target, &mut chain.target_constraint)
        };
        let fits = target.as_deref().is_some_and(|spec| {
            chooser
                .split_once("; ")
                .and_then(|(_, kind)| kind.split_once(" => "))
                .is_none_or(|(from, _)| spec.starts_with(from))
        });
        if !fits || constraint.is_some() || chain.third_target.is_some() {
            return self.deny("`TargetingPlayer$` beside another word on the target".to_string());
        }
        // An activation does not ask whether the first target leaves a second
        // one, so it may only be one that can be left out.
        if chooser == FIRSTS_PLAYER
            && self.trigger_mode.is_none()
            && chain.second_target_up_to.is_none()
        {
            return self.deny("a required target of the first target's player".to_string());
        }
        *constraint = Some(chooser);
        self.lane_choosers_read |= chooser != FIRSTS_PLAYER;
        Some(true)
    }

    /// `valid` without the words that whoever the first target is, or
    /// whoever controls it, controls this one.
    fn of_the_firsts_player(valid: &str) -> Option<String> {
        let mut plain = Vec::new();
        for alternative in valid.split(',').map(str::trim) {
            let (base, atoms) = alternative.split_once('.')?;
            let kept: Vec<_> = atoms
                .split('+')
                .filter(|atom| !FIRSTS_PLAYER_WORDS.contains(atom))
                .collect();
            if kept.len() == atoms.split('+').count() {
                return None;
            }
            plain.push(if kept.is_empty() {
                base.to_string()
            } else {
                format!("{base}.{}", kept.join("+"))
            });
        }
        Some(plain.join(","))
    }

    /// Who `TargetingPlayer$` names, where the engine knows them.
    fn lane_choosers_player(&self, p: &Params, valid: &str, chain: &Chain) -> Option<&'static str> {
        let who = p.peek("TargetingPlayer")?.trim();
        let theirs = p.peek("TargetingPlayerControls") == Some("True");
        let on_trigger = self.trigger_mode.is_some();
        match who {
            "Opponent" | "Player.Opponent" => match (on_trigger, theirs) {
                (false, true) => Some(OPPONENT_THEIRS),
                (false, false) => Some(OPPONENT),
                (true, false) if chain.target.is_none() => Some(OPPONENT),
                (true, _) => None,
            },
            _ if theirs => None,
            "ParentTargetedController" => (chain.target.is_some()
                && chain.target_constraint.is_none()
                && chain.target_up_to.is_none()
                && chain.target_exact.is_none())
            .then_some(FIRST_CONTROLLER),
            // The trigger that says "its controller" of a creature that
            // entered has a reader of its own (`wave29d`).
            "TriggeredCardController" => None,
            "TriggeredTarget" => self.damage_trigger_binds_player.then_some(EVENT_PLAYER),
            "TriggeredPlayer" if self.trigger_mode.as_deref() == Some("Phase") => {
                if !valid.contains("TriggeredPlayer+") {
                    return Some(EVENT_PLAYER);
                }
                STANDINGS
                    .iter()
                    .find(|(words, _)| *words == valid)
                    .map(|(_, against)| *against)
            }
            who => match self.player_rel(Some(who))? {
                "PlayerRel::EventPlayer" => Some(EVENT_PLAYER),
                "PlayerRel::DefendingPlayer" => Some(DEFENDING_PLAYER),
                _ => None,
            },
        }
    }

    /// Whether what a rule became names who chooses, where it read a chooser:
    /// a reader that writes its requirement by hand could lose them.
    pub(super) fn lane_choosers_kept(&mut self, abilities: usize, statics: usize) -> Option<()> {
        if !std::mem::take(&mut self.lane_choosers_read) {
            return Some(());
        }
        let says = |word: &str| {
            self.body.statics[statics..].contains(word)
                || self.body.abilities[abilities..]
                    .iter()
                    .any(|ability| ability.contains(word))
        };
        if says(MARK) || !says(".chosen_by_") {
            return self.deny("a target somebody else chooses, written without them".to_string());
        }
        Some(())
    }
}
