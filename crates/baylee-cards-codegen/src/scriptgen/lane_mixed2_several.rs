//! What several target players ([`super::several_players`]) do each by a number
//! of their own, and what those did who did something else.

use super::{Chain, Params, Tx};

/// "For each of those opponents who didn't discard a card with …": the players
/// less the ones who did, each of whom discards one card.
const THE_OTHERS: &str = "Effect::DrawCards { amount: Amount::Difference { \
     left: &Amount::Players(PlayerRel::Chosen), \
     right: &Amount::ThisWay(ThisWay::DiscardedMatching(";

/// Whether an effect names several chosen players only to count them.
pub(super) fn counts_them(effect: &str) -> bool {
    effect.starts_with(THE_OTHERS) && effect.matches("PlayerRel::Chosen").count() == 1
}

impl Tx<'_> {
    pub(super) fn lane_mixed2_several(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        match api {
            "RepeatEach" => self.several_mill_their_own(p, sub),
            "Draw" => self.several_who_did_not(p, chain),
            _ => None,
        }
    }

    /// "Any number of target players each mill half their library, rounded
    /// down": every number is read before the first card moves.
    fn several_mill_their_own(
        &self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if p.take("RepeatPlayers").as_deref() != Some("Targeted") {
            return None;
        }
        let mut inner = p.take("RepeatSubAbility");
        let (api, mut mill) = self.moved_next(&mut inner)?;
        if api != "Mill" || inner.is_some() || mill.take("Defined").as_deref() != Some("Remembered")
        {
            return None;
        }
        let number = mill.take("NumCards")?;
        let round_up = match self.svars.get(number.trim())?.trim() {
            "Count$ValidLibrary Card.RememberedPlayerOwn/HalfUp" => true,
            "Count$ValidLibrary Card.RememberedPlayerOwn/HalfDown" => false,
            _ => return None,
        };
        // A last step may forget what the loop remembered, and nothing else.
        if sub.is_some() {
            self.moved_forgets(sub)?;
        }
        (mill.exhausted() && sub.is_none()).then(|| {
            vec![format!(
                "Effect::Mill {{ amount: Amount::Half {{ \
                 base: &Amount::LibrarySize(PlayerRel::Recipient), round_up: {round_up} }}, \
                 target: PlayerRel::Chosen }}"
            )]
        })
    }

    /// "[Any number of target opponents each discard a card.] For each of those
    /// opponents who didn't discard a card with mana value 4 or greater, draw a
    /// card."
    fn several_who_did_not(&mut self, p: &mut Params, chain: &Chain) -> Option<Vec<String>> {
        let one_each = chain.effects.last().is_some_and(|effect| {
            effect.starts_with("Effect::DiscardForPlayers {")
                && effect.contains("who: PlayerRel::Chosen")
                && effect.contains("count: 1 ")
        });
        if !one_each || p.take("Defined").as_deref() != Some("You") {
            return None;
        }
        let number = p.take("NumCards")?;
        let spec = self
            .svars
            .get(number.trim())?
            .strip_prefix("TargetedPlayer$Amount/Minus.Remembered$Valid ")?
            .to_string();
        let discarded = self.filter_expr_in_zone(spec.trim(), true)?;
        let discarded = self.body.filter_static("DISCARDED", &discarded);
        Some(vec![format!("{THE_OTHERS}&{discarded})) }} }}")])
    }
}
