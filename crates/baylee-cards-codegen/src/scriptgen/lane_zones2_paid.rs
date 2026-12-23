//! What an ability says of the card its own cost exiled.
use super::{Params, Tx};

impl Tx<'_> {
    /// What the cards and permanents a cost with an X took come to: "the
    /// total power of the sacrificed creatures", "twice the number of cards
    /// exiled this way", "for each creature sacrificed this way".
    pub(super) fn zones2_paid(&mut self, raw: &str) -> Option<String> {
        let said = self.svars.get(raw.trim()).map(|said| said.trim())?;
        if self.svars.get("X").map(|x| x.trim()) != Some("Count$xPaid") {
            return None;
        }
        match said {
            "Sacrificed$CardPower"
                if self.zones2_prints(&["the total power of the sacrificed creatures"]) =>
            {
                Some("Amount::SacrificedTotalPower".to_string())
            }
            "ExiledCards$Amount/Twice"
                if self.zones2_prints(&["twice the number of cards exiled this way"]) =>
            {
                self.amount_or_count_ext("Count$xPaid/Twice")
            }
            // Itself and X others: the card sacrifices itself as well.
            "Sacrificed$Valid Creature"
                if self.zones2_prints(&["for each creature sacrificed this way"])
                    && self.zones2_prints(&["and any number of other "]) =>
            {
                self.amount_or_count_ext("Count$xPaid/Plus.1")
            }
            _ => None,
        }
    }

    /// "Exile an artifact card from your graveyard: Create a token that's a
    /// copy of the exiled card."
    pub(super) fn zones2_copy_the_exiled_card(&mut self, p: &mut Params) -> Option<Vec<String>> {
        if !self.cost_exiles_single_from_grave_activated
            || p.take("Defined")? != "Exiled"
            || !self.zones2_prints(&["of the exiled card", "of that card"])
        {
            return None;
        }
        let amount = match p.take("NumCopies") {
            None => "Amount::Fixed(1)".to_string(),
            Some(raw) => self.amount_or_count_ext(&raw)?,
        };
        let (tapped, attacking, haste, cleanup) = Self::take_copy_permanent_riders(p)?;
        let mods = self.copy_mods(p, false)?.join(", ");
        Some(vec![format!(
            "Effect::RepeatEachObject {{ zone: ZoneSel::ExiledForThis, filter: &Filter::Any, \
             only_found: false, then: &[Effect::CreateTokenCopy {{ target: \
             TargetSpec::EventObject, controller: PlayerRel::You, amount: {amount}, \
             mods: &[{mods}], tapped: {tapped}, attacking: {attacking}, haste_until_eot: {haste}, \
             cleanup: {cleanup} }}] }}"
        )])
    }
}
