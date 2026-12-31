//! "For each permanent destroyed this way, its controller …": what follows an
//! instruction that remembers what it did (lane "faults").

use super::wave27c::CaptureScope;
use super::{Params, Tx};

impl Tx<'_> {
    /// One follow-up step inside a capture, with the step after it.
    pub(super) fn lane_faults_captured_step(
        &mut self,
        api: &str,
        p: &Params,
    ) -> Option<(Vec<String>, Option<String>)> {
        if api != "RepeatEach" {
            return None;
        }
        let mut p = p.clone();
        let next = p.take("SubAbility");
        if p.take("ChangeZoneTable").is_some_and(|v| v != "True") {
            return None;
        }
        let body = self
            .svars
            .get(p.take("RepeatSubAbility")?.trim())
            .cloned()?;
        let (inner, mut each) = Params::parse(&body)?;
        each.drop_prose();
        if p.take("RepeatPlayers").as_deref() == Some("Player") {
            let effect = self.each_players_share(&inner, &mut each)?;
            return p.exhausted().then_some((vec![effect], next));
        }
        let cards = p.take("DefinedCards")?;
        let kind = cards.strip_prefix("DirectRemembered")?;
        // Forgetting them makes room for the players who searched, whom the
        // shuffle behind the loop reads. After any other loop, a later step
        // that counts them would find none.
        let forgets = match p.take("ClearRemembered").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        if p.take("UseImprinted").as_deref() != Some("True") || !p.exhausted() {
            return None;
        }
        let filter = match kind.strip_prefix('.') {
            Some(kind) => {
                let expr = self.filter_expr(kind)?;
                format!("&{}", self.body.filter_static("CAPTURED", &expr))
            }
            None if kind.is_empty() => "&Filter::Any".to_string(),
            None => return None,
        };
        let (effect, shuffles) = match inner.as_str() {
            "Token" => (self.its_controllers_token(&mut each)?, false),
            "ChangeZone" => (its_controllers_basic_land(&mut each)?, true),
            _ => return None,
        };
        if forgets && !shuffles {
            return None;
        }
        let next = if shuffles {
            self.after_their_shuffle(next?.trim())?
        } else {
            next
        };
        let mut effects = vec![format!(
            "Effect::ForEachRemembered {{ filter: {filter}, effects: &[{effect}] }}"
        )];
        if shuffles {
            effects.push("Effect::ShuffleSearched".to_string());
        }
        Some((effects, next))
    }

    /// "[Three] or more creatures attacked this turn" counts everybody's, "you
    /// attacked with [three] or more creatures this turn" only yours. The
    /// scripts count the same for both.
    pub(super) fn lane_faults_attackers(&self, least: impl std::fmt::Display) -> Option<String> {
        if self.zones_prints(&["creatures attacked this turn"]) {
            return Some(format!(
                "Condition::AmountAtLeast(Amount::CreaturesAttackedThisTurn {{ \
                 filter: &Filter::Any, controller: PlayerRel::EachPlayer }}, {least})"
            ));
        }
        // The script counts all attackers even when the printing names a
        // subtype. Never broaden a noun we cannot read to “creatures”.
        let oracle = self.oracle.to_ascii_lowercase();
        if let Some((_, attack)) = oracle.split_once("you attacked with ")
            && let Some((_, subject)) = attack.split_once(" or more ")
            && let Some((noun, _)) = subject.split_once(" this turn")
            && noun != "creatures"
        {
            let name =
                self.cats.creature.iter().find(|name| {
                    super::printed_creature::plural(&name.to_ascii_lowercase()) == noun
                })?;
            let subtype = self
                .cats
                .const_path_of(baylee_core::types::SubtypeKind::Creature, name)?;
            return Some(format!(
                "Condition::AmountAtLeast(Amount::CreaturesAttackedThisTurn {{ \
                 filter: &Filter::HasSubtype({subtype}), controller: PlayerRel::You }}, {least})"
            ));
        }
        Some(format!("Condition::AttackedWithAtLeast({least})"))
    }

    /// "Its controller creates a [token]": the turn's own player, who had it
    /// when it was destroyed. The controller of what the ability triggered on
    /// is somebody else.
    fn its_controllers_token(&mut self, p: &mut Params) -> Option<String> {
        if p.take("TokenOwner").as_deref() != Some("ImprintedController") {
            return None;
        }
        let amount = p.take("TokenAmount").map_or(Some(1), |n| n.parse().ok())?;
        let stem = p.take("TokenScript")?;
        if !p.exhausted() {
            return None;
        }
        let token = self.tokens?.body_fixed(&stem, self.cats)?.constant.clone();
        let amount: u32 = amount;
        Some(format!(
            "Effect::CreateTokensFor {{ player: PlayerRel::EventPlayer, \
             token: &generated_tokens::{token}, amount: Amount::Fixed({amount}) }}"
        ))
    }

    /// "Then each player who searched their library this way shuffles"
    /// (`Effect::ShuffleSearched`). The step after the shuffle goes on.
    #[allow(clippy::option_option)] // is it that step, and what follows it
    fn after_their_shuffle(&self, name: &str) -> Option<Option<String>> {
        let (api, mut p) = Params::parse(self.svars.get(name)?)?;
        p.drop_prose();
        let next = p.take("SubAbility");
        let theirs = p.take("Defined").as_deref() == Some("Player.IsRemembered");
        (api == "Shuffle" && theirs && p.exhausted()).then_some(next)
    }

    /// "Search your library for [count] [cards] and put them onto the
    /// battlefield": as many cards as what was just done counts.
    pub(super) fn lane_faults_counted_search(
        &mut self,
        p: &mut Params,
        count: &str,
    ) -> Option<String> {
        for (key, value) in [("Origin", "Library"), ("Destination", "Battlefield")] {
            if p.take(key).as_deref() != Some(value) {
                return None;
            }
        }
        p.take("ChangeTypeDesc");
        let find = match p.take("Tapped").as_deref() {
            None => "BATTLEFIELD",
            Some("True") => "BATTLEFIELD_TAPPED",
            Some(_) => return None,
        };
        let valid = p.take("ChangeType")?;
        let filter = self.filter_expr_in_zone(&valid, true)?;
        let filter = self.body.filter_static("SOUGHT", &filter);
        p.exhausted().then(|| {
            format!(
                "Effect::SearchLibraryFor {{ library: PlayerRel::You, receiver: PlayerRel::You, \
                 count: {count}, filter: &{filter}, find: &Find::{find}, optional: false }}"
            )
        })
    }

    /// "Each player loses life equal to the number of creatures they
    /// controlled that were destroyed this way."
    fn each_players_share(&self, api: &str, p: &mut Params) -> Option<String> {
        let destroyed = self
            .capture_scope
            .as_ref()
            .is_some_and(|scope: &CaptureScope| scope.destroyed);
        let theirs = p.take("Defined").as_deref() == Some("Player.IsRemembered");
        if api != "LoseLife" || !destroyed || !theirs {
            return None;
        }
        let amount = p.take("LifeAmount")?;
        let amount = self.svars.get(amount.trim())?.trim();
        (amount == "RememberedLKI$Valid Card.RememberedPlayerCtrl" && p.exhausted()).then(|| {
            "Effect::LoseLife { amount: Amount::ThisWayBy { \
             what: ThisWay::Destroyed(&Filter::Any), who: PlayerRel::Recipient }, \
             target: PlayerRel::EachPlayer }"
                .to_string()
        })
    }
}

/// "Its controller may search their library for a basic land card, put it
/// onto the battlefield tapped", with one shuffle after all of them.
fn its_controllers_basic_land(p: &mut Params) -> Option<String> {
    for (key, value) in [
        ("Origin", "Library"),
        ("Destination", "Battlefield"),
        ("ChangeType", "Land.Basic"),
        ("Tapped", "True"),
        ("RememberSearcher", "True"),
        ("DefinedPlayer", "ImprintedController"),
        ("Chooser", "ImprintedController"),
        ("NoShuffle", "True"),
        ("Optional", "True"),
    ] {
        if p.take(key).as_deref() != Some(value) {
            return None;
        }
    }
    p.take("ChangeTypeDesc");
    p.exhausted().then(|| {
        "Effect::OptionalBasicLandSearchFor { player: PlayerRel::EventPlayer }".to_string()
    })
}
