//! Who loses the game: "you", "that player", "target player" and "each
//! player with exactly 13 life" (CR 104.3e).

use super::{Params, Tx};

impl Tx<'_> {
    /// `LosesGame` as the effect it is.
    pub(super) fn loses_game_effect(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_a_player: bool,
    ) -> Option<String> {
        let defined = p.take("Defined");
        let lose = |who: &str, provided: &str| {
            format!("Effect::PlayersLoseGame {{ who: {who}, provided: {provided} }}")
        };
        match defined.as_deref() {
            Some("You") if !targets_a_player => Some("Effect::LoseGame".to_string()),
            // Forgetting to say who would be a player nobody chose.
            None if !targets_a_player => None,
            Some(who) if who.starts_with("Player.lifeEQ") && target.is_none() => {
                let life: u16 = who["Player.lifeEQ".len()..].parse().ok()?;
                Some(lose(
                    "PlayerRel::EachPlayer",
                    &format!(
                        "Some(&Condition::AmountCompare {{ \
                         left: &Amount::LifeTotal(PlayerRel::EventPlayer), \
                         op: AmountCmp::Equal, right: &Amount::Fixed({life}) }})"
                    ),
                ))
            }
            defined => {
                let who = self.wave11_player_of_line(defined, target, targets_a_player)?;
                (who != "PlayerRel::You").then(|| lose(who, "None"))
            }
        }
    }
}
