//! "… you may exile one of them from your graveyard": a choice among the
//! cards of the event itself.

use super::{Chain, Params, Tx};

impl Tx<'_> {
    /// Whether the body of a discard trigger takes one of the discarded cards
    /// out of the graveyard.
    pub(super) fn takes_a_discarded_card(&self, body: &str) -> bool {
        self.trigger_mode.as_deref() == Some("DiscardedAll")
            && body.starts_with("DB$ ChangeZone | ")
            && body.contains("ChangeType$ Card.TriggeredCards")
    }

    /// Exiles one of the discarded cards that is still in the graveyard, and
    /// does what follows about exactly that card. "You may" is the ability's
    /// own question; without it the script must say that one is chosen.
    pub(super) fn discarded_card_chain(&mut self, body: &str, chain: &mut Chain) -> Option<()> {
        let (api, mut p) = Params::parse(body)?;
        p.drop_prose();
        let known = api == "ChangeZone"
            && p.take("Origin").as_deref() == Some("Graveyard")
            && p.take("Destination").as_deref() == Some("Exile")
            && p.take("ChangeType").as_deref() == Some("Card.TriggeredCards")
            && p.take("ChangeNum").as_deref() == Some("1")
            && p.take("Hidden").as_deref() == Some("True");
        let must = match p.take("Mandatory").as_deref() {
            None => self.trigger_is_may,
            Some("True") => true,
            Some(_) => return None,
        };
        let remembers = p.take("RememberChanged").as_deref() == Some("True");
        let next = p.take("SubAbility");
        if !known || !must || !p.exhausted() || remembers != next.is_some() {
            return None;
        }
        let then = match next {
            Some(name) => self.later_about_that_card(&name)?,
            None => String::new(),
        };
        chain.effects.push(format!(
            "Effect::ChooseCardEx {{ chooser: PlayerRel::You, zone: ChooseZone::Found, \
             filter: &Filter::InZone(ZoneRef::Graveyard), min: 1, max: Amount::Fixed(1), \
             reveal_chosen: false, movement: ChooseMove::Exile, \
             not_chosen_movement: ChooseMove::None, then: &[{then}], for_unchosen: &[] }}"
        ));
        Some(())
    }

    /// A delayed trigger that remembers the card just exiled.
    fn later_about_that_card(&mut self, name: &str) -> Option<String> {
        let (api, mut p) = Params::parse(self.svars.get(name.trim())?)?;
        p.drop_prose();
        if api != "DelayedTrigger"
            || !matches!(
                p.take("RememberObjects").as_deref(),
                Some("Remembered" | "RememberedLKI")
            )
        {
            return None;
        }
        if let Some(cleanup) = p.take("SubAbility") {
            let (api, mut c) = Params::parse(self.svars.get(cleanup.trim())?)?;
            if api != "Cleanup" || c.take("ClearRemembered").is_none() || !c.exhausted() {
                return None;
            }
        }
        let nothing = "remember: TriggerRemember::None";
        let written = self.delayed_trigger(&mut p, None, false, &Chain::default())?;
        (written.matches(nothing).count() == 1)
            .then(|| written.replace(nothing, "remember: TriggerRemember::EventObject"))
    }
}
