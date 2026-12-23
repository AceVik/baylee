//! Lines a rule knows step by step. A rule writes the steps down as the
//! scripts have them and gets back what stood in the places it left open.
use super::lane_zones2::Aim;
use super::{Chain, Params, Tx};

/// One step: its api, then what each parameter says. `*` takes whatever
/// stands there, a key with `?` in front may be missing.
pub(super) type Step<'s> = (&'s str, &'s [(&'s str, &'s str)]);

/// A rule for one sentence: the line, what comes after it, whom it targets
/// and the chain it stands in.
pub(super) type Rule<'a> =
    fn(&mut Tx<'a>, &mut Params, &mut Option<String>, Aim<'_>, &mut Chain) -> Option<Vec<String>>;

impl<'a> Tx<'a> {
    /// The first of `rules` that knows the sentence. One that gives up
    /// leaves nothing behind.
    pub(super) fn zones2_first_of(
        &mut self,
        rules: &[Rule<'a>],
        p: &mut Params,
        sub: &mut Option<String>,
        aim: Aim<'_>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let statics = self.body.statics.len();
        for rule in rules {
            let (mut line, mut next, mut own) = (p.clone(), sub.clone(), chain.clone());
            if let Some(effects) = rule(self, &mut line, &mut next, aim, &mut own)
                && (line.exhausted() || Self::only_condition_keys_left(&line))
            {
                (*p, *sub, *chain) = (line, next, own);
                return Some(effects);
            }
            self.body.statics.truncate(statics);
        }
        None
    }
}

impl Tx<'_> {
    /// What `p` says in the places `wanted` leaves open, if it says all the
    /// rest and nothing else. A missing `?` key gives an empty string.
    pub(super) fn zones2_says(p: &mut Params, wanted: &[(&str, &str)]) -> Option<Vec<String>> {
        // Words for a player beside the parameter they describe, and a hint
        // for the reference's own AI.
        for (label, named) in [
            ("NumCardsDesc", "NumCards"),
            ("ValidDescription", "Valid"),
            ("ChangeTypeDesc", "ChangeType"),
            ("ChoiceTitle", "Choices"),
            ("IsCurse", "ValidTgts"),
            ("IsCurse", "Valid"),
        ] {
            p.claim_label(label, named);
        }
        let mut caught = Vec::new();
        for (key, value) in wanted {
            let (key, optional) = key
                .strip_prefix('?')
                .map_or((*key, false), |key| (key, true));
            match (p.take(key), *value) {
                (Some(said), "*") => caught.push(said),
                (None, "*") if optional => caught.push(String::new()),
                (Some(said), value) if said == value => {}
                (None, _) if optional => {}
                _ => return None,
            }
        }
        p.exhausted().then_some(caught)
    }

    /// The steps from `sub` on, if they are `steps`. `sub` is then what
    /// comes after them; a cleanup that only forgets is passed over.
    pub(super) fn zones2_goes_on(
        &self,
        sub: &mut Option<String>,
        steps: &[Step<'_>],
    ) -> Option<Vec<String>> {
        let mut caught = Vec::new();
        for (api, wanted) in steps {
            let (said, mut p) = self.named_step(sub.take().as_deref())?;
            *sub = p.take("SubAbility");
            if said != *api {
                return None;
            }
            caught.extend(Self::zones2_says(&mut p, wanted)?);
        }
        self.zones2_forgotten(sub);
        Some(caught)
    }

    /// Passes over a cleanup that only forgets.
    pub(super) fn zones2_forgotten(&self, sub: &mut Option<String>) {
        if let Some((api, mut p)) = self.named_step(sub.as_deref())
            && api == "Cleanup"
        {
            let next = p.take("SubAbility");
            if p.entries
                .iter()
                .all(|(key, value)| key.starts_with("Clear") && value == "True")
            {
                *sub = next;
            }
        }
    }

    /// What the reader makes of `spec` by itself, on top of the targets
    /// `chain` has: the effects, and `chain` with the targets it adds.
    pub(super) fn zones2_apart(&mut self, spec: &str, chain: &mut Chain) -> Option<Vec<String>> {
        let mut own = chain.clone();
        own.effects.clear();
        self.chain(spec, &mut own)?;
        let effects = std::mem::replace(&mut own.effects, chain.effects.clone());
        *chain = own;
        (!effects.is_empty()).then_some(effects)
    }

    /// The token a `Token` step makes and how many it says: whose they are
    /// is the caller's to read first.
    pub(super) fn zones2_plain_token(&mut self, step: &mut Params) -> Option<(String, String)> {
        let raw = step.take("TokenAmount").unwrap_or_else(|| "1".to_string());
        let stem = step.take("TokenScript")?;
        let [token] = <[String; 1]>::try_from(self.resolve_fixed_token_list(&stem)?).ok()?;
        step.exhausted().then_some((token, raw))
    }

    /// Whether the number called `name` is `said`.
    pub(super) fn zones2_number_is(&self, name: &str, said: &[&str]) -> bool {
        let name = name.trim().trim_start_matches('+');
        said.contains(&self.svars.get(name).map_or(name, |text| text.trim()))
    }

    /// Takes the player a step targets, where nothing is targeted yet.
    pub(super) fn zones2_targets_a_player(
        &mut self,
        api: &str,
        p: &mut Params,
        chain: &mut Chain,
    ) -> Option<()> {
        if chain.target.is_some()
            || p.has("TargetMin")
            || p.has("TargetMax")
            || !matches!(p.peek("ValidTgts"), Some("Opponent" | "Player"))
        {
            return None;
        }
        p.claim_label("ValidTgtsDesc", "ValidTgts");
        let valid = p.take("ValidTgts")?;
        self.chain_target(api, p, &valid, chain, None)
    }
}
