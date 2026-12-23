//! Lane "targets", December 2026: "exile the top card of two target players'
//! libraries. For each nonland card exiled this way, its owner loses life …
//! and it becomes plotted".

use super::{Chain, Params, Tx};

/// The most instructions said of each card.
const STEPS: usize = 8;

impl Tx<'_> {
    /// Cards exiled from the top of a targeted player's library, whole and
    /// face up, then what is said of each of a kind of them. The loop names
    /// the exiled card and its owner; nothing outlives it.
    pub(super) fn lane_exiled_tops(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        let mut top = p.clone();
        if top.take("DestinationZone").as_deref() != Some("Exile")
            || top.take("ChangeNum").as_deref() != Some("All")
            || top.take("RememberChanged").as_deref() != Some("True")
        {
            return None;
        }
        let count = top.take("DigNum")?.parse::<u8>().ok()?;
        top.take("IsCurse");
        if !top.exhausted() {
            return None;
        }
        let who = self.wave11_player_of_line(None, target, true)?;

        let (api, mut each) = Params::parse(self.svars.get(sub.as_deref()?.trim())?)?;
        each.drop_prose();
        if api != "RepeatEach"
            || each.take("Zone").as_deref() != Some("Exile")
            || each.take("ClearRemembered").as_deref() != Some("True")
        {
            return None;
        }
        let kind = Self::strip_filter_attr(&each.take("RepeatCards")?, "IsRemembered")?;
        let mut step = each.take("RepeatSubAbility");
        if !each.exhausted() {
            return None;
        }
        let kind = self.filter_expr(&kind)?;
        let mut said = Vec::new();
        while let Some(name) = step.take() {
            let (api, mut line) = Params::parse(self.svars.get(name.trim())?)?;
            line.drop_prose();
            if said.len() >= STEPS || line.has("ValidTgts") {
                return None;
            }
            step = line.take("SubAbility");
            said.extend(if becomes_plotted(&api, &mut line) {
                vec!["Effect::Plot { target: TargetSpec::EventObject }".to_string()]
            } else {
                let mut nothing_targeted = Chain::default();
                self.compile_event_object_step(
                    &api,
                    &mut line,
                    false,
                    false,
                    true,
                    &mut nothing_targeted,
                )?
            });
            if !line.exhausted() {
                return None;
            }
        }
        if said.is_empty() {
            return None;
        }
        let kind = self.body.filter_static("EXILED", &kind);
        *p = top;
        *sub = None;
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[Effect::ExileTop {{ who: {who}, \
             count: Amount::Fixed({count}) }}], then: &[Effect::ForEachRemembered {{ \
             filter: &{kind}, effects: &[{}] }}] }}",
            said.join(", ")
        )])
    }
}

/// "It becomes plotted", said of the card at hand.
fn becomes_plotted(api: &str, line: &mut Params) -> bool {
    let is = api == "AlterAttribute"
        && line.peek("Defined") == Some("Remembered")
        && line.peek("Attributes") == Some("Plotted");
    if is {
        line.take("Defined");
        line.take("Attributes");
    }
    is
}
