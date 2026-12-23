//! Cards kept in exile that may be played only while something is so
//! (Gandalf, Goblins' Bane // Flameshape), and permanents found in a library
//! that go to one opponent each (Dack Fayden, Helping Hand). Written by the
//! lane "mixed2" (`lane_mixed2_kept.rs`), of which this is the part release
//! 0.5.0 needs.

use super::lane_zones::captured;
use super::{Params, Tx};

/// "Of those permanents": each, one at a time.
fn each(effect: &str) -> String {
    format!("Effect::ForEachRemembered {{ filter: &Filter::Any, effects: &[{effect}] }}")
}

impl Tx<'_> {
    /// The step the chain goes on with, and in `sub` the one after it.
    fn zones2_next(&self, sub: &mut Option<String>) -> Option<(String, Params)> {
        let (api, mut step) = self.named_step(sub.take().as_deref())?;
        *sub = step.take("SubAbility");
        Some((api, step))
    }

    /// The step that forgets what the ability remembered.
    fn zones2_forgets(&self, sub: &mut Option<String>) -> Option<()> {
        let (api, mut last) = self.zones2_next(sub)?;
        if api != "Cleanup" || last.take("ClearRemembered").as_deref() != Some("True") {
            return None;
        }
        last.take("ClearImprinted");
        last.exhausted().then_some(())
    }

    /// "Look at the top two cards of your library and exile them face down. For
    /// as long as they remain exiled, you may play them if you control a
    /// Wizard."
    pub(super) fn zones2_kept_playable_while(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if p.take("ExileFaceDown").as_deref() != Some("True")
            || p.take("WithMayLook").as_deref() != Some("True")
            || !self.zones2_prints(&["face down"])
            || p.take("DestinationZone").as_deref() != Some("Exile")
            || !matches!(p.take("Defined").as_deref(), None | Some("You"))
            || p.take("ChangeNum").as_deref() != Some("All")
            || p.take("RememberChanged").as_deref() != Some("True")
        {
            return None;
        }
        let count = p.take("DigNum")?;
        let count = self.amount_or_count_ext(&count)?;
        let (api, mut said) = self.zones2_next(sub)?;
        if api != "Effect"
            || !matches!(
                said.take("RememberObjects").as_deref(),
                Some("Remembered" | "RememberedCard")
            )
            || said.take("ForgetOnMoved").as_deref() != Some("Exile")
            || said.take("Duration").as_deref() != Some("Permanent")
        {
            return None;
        }
        let name = said.take("StaticAbilities")?;
        let permission = self.zones2_kept_permission(name.trim())?;
        if !said.exhausted() {
            return None;
        }
        self.zones2_forgets(sub)?;
        Some(vec![format!(
            "Effect::ExileTopFaceDown {{ who: PlayerRel::You, count: {count}, \
             permission: {permission} }}"
        )])
    }

    /// The sentence itself. One without a condition is an older reader's.
    fn zones2_kept_permission(&mut self, name: &str) -> Option<String> {
        let (mode, mut said) = Params::parse(self.svars.get(name)?)?;
        said.drop_prose();
        if mode != "Continuous"
            || said.take("MayPlay").as_deref() != Some("True")
            || said.take("AffectedZone").as_deref() != Some("Exile")
            || said.take("Affected").as_deref() != Some("Card.IsRemembered")
        {
            return None;
        }
        let what = if self.zones_only_casts() {
            "cast"
        } else {
            "play"
        };
        let condition = if let Some(var) = said.take("CheckSVar") {
            let least = said
                .take("SVarCompare")
                .unwrap_or_else(|| "GE1".to_string());
            self.svar_condition_clause(&var, &least)?
        } else {
            let valid = said.take("IsPresent")?;
            self.present_clause(&mut said, &valid)?
        };
        said.exhausted()
            .then(|| format!("ExilePermission::{what}(PlayWindow::WhileExiledIf(&{condition}))"))
    }

    /// "Reveal cards until you reveal X creature cards. Put those onto the
    /// battlefield, then shuffle. They're goaded for the rest of the game. For
    /// each of those permanents, choose a different opponent. Each opponent
    /// gains control of the permanent for which they were chosen."
    pub(super) fn zones2_found_for_each_opponent(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        p.take("ImprintFound");
        p.take("ValidDescription");
        if p.take("RevealedDestination").as_deref() != Some("Library")
            || p.take("RevealedLibraryPosition").as_deref() != Some("-1")
            || p.take("FoundDestination").as_deref() != Some("Battlefield")
            || p.take("Shuffle").as_deref() != Some("True")
            || !matches!(p.take("Defined").as_deref(), None | Some("You"))
        {
            return None;
        }
        let kind = p.take("Valid")?;
        // Your library holds the cards you own and no others.
        let kind = Self::strip_filter_attr(&kind, "YouOwn").unwrap_or(kind);
        let filter = self.filter_expr_in_zone(&kind, true)?;
        let count = p.take("Amount").unwrap_or_else(|| "1".to_string());
        let count = self.amount_or_count_ext(&count)?;
        let mut then = Vec::new();
        let (mut api, mut step) = self.zones2_next(sub)?;
        if api == "Goad" {
            if step.take("Defined").as_deref() != Some("Imprinted")
                || step.take("Duration").as_deref() != Some("Permanent")
                || !step.exhausted()
            {
                return None;
            }
            then.push(each(
                "Effect::ModifyEvent { modifier: Modifier::Goaded, duration: Duration::Indefinitely }",
            ));
            (api, step) = self.zones2_next(sub)?;
        }
        if api != "RepeatEach" || step.take("RepeatCards").as_deref() != Some("Card.IsImprinted") {
            return None;
        }
        let mut one = step.take("RepeatSubAbility");
        let (api, mut asks) = self.zones2_next(&mut one)?;
        if !step.exhausted()
            || api != "ChoosePlayer"
            || !matches!(asks.take("Defined").as_deref(), None | Some("You"))
            || asks.take("Choices").as_deref() != Some("Opponent.!IsRemembered")
            || asks.take("RememberChosen").as_deref() != Some("True")
            || !asks.exhausted()
        {
            return None;
        }
        let (api, mut gives) = self.zones2_next(&mut one)?;
        if api != "GainControl"
            || gives.take("Defined").as_deref() != Some("Remembered")
            || gives.take("NewController").as_deref() != Some("ChosenPlayer")
            || !gives.exhausted()
            || one.is_some()
        {
            return None;
        }
        then.push(each(
            "Effect::ChoosePlayerEx { chooser: PlayerRel::You, \
             filter: PlayerFilter::NotYetRemembered(PlayerRel::EachOpponent), random: false, \
             remember: true, if_none: &[], then: &[Effect::GainControlAll { \
             filter: &Filter::Reference, to: PlayerRel::Chosen }] }",
        ));
        self.zones2_forgets(sub)?;
        Some(vec![captured(
            &format!(
                "Effect::RevealUntilThen {{ library: PlayerRel::You, filter: &{filter}, \
                 count: {count}, max_revealed: None, exile_while_revealing: false, \
                 found: RevealUntilFound::Battlefield {{ tapped: false, under_your_control: true }}, \
                 rest: RevealUntilRest::ShuffleIntoLibrary, then: &[] }}"
            ),
            &then.join(", "),
        )])
    }
}
