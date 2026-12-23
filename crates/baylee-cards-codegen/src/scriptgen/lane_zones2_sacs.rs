//! Permanents given up or destroyed: who picks them, who has to, and what
//! each player gets for their own.
use super::lane_zones2::Aim;
use super::{Chain, Params, Tx};

/// `first`, and what follows from the objects or players it named.
fn captured(first: &str, then: &str) -> String {
    format!("Effect::CaptureAffected {{ first: &[{first}], then: &[{then}] }}")
}

/// `chooser` picks `count` permanents `filter` matches; nothing happens to
/// them yet.
fn picks(chooser: &str, filter: &str, count: i64) -> String {
    format!(
        "Effect::ChooseCardEx {{ chooser: {chooser}, zone: ChooseZone::Battlefield, \
         filter: &{filter}, min: {count}, max: Amount::Fixed({count}), reveal_chosen: false, \
         movement: ChooseMove::None, not_chosen_movement: ChooseMove::None, then: &[], \
         for_unchosen: &[] }}"
    )
}

const DESTROY_THEM: &str = "Effect::DestroyAll { filter: &Filter::IsRemembered, no_regen: false }";

impl Tx<'_> {
    /// "Target opponent chooses a creature they control. Destroy that
    /// creature", "you destroy four lands you control".
    pub(super) fn zones2_destroys_its_pick(
        &mut self,
        p: &mut Params,
        aim: Aim<'_>,
    ) -> Option<Vec<String>> {
        let caught = Self::zones2_says(
            p,
            &[
                ("Destroy", "True"),
                ("SacValid", "*"),
                ("?Amount", "*"),
                ("?Defined", "You"),
            ],
        )?;
        let who = if aim.is_here() {
            "PlayerRel::Chosen"
        } else if aim.is_nobody() {
            "PlayerRel::You"
        } else {
            return None;
        };
        let count = match caught[1].as_str() {
            "" => 1,
            raw => self.plain_num(raw)?,
        };
        // Whoever has to choose may choose what cannot be destroyed.
        let valid = caught[0].replace(".withoutIndestructible", "");
        let expr = self.filter_expr(&valid)?;
        let filter = self.body.filter_static(
            "PICKED",
            &format!("Filter::And(&[{expr}, Filter::ControlledBy({who})])"),
        );
        Some(vec![captured(&picks(who, &filter, count), DESTROY_THEM)])
    }

    /// "Choose a land of each basic land type, then destroy those lands."
    /// One land may be chosen for several types.
    pub(super) fn zones2_destroys_one_of_each_basic_type(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        Self::zones2_says(
            p,
            &[
                ("?Defined", "You"),
                ("Choices", "Land"),
                ("EachBasicType", "True"),
            ],
        )?;
        self.zones2_goes_on(sub, &[("DestroyAll", &[("ValidCards", "Card.ChosenCard")])])?;
        let mut chosen = Vec::new();
        for kind in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
            let expr = self.filter_expr(kind)?;
            let filter = self.body.filter_static("BASIC", &expr);
            chosen.push(picks("PlayerRel::You", &filter, 1));
        }
        Some(vec![captured(&chosen.join(", "), DESTROY_THEM)])
    }

    /// "Each player who controls the most lands sacrifices two lands." Who
    /// that is is settled before the first one goes.
    pub(super) fn zones2_the_richest_pay(&mut self, p: &mut Params) -> Option<Vec<String>> {
        let caught = Self::zones2_says(
            p,
            &[
                ("Defined", "Player.withMostTypeLand"),
                ("SacValid", "Land"),
                ("?Amount", "*"),
            ],
        )?;
        let count = match caught[0].as_str() {
            "" => 1,
            raw => self.plain_num(raw)?,
        };
        if !self.zones2_prints(&["each player who controls the most lands"]) {
            return None;
        }
        Some(vec![captured(
            "Effect::ForEachPlayer { players: PlayerRel::EachPlayer, effects: &[\
             Effect::IfCondition { condition: Condition::AmountCompare { \
             left: &Amount::CountOf { filter: &Filter::And(&[Filter::LAND, \
             Filter::ControlledBy(PlayerRel::EventPlayer)]), zone: ZoneSel::Battlefield }, \
             op: AmountCmp::AtLeast, right: &Amount::HighestControlledCount { \
             among: PlayerRel::EachPlayer, filter: &Filter::LAND } }, then: &[\
             Effect::ChoosePlayerFrom { among: PlayerRel::EventPlayer }], otherwise: &[] }] }",
            &format!(
                "Effect::SacrificeAmountForPlayers {{ who: PlayerRel::RememberedPlayer, \
                 filter: &Filter::LAND, amount: Amount::Fixed({count}) }}"
            ),
        )])
    }

    /// "Destroy target land. If that land was legendary, its controller
    /// sacrifices another land."
    pub(super) fn zones2_destroys_and_asks_for_more(
        &mut self,
        mut p: Params,
        chain: &mut Chain,
    ) -> Option<()> {
        let mut sub = p.take("SubAbility");
        let first = self.zones2_apart(&p.to_node_spec("Destroy"), chain)?;
        let (api, mut more) = self.named_step(sub.take().as_deref())?;
        sub = more.take("SubAbility");
        let caught = Self::zones2_says(
            &mut more,
            &[
                ("Defined", "TargetedController"),
                ("SacValid", "*"),
                ("ConditionDefined", "Targeted"),
                ("ConditionPresent", "*"),
                ("ConditionCompare", "EQ1"),
            ],
        )?;
        let (kind, rest) = caught[1].split_once('.')?;
        if api != "Sacrifice"
            || kind != caught[0]
            || !self.zones2_prints(&["its controller sacrifices another "])
            || !self.zones2_prints(&["if that land was ", "if that permanent was "])
        {
            return None;
        }
        let was = self.filter_expr(&format!("Permanent.{rest}"))?;
        let was = self.body.filter_static("WAS", &was);
        let other = self.filter_expr(kind)?;
        let other = self.body.filter_static(
            "ANOTHER",
            &format!("Filter::And(&[{other}, Filter::NotRemembered])"),
        );
        chain.effects.push(format!(
            "Effect::RememberTargetsThen {{ then: &[{}, Effect::IfCondition {{ \
             condition: Condition::RememberedMatches(&{was}), then: &[\
             Effect::SacrificeFilter {{ who: PlayerRel::ControllerOfTarget, \
             filter: &{other} }}], otherwise: &[] }}] }}",
            first.join(", ")
        ));
        self.chain_sub_ability(sub, chain)
    }

    /// "Choose target creature that player controls. The player sacrifices
    /// that creature."
    pub(super) fn zones2_the_target_is_sacrificed(
        &mut self,
        mut p: Params,
        chain: &mut Chain,
    ) -> Option<()> {
        let sub = p.take("SubAbility");
        if p.take("Defined")? != "Targeted"
            || chain.target.is_some()
            || p.has("TargetMin")
            || p.has("TargetMax")
            || !self.zones2_prints(&[
                "the player sacrifices that creature",
                "its controller sacrifices it",
            ])
        {
            return None;
        }
        p.claim_label("ValidTgtsDesc", "ValidTgts");
        let valid = p.take("ValidTgts")?;
        self.chain_target("SacrificeAll", &mut p, &valid, chain, None)?;
        if !p.exhausted() {
            return None;
        }
        chain.effects.push(
            "Effect::RememberTargetsThen { then: &[\
             Effect::SacrificeAll { filter: &Filter::IsRemembered }] }"
                .to_string(),
        );
        self.chain_sub_ability(sub, chain)
    }

    /// "Choose an opponent. You and that player each sacrifice a creature.
    /// Each player who sacrificed a creature this way draws two cards", and
    /// "choose an opponent. Return a creature card from your graveyard to the
    /// battlefield, then that player returns a creature card from their
    /// graveyard to the battlefield".
    pub(super) fn zones2_offers_to_an_opponent(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        Self::zones2_says(p, &[("?Defined", "You"), ("Choices", "Player.Opponent")])?;
        let (api, _) = self.named_step(sub.as_deref())?;
        if api == "ChangeZone" {
            return self.zones2_both_raise_one(sub);
        }
        let caught = self.zones2_goes_on(
            sub,
            &[
                (
                    "Sacrifice",
                    &[
                        ("Defined", "Player.Chosen,You"),
                        ("SacValid", "*"),
                        ("RememberSacrificed", "True"),
                    ],
                ),
                (
                    "RepeatEach",
                    &[
                        ("RepeatPlayers", "Player.Chosen,You"),
                        ("RepeatSubAbility", "*"),
                    ],
                ),
            ],
        )?;
        let (api, mut draw) = self.named_step(Some(&caught[1]))?;
        let drawn = Self::zones2_says(
            &mut draw,
            &[
                ("Defined", "Player.IsRemembered"),
                ("NumCards", "*"),
                ("ConditionCheckSVar", "*"),
                ("ConditionSVarCompare", "GE1"),
            ],
        )?;
        let valid = &caught[0];
        if api != "Draw"
            || !self.zones2_number_is(
                &drawn[1],
                &[&format!("RememberedLKI$Valid {valid}.RememberedPlayerCtrl")],
            )
        {
            return None;
        }
        let count = self.plain_num(&drawn[0])?;
        let expr = self.filter_expr(valid)?;
        let filter = self.body.filter_static("GIVEN", &expr);
        // The two of them are named first so that they sacrifice at once.
        Some(vec![captured(
            "Effect::ChoosePlayerFrom { among: PlayerRel::You }, \
             Effect::ChoosePlayerFrom { among: PlayerRel::EachOpponent }",
            &captured(
                &format!(
                    "Effect::SacrificeAmountForPlayers {{ who: PlayerRel::RememberedPlayer, \
                     filter: &{filter}, amount: Amount::Fixed(1) }}"
                ),
                &format!(
                    "Effect::DrawCardsFor {{ amount: Amount::Fixed({count}), \
                     who: PlayerRel::RememberedController }}"
                ),
            ),
        )])
    }

    fn zones2_both_raise_one(&mut self, sub: &mut Option<String>) -> Option<Vec<String>> {
        let caught = self.zones2_goes_on(
            sub,
            &[
                (
                    "ChangeZone",
                    &[
                        ("Origin", "Graveyard"),
                        ("Destination", "Battlefield"),
                        ("ChangeType", "*"),
                        ("?ChangeNum", "1"),
                        ("Hidden", "True"),
                        ("Mandatory", "True"),
                    ],
                ),
                (
                    "ChangeZone",
                    &[
                        ("Origin", "Graveyard"),
                        ("Destination", "Battlefield"),
                        ("ChangeType", "*"),
                        ("DefinedPlayer", "ChosenPlayer"),
                        ("Chooser", "ChosenPlayer"),
                        ("?ChangeNum", "1"),
                        ("Hidden", "True"),
                        ("Mandatory", "True"),
                    ],
                ),
            ],
        )?;
        let mine = caught[0].strip_suffix(".YouCtrl")?;
        if caught[1].strip_suffix(".ChosenCtrl")? != mine {
            return None;
        }
        let filter = self.zones2_cards(mine, "RAISED")?;
        let raise = |who: &str, then: &str, movement: &str| {
            format!(
                "Effect::ChooseCardEx {{ chooser: {who}, zone: ChooseZone::Graveyard({who}), \
                 filter: &{filter}, min: 1, max: Amount::Fixed(1), reveal_chosen: false, \
                 movement: {movement}, not_chosen_movement: ChooseMove::None, then: &[{then}], \
                 for_unchosen: &[] }}"
            )
        };
        Some(vec![
            "Effect::ChoosePlayerFrom { among: PlayerRel::EachOpponent }".to_string(),
            raise(
                "PlayerRel::You",
                "",
                "ChooseMove::Battlefield { tapped: false }",
            ),
            raise(
                "PlayerRel::Chosen",
                "Effect::GraveyardToBattlefield { target: TargetSpec::EventObject, \
                 owner_control: true, counters: None }",
                "ChooseMove::None",
            ),
        ])
    }

    /// "For each land sacrificed this way, its controller may search their
    /// library for a basic land card and put it onto the battlefield tapped",
    /// each player for all of theirs at once.
    pub(super) fn zones2_each_finds_as_many(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        let caught = Self::zones2_says(p, &[("ValidCards", "*"), ("RememberSacrificed", "True")])?;
        let steps = self.zones2_goes_on(
            sub,
            &[
                (
                    "RepeatEach",
                    &[
                        ("DefinedCards", "*"),
                        ("UseImprinted", "True"),
                        ("RepeatSubAbility", "*"),
                        ("?ClearRemembered", "True"),
                    ],
                ),
                ("Shuffle", &[("Defined", "Player.IsRemembered")]),
            ],
        )?;
        let kind = steps[0].strip_prefix("DirectRemembered.")?;
        let (api, mut search) = self.named_step(Some(&steps[1]))?;
        let found = Self::zones2_says(
            &mut search,
            &[
                ("Origin", "Library"),
                ("Destination", "Battlefield"),
                ("ChangeType", "*"),
                ("Tapped", "True"),
                ("RememberSearcher", "True"),
                ("DefinedPlayer", "ImprintedController"),
                ("Chooser", "ImprintedController"),
                ("NoShuffle", "True"),
                ("Optional", "True"),
            ],
        )?;
        if api != "ChangeZone" || !self.zones2_prints(&["sacrificed this way, its controller"]) {
            return None;
        }
        let given = self.filter_expr(&caught[0])?;
        let given = self.body.filter_static("GIVEN", &given);
        let kind = self.filter_expr(kind)?;
        let filter = self.zones2_cards(&found[0], "FOUND")?;
        Some(vec![captured(
            &format!("Effect::SacrificeAll {{ filter: &{given} }}"),
            &Self::zones2_searches_for_own(&kind, &filter),
        )])
    }

    /// Each player searches for as many cards as they lost of `kind`; who
    /// lost none doesn't search.
    fn zones2_searches_for_own(kind: &str, filter: &str) -> String {
        let theirs = format!(
            "Amount::RememberedMatching(&Filter::And(&[{kind}, \
             Filter::ControlledBy(PlayerRel::EventPlayer)]))"
        );
        format!(
            "Effect::ForEachPlayer {{ players: PlayerRel::EachPlayer, effects: &[\
             Effect::IfCondition {{ condition: Condition::AmountAtLeast({theirs}, 1), then: &[\
             Effect::PlayersSearch {{ players: PlayerRel::EventPlayer, filter: &{filter}, \
             count: {theirs}, find: &Find::BATTLEFIELD_TAPPED }}], otherwise: &[] }}] }}"
        )
    }

    /// "Exile target creature you don't control. For each creature exiled
    /// this way, its controller searches their library for a basic land
    /// card. Those players put those cards onto the battlefield tapped, then
    /// shuffle."
    pub(super) fn zones2_exiles_for_lands(
        &mut self,
        mut p: Params,
        chain: &mut Chain,
    ) -> Option<()> {
        if p.take("RememberLKI")? != "True" {
            return None;
        }
        let mut sub = p.take("SubAbility");
        let first = self.zones2_apart(&p.to_node_spec("ChangeZone"), chain)?;
        let caught = self.zones2_goes_on(
            &mut sub,
            &[(
                "RepeatEach",
                &[("RepeatPlayers", "Player"), ("RepeatSubAbility", "*")],
            )],
        )?;
        let (api, mut search) = self.named_step(Some(&caught[0]))?;
        let found = Self::zones2_says(
            &mut search,
            &[
                ("Optional", "True"),
                ("Origin", "Library"),
                ("Destination", "Battlefield"),
                ("Tapped", "True"),
                ("ChangeType", "*"),
                ("ChangeNum", "*"),
                ("DefinedPlayer", "Player.IsRemembered"),
                ("ConditionCheckSVar", "*"),
                ("ConditionSVarCompare", "GE1"),
            ],
        )?;
        let theirs = ["RememberedLKI$Valid Card.RememberedPlayerCtrl"];
        if api != "ChangeZone"
            || !self.zones2_number_is(&found[1], &theirs)
            || !self.zones2_number_is(&found[2], &theirs)
            || !self.zones2_prints(&["exiled this way, its controller searches their library"])
        {
            return None;
        }
        let filter = self.zones2_cards(&found[0], "FOUND")?;
        chain.effects.push(captured(
            &first.join(", "),
            &Self::zones2_searches_for_own("Filter::Any", &filter),
        ));
        self.chain_sub_ability(sub, chain)
    }
}
