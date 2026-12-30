//! Wave 29 Codegen Lane 3 (`wave29_zones`): orthogonal rules for
//! `ChangeZone` / `ChangeZoneAll` / `Dig` / `Mill` / `TwoPiles` / zone triggers.

use super::chains::LineFlags;
use super::{Chain, Params, Tx};

impl Tx<'_> {
    // =========================================================================
    // 1. Spell self-shuffle into owner's library (`Origin$ Stack`, `Defined$ Parent`)
    // =========================================================================

    /// Lower a resolving spell's self-shuffle into its owner's library
    /// (`Origin$ Stack | Destination$ Library | Shuffle$ True | Defined$ Parent`)
    /// to `Effect::PutSourceOnTopOfLibrary` followed by
    /// `Effect::ShuffleLibrary { who: PlayerRel::OwnerOfSource }` (`CR 701.20e`,
    /// `CR 903.9b`).
    pub(super) fn wave29_zones_shuffle_self_from_stack(
        &mut self,
        p: &mut Params,
    ) -> Option<Vec<String>> {
        if !self.on_a_spell
            || p.peek("Origin") != Some("Stack")
            || p.peek("Destination") != Some("Library")
            || p.peek("Shuffle") != Some("True")
            || p.peek("Defined") != Some("Parent")
            || p.has("LibraryPosition")
            || p.has("ValidTgts")
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("Shuffle");
        probe.take("Defined");
        if !probe.exhausted() {
            return None;
        }
        *p = probe;
        Some(vec![
            "Effect::PutSourceOnTopOfLibrary".to_string(),
            "Effect::ShuffleLibrary { who: PlayerRel::OwnerOfSource }".to_string(),
        ])
    }

    // =========================================================================
    // 3. `ChangeZoneAll` orthogonal rules
    // =========================================================================

    pub(super) fn wave29_zones_change_zone_all(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_a_player: bool,
        prior_target_used: bool,
    ) -> Option<Vec<String>> {
        if let Some(effs) =
            self.wave29_zones_cza_linked_hand_exile_self(p, targets_a_player, prior_target_used)
        {
            return Some(effs);
        }
        self.wave29_zones_cza_top_graveyard(p, target, targets_a_player, prior_target_used)
    }

    /// Untargeted linked hand-exile on a permanent (`Origin$ Hand | Destination$ Exile |
    /// RememberChanged$ True | ChangeType$ Card.YouCtrl|Card.YouOwn`) paired with
    /// an LTB `Defined$ Remembered` return trigger.
    fn wave29_zones_cza_linked_hand_exile_self(
        &mut self,
        p: &mut Params,
        targets_a_player: bool,
        prior_target_used: bool,
    ) -> Option<Vec<String>> {
        if self.on_a_spell
            || targets_a_player
            || prior_target_used
            || p.peek("Origin") != Some("Hand")
            || p.peek("Destination") != Some("Exile")
            || p.peek("RememberChanged") != Some("True")
            || p.has("ExileFaceDown")
            || p.has("Duration")
            || !self.wave28_zones_has_linked_remembered_return_pair()
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("RememberChanged");
        probe.take("IsCurse");
        if !matches!(probe.take("Defined").as_deref(), None | Some("You"))
            || !matches!(
                probe.take("ChangeType").as_deref(),
                Some("Card.YouCtrl" | "Card.YouOwn")
            )
            || !Self::wave29_zones_only_condition_keys_left(&probe)
        {
            return None;
        }
        *p = probe;
        Some(vec![
            "Effect::ChooseCardEx { chooser: PlayerRel::You, \
             zone: ChooseZone::Hand(PlayerRel::You), filter: &Filter::Any, min: 0, \
             max: Amount::Fixed(0), reveal_chosen: false, movement: ChooseMove::None, \
             not_chosen_movement: ChooseMove::ExileLinked, then: &[], for_unchosen: &[] }"
                .to_string(),
        ])
    }

    /// Ordered-graveyard top card movement (`TopGraveyard` / `TopGraveyardCreature`,
    /// `CR 404.2`) from your graveyard to bottom of library or battlefield.
    #[allow(clippy::unused_self)]
    fn wave29_zones_cza_top_graveyard(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_a_player: bool,
        prior_target_used: bool,
    ) -> Option<Vec<String>> {
        let _ = prior_target_used;
        if targets_a_player
            || target.is_some_and(|t| t != "TargetSpec::AnyPlayer")
            || p.peek("Origin") != Some("Graveyard")
            || p.has("Shuffle")
            || p.has("RememberChanged")
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Origin");
        let dest = probe.take("Destination")?;
        let change_type = probe.take("ChangeType")?;
        probe.take("Hidden");
        probe.take("Mandatory");
        if let Some(num) = probe.take("ChangeNum")
            && num != "1"
        {
            return None;
        }
        if !matches!(probe.take("Defined").as_deref(), None | Some("You")) {
            return None;
        }
        let (filter_ref, move_eff) = match (dest.as_str(), change_type.as_str()) {
            ("Library", "Card.TopGraveyard+YouOwn" | "Card.YouOwn+TopGraveyard")
                if probe.take("LibraryPosition").as_deref() == Some("-1") =>
            {
                (
                    "&Filter::Any",
                    "Effect::PutOnBottomOfLibraryFromGraveyard { \
                 target: TargetSpec::CardInGraveyard(&Filter::Any, PlayerRel::You) }",
                )
            }
            (
                "Battlefield",
                "Creature.YouOwn+TopGraveyardCreature"
                | "Creature.TopGraveyardCreature+YouOwn"
                | "Card.Creature+YouOwn+TopGraveyardCreature",
            ) if !probe.has("Tapped") && !probe.has("GainControl") => (
                "&Filter::CREATURE",
                "Effect::GraveyardToBattlefield { \
                 target: TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You), \
                 owner_control: false, counters: None }",
            ),
            _ => return None,
        };
        if !Self::wave29_zones_only_condition_keys_left(&probe) {
            return None;
        }
        *p = probe;
        Some(vec![
            format!("Effect::TopOfYourGraveyard {{ filter: {filter_ref} }}"),
            move_eff.to_string(),
        ])
    }

    // =========================================================================
    // 4. `ChangeZone` with no target nor `Defined$` (`TopGraveyard`)
    // =========================================================================

    #[allow(clippy::unused_self)]
    pub(super) fn wave29_zones_change_zone_no_target(
        &mut self,
        p: &mut Params,
        origin: &str,
        destination: &str,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        if targets_here
            || target != Some("TargetSpec::AnyPlayer")
            || origin != "Graveyard"
            || p.has("Shuffle")
            || p.has("RememberChanged")
        {
            return None;
        }
        let mut probe = p.clone();
        let change_type = probe.take("ChangeType")?;
        probe.take("Hidden");
        probe.take("Mandatory");
        if let Some(num) = probe.take("ChangeNum")
            && num != "1"
        {
            return None;
        }
        let (filter_ref, move_eff) = match (destination, change_type.as_str()) {
            ("Library", "Card.TopGraveyard+YouOwn" | "Card.YouOwn+TopGraveyard")
                if probe.take("LibraryPosition").as_deref() == Some("-1") =>
            {
                (
                    "&Filter::Any",
                    "Effect::PutOnBottomOfLibraryFromGraveyard { \
                 target: TargetSpec::CardInGraveyard(&Filter::Any, PlayerRel::You) }",
                )
            }
            (
                "Battlefield",
                "Creature.YouOwn+TopGraveyardCreature"
                | "Creature.TopGraveyardCreature+YouOwn"
                | "Card.Creature+YouOwn+TopGraveyardCreature",
            ) if !probe.has("Tapped") && !probe.has("GainControl") => (
                "&Filter::CREATURE",
                "Effect::GraveyardToBattlefield { \
                 target: TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You), \
                 owner_control: false, counters: None }",
            ),
            _ => return None,
        };
        if !Self::wave29_zones_only_condition_keys_left(&probe) {
            return None;
        }
        *p = probe;
        Some(vec![
            format!("Effect::TopOfYourGraveyard {{ filter: {filter_ref} }}"),
            move_eff.to_string(),
        ])
    }

    // =========================================================================
    // 5. Standalone `TwoPiles` in your graveyard (`Effect::SeparateIntoTwoPiles`)
    // =========================================================================

    pub(super) fn wave29_zones_two_piles(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        if targets_here
            || target.is_some()
            || !matches!(p.peek("Defined"), None | Some("You"))
            || p.peek("Zone") != Some("Graveyard")
            || p.has("FaceDown")
            || p.has("RememberChosen")
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Defined");
        probe.take("Zone");
        let separator = match probe.take("Separator").as_deref() {
            Some("You") => "PlayerRel::You",
            Some("Opponent") => "PlayerRel::Opponent",
            _ => return None,
        };
        let pile_chooser = match probe.take("Chooser").as_deref() {
            Some("You") => "PlayerRel::You",
            Some("Opponent") => "PlayerRel::Opponent",
            _ => return None,
        };
        let valid = probe.take("ValidCards")?;
        let chosen_svar = probe.take("ChosenPile")?;
        let unchosen_svar = probe.take("UnchosenPile")?;
        if !probe.exhausted() {
            return None;
        }
        let chosen_move = self.wave29_zones_graveyard_pile_move(&chosen_svar)?;
        let unchosen_move = self.wave29_zones_graveyard_pile_move(&unchosen_svar)?;
        let filter_expr = self.filter_expr_in_zone(&valid, true)?;
        let filter_ref = if filter_expr == "Filter::Any" {
            "&Filter::Any".to_string()
        } else {
            format!("&{}", self.body.filter_static("TWO_PILES", &filter_expr))
        };
        *p = probe;
        Some(vec![format!(
            "Effect::SeparateIntoTwoPiles {{ \
             separator: {separator}, \
             pile_chooser: {pile_chooser}, \
             zone: ZoneSel::GraveyardYou, \
             filter: {filter_ref}, \
             only_found: false, \
             chosen_pile: &[Effect::ChooseCardEx {{ chooser: PlayerRel::You, \
             zone: ChooseZone::Found, filter: &Filter::Any, min: 0, max: Amount::Fixed(0), \
             reveal_chosen: false, movement: ChooseMove::None, \
             not_chosen_movement: {chosen_move}, then: &[], for_unchosen: &[] }}], \
             unchosen_pile: &[Effect::ChooseCardEx {{ chooser: PlayerRel::You, \
             zone: ChooseZone::Found, filter: &Filter::Any, min: 0, max: Amount::Fixed(0), \
             reveal_chosen: false, movement: ChooseMove::None, \
             not_chosen_movement: {unchosen_move}, then: &[], for_unchosen: &[] }}] }}"
        )])
    }

    fn wave29_zones_graveyard_pile_move(&self, svar: &str) -> Option<&'static str> {
        let body = self.svars.get(svar.trim())?;
        let (api, mut sp) = Params::parse(body)?;
        sp.drop_prose();
        if api != "ChangeZone"
            || sp.take("Defined").as_deref() != Some("Remembered")
            || sp.take("Origin").as_deref() != Some("Graveyard")
            || sp.has("SubAbility")
        {
            return None;
        }
        let dest = sp.take("Destination")?;
        let mv = match dest.as_str() {
            "Exile" => "ChooseMove::Exile",
            "Hand" => "ChooseMove::Hand",
            "Battlefield" => match sp.take("Tapped").as_deref() {
                None | Some("False") => "ChooseMove::Battlefield { tapped: false }",
                Some("True") => "ChooseMove::Battlefield { tapped: true }",
                Some(_) => return None,
            },
            "Library" => match sp.take("LibraryPosition").as_deref() {
                None | Some("0") => "ChooseMove::TopOfLibrary",
                Some("-1") => "ChooseMove::BottomOfLibrary",
                Some(_) => return None,
            },
            _ => return None,
        };
        if !sp.exhausted() {
            return None;
        }
        Some(mv)
    }

    // =========================================================================
    // 6. Chained zone / dig / mill / RememberChanged / RememberLKI rules
    // =========================================================================

    #[allow(clippy::too_many_arguments)]
    pub(super) fn wave29_zones_remembered_chain(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        targets_here: bool,
        single_target: bool,
        flags: LineFlags,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        if let Some(effs) = self.wave29_zones_search_opponent_splits(api, p, sub, targets_here) {
            return Some(effs);
        }
        if let Some(effs) =
            self.wave29_zones_exile_targets_create_tokens(api, p, sub, target, targets_here)
        {
            return Some(effs);
        }
        if let Some(effs) = self.wave29_zones_expressive_iteration(api, p, sub, targets_here) {
            return Some(effs);
        }
        if let Some(effs) =
            self.wave29_zones_top_graveyard_reanimate_haste_exile(api, p, sub, targets_here)
        {
            return Some(effs);
        }
        if let Some(effs) = self.wave29_zones_reanimate_haste_at_eot(
            api,
            p,
            sub,
            target,
            targets_here,
            single_target,
        ) {
            return Some(effs);
        }
        if let Some(effs) = self.wave29_zones_revealed_dig_pick(api, p, sub, targets_here, chain) {
            return Some(effs);
        }
        if let Some(effs) =
            self.wave29_zones_dig_skip_reorder_or_chains(api, p, sub, targets_here, flags)
        {
            return Some(effs);
        }
        if let Some(effs) = self.wave29_zones_plot_from_hand_chain(api, p, sub, targets_here) {
            return Some(effs);
        }
        if let Some(effs) =
            self.wave29_zones_hand_exile_remember_chains(api, p, sub, target, targets_here)
        {
            return Some(effs);
        }
        if let Some(effs) =
            self.wave29_zones_dig_imprint_exile_play(api, p, sub, target, targets_here, flags)
        {
            return Some(effs);
        }
        if let Some(effs) =
            self.wave29_zones_mill_remember_count_or_branches(api, p, sub, target, flags)
        {
            return Some(effs);
        }
        if let Some(effs) = self.wave29_zones_cza_exile_count_tokens(api, p, sub, target, flags) {
            return Some(effs);
        }
        self.wave29_zones_dig_exile_this_way_counts(api, p, sub, targets_here)
    }

    /// Search library for up to N distinct-name cards matching `filter`,
    /// opponent chooses K for graveyard, rest to hand, then shuffle
    /// (`Effect::SearchOpponentSplits`).
    pub(super) fn wave29_zones_search_opponent_splits(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        if api != "ChangeZone"
            || targets_here
            || p.peek("Origin") != Some("Library")
            || p.peek("Destination") != Some("Library")
            || p.peek("DifferentNames") != Some("True")
            || p.peek("Reveal") != Some("True")
            || p.peek("Shuffle") != Some("False")
            || p.peek("RememberChanged") != Some("True")
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("DifferentNames");
        probe.take("Reveal");
        probe.take("Shuffle");
        probe.take("RememberChanged");
        probe.take("Hidden");
        if !matches!(probe.take("DefinedPlayer").as_deref(), None | Some("You")) {
            return None;
        }
        let change_type = probe.take("ChangeType")?;
        let up_to: u8 = probe.take("ChangeNum")?.parse().ok()?;
        if up_to == 0 || !probe.exhausted() {
            return None;
        }

        let s1_name = sub.as_deref()?.trim().to_string();
        let s1_body = self.svars.get(&s1_name)?.clone();
        let (a1, mut p1) = Params::parse(&s1_body)?;
        p1.drop_prose();
        if a1 != "ChangeZone"
            || p1.take("Origin").as_deref() != Some("Library")
            || p1.take("Destination").as_deref() != Some("Graveyard")
            || p1.take("ChangeType").as_deref() != Some("Card.IsRemembered")
            || p1.take("Chooser").as_deref() != Some("Opponent")
            || p1.take("Mandatory").as_deref() != Some("True")
            || !matches!(p1.take("ForgetChanged").as_deref(), None | Some("True"))
            || !matches!(p1.take("Shuffle").as_deref(), None | Some("False"))
        {
            return None;
        }
        p1.take("NoLooking");
        p1.take("Hidden");
        p1.take("SelectPrompt");
        let chosen: u8 = p1.take("ChangeNum")?.parse().ok()?;
        let s2_name = p1.take("SubAbility")?;
        if chosen == 0 || chosen >= up_to || !p1.exhausted() {
            return None;
        }

        let s2_body = self.svars.get(s2_name.trim())?.clone();
        let (a2, mut p2) = Params::parse(&s2_body)?;
        p2.drop_prose();
        if a2 != "ChangeZone"
            || p2.take("Origin").as_deref() != Some("Library")
            || p2.take("Destination").as_deref() != Some("Hand")
            || p2.take("ChangeType").as_deref() != Some("Card.IsRemembered")
            || p2.take("Mandatory").as_deref() != Some("True")
        {
            return None;
        }
        p2.take("NoLooking");
        p2.take("Hidden");
        p2.take("ForgetChanged");
        let rest_num: u8 = p2.take("ChangeNum")?.parse().ok()?;
        if rest_num < up_to.saturating_sub(chosen) {
            return None;
        }
        let shuffled_here = !matches!(p2.take("Shuffle").as_deref(), Some("False"));
        let mut cursor = p2.take("SubAbility");
        if !p2.exhausted() {
            return None;
        }
        if !shuffled_here {
            let sh_name = cursor.take()?;
            let sh_body = self.svars.get(sh_name.trim())?.clone();
            let (sh_api, mut shp) = Params::parse(&sh_body)?;
            shp.drop_prose();
            if sh_api != "Shuffle" || !matches!(shp.take("Defined").as_deref(), None | Some("You"))
            {
                return None;
            }
            cursor = shp.take("SubAbility");
            if !shp.exhausted() {
                return None;
            }
        }
        let trailing = self.wave29_zones_consume_cleanup(cursor)?;
        let filter_expr = self.filter_expr_in_zone(&change_type, true)?;
        let filter_ref = if filter_expr == "Filter::Any" {
            "&Filter::Any".to_string()
        } else {
            format!("&{}", self.body.filter_static("SEARCH", &filter_expr))
        };
        *p = probe;
        *sub = trailing;
        Some(vec![format!(
            "Effect::SearchOpponentSplits {{ filter: {filter_ref}, up_to: {up_to}, chosen: {chosen} }}"
        )])
    }

    /// Exile targets from the battlefield (`RememberLKI$ True`) followed by
    /// `RepeatEach` creating one token per exiled permanent under its
    /// controller's control (`Effect::ExileTargetsCreateTokens`).
    fn wave29_zones_exile_targets_create_tokens(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        if api != "ChangeZone"
            || !targets_here
            || p.peek("Origin") != Some("Battlefield")
            || p.peek("Destination") != Some("Exile")
            || p.peek("RememberLKI") != Some("True")
            || p.has("Duration")
            || !target.is_some_and(|t| t.starts_with("TargetSpec::Object("))
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("RememberLKI");
        probe.take("IsCurse");
        if !probe.exhausted() {
            return None;
        }
        let rep_name = sub.as_deref()?.trim().to_string();
        let rep_body = self.svars.get(&rep_name)?.clone();
        let (r_api, mut rp) = Params::parse(&rep_body)?;
        rp.drop_prose();
        if r_api != "RepeatEach"
            || rp.take("DefinedCards").as_deref() != Some("DirectRemembered")
            || rp.take("UseImprinted").as_deref() != Some("True")
        {
            return None;
        }
        rp.take("ChangeZoneTable");
        let tok_svar = rp.take("RepeatSubAbility")?;
        let after_rep = rp.take("SubAbility");
        if !rp.exhausted() {
            return None;
        }
        let tok_body = self.svars.get(tok_svar.trim())?.clone();
        let (t_api, mut tp) = Params::parse(&tok_body)?;
        tp.drop_prose();
        if t_api != "Token"
            || tp.take("TokenOwner").as_deref() != Some("ImprintedController")
            || !matches!(tp.take("TokenAmount").as_deref(), None | Some("1"))
        {
            return None;
        }
        let stem = tp.take("TokenScript")?;
        if !tp.exhausted() {
            return None;
        }
        let trailing = self.wave29_zones_consume_cleanup(after_rep)?;
        let token_body = self.tokens?.body_fixed(&stem, self.cats)?;
        let token = format!("&generated_tokens::{}", token_body.constant);
        *p = probe;
        *sub = trailing;
        Some(vec![format!(
            "Effect::ExileTargetsCreateTokens {{ token: {token} }}"
        )])
    }

    /// Look at the top N cards of your library: put 1 into hand, 1 on bottom,
    /// and exile the remaining card(s) playable this turn
    /// (`Effect::LookAtTopKeepBottomPlay { count: N }`).
    #[allow(clippy::too_many_lines)]
    fn wave29_zones_expressive_iteration(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        if api != "Dig"
            || targets_here
            || p.peek("SkipReorder") != Some("True")
            || p.peek("LibraryPosition2") != Some("0")
            || p.peek("ChangeNum") != Some("1")
        {
            return None;
        }
        let mut probe = p.clone();
        let n: u8 = probe.take("DigNum")?.parse().ok()?;
        if n < 3 {
            return None;
        }
        probe.take("ChangeNum");
        probe.take("SkipReorder");
        probe.take("LibraryPosition2");
        probe.take("NoReveal");
        probe.take("NoLooking");
        if !matches!(probe.take("Defined").as_deref(), None | Some("You"))
            || !matches!(
                probe.take("DestinationZone").as_deref(),
                None | Some("Hand")
            )
            || !matches!(probe.take("ChangeValid").as_deref(), None | Some("Card"))
            || !probe.exhausted()
        {
            return None;
        }
        // Step 2: put 1 of the remaining (n-1) cards on the bottom of library.
        let s2_name = sub.as_deref()?.trim().to_string();
        let s2_body = self.svars.get(&s2_name)?.clone();
        let (a2, mut p2) = Params::parse(&s2_body)?;
        p2.drop_prose();
        if a2 != "Dig"
            || p2.take("DigNum").and_then(|s| s.parse::<u8>().ok()) != Some(n - 1)
            || p2.take("ChangeNum").as_deref() != Some("1")
            || p2.take("DestinationZone").as_deref() != Some("Library")
            || !matches!(p2.take("LibraryPosition").as_deref(), None | Some("-1"))
            || p2.take("LibraryPosition2").as_deref() != Some("0")
        {
            return None;
        }
        p2.take("NoReveal");
        p2.take("NoLooking");
        p2.take("SkipReorder");
        let s3_name = p2.take("SubAbility")?;
        if !p2.exhausted() {
            return None;
        }
        // Step 3: exile the remaining (n-2) card(s) with RememberChanged$ True.
        let s3_body = self.svars.get(s3_name.trim())?.clone();
        let (a3, mut p3) = Params::parse(&s3_body)?;
        p3.drop_prose();
        if a3 != "Dig"
            || p3.take("DigNum").and_then(|s| s.parse::<u8>().ok()) != Some(n - 2)
            || p3.take("ChangeNum").as_deref() != Some("All")
            || p3.take("DestinationZone").as_deref() != Some("Exile")
            || p3.take("RememberChanged").as_deref() != Some("True")
        {
            return None;
        }
        p3.take("NoReveal");
        p3.take("NoLooking");
        p3.take("SkipReorder");
        let eff_name = p3.take("SubAbility")?;
        if !p3.exhausted() {
            return None;
        }
        // Step 4: DB$ Effect granting MayPlay this turn on Card.IsRemembered in Exile.
        let eff_body = self.svars.get(eff_name.trim())?.clone();
        let (a4, mut p4) = Params::parse(&eff_body)?;
        p4.drop_prose();
        if a4 != "Effect"
            || !matches!(
                p4.take("RememberObjects").as_deref(),
                Some("Remembered" | "RememberedCard")
            )
            || !matches!(p4.take("Duration").as_deref(), None | Some("EndOfTurn"))
            || !matches!(
                p4.take("ForgetOnMoved")
                    .or_else(|| p4.take("ExileOnMoved"))
                    .as_deref(),
                Some("Exile")
            )
        {
            return None;
        }
        let st_name = p4.take("StaticAbilities")?;
        let after_eff = p4.take("SubAbility");
        if !p4.exhausted() {
            return None;
        }
        let st_body = self.svars.get(st_name.trim())?.clone();
        let (st_mode, mut stp) = Params::parse(&st_body)?;
        stp.drop_prose();
        if st_mode != "Continuous"
            || stp.take("MayPlay").as_deref() != Some("True")
            || stp.take("Affected").as_deref() != Some("Card.IsRemembered")
            || stp.take("AffectedZone").as_deref() != Some("Exile")
            || !stp.exhausted()
        {
            return None;
        }
        let trailing = self.wave29_zones_consume_cleanup(after_eff)?;
        *p = probe;
        *sub = trailing;
        Some(vec![format!(
            "Effect::LookAtTopKeepBottomPlay {{ count: {n} }}"
        )])
    }

    /// `Mill | RememberMilled$ True` chains:
    /// - Count follow-ups reading `Remembered$Valid <F>` (including `.inZoneGraveyard`)
    ///   or `Remembered$CardManaCost` (for 1-card mill).
    /// - 1-card mill followed by conditional `ConditionDefined$ Remembered | ConditionPresent$ <F>`
    ///   token/life/draw branches.
    fn wave29_zones_mill_remember_count_or_branches(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        if api != "Mill" || p.peek("RememberMilled") != Some("True") {
            return None;
        }
        let mut probe = p.clone();
        probe.take("RememberMilled");
        probe.take("ForgetOtherRemembered");
        let who = self.wave11_player_of_line(
            probe.take("Defined").as_deref(),
            target,
            flags.targets_a_player,
        )?;
        let num_raw = probe.take("NumCards").unwrap_or_else(|| "1".to_string());
        let mill_amt = self.amount_or_count_ext(&num_raw)?;
        if !probe.exhausted() {
            return None;
        }
        let is_single_card = mill_amt == "Amount::Fixed(1)" && Self::is_single_player_rel(who);
        let mill_eff = format!("Effect::Mill {{ amount: {mill_amt}, target: {who} }}");

        let mut cursor = sub.clone();
        let mut then_effs = Vec::new();
        let mut saw_cleanup = false;
        let mut steps = 0usize;
        while let Some(name) = cursor.take() {
            steps += 1;
            if steps > 6 {
                return None;
            }
            if self.is_wave8_cleanup_svar(&name, false) {
                let body = self.svars.get(name.trim())?;
                let (_, mut cp) = Params::parse(body)?;
                cp.drop_prose();
                cursor = cp.take("SubAbility");
                saw_cleanup = true;
                break;
            }
            let body = self.svars.get(name.trim())?.clone();
            let (s_api, mut sp) = Params::parse(&body)?;
            sp.drop_prose();
            if sp.has("ValidTgts") || sp.has("UnlessCost") {
                return None;
            }
            let next = sp.take("SubAbility");
            // Branch A: conditional step on single milled card (`ConditionDefined$ Remembered`).
            if sp.peek("ConditionDefined") == Some("Remembered") {
                if !is_single_card {
                    return None;
                }
                sp.take("ConditionDefined");
                let present = sp.take("ConditionPresent")?;
                let cmp = sp.take("ConditionCompare");
                let negate = match cmp.as_deref() {
                    None | Some("GE1" | "EQ1" | "GT0") => false,
                    Some("EQ0") => true,
                    Some(_) => return None,
                };
                let step_eff = self.wave29_zones_simple_mill_followup(&s_api, &mut sp, None)?;
                if !sp.exhausted() {
                    return None;
                }
                let f_expr = self.filter_expr_in_zone(&present, true)?;
                let f_ref = if f_expr == "Filter::Any" {
                    "&Filter::Any".to_string()
                } else {
                    format!("&{}", self.body.filter_static("MILL", &f_expr))
                };
                let cond = if negate {
                    format!("Condition::Not(&Condition::CapturedMatches({f_ref}))")
                } else {
                    format!("Condition::CapturedMatches({f_ref})")
                };
                then_effs.push(format!(
                    "Effect::IfCondition {{ condition: {cond}, then: &[{step_eff}], otherwise: &[] }}"
                ));
                cursor = next;
                continue;
            }
            // Branch B: amount-driven follow-up (`Remembered$Valid ...` or `Remembered$CardManaCost`).
            let amt_expr = self.wave29_zones_mill_amount_param(&s_api, &mut sp, is_single_card)?;
            let step_eff =
                self.wave29_zones_simple_mill_followup(&s_api, &mut sp, Some(amt_expr))?;
            if !sp.exhausted() {
                return None;
            }
            then_effs.push(step_eff);
            cursor = next;
        }
        if then_effs.is_empty() || (!saw_cleanup && !self.on_a_spell) {
            return None;
        }
        *p = probe;
        *sub = cursor;
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[{mill_eff}], then: &[{}] }}",
            then_effs.join(", ")
        )])
    }

    fn wave29_zones_mill_amount_param(
        &mut self,
        api: &str,
        sp: &mut Params,
        is_single_card: bool,
    ) -> Option<String> {
        let key = match api {
            "Token" => "TokenAmount",
            "Draw" => "NumCards",
            "GainLife" | "LoseLife" => "LifeAmount",
            "DealDamage" => "NumDmg",
            _ => return None,
        };
        let raw = sp.take(key)?;
        let def = self.svars.get(raw.trim())?.trim().to_string();
        if def == "Remembered$CardManaCost" || def == "RememberedLKI$CardManaCost" {
            return is_single_card.then(|| "Amount::RememberedManaValue".to_string());
        }
        if def == "Remembered$Amount" {
            return Some("Amount::RememberedCount".to_string());
        }
        let valid_raw = def.strip_prefix("Remembered$Valid ")?.trim();
        let (in_gy_only, cleaned) = Self::wave29_zones_strip_in_zone_graveyard(valid_raw);
        let base_expr = self.filter_expr_in_zone(&cleaned, true)?;
        let combined = if base_expr == "Filter::Any" {
            "Filter::IsRemembered".to_string()
        } else {
            format!("Filter::And(&[Filter::IsRemembered, {base_expr}])")
        };
        let f_name = self.body.filter_static("MILLED", &combined);
        if in_gy_only {
            Some(format!(
                "Amount::CountOf {{ filter: &{f_name}, zone: ZoneSel::GraveyardAll }}"
            ))
        } else {
            // CR 701.17c: milled cards replaced into exile still count as milled.
            Some(format!(
                "Amount::Plus(&Amount::CountOf {{ filter: &{f_name}, zone: ZoneSel::GraveyardAll }}, \
                 &Amount::CountOf {{ filter: &{f_name}, zone: ZoneSel::ExileAll }})"
            ))
        }
    }

    fn wave29_zones_strip_in_zone_graveyard(raw: &str) -> (bool, String) {
        let mut all_gy = true;
        let mut alts = Vec::new();
        for alt in raw.split(',').map(str::trim) {
            let (base, rest) = alt.split_once('.').unwrap_or((alt, ""));
            let mut saw_gy = false;
            let mut kept = Vec::new();
            for atom in rest.split('+').map(str::trim).filter(|a| !a.is_empty()) {
                if atom == "inZoneGraveyard" {
                    saw_gy = true;
                } else {
                    kept.push(atom);
                }
            }
            if !saw_gy {
                all_gy = false;
            }
            if kept.is_empty() {
                alts.push(base.to_string());
            } else {
                alts.push(format!("{base}.{}", kept.join("+")));
            }
        }
        if all_gy {
            (true, alts.join(","))
        } else {
            (false, raw.to_string())
        }
    }

    fn wave29_zones_simple_mill_followup(
        &mut self,
        api: &str,
        sp: &mut Params,
        amount_override: Option<String>,
    ) -> Option<String> {
        match api {
            "Token" => {
                let stem = sp.take("TokenScript")?;
                let who = self.player_rel(sp.take("TokenOwner").as_deref())?;
                let tapped = match sp.take("TokenTapped").as_deref() {
                    None | Some("False") => false,
                    Some("True") => true,
                    Some(_) => return None,
                };
                let amt = if let Some(a) = amount_override {
                    a
                } else {
                    let raw = sp.take("TokenAmount").unwrap_or_else(|| "1".to_string());
                    self.amount_or_count_ext(&raw)?
                };
                let body = self.tokens?.body_fixed(&stem, self.cats)?;
                let token = format!("&generated_tokens::{}", body.constant);
                if tapped {
                    if who != "PlayerRel::You" {
                        return None;
                    }
                    Some(format!(
                        "Effect::CreateTokenModified {{ token: {token}, amount: {amt}, \
                         tapped: true, attacking: false, haste_until_eot: false, \
                         sacrifice_at_eot: false }}"
                    ))
                } else if who == "PlayerRel::You" {
                    Some(format!(
                        "Effect::CreateTokenN {{ token: {token}, amount: {amt} }}"
                    ))
                } else {
                    Some(format!(
                        "Effect::CreateTokensFor {{ player: {who}, token: {token}, amount: {amt} }}"
                    ))
                }
            }
            "Draw" => {
                let who = self.player_rel(sp.take("Defined").as_deref())?;
                let amt = if let Some(a) = amount_override {
                    a
                } else {
                    let raw = sp.take("NumCards").unwrap_or_else(|| "1".to_string());
                    self.amount_or_count_ext(&raw)?
                };
                if who == "PlayerRel::You" {
                    Some(format!("Effect::DrawCards {{ amount: {amt} }}"))
                } else {
                    Some(format!(
                        "Effect::DrawCardsFor {{ amount: {amt}, who: {who} }}"
                    ))
                }
            }
            "GainLife" => {
                let who = self.player_rel(sp.take("Defined").as_deref())?;
                let amt = if let Some(a) = amount_override {
                    a
                } else {
                    let raw = sp.take("LifeAmount")?;
                    self.amount_or_count_ext(&raw)?
                };
                if who == "PlayerRel::You" {
                    Some(format!("Effect::GainLife {{ amount: {amt} }}"))
                } else {
                    Some(format!(
                        "Effect::GainLifeFor {{ amount: {amt}, target: {who} }}"
                    ))
                }
            }
            "LoseLife" => {
                let who = self.player_rel(sp.take("Defined").as_deref())?;
                let amt = if let Some(a) = amount_override {
                    a
                } else {
                    let raw = sp.take("LifeAmount")?;
                    self.amount_or_count_ext(&raw)?
                };
                Some(format!(
                    "Effect::LoseLife {{ amount: {amt}, target: {who} }}"
                ))
            }
            "DealDamage" => {
                let who = self.player_rel(sp.take("Defined").as_deref())?;
                let amt = if let Some(a) = amount_override {
                    a
                } else {
                    let raw = sp.take("NumDmg")?;
                    self.amount_or_count_ext(&raw)?
                };
                Some(format!(
                    "Effect::DealDamage {{ amount: {amt}, target: TargetSpec::Player({who}) }}"
                ))
            }
            _ => None,
        }
    }

    /// `ChangeZoneAll(Graveyard -> Exile | RememberChanged$ True)` followed by
    /// token creation counting `Remembered$Amount` or `Remembered$Valid <F>`
    /// (in `ZoneSel::ExileAll`).
    fn wave29_zones_cza_exile_count_tokens(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        if api != "ChangeZoneAll"
            || p.peek("Origin") != Some("Graveyard")
            || p.peek("Destination") != Some("Exile")
            || p.peek("RememberChanged") != Some("True")
            || p.has("ExileFaceDown")
            || p.has("Duration")
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("RememberChanged");
        probe.take("ForgetOtherRemembered");
        probe.take("IsCurse");
        let change_type = probe.take("ChangeType")?;
        let who = if flags.targets_a_player && !flags.prior_target_used {
            let defined = probe.take("Defined");
            if !matches!(defined.as_deref(), None | Some("Targeted")) {
                return None;
            }
            "PlayerRel::Chosen"
        } else {
            match probe.take("Defined").as_deref() {
                None => "PlayerRel::EachPlayer",
                Some(d) => self.wave11_player_of_line(Some(d), target, false)?,
            }
        };
        if !probe.exhausted() {
            return None;
        }
        let exile_eff = if change_type == "Card" {
            format!("Effect::ExileGraveyard {{ player: {who} }}")
        } else {
            let filter_expr = self.filter_expr_in_zone(&change_type, true)?;
            let f_name = self.body.filter_static("EXILE_GY", &filter_expr);
            format!(
                "Effect::ChooseCardEx {{ chooser: PlayerRel::You, \
                 zone: ChooseZone::Graveyard({who}), filter: &{f_name}, min: 0, \
                 max: Amount::Fixed(0), reveal_chosen: false, movement: ChooseMove::None, \
                 not_chosen_movement: ChooseMove::Exile, then: &[], for_unchosen: &[] }}"
            )
        };

        let s1_name = sub.as_deref()?.trim().to_string();
        let s1_body = self.svars.get(&s1_name)?.clone();
        let (a1, mut p1) = Params::parse(&s1_body)?;
        p1.drop_prose();
        if a1 != "Token" || p1.has("ValidTgts") {
            return None;
        }
        let next = p1.take("SubAbility");
        let raw_amt = p1.take("TokenAmount")?;
        let def = self.svars.get(raw_amt.trim())?.trim().to_string();
        let amt_expr = if def == "Remembered$Amount" {
            "Amount::RememberedCount".to_string()
        } else {
            let valid = def.strip_prefix("Remembered$Valid ").map(str::trim)?;
            let sub_expr = self.filter_expr_in_zone(valid, true)?;
            let combined = if sub_expr == "Filter::Any" {
                "Filter::IsRemembered".to_string()
            } else {
                format!("Filter::And(&[Filter::IsRemembered, {sub_expr}])")
            };
            let f_name = self.body.filter_static("EXILED", &combined);
            format!("Amount::CountOf {{ filter: &{f_name}, zone: ZoneSel::ExileAll }}")
        };
        let tok_eff = self.wave29_zones_simple_mill_followup("Token", &mut p1, Some(amt_expr))?;
        if !p1.exhausted() {
            return None;
        }
        // On permanents (like planeswalker ultimates) without a Cleanup SVar,
        // ensure no other SVar on the card reads Remembered.
        let trailing = if next.is_some() {
            self.wave29_zones_consume_cleanup(next)?
        } else if !self.wave29_zones_other_svar_reads_remembered(&s1_name) {
            None
        } else {
            return None;
        };
        *p = probe;
        *sub = trailing;
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[{exile_eff}], then: &[{tok_eff}] }}"
        )])
    }

    /// `Dig(Defined$ You | DigNum$ <Amt> | ChangeNum$ All | DestinationZone$ Exile |
    /// RememberChanged$ True)` followed by 1..=4 count follow-ups (`Token`, `Draw`,
    /// `DealDamage`, `GainLife`, `LoseLife`) reading `Remembered$Valid <F>` via
    /// `Amount::ThisWay(ThisWay::ExiledFromLibrary(&F))`.
    fn wave29_zones_dig_exile_this_way_counts(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        if api != "Dig"
            || targets_here
            || p.peek("ChangeNum") != Some("All")
            || p.peek("DestinationZone") != Some("Exile")
            || p.peek("RememberChanged") != Some("True")
            || p.has("ExileFaceDown")
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("ChangeNum");
        probe.take("DestinationZone");
        probe.take("RememberChanged");
        if !matches!(probe.take("Defined").as_deref(), None | Some("You")) {
            return None;
        }
        let dig_num = probe.take("DigNum")?;
        let count_amt = self.amount_or_count_ext(&dig_num)?;
        if !probe.exhausted() {
            return None;
        }
        let mut cursor = sub.clone();
        let mut out = vec![format!(
            "Effect::ExileTop {{ who: PlayerRel::You, count: {count_amt} }}"
        )];
        let mut saw_cleanup = false;
        let mut steps = 0usize;
        while let Some(name) = cursor.take() {
            steps += 1;
            if steps > 6 {
                return None;
            }
            if self.is_wave8_cleanup_svar(&name, false) {
                let body = self.svars.get(name.trim())?;
                let (_, mut cp) = Params::parse(body)?;
                cp.drop_prose();
                cursor = cp.take("SubAbility");
                saw_cleanup = true;
                break;
            }
            let body = self.svars.get(name.trim())?.clone();
            let (s_api, mut sp) = Params::parse(&body)?;
            sp.drop_prose();
            if sp.has("ValidTgts") || sp.has("UnlessCost") || sp.has("ConditionDefined") {
                return None;
            }
            let next = sp.take("SubAbility");
            let key = match s_api.as_str() {
                "Token" => "TokenAmount",
                "Draw" => "NumCards",
                "GainLife" | "LoseLife" => "LifeAmount",
                "DealDamage" => "NumDmg",
                _ => return None,
            };
            let raw = sp.take(key)?;
            let def = self.svars.get(raw.trim())?.trim().to_string();
            let valid = def.strip_prefix("Remembered$Valid ")?.trim();
            let f_expr = self.filter_expr_in_zone(valid, true)?;
            let f_ref = if f_expr == "Filter::Any" {
                "&Filter::Any".to_string()
            } else {
                format!("&{}", self.body.filter_static("EXILED", &f_expr))
            };
            let amt = format!("Amount::ThisWay(ThisWay::ExiledFromLibrary({f_ref}))");
            let eff = self.wave29_zones_simple_mill_followup(&s_api, &mut sp, Some(amt))?;
            if !sp.exhausted() {
                return None;
            }
            out.push(eff);
            cursor = next;
        }
        if out.len() <= 1 || (!saw_cleanup && !self.on_a_spell) {
            return None;
        }
        *p = probe;
        *sub = cursor;
        Some(out)
    }

    // =========================================================================
    // Helpers
    // =========================================================================

    fn wave29_zones_only_condition_keys_left(p: &Params) -> bool {
        p.entries.iter().all(|(k, _)| {
            matches!(
                k.as_str(),
                "ConditionCheckSVar"
                    | "ConditionSVarCompare"
                    | "ConditionPresent"
                    | "ConditionCompare"
                    | "ConditionDefined"
                    | "ConditionZone"
                    | "ConditionTypes"
                    | "Condition"
                    | "ConditionPlayer"
                    | "ConditionLifeTotal"
                    | "ConditionLifeAmount"
            )
        })
    }

    #[allow(clippy::option_option)]
    fn wave29_zones_consume_cleanup(&self, sub: Option<String>) -> Option<Option<String>> {
        let Some(name) = sub else {
            return Some(None);
        };
        let body = self.svars.get(name.trim())?;
        let (api, mut cp) = Params::parse(body)?;
        cp.drop_prose();
        if api != "Cleanup" {
            return None;
        }
        let next = cp.take("SubAbility");
        let mut any = false;
        for key in ["ClearRemembered", "ClearImprinted", "ClearChosenCard"] {
            if let Some(v) = cp.take(key) {
                if v != "True" {
                    return None;
                }
                any = true;
            }
        }
        if !any || !cp.exhausted() {
            return None;
        }
        Some(next)
    }

    fn wave29_zones_other_svar_reads_remembered(&self, exclude_svar: &str) -> bool {
        self.svars.iter().any(|(name, body)| {
            if name == exclude_svar || name.starts_with("AI") {
                return false;
            }
            let b = body.trim();
            if b.starts_with("Remembered$") || b.starts_with("RememberedLKI$") {
                return false;
            }
            b.contains("IsRemembered")
                || b.contains("Defined$ Remembered")
                || b.contains("RememberObjects$ Remembered")
        })
    }

    // =========================================================================
    // 11. Single-object `ChangeZone -> Battlefield` with `AtEOT$` delayed trigger
    // =========================================================================

    pub(super) fn wave29_zones_defers_at_eot(
        &self,
        api: &str,
        p: &Params,
        sub: Option<&str>,
        single_target: bool,
        targets_here: bool,
    ) -> bool {
        if api != "ChangeZone"
            || p.peek("Destination") != Some("Battlefield")
            || (p.has("RememberChanged")
                && !(p.peek("Origin") == Some("Graveyard")
                    && targets_here
                    && single_target
                    && self.sub_is_api(sub, "Animate")))
            || p.has("RememberTargets")
            || p.has("RememberLKI")
            || p.has("Attacking")
            || p.has("Duration")
            || !matches!(
                p.peek("AtEOT"),
                Some(
                    "Sacrifice"
                        | "Exile"
                        | "Hand"
                        | "YourSacrifice"
                        | "YourExile"
                        | "YourExileUpkeep"
                )
            )
        {
            return false;
        }
        if targets_here {
            single_target
        } else {
            matches!(p.peek("ChangeNum"), None | Some("1"))
                && !matches!(
                    p.peek("DefinedPlayer"),
                    Some("Player" | "Player.Opponent" | "Player.Other" | "Opponent")
                )
        }
    }

    pub(super) fn wave29_zones_change_zone_with_at_eot(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
        single_target: bool,
        prior_target_used: bool,
    ) -> Option<Vec<String>> {
        if self.capture_scope.is_some()
            || !self.wave29_zones_defers_at_eot("ChangeZone", p, None, single_target, targets_here)
        {
            return None;
        }
        let saved_p = p.clone();
        let saved_unclaimed = self.unclaimed.borrow().clone();
        let saved_statics_len = self.body.statics.len();
        let at_eot = p.take("AtEOT")?;
        let Some((when_expr, action_expr)) = Self::wave29_zones_at_eot_spec(&at_eot) else {
            *p = saved_p;
            return None;
        };
        let Some(inner) =
            self.change_zone_with_prior(p, target, targets_here, single_target, prior_target_used)
        else {
            *p = saved_p;
            *self.unclaimed.borrow_mut() = saved_unclaimed;
            self.body.statics.truncate(saved_statics_len);
            return None;
        };
        if inner.is_empty() {
            *p = saved_p;
            *self.unclaimed.borrow_mut() = saved_unclaimed;
            self.body.statics.truncate(saved_statics_len);
            return None;
        }
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[{}], then: &[Effect::ForEachRemembered {{ \
             filter: &Filter::Any, effects: &[Effect::RegisterDelayedTrigger {{ \
             when: {when_expr}, condition: None, targets: None, \
             remember: TriggerRemember::EventObject, effects: &[{action_expr}] }}] }}] }}",
            inner.join(", ")
        )])
    }

    fn wave29_zones_at_eot_spec(raw: &str) -> Option<(&'static str, &'static str)> {
        let next_end = "DelayedTriggerWhen::AtStep { step: DelayedStep::EndStep, whose: None, this_turn_only: false, recurring: false }";
        let your_end = "DelayedTriggerWhen::AtStep { step: DelayedStep::EndStep, whose: Some(PlayerRel::You), this_turn_only: false, recurring: false }";
        let your_upkeep = "DelayedTriggerWhen::AtStep { step: DelayedStep::Upkeep, whose: Some(PlayerRel::You), this_turn_only: false, recurring: false }";
        match raw {
            "Sacrifice" => Some((next_end, super::lane_values::SACRIFICE_IT)),
            "Exile" => Some((next_end, "Effect::exile(TargetSpec::EventObject)")),
            "Hand" => Some((
                next_end,
                "Effect::ReturnToHand { target: TargetSpec::EventObject }",
            )),
            "YourSacrifice" => Some((your_end, super::lane_values::SACRIFICE_IT)),
            "YourExile" => Some((your_end, "Effect::exile(TargetSpec::EventObject)")),
            "YourExileUpkeep" => Some((your_upkeep, "Effect::exile(TargetSpec::EventObject)")),
            _ => None,
        }
    }

    // =========================================================================
    // 12. Ordered-graveyard `TopGraveyardCreature` reanimate + Haste + AtEOT$ Exile
    //     (*Corpse Dance*, *Shallow Grave*)
    // =========================================================================

    fn wave29_zones_top_graveyard_reanimate_haste_exile(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        if api != "ChangeZone"
            || targets_here
            || p.peek("Origin") != Some("Graveyard")
            || p.peek("Destination") != Some("Battlefield")
            || p.peek("RememberChanged") != Some("True")
            || p.has("Tapped")
            || p.has("GainControl")
            || p.has("Duration")
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("RememberChanged");
        probe.take("Hidden");
        probe.take("Mandatory");
        let change_type = probe.take("ChangeType")?;
        if !matches!(
            change_type.as_str(),
            "Creature.TopGraveyardCreature+YouOwn"
                | "Creature.YouOwn+TopGraveyardCreature"
                | "Creature.TopGraveyardCreature+YouCtrl"
                | "Creature.YouCtrl+TopGraveyardCreature"
        ) || !probe.exhausted()
        {
            return None;
        }
        let s1_name = sub.as_deref()?.trim().to_string();
        let s1_body = self.svars.get(&s1_name)?.clone();
        let (a1, mut p1) = Params::parse(&s1_body)?;
        p1.drop_prose();
        if a1 != "Animate"
            || p1.take("Defined").as_deref() != Some("Remembered")
            || p1.take("Keywords").as_deref() != Some("Haste")
        {
            return None;
        }
        p1.take("DefinedDesc");
        let at_eot = p1.take("AtEOT")?;
        let (when_expr, action_expr) = Self::wave29_zones_at_eot_spec(&at_eot)?;
        let after = p1.take("SubAbility");
        if !p1.exhausted() {
            return None;
        }
        let trailing = self.wave29_zones_consume_cleanup(after)?;
        *p = probe;
        *sub = trailing;
        Some(vec![
            "Effect::TopOfYourGraveyard { filter: &Filter::CREATURE }".to_string(),
            format!(
                "Effect::CaptureAffected {{ \
                 first: &[Effect::GraveyardToBattlefield {{ \
                 target: TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You), \
                 owner_control: false, counters: None }}], \
                 then: &[Effect::ForEachRemembered {{ filter: &Filter::Any, effects: &[\
                 Effect::ModifyEvent {{ modifier: Modifier::AddKeyword(KeywordSet::HASTE), \
                 duration: Duration::UntilEndOfTurn }}, \
                 Effect::RegisterDelayedTrigger {{ when: {when_expr}, condition: None, \
                 targets: None, remember: TriggerRemember::EventObject, \
                 effects: &[{action_expr}] }}] }}] }}"
            ),
        ])
    }

    // =========================================================================
    // 13. Revealed top-card `Dig` (`DigNum$ 1 | Reveal$ True | LibraryPosition$ 0`)
    //     (*Judge Unworthy*, *Riddle of Lightning*, *Putrid Cyclops*,
    //      *Nissa's Revelation*, *Track Down*)
    // =========================================================================

    #[allow(clippy::too_many_lines)]
    fn wave29_zones_revealed_dig_pick(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        targets_here: bool,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        if api != "Dig"
            || targets_here
            || p.peek("DigNum") != Some("1")
            || p.peek("Reveal") != Some("True")
            || p.peek("DestinationZone") != Some("Library")
            || p.peek("LibraryPosition") != Some("0")
            || !matches!(p.peek("Defined"), None | Some("You"))
            || p.has("ChangeValid")
            || p.has("Optional")
            || p.has("Choser")
            || p.has("ForEachColorPair")
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("DigNum");
        probe.take("Reveal");
        probe.take("DestinationZone");
        probe.take("LibraryPosition");
        probe.take("Defined");
        if let Some(lp2) = probe.take("LibraryPosition2")
            && lp2 != "0"
        {
            return None;
        }
        let remembered = match probe.take("RememberRevealed").as_deref() {
            Some("True") => true,
            None => false,
            Some(_) => return None,
        };
        if !probe.exhausted() {
            return None;
        }
        let s1_name = sub.as_deref()?.trim().to_string();
        let reveal_top = "Effect::RevealTop { player: PlayerRel::You, count: Amount::Fixed(1), \
                          filter: &Filter::Any, if_matches: &[], otherwise: &[] }";

        // Case A: `RememberRevealed$ True` (*Nissa's Revelation*, *Track Down*)
        if remembered {
            let mut then_effs = Vec::new();
            let mut cursor = Some(s1_name);
            let mut steps = 0usize;
            while let Some(name) = cursor.take() {
                steps += 1;
                if steps > 6 {
                    return None;
                }
                if self.is_wave8_cleanup_svar(&name, false) {
                    cursor = None;
                    break;
                }
                let body = self.svars.get(&name)?.clone();
                let (s_api, mut sp) = Params::parse(&body)?;
                sp.drop_prose();
                if sp.has("ValidTgts") || sp.has("UnlessCost") || sp.has("AtEOT") {
                    return None;
                }
                let next = sp.take("SubAbility");
                let cond_filter_raw = if sp.peek("ConditionDefined") == Some("Remembered") {
                    sp.take("ConditionDefined");
                    let present = sp.take("ConditionPresent")?;
                    if let Some(cmp) = sp.take("ConditionCompare")
                        && !matches!(cmp.as_str(), "GE1" | "EQ1")
                    {
                        return None;
                    }
                    Some(present)
                } else if let Some(svar) = sp.take("ConditionCheckSVar") {
                    let cmp = sp.take("ConditionSVarCompare");
                    if !matches!(cmp.as_deref(), None | Some("GE1" | "EQ1" | "GT0")) {
                        return None;
                    }
                    let def = self.svars.get(svar.trim())?.trim().to_string();
                    Some(def.strip_prefix("Remembered$Valid ")?.trim().to_string())
                } else {
                    None
                };
                let step_eff = match s_api.as_str() {
                    "Draw" => {
                        if !matches!(sp.take("Defined").as_deref(), None | Some("You")) {
                            return None;
                        }
                        let amt = match sp.take("NumCards") {
                            None => "Amount::Fixed(1)".to_string(),
                            Some(raw) => self.wave29_zones_revealed_amount(&raw)?,
                        };
                        if !sp.exhausted() {
                            return None;
                        }
                        format!("Effect::DrawCards {{ amount: {amt} }}")
                    }
                    "GainLife" => {
                        if !matches!(sp.take("Defined").as_deref(), None | Some("You")) {
                            return None;
                        }
                        let amt = self.wave29_zones_revealed_amount(&sp.take("LifeAmount")?)?;
                        if !sp.exhausted() {
                            return None;
                        }
                        format!("Effect::GainLife {{ amount: {amt} }}")
                    }
                    _ => return None,
                };
                if let Some(raw_f) = cond_filter_raw {
                    let expr = self.filter_expr_in_zone(&raw_f, true)?;
                    let f_ref = format!("&{}", self.body.filter_static("REVEAL_TOP", &expr));
                    then_effs.push(format!(
                        "Effect::IfCondition {{ condition: Condition::CapturedMatches({f_ref}), \
                         then: &[{step_eff}], otherwise: &[] }}"
                    ));
                } else {
                    then_effs.push(step_eff);
                }
                cursor = next;
            }
            if then_effs.is_empty() {
                return None;
            }
            *p = probe;
            *sub = cursor;
            return Some(vec![format!(
                "Effect::CaptureAffected {{ first: &[{reveal_top}], then: &[{}] }}",
                then_effs.join(", ")
            )]);
        }

        // Case B: `Count$TopOfLibraryCMC` follow-up (*Judge Unworthy*, *Riddle of Lightning*, *Putrid Cyclops*)
        let s1_body = self.svars.get(&s1_name)?.clone();
        let (a1, mut p1) = Params::parse(&s1_body)?;
        p1.drop_prose();
        if p1.has("UnlessCost")
            || p1.has("AtEOT")
            || p1.has("TargetMin")
            || p1.has("TargetMax")
            || p1.entries.iter().any(|(k, _)| k.starts_with("Condition"))
        {
            return None;
        }
        let next = p1.take("SubAbility");
        let is_top_cmc = |raw: &str| -> bool {
            let trimmed = raw.trim();
            trimmed == "Count$TopOfLibraryCMC"
                || self
                    .svars
                    .get(trimmed)
                    .is_some_and(|d| d.trim() == "Count$TopOfLibraryCMC")
        };
        let followup = match a1.as_str() {
            "DealDamage" => {
                let dmg_raw = p1.take("NumDmg")?;
                if !is_top_cmc(&dmg_raw) || p1.has("Defined") {
                    return None;
                }
                p1.take("IsCurse");
                let valid = p1.take("ValidTgts")?;
                if chain.target.is_some() || !p1.exhausted() {
                    return None;
                }
                let spec = self.target_spec(&valid, "DealDamage")?;
                chain.target = Some(spec.clone());
                format!(
                    "Effect::DealDamage {{ amount: Amount::RememberedManaValue, target: {spec} }}"
                )
            }
            "Pump" => {
                if p1.has("ValidTgts") || self.on_a_spell {
                    return None;
                }
                let def = p1.take("Defined");
                let targets_self = match def.as_deref() {
                    None | Some("Self") => true,
                    Some("TriggeredCard" | "TriggeredCardLKICopy") if self.trigger_is_self => true,
                    _ => false,
                };
                if !targets_self {
                    return None;
                }
                let att_raw = p1.take("NumAtt")?;
                let def_raw = p1.take("NumDef")?;
                let parse_signed = |raw: &str| -> Option<String> {
                    if let Some(rest) = raw.strip_prefix('-')
                        && is_top_cmc(rest)
                    {
                        return Some("Amount::Negated(&Amount::RememberedManaValue)".to_string());
                    }
                    let pos = raw.strip_prefix('+').unwrap_or(raw);
                    if is_top_cmc(pos) {
                        return Some("Amount::RememberedManaValue".to_string());
                    }
                    None
                };
                let p_amt = parse_signed(&att_raw)?;
                let t_amt = parse_signed(&def_raw)?;
                if !p1.exhausted() {
                    return None;
                }
                format!(
                    "Effect::PumpFilter {{ filter: &Filter::This, controlled_by: None, \
                     power: {p_amt}, toughness: {t_amt}, keywords: KeywordSet::EMPTY, \
                     duration: Duration::UntilEndOfTurn }}"
                )
            }
            _ => return None,
        };
        *p = probe;
        *sub = next;
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[{reveal_top}], then: &[{followup}] }}"
        )])
    }

    fn wave29_zones_revealed_amount(&self, raw: &str) -> Option<String> {
        let t = raw.trim();
        if let Ok(n) = t.parse::<u32>() {
            return Some(format!("Amount::Fixed({n})"));
        }
        let def = self.svars.get(t)?.trim();
        match def {
            "Remembered$CardPower" => Some("Amount::RememberedPower".to_string()),
            "Remembered$CardToughness" => Some("Amount::RememberedToughness".to_string()),
            "Remembered$CardManaCost" => Some("Amount::RememberedManaValue".to_string()),
            _ => None,
        }
    }

    // =========================================================================
    // 14. `Dig` with `SkipReorder$ True` + `Dig` chains
    //     (*Famished Worldsire*, *Through the Forest Gate*, *Telling Time*,
    //      *Moment of Truth*, *Bounty of Skemfar*, *Inscribed Tablet*,
    //      *Make Your Own Luck*)
    // =========================================================================

    #[allow(clippy::too_many_lines)]
    fn wave29_zones_dig_skip_reorder_or_chains(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        targets_here: bool,
        _flags: LineFlags,
    ) -> Option<Vec<String>> {
        if api != "Dig"
            || targets_here
            || !matches!(p.peek("Defined"), None | Some("You"))
            || p.has("Choser")
            || p.has("ExileFaceDown")
            || p.has("WithMayLook")
        {
            return None;
        }
        if p.peek("SkipReorder") == Some("True")
            && !p.has("RememberChanged")
            && !p.has("RememberRevealed")
            && !p.has("Imprint")
            && self.sub_is_api(sub.as_deref(), "Shuffle")
        {
            let mut probe = p.clone();
            probe.take("Defined");
            probe.take("SkipReorder");
            let count = self.dig_count(&probe.take("DigNum")?)?;
            let reveal_all = match probe.take("Reveal").as_deref() {
                None | Some("False") => false,
                Some("True") => true,
                Some(_) => return None,
            };
            let dest = probe.take("DestinationZone")?;
            let tapped = match probe.take("Tapped").as_deref() {
                None | Some("False") => false,
                Some("True") => true,
                Some(_) => return None,
            };
            let picked = match dest.as_str() {
                "Battlefield" => format!("PeekPickDest::Battlefield {{ tapped: {tapped} }}"),
                "Hand" if !tapped => "PeekPickDest::Hand".to_string(),
                _ => return None,
            };
            if !matches!(
                probe.take("DestinationZone2").as_deref(),
                None | Some("Library")
            ) {
                return None;
            }
            let (min_pick, max_pick) = match (
                probe.take("ChangeNum").as_deref(),
                probe.take("Optional").as_deref(),
            ) {
                (Some("Any"), None | Some("True")) => (0u8, u8::MAX),
                (Some(n), opt) => {
                    let k: u8 = n.parse().ok()?;
                    let min = if opt == Some("True") { 0 } else { k };
                    (min, k)
                }
                _ => return None,
            };
            let filter_ref = match probe.take("ChangeValid") {
                None => "&Filter::Any".to_string(),
                Some(ref raw) if raw.trim() == "Card" => "&Filter::Any".to_string(),
                Some(raw) => {
                    let expr = self.filter_expr_in_zone(&raw, true)?;
                    format!("&{}", self.body.filter_static("DIG_SKIP", &expr))
                }
            };
            if !probe.exhausted() {
                return None;
            }
            *p = probe;
            return Some(vec![format!(
                "Effect::PeekAndReveal {{ library: PlayerRel::You, count: {count}, \
                 reveal_all: {reveal_all}, reveal_chosen: {reveal_all}, filter: {filter_ref}, \
                 min_pick: {min_pick}, max_pick: {max_pick}, picked: {picked}, \
                 rest: PeekRestDest::StayInOrder, if_picked: &[] }}"
            )]);
        }

        if p.peek("SkipReorder") == Some("True")
            && p.peek("LibraryPosition2") == Some("0")
            && self.sub_is_api(sub.as_deref(), "Dig")
            && !p.has("RememberChanged")
            && !p.has("Imprint")
            && !p.has("RememberRevealed")
        {
            let mut probe = p.clone();
            probe.take("Defined");
            probe.take("SkipReorder");
            probe.take("LibraryPosition2");
            if !matches!(
                probe.take("DestinationZone2").as_deref(),
                None | Some("Library")
            ) {
                return None;
            }
            let n1: u32 = probe.take("DigNum")?.parse().ok()?;
            if n1 < 2 {
                return None;
            }
            let reveal1 = match probe.take("Reveal").as_deref() {
                None | Some("False") => false,
                Some("True") => true,
                Some(_) => return None,
            };
            let opt1 = match probe.take("Optional").as_deref() {
                None | Some("False") => false,
                Some("True") => true,
                Some(_) => return None,
            };
            if probe.take("ChangeNum").as_deref() != Some("1") {
                return None;
            }
            let tapped1 = match probe.take("Tapped").as_deref() {
                None | Some("False") => false,
                Some("True") => true,
                Some(_) => return None,
            };
            let picked1 = match probe.take("DestinationZone").as_deref() {
                None | Some("Hand") if !tapped1 => "PeekPickDest::Hand".to_string(),
                Some("Battlefield") => format!("PeekPickDest::Battlefield {{ tapped: {tapped1} }}"),
                Some("Graveyard") if !tapped1 => "PeekPickDest::Graveyard".to_string(),
                _ => return None,
            };
            let filter1 = match probe.take("ChangeValid") {
                None => "&Filter::Any".to_string(),
                Some(ref raw) if raw.trim() == "Card" => "&Filter::Any".to_string(),
                Some(raw) => {
                    let expr = self.filter_expr_in_zone(&raw, true)?;
                    format!("&{}", self.body.filter_static("DIG_STEP1", &expr))
                }
            };
            let rem1 = match probe.take("RememberChanged").as_deref() {
                Some("True") => true,
                None => false,
                Some(_) => return None,
            };
            if !probe.exhausted() {
                return None;
            }
            let min1 = u8::from(!opt1);
            let step1_eff = format!(
                "Effect::PeekAndReveal {{ library: PlayerRel::You, count: Amount::Fixed({n1}), \
                 reveal_all: {reveal1}, reveal_chosen: false, filter: {filter1}, \
                 min_pick: {min1}, max_pick: 1, picked: {picked1}, \
                 rest: PeekRestDest::StayInOrder, if_picked: &[] }}"
            );

            let s2_name = sub.as_deref()?.trim().to_string();
            let s2_body = self.svars.get(&s2_name)?.clone();
            let (a2, mut p2) = Params::parse(&s2_body)?;
            p2.drop_prose();
            if a2 != "Dig"
                || !matches!(p2.take("Defined").as_deref(), None | Some("You"))
                || p2.has("RememberChanged")
                || p2.has("SkipReorder")
            {
                return None;
            }
            let dig2_raw = p2.take("DigNum")?;
            let opt2 = match p2.take("Optional").as_deref() {
                None | Some("False") => false,
                Some("True") => true,
                Some(_) => return None,
            };
            if p2.take("ChangeNum").as_deref() != Some("1") {
                return None;
            }
            let random2 = match p2.take("RestRandomOrder").as_deref() {
                None | Some("False") => false,
                Some("True") => true,
                Some(_) => return None,
            };
            let picked2 = match (
                p2.take("DestinationZone").as_deref(),
                p2.take("LibraryPosition").as_deref(),
            ) {
                (None | Some("Hand"), None) => "PeekPickDest::Hand",
                (Some("Graveyard"), None) => "PeekPickDest::Graveyard",
                (Some("Library"), Some("0")) => "PeekPickDest::TopOfLibrary",
                _ => return None,
            };
            let rest2 = match (
                p2.take("DestinationZone2").as_deref(),
                p2.take("LibraryPosition2").as_deref(),
            ) {
                (None | Some("Library"), None | Some("-1")) => {
                    format!("PeekRestDest::BottomOfLibrary {{ random: {random2} }}")
                }
                (Some("Graveyard"), None) if !random2 => "PeekRestDest::Graveyard".to_string(),
                _ => return None,
            };
            let filter2 = match p2.take("ChangeValid") {
                None => "&Filter::Any".to_string(),
                Some(ref raw) if raw.trim() == "Card" => "&Filter::Any".to_string(),
                Some(raw) => {
                    let expr = self.filter_expr_in_zone(&raw, true)?;
                    format!("&{}", self.body.filter_static("DIG_STEP2", &expr))
                }
            };
            let after2 = p2.take("SubAbility");
            if !p2.exhausted() {
                return None;
            }
            let min2 = u8::from(!opt2);
            let make_step2 = |cnt: u32| -> String {
                format!(
                    "Effect::PeekAndReveal {{ library: PlayerRel::You, count: Amount::Fixed({cnt}), \
                     reveal_all: false, reveal_chosen: false, filter: {filter2}, \
                     min_pick: {min2}, max_pick: 1, picked: {picked2}, \
                     rest: {rest2}, if_picked: &[] }}"
                )
            };

            if !rem1 {
                let n2: u32 = dig2_raw.parse().ok()?;
                if opt1 || n2 + 1 != n1 {
                    return None;
                }
                *p = probe;
                *sub = after2;
                return Some(vec![step1_eff, make_step2(n2)]);
            }
            let expected = format!("GE1.{}.{n1}", n1 - 1);
            let svar_def = self.svars.get(dig2_raw.trim())?.trim();
            let rest_cmp = svar_def.strip_prefix("Count$Compare ")?;
            let (cond_var, tail) = rest_cmp.split_once(' ')?;
            if tail != expected
                || self.svars.get(cond_var.trim()).map(|s| s.trim()) != Some("Remembered$Amount")
            {
                return None;
            }
            let trailing = self.wave29_zones_consume_cleanup(after2)?;
            *p = probe;
            *sub = trailing;
            return Some(vec![format!(
                "Effect::CaptureAffected {{ first: &[{step1_eff}], then: &[Effect::IfCondition {{ \
                 condition: Condition::CapturedMatches(&Filter::Any), then: &[{}], \
                 otherwise: &[{}] }}] }}",
                make_step2(n1 - 1),
                make_step2(n1),
            )]);
        }

        if p.peek("RememberChanged") == Some("True")
            && p.peek("DestinationZone") == Some("Exile")
            && self.sub_is_api(sub.as_deref(), "AlterAttribute")
        {
            let mut probe = p.clone();
            probe.take("Defined");
            probe.take("RememberChanged");
            probe.take("DestinationZone");
            probe.take("ChangeValidDesc");
            let count = self.dig_count(&probe.take("DigNum")?)?;
            let reveal_all = match probe.take("Reveal").as_deref() {
                None | Some("False") => false,
                Some("True") => true,
                Some(_) => return None,
            };
            let opt = match probe.take("Optional").as_deref() {
                None | Some("False") => false,
                Some("True") => true,
                Some(_) => return None,
            };
            if probe.take("ChangeNum").as_deref() != Some("1") {
                return None;
            }
            let random = match probe.take("RestRandomOrder").as_deref() {
                None | Some("False") => false,
                Some("True") => true,
                Some(_) => return None,
            };
            let rest_dest = match probe.take("DestinationZone2").as_deref() {
                Some("Graveyard") if !random => "PeekRestDest::Graveyard".to_string(),
                None | Some("Library") => {
                    format!("PeekRestDest::BottomOfLibrary {{ random: {random} }}")
                }
                _ => return None,
            };
            let filter_ref = match probe.take("ChangeValid") {
                None => "&Filter::Any".to_string(),
                Some(raw) => {
                    let expr = self.filter_expr_in_zone(&raw, true)?;
                    format!("&{}", self.body.filter_static("DIG_PLOT", &expr))
                }
            };
            if !probe.exhausted() {
                return None;
            }
            let s1_name = sub.as_deref()?.trim().to_string();
            let s1_body = self.svars.get(&s1_name)?.clone();
            let (a1, mut p1) = Params::parse(&s1_body)?;
            p1.drop_prose();
            if a1 != "AlterAttribute"
                || p1.take("Defined").as_deref() != Some("Remembered")
                || p1.take("Attributes").as_deref() != Some("Plotted")
            {
                return None;
            }
            let after = p1.take("SubAbility");
            if !p1.exhausted() {
                return None;
            }
            let trailing = self.wave29_zones_consume_cleanup(after)?;
            let min_pick = u8::from(!opt);
            *p = probe;
            *sub = trailing;
            return Some(vec![format!(
                "Effect::PeekAndReveal {{ library: PlayerRel::You, count: {count}, \
                 reveal_all: {reveal_all}, reveal_chosen: false, filter: {filter_ref}, \
                 min_pick: {min_pick}, max_pick: 1, picked: PeekPickDest::Exile, \
                 rest: {rest_dest}, if_picked: &[Effect::Plot {{ target: TargetSpec::EventObject }}] }}"
            )]);
        }

        None
    }

    // =========================================================================
    // 15. Exile a card from your hand and plot it (*Jace Reawakened*)
    // =========================================================================

    pub(super) fn wave29_zones_plot_from_hand_chain(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        if api != "ChangeZone"
            || targets_here
            || p.peek("Origin") != Some("Hand")
            || p.peek("Destination") != Some("Exile")
            || p.peek("RememberChanged") != Some("True")
            || !self.sub_is_api(sub.as_deref(), "AlterAttribute")
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("RememberChanged");
        probe.take("Hidden");
        if !matches!(probe.take("DefinedPlayer").as_deref(), None | Some("You"))
            || !matches!(probe.take("Chooser").as_deref(), None | Some("You"))
            || !matches!(probe.take("ChangeNum").as_deref(), None | Some("1"))
        {
            return None;
        }
        let mandatory = probe.take("Mandatory").as_deref() == Some("True");
        let _opt = probe.take("Optional");
        let change_type = probe.take("ChangeType")?;
        if !probe.exhausted() {
            return None;
        }
        let expr = self.filter_expr_in_zone(&change_type, true)?;
        let filter_ref = format!("&{}", self.body.filter_static("HAND_PLOT", &expr));

        let s1_name = sub.as_deref()?.trim().to_string();
        let s1_body = self.svars.get(&s1_name)?.clone();
        let (a1, mut p1) = Params::parse(&s1_body)?;
        p1.drop_prose();
        if a1 != "AlterAttribute"
            || p1.take("Defined").as_deref() != Some("Remembered")
            || p1.take("Attributes").as_deref() != Some("Plotted")
        {
            return None;
        }
        let after = p1.take("SubAbility");
        if !p1.exhausted() {
            return None;
        }
        let trailing = self.wave29_zones_consume_cleanup(after)?;
        let min = u8::from(mandatory);
        *p = probe;
        *sub = trailing;
        Some(vec![format!(
            "Effect::ChooseCardEx {{ chooser: PlayerRel::You, zone: ChooseZone::Hand(PlayerRel::You), \
             filter: {filter_ref}, min: {min}, max: Amount::Fixed(1), reveal_chosen: false, \
             movement: ChooseMove::Exile, not_chosen_movement: ChooseMove::None, \
             then: &[Effect::Plot {{ target: TargetSpec::EventObject }}], for_unchosen: &[] }}"
        )])
    }

    // =========================================================================
    // 16. Opponent hand-exile + remembered follow-up
    //     (*Salt Vampire*, *Cruelclaw's Heist*, *Psychic Theft*)
    // =========================================================================

    #[allow(clippy::too_many_lines)]
    pub(super) fn wave29_zones_hand_exile_remember_chains(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        if api != "ChangeZone"
            || !targets_here
            || target != Some("TargetSpec::Player(PlayerRel::Chosen)")
            || p.peek("Origin") != Some("Hand")
            || p.peek("Destination") != Some("Exile")
            || p.peek("Chooser") != Some("You")
            || p.peek("RememberChanged") != Some("True")
            || p.has("Duration")
            || p.has("ExileFaceDown")
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("Chooser");
        probe.take("RememberChanged");
        probe.take("IsCurse");
        if !matches!(
            probe.take("DefinedPlayer").as_deref(),
            None | Some("Targeted")
        ) || !matches!(probe.take("ChangeNum").as_deref(), None | Some("1"))
        {
            return None;
        }
        let mandatory = probe.take("Mandatory").as_deref() == Some("True");
        let _opt = probe.take("Optional");
        let change_type = probe.take("ChangeType")?;
        if !probe.exhausted() {
            return None;
        }
        let oracle_lower = self.oracle.to_ascii_lowercase();
        let inspect = if oracle_lower.contains("reveals their hand") {
            Some("Effect::RevealHand { who: PlayerRel::Chosen }")
        } else if oracle_lower.contains("look at target opponent's hand")
            || oracle_lower.contains("look at target player's hand")
        {
            // The later choice shows only legal candidates. This look
            // also shows the other cards, privately, even with no candidates.
            Some("Effect::LookAtChosenHand")
        } else {
            None
        };
        let min = u8::from(mandatory);
        let expr = self.filter_expr_in_zone(&change_type, true)?;
        let filter_ref = format!("&{}", self.body.filter_static("HAND_EXILE", &expr));

        let s1_name = sub.as_deref()?.trim().to_string();
        let s1_body = self.svars.get(&s1_name)?.clone();
        let (a1, mut p1) = Params::parse(&s1_body)?;
        p1.drop_prose();

        if a1 == "Draw"
            && p1.take("Defined").as_deref() == Some("Targeted")
            && p1.take("ConditionDefined").as_deref() == Some("Remembered")
            && p1.take("ConditionPresent").as_deref() == Some("Card")
            && matches!(
                p1.take("ConditionCompare").as_deref(),
                None | Some("GE1" | "EQ1")
            )
        {
            let draw_n: u32 = p1.take("NumCards").as_deref().unwrap_or("1").parse().ok()?;
            let after = p1.take("SubAbility");
            if !p1.exhausted() {
                return None;
            }
            let trailing = self.wave29_zones_consume_cleanup(after)?;
            *p = probe;
            *sub = trailing;
            let mut out: Vec<_> = inspect.into_iter().map(str::to_owned).collect();
            out.push(format!(
                "Effect::ChooseCardEx {{ chooser: PlayerRel::You, \
                 zone: ChooseZone::Hand(PlayerRel::Chosen), filter: {filter_ref}, \
                 min: {min}, max: Amount::Fixed(1), reveal_chosen: false, \
                 movement: ChooseMove::Exile, not_chosen_movement: ChooseMove::None, \
                 then: &[Effect::DrawCardsFor {{ amount: Amount::Fixed({draw_n}), \
                 who: PlayerRel::Chosen }}], for_unchosen: &[] }}"
            ));
            return Some(out);
        }

        if a1 == "Effect" {
            let (perm_expr, gift_cond, after_eff) =
                self.wave29_zones_parse_remembered_exile_play_effect(&mut p1, false)?;
            let exile_with_perm = format!(
                "Effect::ExileWithPermission {{ target: TargetSpec::EventObject, until: None, permission: {perm_expr} }}"
            );
            let mut has_end_return = false;
            let trailing = if let Some(ref d_name) = after_eff
                && self.sub_is_api(Some(d_name.as_str()), "DelayedTrigger")
            {
                if gift_cond {
                    return None;
                }
                let d_body = self.svars.get(d_name.trim())?.clone();
                let (d_api, mut dp) = Params::parse(&d_body)?;
                dp.drop_prose();
                if d_api != "DelayedTrigger"
                    || dp.take("Mode").as_deref() != Some("Phase")
                    || dp.take("Phase").as_deref() != Some("End of Turn")
                    || dp.take("RememberObjects").as_deref() != Some("Remembered")
                    || dp.take("PresentZone").as_deref() != Some("Exile")
                    || dp.take("IsPresent").as_deref() != Some("Card.IsTriggerRemembered")
                {
                    return None;
                }
                let exec_name = dp.take("Execute")?;
                let after_d = dp.take("SubAbility");
                if !dp.exhausted() {
                    return None;
                }
                let e_body = self.svars.get(exec_name.trim())?.clone();
                let (e_api, mut ep) = Params::parse(&e_body)?;
                ep.drop_prose();
                if e_api != "ChangeZone"
                    || !matches!(
                        ep.take("Defined").as_deref(),
                        Some("DelayTriggerRememberedLKI" | "DelayTriggerRemembered")
                    )
                    || ep.take("Origin").as_deref() != Some("Exile")
                    || ep.take("Destination").as_deref() != Some("Hand")
                    || !ep.exhausted()
                {
                    return None;
                }
                has_end_return = true;
                self.wave29_zones_consume_cleanup(after_d)?
            } else {
                self.wave29_zones_consume_cleanup(after_eff)?
            };
            let inner_then = if gift_cond {
                format!(
                    "Effect::IfCondition {{ condition: Condition::GiftWasPromised, \
                     then: &[{exile_with_perm}], \
                     otherwise: &[Effect::exile(TargetSpec::EventObject)] }}"
                )
            } else if has_end_return {
                format!(
                    "Effect::CaptureAffected {{ first: &[{exile_with_perm}], \
                     then: &[Effect::ForEachRemembered {{ filter: &Filter::Any, \
                     effects: &[Effect::RegisterDelayedTrigger {{ \
                     when: DelayedTriggerWhen::AtStep {{ step: DelayedStep::EndStep, \
                     whose: None, this_turn_only: false, recurring: false }}, \
                     condition: None, targets: None, remember: TriggerRemember::EventObject, \
                     effects: &[Effect::ReturnToHand {{ target: TargetSpec::EventObject }}] }}] }}] }}"
                )
            } else {
                exile_with_perm
            };
            *p = probe;
            *sub = trailing;
            let mut out: Vec<_> = inspect.into_iter().map(str::to_owned).collect();
            out.push(format!(
                "Effect::ChooseCardEx {{ chooser: PlayerRel::You, \
                 zone: ChooseZone::Hand(PlayerRel::Chosen), filter: {filter_ref}, \
                 min: {min}, max: Amount::Fixed(1), reveal_chosen: false, \
                 movement: ChooseMove::None, not_chosen_movement: ChooseMove::None, \
                 then: &[{inner_then}], for_unchosen: &[] }}"
            ));
            return Some(out);
        }

        None
    }

    // =========================================================================
    // 17. `Dig | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile | Imprint$ True`
    //     (*Rassilon*, *Reno and Rude*, *Synth Eradicator*)
    // =========================================================================

    #[allow(clippy::too_many_lines)]
    fn wave29_zones_dig_imprint_exile_play(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        targets_here: bool,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        if api != "Dig"
            || targets_here
            || p.peek("DigNum") != Some("1")
            || p.peek("ChangeNum") != Some("All")
            || p.peek("DestinationZone") != Some("Exile")
            || p.peek("Imprint") != Some("True")
            || p.has("ExileFaceDown")
            || p.has("RememberChanged")
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("DigNum");
        probe.take("ChangeNum");
        probe.take("DestinationZone");
        probe.take("Imprint");
        let who = self.wave11_player_of_line(
            probe.take("Defined").as_deref(),
            target,
            flags.targets_a_player,
        )?;
        if !Self::is_single_player_rel(who) || !probe.exhausted() {
            return None;
        }

        let s1_name = sub.as_deref()?.trim().to_string();
        let s1_body = self.svars.get(&s1_name)?.clone();
        let (a1, mut p1) = Params::parse(&s1_body)?;
        p1.drop_prose();

        if a1 == "Effect" {
            let (perm_expr, gift_cond, after_eff) =
                self.wave29_zones_parse_remembered_exile_play_effect(&mut p1, true)?;
            if gift_cond {
                return None;
            }
            let trailing = self.wave29_zones_consume_cleanup(after_eff)?;
            *p = probe;
            *sub = trailing;
            return Some(vec![format!(
                "Effect::ExileTopWithPermission {{ who: {who}, count: Amount::Fixed(1), \
                 permission: {perm_expr} }}"
            )]);
        }

        if a1 == "Sacrifice"
            && p1.take("Optional").as_deref() == Some("True")
            && p1.take("RememberSacrificed").as_deref() == Some("True")
            && matches!(p1.take("Defined").as_deref(), None | Some("You"))
            && matches!(p1.take("Amount").as_deref(), None | Some("1"))
        {
            p1.take("SacMessage");
            let sac_valid = p1.take("SacValid")?;
            let eff_svar = p1.take("SubAbility")?;
            if !p1.exhausted() {
                return None;
            }
            let sac_expr = self.filter_expr(&sac_valid)?;
            let sac_filter = format!("&{}", self.body.filter_static("EXILE_SAC", &sac_expr));

            let e_body = self.svars.get(eff_svar.trim())?.clone();
            let (e_api, mut ep) = Params::parse(&e_body)?;
            ep.drop_prose();
            if e_api != "Effect"
                || ep.take("ConditionDefined").as_deref() != Some("Remembered")
                || ep.take("ConditionPresent").as_deref() != Some("Card")
                || !matches!(
                    ep.take("ConditionCompare").as_deref(),
                    None | Some("GE1" | "EQ1")
                )
            {
                return None;
            }
            let (perm_expr, gift_cond, after_eff) =
                self.wave29_zones_parse_remembered_exile_play_effect(&mut ep, true)?;
            if gift_cond {
                return None;
            }
            let trailing = self.wave29_zones_consume_cleanup(after_eff)?;
            *p = probe;
            *sub = trailing;
            return Some(vec![format!(
                "Effect::CaptureAffected {{ \
                 first: &[Effect::ExileTop {{ who: {who}, count: Amount::Fixed(1) }}], \
                 then: &[Effect::MayDo {{ effects: &[Effect::SacrificeOneThen {{ \
                 filter: {sac_filter}, if_it_was: &Filter::Any, \
                 then: &[Effect::GrantRememberedExilePermission {{ \
                 filter: &Filter::Any, permission: {perm_expr} }}] }}] }}] }}"
            )]);
        }

        if a1 == "PutCounter"
            && p1.take("Defined").as_deref() == Some("You")
            && p1.take("CounterType").as_deref() == Some("ENERGY")
            && p1.take("Optional").as_deref() == Some("True")
            && p1.take("RememberPut").as_deref() == Some("True")
        {
            let energy_n: u32 = p1.take("CounterNum")?.parse().ok()?;
            let eff_svar = p1.take("SubAbility")?;
            if !p1.exhausted() {
                return None;
            }
            let e_body = self.svars.get(eff_svar.trim())?.clone();
            let (e_api, mut ep) = Params::parse(&e_body)?;
            ep.drop_prose();
            if e_api != "Effect"
                || ep.take("ConditionDefined").as_deref() != Some("Remembered")
                || ep.take("ConditionPresent").as_deref() != Some("Player")
                || ep.take("ConditionCompare").as_deref() != Some("EQ0")
            {
                return None;
            }
            let (perm_expr, gift_cond, after_eff) =
                self.wave29_zones_parse_remembered_exile_play_effect(&mut ep, true)?;
            if gift_cond {
                return None;
            }
            let trailing = self.wave29_zones_consume_cleanup(after_eff)?;
            *p = probe;
            *sub = trailing;
            return Some(vec![format!(
                "Effect::CaptureAffected {{ \
                 first: &[Effect::ExileTop {{ who: {who}, count: Amount::Fixed(1) }}], \
                 then: &[Effect::ChooseOne {{ choices: &[\
                 Effect::Energy {{ who: PlayerRel::You, amount: Amount::Fixed({energy_n}) }}, \
                 Effect::GrantRememberedExilePermission {{ filter: &Filter::Any, permission: {perm_expr} }}] }}] }}"
            )]);
        }

        None
    }

    fn wave29_zones_parse_remembered_exile_play_effect(
        &self,
        ep: &mut Params,
        from_imprinted: bool,
    ) -> Option<(String, bool, Option<String>)> {
        let expected_rem = if from_imprinted {
            "Imprinted"
        } else {
            "Remembered"
        };
        if !matches!(
            ep.take("RememberObjects").as_deref(),
            Some(v) if v == expected_rem || (!from_imprinted && v == "RememberedCard")
        ) {
            return None;
        }
        let moved = ep.take("ForgetOnMoved").or_else(|| ep.take("ExileOnMoved"));
        if !matches!(moved.as_deref(), None | Some("Exile")) {
            return None;
        }
        let window = match ep.take("Duration").as_deref() {
            None | Some("EndOfTurn") => "PlayWindow::ThisTurn",
            Some("Permanent") => "PlayWindow::WhileExiled",
            Some("UntilTheEndOfYourNextTurn") => "PlayWindow::ThroughYourNextTurn",
            Some("UntilYourNextTurn") => "PlayWindow::UntilYourNextTurn",
            Some("UntilYourNextUpkeep") => "PlayWindow::UntilYourNextUpkeep",
            Some("AsLongAsControl") => "PlayWindow::WhileYouControlSource",
            Some("UntilYourNextEndStep") => "PlayWindow::UntilYourNextEndStep",
            _ => return None,
        };
        let gift_cond = if ep.peek("ConditionPresent") == Some("Card.Self+PromisedGift") {
            ep.take("ConditionZone");
            ep.take("ConditionPresent");
            if !matches!(
                ep.take("ConditionCompare").as_deref(),
                None | Some("EQ1" | "GE1")
            ) {
                return None;
            }
            true
        } else {
            false
        };
        let static_name = ep.take("StaticAbilities")?;
        let after = ep.take("SubAbility");
        if !ep.exhausted() {
            return None;
        }
        let st_body = self.svars.get(static_name.trim())?.clone();
        let (st_mode, mut stp) = Params::parse(&st_body)?;
        stp.drop_prose();
        if st_mode != "Continuous"
            || stp.take("MayPlay").as_deref() != Some("True")
            || stp.take("AffectedZone").as_deref() != Some("Exile")
        {
            return None;
        }
        let cast_only = match stp.take("Affected").as_deref() {
            Some("Card.IsRemembered") => self.zones_only_casts(),
            Some("Card.IsRemembered+nonLand" | "Card.nonLand+IsRemembered") => true,
            _ => return None,
        };
        let any_type = stp.take("MayPlayIgnoreType").as_deref() == Some("True");
        let any_color = stp.take("MayPlayIgnoreColor").as_deref() == Some("True");
        let free = stp.take("MayPlayWithoutManaCost").as_deref() == Some("True");
        if !stp.exhausted() {
            return None;
        }
        let mut perm = if cast_only {
            format!("ExilePermission::cast({window})")
        } else {
            format!("ExilePermission::play({window})")
        };
        if free {
            perm.push_str(".without_paying_mana_cost()");
        }
        if any_type {
            perm.push_str(".spend_mana_as_any_type()");
        } else if any_color {
            perm.push_str(".spend_mana_as_any_color()");
        }
        Some((perm, gift_cond, after))
    }

    /// Single-target graveyard reanimate with `RememberChanged$ True` + `AtEOT$`
    /// followed by `Animate | Keywords$ Haste | Defined$ Remembered` (*Greasefang*).
    pub(super) fn wave29_zones_reanimate_haste_at_eot(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        targets_here: bool,
        single_target: bool,
    ) -> Option<Vec<String>> {
        let tgt = target.filter(|t| t.starts_with("TargetSpec::CardInGraveyard("))?;
        if api != "ChangeZone"
            || !targets_here
            || !single_target
            || p.peek("Origin") != Some("Graveyard")
            || p.peek("Destination") != Some("Battlefield")
            || p.peek("RememberChanged") != Some("True")
            || !p.has("AtEOT")
            || p.has("Tapped")
            || p.has("Attacking")
            || p.has("Duration")
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("RememberChanged");
        if let Some(g) = probe.take("GainControl")
            && g != "True"
        {
            return None;
        }
        let at_eot = probe.take("AtEOT")?;
        if !probe.exhausted() {
            return None;
        }
        let (mut when_expr, action_expr) = Self::wave29_zones_at_eot_spec(&at_eot)?;
        if at_eot == "Hand"
            && self
                .oracle
                .to_ascii_lowercase()
                .contains("your next end step")
        {
            when_expr = "DelayedTriggerWhen::AtStep { step: DelayedStep::EndStep, whose: Some(PlayerRel::You), this_turn_only: false, recurring: false }";
        }
        let s1_name = sub.as_deref()?.trim().to_string();
        let s1_body = self.svars.get(&s1_name)?.clone();
        let (a1, mut p1) = Params::parse(&s1_body)?;
        p1.drop_prose();
        if a1 != "Animate"
            || p1.take("Defined").as_deref() != Some("Remembered")
            || p1.take("Keywords").as_deref() != Some("Haste")
        {
            return None;
        }
        let dur = match p1.take("Duration").as_deref() {
            None | Some("EndOfTurn") => "Duration::UntilEndOfTurn",
            Some("Permanent") => "Duration::Indefinitely",
            _ => return None,
        };
        let after = p1.take("SubAbility");
        if !p1.exhausted() {
            return None;
        }
        let trailing = self.wave29_zones_consume_cleanup(after)?;
        *p = probe;
        *sub = trailing;
        Some(vec![format!(
            "Effect::CaptureAffected {{ \
             first: &[Effect::GraveyardToBattlefield {{ target: {tgt}, owner_control: false, \
             counters: None }}], \
             then: &[Effect::ForEachRemembered {{ filter: &Filter::Any, effects: &[\
             Effect::ModifyEvent {{ modifier: Modifier::AddKeyword(KeywordSet::HASTE), \
             duration: {dur} }}, \
             Effect::RegisterDelayedTrigger {{ when: {when_expr}, condition: None, \
             targets: None, remember: TriggerRemember::EventObject, \
             effects: &[{action_expr}] }}] }}] }}"
        )])
    }
}
