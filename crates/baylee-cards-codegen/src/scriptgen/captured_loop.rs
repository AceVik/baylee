//! "For each creature destroyed this way, …": the loop over the objects an
//! instruction of the same resolution acted on.

use super::{Chain, Params, Tx};

impl Tx<'_> {
    /// `RepeatEach | DefinedCards$ [Direct]Remembered[.<F>]` after an
    /// instruction whose objects are captured, as `Effect::ForEachRemembered`.
    ///
    /// The loop has to name its current object `Imprinted` (`UseImprinted$
    /// True`): without it `Remembered` still means every captured object
    /// inside the loop. Its controller is the one from before it left (CR
    /// 608.2h), so a body that asks for its *owner* is another sentence.
    pub(super) fn for_each_captured(&mut self, p: &Params, chain: &Chain) -> Option<String> {
        let scope = self.capture_scope.as_ref()?;
        if scope.in_delayed != self.in_delayed {
            return None;
        }
        let mut p = p.clone();
        let cards = p.take("DefinedCards")?;
        let cards = cards.strip_prefix("Direct").unwrap_or(&cards);
        let kind = ["RememberedLKI", "RememberedCard", "Remembered"]
            .iter()
            .find_map(|name| cards.strip_prefix(name))?;
        let kind = match kind.strip_prefix('.') {
            None if kind.is_empty() => None,
            other => Some(other?),
        };
        if p.take("UseImprinted").as_deref() != Some("True") {
            return self.deny("a loop over captured objects that names all of them".into());
        }
        let at_once = match p.take("ChangeZoneTable").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let body = p.take("RepeatSubAbility")?;
        // `ChooseOrder$`, `DamageMap$`, `ClearRemembered$`, `AmountFromVotes$`
        // and `Zone$` each change what the loop does.
        if !p.exhausted() {
            return None;
        }
        if self.loop_body_names(&body, "ImprintedOwner") {
            return self.deny("the owner of a captured object".into());
        }
        let filter = match kind {
            None => "&Filter::Any".to_string(),
            Some(kind) => {
                let expr = self.filter_expr(kind)?;
                format!("&{}", self.body.filter_static("REMEMBERED", &expr))
            }
        };
        let effects = self.compile_per_object_body(&body, true, at_once, chain)?;
        Some(format!(
            "Effect::ForEachRemembered {{ filter: {filter}, effects: &[{}] }}",
            effects.join(", ")
        ))
    }

    /// Whether a line of the chain that starts at `first` has `word` in one of
    /// its values.
    fn loop_body_names(&self, first: &str, word: &str) -> bool {
        let mut next = Some(first.to_string());
        for _ in 0..12 {
            let Some((_, step)) = self.named_step(next.as_deref()) else {
                return false;
            };
            if step.entries.iter().any(|(_, value)| value.contains(word)) {
                return true;
            }
            next = step.peek("SubAbility").map(str::to_string);
        }
        false
    }
}
