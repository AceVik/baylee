//! "Reveal the first card you draw [each turn / on each of your turns].
//! Whenever you reveal a [filter] card this way, …" (CR 701.20a).
//!
//! The reference writes one `T: Mode$ Drawn | Static$ True | ForReveal$ True`
//! line whose body reveals the card and then asks, once per "whenever"
//! sentence, for an `ImmediateTrigger` on what was revealed. On the card those
//! are separate abilities. The reveal is a static that shows the card as it is
//! drawn, with nothing on the stack to counter; each "whenever" is a triggered
//! ability of its own.

use super::{Params, Tx};

/// The mode of the trigger line each "whenever you reveal …" sentence is
/// rewritten to. The reference has no such mode; [`Tx::triggered`] reads the
/// line like any other, so the sentence's effect, targets and conditions come
/// through the one reader.
pub(super) const REVEALED_MODE: &str = "DrawRevealed";

impl Tx<'_> {
    /// Whether a `T:` line is the reveal rather than a trigger.
    pub(super) fn is_first_draw_reveal(mode: &str, p: &Params) -> bool {
        mode == "Drawn" && p.has("ForReveal")
    }

    /// The reveal and its "whenever" sentences, each as an ability.
    ///
    /// "You **may** reveal the first card you draw each turn as you draw it"
    /// (`OptionalDecider$`) is a question in the middle of a draw, which
    /// nothing asks yet.
    pub(super) fn first_draw_reveal(&mut self, mut p: Params) -> Option<()> {
        p.drop_prose();
        if p.has("OptionalDecider") {
            return self.deny("an optional reveal of the first card drawn".to_string());
        }
        for (key, value) in [("ForReveal", "True"), ("Static", "True"), ("Number", "1")] {
            if p.take(key).as_deref() != Some(value) {
                return self.deny(format!("a first-draw reveal without `{key}$ {value}`"));
            }
        }
        if !matches!(
            p.take("ValidCard").as_deref(),
            Some("Card.YouOwn" | "Card.YouCtrl")
        ) {
            return self.deny("a first-draw reveal of another player's card".to_string());
        }
        if p.take("TriggerZones").as_deref() != Some("Battlefield") {
            return self.deny("a first-draw reveal off the battlefield".to_string());
        }
        let modifier = match p.take("PlayerTurn").as_deref() {
            None => "Modifier::RevealsFirstDrawEachTurn",
            Some("True") => "Modifier::RevealsFirstDrawOnOwnTurns",
            Some(other) => {
                return self.deny(format!("a first-draw reveal with `PlayerTurn$ {other}`"));
            }
        };
        let body = p.take("Execute");
        if let Some(key) = p.first_key() {
            return self.deny(format!("unclaimed parameter `Drawn.{key}`"));
        }
        let Some((api, mut reveal)) = self.named_step(body.as_deref()) else {
            return self.deny("a first-draw reveal with no body".to_string());
        };
        if api != "Reveal"
            || !matches!(reveal.take("Defined").as_deref(), None | Some("You"))
            || reveal.take("RevealDefined").as_deref() != Some("TriggeredCard")
            || reveal.take("RememberRevealed").as_deref() != Some("True")
        {
            return self.deny("a first-draw reveal that does not reveal the card".to_string());
        }
        let mut next = reveal.take("SubAbility");
        if let Some(key) = reveal.first_key() {
            return self.deny(format!("unclaimed parameter `Reveal.{key}`"));
        }
        let mut whenevers = Vec::new();
        while let Some(name) = next {
            let Some((api, mut step)) = self.named_step(Some(&name)) else {
                return self.deny(format!("`SubAbility$ {name}` names no SVar"));
            };
            next = step.take("SubAbility");
            match api.as_str() {
                "ImmediateTrigger"
                    if step.take("ConditionDefined").as_deref() == Some("Remembered") =>
                {
                    let (Some(valid), Some(execute)) =
                        (step.take("ConditionPresent"), step.take("Execute"))
                    else {
                        return self.deny("a first-draw reveal's trigger with no body".to_string());
                    };
                    whenevers.push((valid, execute));
                }
                "Cleanup" => {
                    step.take("ClearRemembered");
                }
                other => {
                    return self.deny(format!("effect `{other}` after a first-draw reveal"));
                }
            }
            if let Some(key) = step.first_key() {
                return self.deny(format!("unclaimed parameter `{api}.{key}`"));
            }
        }
        self.body
            .abilities
            .push(Self::static_expr("Filter::This", modifier));
        for (valid, execute) in whenevers {
            self.triggered(&format!(
                "Mode$ {REVEALED_MODE} | ValidCard$ {valid} | TriggerZones$ Battlefield \
                 | Execute$ {execute}"
            ))?;
        }
        Some(())
    }

    /// "Whenever you reveal a [filter] card this way". The card is in its
    /// owner's hand, and only its controller's own draws are revealed, so a
    /// `YouCtrl` or `YouOwn` beside the filter asks nothing more.
    pub(super) fn draw_revealed_trigger(&mut self, p: &mut Params) -> Option<String> {
        let valid = p.take("ValidCard")?;
        let (who, card) = self.split_cycled_valid(&valid)?;
        if !matches!(who, None | Some("PlayerRel::You")) {
            return self.deny(format!("a revealed first draw matching `{valid}`"));
        }
        let filter = if card == "Card" {
            "Filter::Any".to_string()
        } else {
            let expr = self.filter_expr_in_zone(&card, true)?;
            self.body.filter_static("TRIGGER", &expr)
        };
        Some(format!("Trigger::DrawRevealed(&{filter})"))
    }

    /// The `SVar` a step names, parsed and without its prose.
    pub(super) fn named_step(&self, name: Option<&str>) -> Option<(String, Params)> {
        let (api, mut step) = Params::parse(self.svars.get(name?.trim())?)?;
        step.drop_prose();
        Some((api, step))
    }
}
