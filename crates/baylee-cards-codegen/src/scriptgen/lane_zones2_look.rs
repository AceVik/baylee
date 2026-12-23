//! One look at the top of a library: who looks, who picks and how many, what
//! the cards picked may add up to, and where both halves go. The steps after
//! it speak of the cards picked.
use super::chains::LineFlags;
use super::lane_zones2::Aim;
#[allow(clippy::wildcard_imports)] // the reader's own vocabulary
use super::*;
use std::collections::BTreeSet;

/// A card picked enters tapped and attacking.
const ATTACKING: &str = "Effect::PutOntoBattlefieldAttacking { subject: \
                         DefinedObjects::Spec(TargetSpec::EventObject), \
                         owner_control: false, tapped: true }";

/// How many cards a look takes.
struct Picks {
    min: String,
    max: String,
    /// The number where it is counted as the ability resolves.
    counted: Option<String>,
}

impl Tx<'_> {
    /// A step the readers of single sentences do not know, by its parts.
    pub(super) fn zones2_general(
        &mut self,
        api: &str,
        p: &mut Params,
        aim: Aim<'_>,
    ) -> Option<Vec<String>> {
        match api {
            "Dig"
                if p.peek("DestinationZone") == Some("Exile")
                    && p.peek("ChangeNum") == Some("All") =>
            {
                self.zones2_exile_the_top(p, aim)
            }
            "Dig" => self.zones2_look(p, aim),
            "Discard" if aim.is_nobody() => self.zones2_may_discard_some(p).map(|one| vec![one]),
            "Draw" if aim.is_nobody() => Self::zones2_draws_one_shown(p),
            "Reveal" if aim.is_nobody() && p.has("AnyNumber") => self.zones2_reveals_any_number(p),
            "Reveal"
                if aim.is_nobody()
                    && self.zones2_prints(&["card in your hand", "card from your hand"]) =>
            {
                self.zones2_reveals_of_the_hand(p)
            }
            _ if Self::zones2_is_face_down(api, p) => self.zones2_face_down(api, p, aim),
            _ => None,
        }
    }

    /// The same for a step whose cards the next ones speak of.
    pub(super) fn zones2_remembering(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        aim: Aim<'_>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        if self.capture_scope.is_some() {
            return None;
        }
        let flag = Self::wave27c_capture_flag(api, p)?;
        let said = p.clone();
        p.take(flag);
        let first = self.zones2_general(api, p, aim)?;
        let flags = LineFlags {
            targets_here: aim.is_here(),
            targets_a_player: aim.is_here(),
            single_target: true,
            prior_target_used: !aim.is_here() && !chain.effects.is_empty(),
        };
        let scope = Self::compute_capture_scope(
            api,
            &said,
            chain.target.as_deref(),
            flags,
            chain,
            self.in_delayed,
        );
        let next = sub.take()?;
        let mut then = chain.clone();
        then.effects.clear();
        let mut seen = BTreeSet::new();
        let outer = self.capture_scope.replace(scope);
        let walked = self.wave27c_walk_capture_then(next.trim(), &mut then, &mut seen);
        self.capture_scope = outer;
        let (forgets, after) = walked?;
        // What an ability remembers and never forgets would still be there
        // the next time it resolves.
        if then.effects.is_empty()
            || (!forgets
                && ((!self.on_a_spell && !self.preceded_by_cleanup)
                    || self.wave27c_has_unvisited_remembered(&seen)))
        {
            return None;
        }
        let effects = std::mem::replace(&mut then.effects, chain.effects.clone());
        *chain = then;
        *sub = after;
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[{}], then: &[{}] }}",
            first.join(", "),
            effects.join(", ")
        )])
    }

    /// "Look at the top seven cards of your library. Put any number of
    /// nonland permanent cards with total mana value 4 or less from among
    /// them onto the battlefield. Put the rest on the bottom …"
    fn zones2_look(&mut self, p: &mut Params, aim: Aim<'_>) -> Option<Vec<String>> {
        let defined = p.take("Defined");
        let libraries = self.zones2_libraries(defined.as_deref(), aim)?;
        if !libraries.is_one() {
            return None;
        }
        let library = libraries.library();
        let mine = library == "PlayerRel::You";
        let count = self.zones2_amount(&p.take("DigNum")?)?;
        // The scripts mix these up; the card says one or the other.
        if !matches!(p.take("Reveal").as_deref(), None | Some("True" | "False")) {
            return None;
        }
        let shown = self.zones2_prints(&["reveal the top ", "reveals the top "]);
        if shown == self.zones2_prints(&["look at ", "looks at "]) {
            return None;
        }
        let (by, mut effects) = self.zones2_who_picks(p, aim, library, shown)?;
        let valid = p.take("ChangeValid").filter(|valid| valid != "Card");
        let filter = match &valid {
            None => "Filter::Any".to_string(),
            Some(valid) => {
                let expr = self.filter_expr_in_zone(valid, true)?;
                self.body.filter_static("DIG", &expr)
            }
        };
        let picks = self.zones2_picks(p)?;
        // A card of a stated kind may always be missed in secret (CR 701.23b
        // by analogy), which a counted number does not leave room for.
        if !shown
            && valid.is_some()
            && picks
                .counted
                .as_deref()
                .is_some_and(|n| n.starts_with("ChosenCount::Of"))
        {
            return None;
        }
        let total = if Self::zones2_has_a_total(p) {
            Some(self.zones2_total(p)?)
        } else {
            None
        };
        let (picked, if_picked) =
            self.zones2_pick_goes(p, &picks, mine, shown || valid.is_none())?;
        let rest = self.zones2_look_rest(p)?;
        if rest == "PeekRestDest::Hand" && !(mine && shown) {
            return None;
        }
        let Picks { min, max, counted } = picks;
        let look = format!(
            "Effect::PeekAndReveal {{ library: {library}, count: {count}, reveal_all: {shown}, \
             reveal_chosen: false, filter: &{filter}, min_pick: {min}, max_pick: {max}, \
             picked: {picked}, rest: {rest}, if_picked: &[{if_picked}] }}"
        );
        effects.push(
            if by == "PlayerRel::You" && counted.is_none() && total.is_none() {
                look
            } else {
                let count = counted.map_or_else(|| "None".to_string(), |n| format!("Some({n})"));
                let most = total.map_or_else(
                    || "None".to_string(),
                    |most| format!("Some({most})"),
                );
                format!(
                    "Effect::ChooseWith {{ by: {by}, count: {count}, most: {most}, effect: &{look} }}"
                )
            },
        );
        Some(effects)
    }

    /// The player who picks, and what is done first to find them.
    fn zones2_who_picks(
        &self,
        p: &mut Params,
        aim: Aim<'_>,
        library: &'static str,
        shown: bool,
    ) -> Option<(&'static str, Vec<String>)> {
        match p.take("Choser").as_deref() {
            None => Some(("PlayerRel::You", Vec::new())),
            Some("Opponent" | "Player.Opponent")
                if aim.is_nobody()
                    && shown
                    && self.zones2_prints(&["an opponent "])
                    && matches!(p.take("SetChosenPlayer").as_deref(), None | Some("True")) =>
            {
                Some((
                    "PlayerRel::Chosen",
                    vec!["Effect::ChoosePlayerFrom { among: PlayerRel::EachOpponent }".to_string()],
                ))
            }
            Some("Targeted") if library == "PlayerRel::Chosen" => Some((library, Vec::new())),
            _ => None,
        }
    }

    /// Where a card picked goes, and what is done to it there.
    fn zones2_pick_goes(
        &self,
        p: &mut Params,
        picks: &Picks,
        mine: bool,
        may_go_to_hand: bool,
    ) -> Option<(String, &'static str)> {
        let zone = p.take("DestinationZone");
        let place = p.take("LibraryPosition");
        let picked = match (zone.as_deref(), place.as_deref()) {
            (Some("Battlefield"), None | Some("-1")) if mine => {
                let tapped = Self::zones2_flag(p, "Tapped")?;
                if Self::zones2_flag(p, "Attacking")? {
                    let attack = self
                        .trigger_mode
                        .as_deref()
                        .is_some_and(|mode| mode.starts_with("Attack"));
                    let printed =
                        self.zones2_prints(&["onto the battlefield tapped and attacking"]);
                    return (attack && tapped && picks.max == "1" && printed)
                        .then(|| ("PeekPickDest::StayOnTop".to_string(), ATTACKING));
                }
                format!("PeekPickDest::Battlefield {{ tapped: {tapped} }}")
            }
            (Some("Exile"), None | Some("-1")) => "PeekPickDest::Exile".to_string(),
            (Some("Graveyard"), None) => "PeekPickDest::Graveyard".to_string(),
            (Some("Library"), Some("0")) => "PeekPickDest::TopOfLibrary".to_string(),
            // A card of a kind goes to the hand in the open; the readers of
            // single sentences know that one.
            (None | Some("Hand"), None) if mine && may_go_to_hand => {
                "PeekPickDest::Hand".to_string()
            }
            _ => return None,
        };
        Some((picked, ""))
    }

    fn zones2_flag(p: &mut Params, key: &str) -> Option<bool> {
        match p.take(key).as_deref() {
            None | Some("False") => Some(false),
            Some("True") => Some(true),
            Some(_) => None,
        }
    }

    /// How many are picked, and whether the card leaves it open.
    fn zones2_picks(&mut self, p: &mut Params) -> Option<Picks> {
        let optional = Self::zones2_flag(p, "Optional")?;
        let raw = p.take("ChangeNum");
        let raw = raw.as_deref().unwrap_or("1").trim();
        let open = optional || raw == "Any";
        if open != self.zones2_prints(&["you may ", "up to ", "any number of "]) {
            return None;
        }
        let picks = |min: u8, max: String, counted| Picks {
            min: min.to_string(),
            max,
            counted,
        };
        Some(match raw {
            "All" => return None,
            "Any" => picks(0, "u8::MAX".to_string(), None),
            raw => {
                if let Some(n) = self.plain_num(raw) {
                    let n = u8::try_from(n).ok().filter(|n| *n > 0)?;
                    picks(if optional { 0 } else { n }, n.to_string(), None)
                } else {
                    let n = self.amount_or_count_ext(raw)?;
                    let kind = if optional { "UpTo" } else { "Of" };
                    picks(
                        0,
                        "u8::MAX".to_string(),
                        Some(format!("ChosenCount::{kind}({n})")),
                    )
                }
            }
        })
    }

    /// Where the cards go that were not picked.
    fn zones2_look_rest(&self, p: &mut Params) -> Option<&'static str> {
        let zone = p.take("DestinationZone2");
        let place = p.take("LibraryPosition2");
        let random = Self::zones2_flag(p, "RestRandomOrder")?;
        let kept = Self::zones2_flag(p, "SkipReorder")?;
        let any_order = self.zones2_prints(&["in any order"]);
        let random_order = self.zones2_prints(&["in a random order"]);
        let below = self.zones2_prints(&["on the bottom"]);
        Some(match (zone.as_deref(), place.as_deref()) {
            (None | Some("Library"), None | Some("-1")) if !kept && below => {
                if random && random_order && !any_order {
                    "PeekRestDest::BottomOfLibrary { random: true }"
                } else if !random && !random_order {
                    "PeekRestDest::BottomOfLibrary { random: false }"
                } else {
                    return None;
                }
            }
            (None | Some("Library"), Some("0")) if !random && any_order && !kept && !below => {
                "PeekRestDest::TopAnyOrder"
            }
            (Some("Graveyard"), None) if !random => "PeekRestDest::Graveyard",
            (Some("Hand"), None) if !random => "PeekRestDest::Hand",
            (Some("Exile"), None) if !random => "PeekRestDest::Exile",
            _ => return None,
        })
    }
}
