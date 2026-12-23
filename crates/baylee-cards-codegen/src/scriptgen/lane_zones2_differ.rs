//! Any number of cards no two of which are alike: "any number of cards with
//! different mana values" (`Effect::PickDifferent`).
use super::lane_zones2::Aim;
use super::{Params, Tx};

/// Picks from `from` with nothing said about how many.
fn picked(from: &str, (filter, movement): (&str, &str), differ: &str, rest: &str) -> String {
    format!(
        "Effect::PickDifferent {{ from: PickFrom::{from}, pick: &CardPick {{ filter: &{filter}, \
         to: ChooseMove::{movement} }}, differ: SearchDistinct::{differ}, rest: ChooseMove::{rest} }}"
    )
}

impl Tx<'_> {
    /// Whether the line asks for cards that differ and states no number.
    pub(super) fn zones2_asks_for_different(api: &str, p: &Params, aim: Aim<'_>) -> bool {
        let said = match api {
            "ChangeZone" if p.peek("Origin") == Some("Graveyard") => "DifferentCMC",
            "Dig" => "WithDifferentPowers",
            "CopyPermanent" => "WithDifferentNames",
            _ => return false,
        };
        aim.is_nobody() && p.has(said)
    }

    /// "Return any number of cards with different mana values from your
    /// graveyard to your hand", "put any number of creature cards with
    /// different powers from among them into your hand", "choose any number
    /// of tokens you control with different names. For each of them, create a
    /// token that's a copy of it".
    pub(super) fn zones2_picks_different(
        &mut self,
        api: &str,
        p: &mut Params,
    ) -> Option<Vec<String>> {
        let effect = match api {
            "ChangeZone" => self.zones2_returns_different_values(p)?,
            "Dig" => self.zones2_takes_different_powers(p)?,
            _ => self.zones2_copies_different_names(p)?,
        };
        Some(vec![effect])
    }

    fn zones2_returns_different_values(&mut self, p: &mut Params) -> Option<String> {
        let said = Self::zones2_says(
            p,
            &[
                ("ChangeType", "*"),
                ("Hidden", "True"),
                ("Origin", "Graveyard"),
                ("Destination", "Hand"),
                ("DifferentCMC", "True"),
                ("ChangeNum", "*"),
            ],
        )?;
        let [valid, many] = said.as_slice() else {
            return None;
        };
        // As many as there are: the number is no limit.
        let all = format!("Count$ValidGraveyard {valid}");
        if self.svars.get(many).map(|said| said.trim()) != Some(all.as_str())
            || !self.zones2_prints(&["return any number of cards with different mana values from"])
        {
            return self.deny("cards that differ in mana value, but only so many".to_string());
        }
        let valid = match valid.strip_suffix("YouOwn")? {
            "Card." => String::new(),
            valid => valid.strip_suffix(['+', '.'])?.to_string(),
        };
        let filter = self.zones2_cards(&valid, "DIFFERENT")?;
        Some(picked(
            "Zone(ChooseZone::Graveyard(PlayerRel::You))",
            (&filter, "Hand"),
            "ManaValues",
            "None",
        ))
    }

    fn zones2_takes_different_powers(&mut self, p: &mut Params) -> Option<String> {
        let said = Self::zones2_says(
            p,
            &[
                ("DigNum", "*"),
                ("ChangeNum", "Any"),
                ("WithDifferentPowers", "True"),
                ("ChangeValid", "*"),
                ("RestRandomOrder", "True"),
                ("ForceRevealToController", "True"),
            ],
        )?;
        let [count, valid] = said.as_slice() else {
            return None;
        };
        if !self.zones2_prints(&["cards with different powers from among them into your hand"])
            || !self.zones2_prints(&["reveal the top"])
        {
            return self.deny("cards that differ in power, taken another way".to_string());
        }
        let count = self.zones2_amount(count)?;
        let filter = self.zones2_cards(valid, "DIFFERENT")?;
        Some(picked(
            &format!("RevealedTop({count})"),
            (&filter, "Hand"),
            "Powers",
            "BottomOfLibraryRandom",
        ))
    }

    fn zones2_copies_different_names(&mut self, p: &mut Params) -> Option<String> {
        let said = Self::zones2_says(p, &[("Choices", "*"), ("WithDifferentNames", "True")])?;
        if !self.zones2_prints(&[
            "with different names. for each of them, create a token that's a copy of it",
        ]) {
            return self.deny("permanents that differ in name, copied another way".to_string());
        }
        let expr = self.filter_expr(said.first()?)?;
        let filter = self.body.filter_static("DIFFERENT", &expr);
        let chosen = picked(
            "Zone(ChooseZone::Battlefield)",
            (&filter, "None"),
            "Names",
            "None",
        );
        Some(format!(
            "Effect::CaptureAffected {{ first: &[{chosen}], then: &[Effect::ForEachRemembered {{ \
             filter: &Filter::Any, effects: &[Effect::CreateTokenCopy {{ \
             target: TargetSpec::EventObject, controller: PlayerRel::You, \
             amount: Amount::Fixed(1), mods: &[], tapped: false, attacking: false, \
             haste_until_eot: false, cleanup: CopyCleanup::None }}] }}] }}"
        ))
    }
}
