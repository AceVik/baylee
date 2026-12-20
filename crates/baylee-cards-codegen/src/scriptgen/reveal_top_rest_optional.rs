//! "Reveal the top card of your library. If it's a [filter] card, put it into
//! your hand. Otherwise, you may put it into your graveyard."

use super::{Params, Tx};

impl Tx<'_> {
    /// A `Dig` whose remainder may stay on top (`DestZone2Optional$ True`).
    ///
    /// The reveal is remembered, and two choices then read it. A match goes to
    /// the hand with nobody choosing (a choice of none, with the move on what
    /// was not chosen); any other card is the player's to put into the
    /// graveyard or leave. Each asks for a card still in the library, so a
    /// replaced move is not moved again.
    pub(super) fn reveal_top_rest_optional(
        &mut self,
        p: &mut Params,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        for (key, value) in [
            ("DestZone2Optional", "True"),
            ("DigNum", "1"),
            ("Reveal", "True"),
            ("DestinationZone", "Hand"),
            ("DestinationZone2", "Graveyard"),
        ] {
            if p.take(key).as_deref() != Some(value) {
                return self.deny(format!(
                    "a `Dig` with an optional remainder and no `{key}$ {value}`"
                ));
            }
        }
        if targets_here
            || !matches!(p.take("Defined").as_deref(), None | Some("You"))
            || !matches!(p.take("ChangeNum").as_deref(), None | Some("All" | "1"))
        {
            return self.deny("a `Dig` with an optional remainder off your library".to_string());
        }
        p.claim_label("ChangeValidDesc", "ChangeValid");
        let Some(valid) = p.take("ChangeValid") else {
            return self.deny("a `Dig` with an optional remainder and no filter".to_string());
        };
        let wanted = self.filter_expr_in_zone(&valid, true)?;
        let matching = self.body.filter_static(
            "REVEALED",
            &format!("Filter::And(&[{wanted}, Filter::InZone(ZoneRef::Library)])"),
        );
        let other = self.body.filter_static(
            "REVEALED",
            &format!("Filter::And(&[Filter::Not(&{wanted}), Filter::InZone(ZoneRef::Library)])"),
        );
        let choose = |filter: &str, max: u8, chosen: &str, not_chosen: &str| {
            format!(
                "Effect::ChooseCardEx {{ chooser: PlayerRel::You, zone: ChooseZone::Remembered, \
                 filter: &{filter}, min: 0, max: Amount::Fixed({max}), reveal_chosen: false, \
                 movement: ChooseMove::{chosen}, not_chosen_movement: ChooseMove::{not_chosen}, \
                 then: &[], for_unchosen: &[] }}"
            )
        };
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[Effect::RevealTop {{ player: PlayerRel::You, \
             count: Amount::Fixed(1), filter: &Filter::Any, if_matches: &[], otherwise: &[] }}], \
             then: &[{}, {}] }}",
            choose(&matching, 0, "None", "Hand"),
            choose(&other, 1, "Graveyard", "None"),
        )])
    }
}
