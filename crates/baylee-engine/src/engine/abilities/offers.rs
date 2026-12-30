//! Legal-action offers and payable activation windows.
#[allow(clippy::wildcard_imports)] // shared ability vocabulary
use super::*;

/// The two cost lists [`Engine::spell_adjustments`] builds in one walk.
#[derive(Default)]
pub(super) struct SpellAdjustments {
    increases: Vec<(ObjectId, crate::choice::CastModeKind, u32)>,
    reductions: Vec<(ObjectId, crate::choice::CastModeKind, u32)>,
}

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    pub(super) fn activation_increases(&self, player: PlayerId) -> Vec<(ObjectId, u32)> {
        if !self.state.effects.may_change_or_forbid_abilities()
            || !self.state.effects.iter().any(|fx| {
                matches!(
                    fx.modifier,
                    baylee_cards_dsl::Modifier::AbilitiesCostMore(_)
                )
            })
        {
            return Vec::new();
        }
        self.state
            .battlefield_seen()
            .filter(|id| {
                self.state
                    .object(*id)
                    .is_some_and(|o| o.controller == player)
            })
            .filter_map(|id| {
                let n = casting::activation_increase(&self.state, id);
                (n > 0).then_some((id, n))
            })
            .collect()
    }

    /// The cards whose price `spell_adjustments` publishes: the seat's own
    /// candidate zones and its explicit play permissions, each once, in
    /// handle order. Never another seat's hand (`docs/protocol.md`).
    fn cost_candidates(&self, player: PlayerId) -> Vec<ObjectId> {
        let mut cards: Vec<_> = [
            ZoneLocation::Hand(player),
            ZoneLocation::Graveyard(player),
            ZoneLocation::Command(player),
            ZoneLocation::Exile(player),
        ]
        .into_iter()
        .flat_map(|zone| self.state.zones.list(zone).iter().copied())
        .collect();
        cards.extend(
            self.state
                .play_permissions
                .iter()
                .filter(|p| p.player == player)
                .map(|p| p.card),
        );
        if let Some(card) = self
            .state
            .zones
            .list(ZoneLocation::Library(player))
            .last()
            .filter(|card| casting::library_top_spell_open(&self.state, player, **card))
        {
            cards.push(*card);
        }
        cards.sort_unstable();
        cards.dedup();
        cards
    }

    /// What `LegalActions::spell_increases` and `spell_reductions` publish:
    /// the generic mana CR 601.2f adds to and takes off each card this seat
    /// might cast, per way of casting it that prices differently, so that a
    /// planner tapping lands before the cast taps for the price the wizard
    /// will charge (`SpellAdjustment::price`) and not the printed one.
    ///
    /// The reductions are the rules effects' (Goblin Warchief's "Goblin
    /// spells you cast cost {1} less") **and** the card's own printed one
    /// (affinity, Surgical Metamorph), because the planners can read neither
    /// off the view — a printed reduction's condition or count is evaluated
    /// here. Increases exclude commander tax, which the view carries and the
    /// planners add themselves. Both lists are empty on a board without
    /// either, which is the usual board: the walk over `cost_candidates` asks
    /// nothing more of a card than whether its faces print a reduction.
    fn board_spell_cost_flags(&self, player: PlayerId) -> (bool, bool, u32) {
        let effects = self.state.effects.may_change_spell_costs();
        let increases = effects
            && self.state.effects.iter().any(|fx| {
                matches!(
                    fx.modifier,
                    baylee_cards_dsl::Modifier::SpellsCostMore(_)
                        | baylee_cards_dsl::Modifier::SpellsCostMorePerControlled(_)
                        | baylee_cards_dsl::Modifier::SpellsCostMoreMana(_)
                        | baylee_cards_dsl::Modifier::RaiseCostIfTargets {
                            abilities: false,
                            ..
                        }
                        | baylee_cards_dsl::Modifier::AdjustSpellCostByCast {
                            delta_per_unit: 1..=i8::MAX,
                            ..
                        }
                        | baylee_cards_dsl::Modifier::AdjustSpellCostByAmount {
                            increase: true,
                            ..
                        }
                        | baylee_cards_dsl::Modifier::FirstSpellEachTurnCostAdjust {
                            increase: true,
                            ..
                        }
                        | baylee_cards_dsl::Modifier::FirstSpellEachTurnCostAdjustByAmount {
                            increase: true,
                            ..
                        }
                        | baylee_cards_dsl::Modifier::RaiseCostIfTargetsYouOrPermanent { .. }
                        | baylee_cards_dsl::Modifier::AdjustSpellCostBeyondFirstTarget { .. }
                )
            });
        let next = self
            .state
            .per_turn
            .next_spell_cost_reduction
            .get(usize::from(player.get()))
            .copied()
            .unwrap_or(0);
        let reductions = next > 0
            || (effects
                && self.state.effects.iter().any(|fx| {
                    matches!(
                fx.modifier,
                baylee_cards_dsl::Modifier::SpellsCostLess(_)
                    | baylee_cards_dsl::Modifier::SpellsCostLessMana { .. }
                    | baylee_cards_dsl::Modifier::SpellsCostLessManaByAmount { .. }
                    | baylee_cards_dsl::Modifier::SpellsCostLessByAmount(_)
                    | baylee_cards_dsl::Modifier::SpellsCostLessPerCounter(_)
                    | baylee_cards_dsl::Modifier::AdjustSpellCostByCast {
                        delta_per_unit: i8::MIN..=-1,
                        ..
                    }
                    | baylee_cards_dsl::Modifier::ReduceCostIfTargets {
                        abilities: false,
                        ..
                    }
                    | baylee_cards_dsl::Modifier::AdjustSpellCostByAmount {
                        increase: false,
                        ..
                    }
                    | baylee_cards_dsl::Modifier::FirstSpellEachTurnCostAdjust {
                        increase: false,
                        ..
                    }
                    | baylee_cards_dsl::Modifier::FirstSpellEachTurnCostAdjustByAmount {
                        increase: false,
                        ..
                    }
                    | baylee_cards_dsl::Modifier::SpellsCostLessPerSharedCardTypeWithExiled { .. }
                    | baylee_cards_dsl::Modifier::ReduceCostIfTargetsCheck { .. }
            )
                }));
        (increases, reductions, next)
    }

    #[allow(clippy::too_many_lines)]
    pub(super) fn spell_adjustments(&self, player: PlayerId) -> SpellAdjustments {
        use crate::choice::CastModeKind;
        let (increases, reductions, next) = self.board_spell_cost_flags(player);
        let mut out = SpellAdjustments::default();
        for card in self.cost_candidates(player) {
            let Some(def) = self
                .state
                .object(card)
                .and_then(|o| o.card)
                .and_then(|c| self.lookup.card(c.index))
            else {
                continue;
            };
            let printed = def.faces.iter().any(|f| f.cost_reduction.is_some());
            let self_statics = casting::card_has_self_spell_cost_statics(def);
            if !increases && !reductions && !printed && !self_statics {
                continue;
            }
            let commander = casting::commander_tax(&self.state, player, card);
            let board_adjusts = increases || reductions || self_statics;
            let adjust = |face: usize, form: Option<casting::SpellForm>| {
                self.face_cast_adjustment(
                    player,
                    card,
                    def,
                    face,
                    form,
                    commander,
                    board_adjusts,
                    next,
                )
            };
            let normal = adjust(0, None);
            let mut publish = |kind, (increase, reduction): (u32, u32)| {
                // `Normal` only when it is something; another way of casting
                // whenever it differs from `Normal`, zero included, because
                // it overrides `Normal` (`LegalActions::spell_increase`).
                let says_something = |n: u32, normal: u32| {
                    if kind == CastModeKind::Normal {
                        n > 0
                    } else {
                        n != normal
                    }
                };
                if says_something(increase, normal.0) {
                    out.increases.push((card, kind, increase));
                }
                if says_something(reduction, normal.1) {
                    out.reductions.push((card, kind, reduction));
                }
            };
            publish(CastModeKind::Normal, normal);
            for face in 1..def.faces.len() {
                publish(CastModeKind::Face(face), adjust(face, None));
            }
            if let Some(prototype) = def.faces[0].prototype {
                publish(
                    CastModeKind::Prototype,
                    adjust(0, Some(casting::SpellForm::Prototype(prototype))),
                );
            }
            if def.faces[0].has_face_down_cast() {
                publish(
                    CastModeKind::Disguise,
                    adjust(0, Some(casting::SpellForm::Disguise)),
                );
            }
            if let Some(bestow) = def.faces[0].bestow {
                publish(
                    CastModeKind::Bestow,
                    adjust(0, Some(casting::SpellForm::Bestow(bestow))),
                );
            }
            if let Some((_, cost)) = def.faces[0].impending {
                publish(
                    CastModeKind::Impending,
                    adjust(0, Some(casting::SpellForm::Impending(cost))),
                );
            }
            if casting::plot_permission(&self.state, player, card) {
                publish(
                    CastModeKind::Plot,
                    adjust(0, Some(casting::SpellForm::Plot)),
                );
            }
            if let Some(opt_cost) = def.faces[0].optional_cost {
                publish(
                    CastModeKind::OptionalCost,
                    adjust(0, Some(casting::SpellForm::OptionalCost(opt_cost.mana))),
                );
            }
            if let Some(fb) = def.faces[0].flashback {
                publish(
                    CastModeKind::Flashback,
                    adjust(0, Some(casting::SpellForm::Flashback(fb))),
                );
            }
            if let Some(dash) = def.faces[0].dash {
                publish(
                    CastModeKind::Dash,
                    adjust(0, Some(casting::SpellForm::Dash(dash))),
                );
            }
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn face_cast_adjustment(
        &self,
        player: PlayerId,
        card: ObjectId,
        def: &'static baylee_cards_dsl::CardDef,
        face: usize,
        form: Option<casting::SpellForm>,
        commander: u32,
        board_adjusts: bool,
        next: u32,
    ) -> (u32, u32) {
        // One adjustment per way of casting, read for both lists. The
        // printed reduction rides with the face it is printed on, and the
        // disguise form has none: `cast_wizard::options` prices a face
        // down spell at `{3}` with no reduction of the card's own.
        let adjustment = if board_adjusts {
            casting::face_adjustment(&self.state, player, card, def, face, form)
        } else {
            casting::SpellAdjustment {
                reduction: next,
                ..casting::SpellAdjustment::default()
            }
        };
        let own = if matches!(form, Some(casting::SpellForm::Disguise)) {
            0
        } else {
            casting::printed_reduction(&self.state, &def.faces[face], player, card)
        };
        let raw_cost = form.map_or(def.faces[face].mana_cost, |f| match f {
            casting::SpellForm::Prototype(p) => p.cost,
            casting::SpellForm::Disguise => const { baylee_core::mana::ManaCost::parse("{3}") },
            casting::SpellForm::Bestow(c) => c.mana,
            casting::SpellForm::Foretell(c)
            | casting::SpellForm::Impending(c)
            | casting::SpellForm::Flashback(c)
            | casting::SpellForm::Dash(c) => c,
            casting::SpellForm::OptionalCost(c) => def.faces[face].mana_cost.combine(&c),
            casting::SpellForm::Plot => baylee_core::mana::ManaCost::ZERO,
            casting::SpellForm::Blitz => {
                casting::effective_blitz_cost(&self.state, player, card, &def.faces[face], face)
                    .map_or(def.faces[face].mana_cost, |c| c.mana)
            }
        });
        let preview = if matches!(form, Some(casting::SpellForm::Disguise)) {
            casting::PreviewDynamicDelta::default()
        } else {
            let preview_kind = if matches!(form, Some(casting::SpellForm::Bestow(_))) {
                casting::PreviewCastKind::Bestow
            } else {
                casting::PreviewCastKind::Face
            };
            casting::preview_cast_metric_bounds_for(
                &self.state,
                player,
                card,
                def,
                face,
                form,
                preview_kind,
                &adjustment,
            )
        };
        let with_inc = raw_cost
            .with_x(0)
            .combine(&adjustment.mana_increase)
            .with_more_generic(adjustment.increase.saturating_add(preview.min_increase));
        let colored_only_saved = with_inc.cmc().saturating_sub(
            with_inc
                .with_less_mana(&adjustment.colored_only_reduction, true)
                .cmc(),
        );
        (
            adjustment
                .increase
                .saturating_add(preview.min_increase)
                .saturating_add(adjustment.mana_increase.cmc())
                .saturating_sub(if adjustment.commander_tax_replaced {
                    0
                } else {
                    commander
                }),
            adjustment
                .reduction
                .saturating_add(preview.min_reduction)
                .saturating_add(own)
                .saturating_add(adjustment.mana_reduction.cmc())
                .saturating_add(preview.min_mana_reduction.cmc())
                .saturating_add(colored_only_saved),
        )
    }

    /// `LegalActions::buyback_less`: every printed reduction applies to every
    /// spell, so one number serves the planners.
    fn buyback_less(&self) -> u32 {
        if !self.state.effects.may_change_spell_costs() {
            return 0;
        }
        self.state
            .effects
            .iter()
            .filter_map(|effect| match effect.modifier {
                baylee_cards_dsl::Modifier::BuybackCostsLess(amount) => Some(amount),
                _ => None,
            })
            .fold(0, u32::saturating_add)
    }

    #[doc(hidden)]
    pub fn compute_legal(&self, player: PlayerId) -> LegalActions {
        self.compute_legal_inner(player, true)
    }

    /// [`Self::compute_legal`] for a caller that reads its mana alone. The
    /// ways to cast each card are left out: whether one can be paid for asks
    /// this very list.
    pub(in crate::engine) fn compute_legal_for_mana(&self, player: PlayerId) -> LegalActions {
        self.compute_legal_inner(player, false)
    }

    #[allow(clippy::too_many_lines)]
    fn compute_legal_inner(&self, player: PlayerId, check_assist: bool) -> LegalActions {
        let adjustments = self.spell_adjustments(player);
        let mut legal = LegalActions {
            can_pass: true,
            spell_increases: adjustments.increases,
            spell_reductions: adjustments.reductions,
            buyback_less: self.buyback_less(),
            activation_increases: self.activation_increases(player),
            ..LegalActions::default()
        };
        let main_phase = matches!(self.state.turn.phase, Phase::FirstMain | Phase::SecondMain);
        let sorcery_timing =
            main_phase && self.state.is_active_player(player) && self.state.zones.stack_is_empty();
        // Check broad zone access once; native Mayhem opens only its own card.
        let graveyard_open = casting::land_zone_open(&self.state, player, Zone::Graveyard);
        let graveyard: &[ObjectId] = if graveyard_open
            || self
                .state
                .per_turn
                .discarded_to_graveyard
                .iter()
                .any(|(_, discarder)| *discarder == player)
        {
            self.state.zones.list(ZoneLocation::Graveyard(player))
        } else {
            &[]
        };
        for (&card, from_hand) in self
            .state
            .zones
            .list(ZoneLocation::Hand(player))
            .iter()
            .map(|c| (c, true))
            .chain(
                graveyard
                    .iter()
                    .filter(|card| {
                        graveyard_open
                            || casting::mayhem_land_permission(&self.state, player, **card)
                            || casting::mayhem_spell_permission(&self.state, player, **card)
                    })
                    .map(|c| (c, false)),
            )
            .chain(
                self.state
                    .zones
                    .list(ZoneLocation::Library(player))
                    .last()
                    .filter(|card| {
                        casting::land_card_open(&self.state, player, **card)
                            || casting::library_top_spell_open(&self.state, player, **card)
                    })
                    .map(|card| (card, false)),
            )
        {
            let Some(obj) = self.state.object(card) else {
                continue;
            };
            // A modal card's land back is a land drop (CR 712.9); a
            // transforming card's is not (CR 712.8a) — see
            // `CardDef::land_faces_from_hand`, which `PlayLand` and the house
            // AI ask as well.
            let plays_as_land = obj.characteristics().types.contains(TypeSet::LAND)
                || obj
                    .card
                    .and_then(|c| self.lookup.card(c.index))
                    .is_some_and(|def| def.land_faces_from_hand().next().is_some());
            if plays_as_land
                && sorcery_timing
                && casting::has_a_land_drop_left(&self.state, player)
                && casting::land_card_open(&self.state, player, card)
            {
                legal.lands.push(card);
            }
            let library_spell = casting::library_top_spell_open(&self.state, player, card);
            if !from_hand && !library_spell {
                continue;
            }
            match casting::can_cast(&self.state, &self.lookup, player, card) {
                Ok(()) if library_spell || self.has_a_legal_target(player, card) => {
                    legal.castable.push(card);
                }
                Err(casting::CastError::NotEnoughMana)
                    if library_spell || self.has_a_legal_target(player, card) =>
                {
                    legal.payable.push(card);
                }
                _ => {}
            }
        }
        // Permission can belong to someone other than the owner, so inspect
        // each exile zone once, in seat order, without copying any cards.
        for &card in self.state.players.iter().enumerate().flat_map(|(seat, _)| {
            self.state
                .zones
                .list(ZoneLocation::Exile(PlayerId::new(seat as u8)))
        }) {
            let permitted = casting::adventure_permission(&self.state, player, card)
                || casting::foretell_permission(&self.state, player, card)
                || casting::plot_permission(&self.state, player, card)
                || casting::warp_exile_permission(&self.state, player, card)
                || casting::alt_cast_zone_spell_open(&self.state, player, card)
                || casting::alt_cast_land_open(&self.state, player, card)
                || self.state.object(card).is_some_and(|o| {
                    o.riders
                        .contains(&crate::object::Rider::PlayableFromExileFor(player))
                });
            if !permitted {
                continue;
            }
            let exile_plays_as_land = self.state.object(card).is_some_and(|o| {
                o.characteristics().types.contains(TypeSet::LAND)
                    || o.card
                        .and_then(|c| self.lookup.card(c.index))
                        .is_some_and(|def| def.land_faces_from_hand().next().is_some())
            });
            if sorcery_timing
                && exile_plays_as_land
                && casting::has_a_land_drop_left(&self.state, player)
                && casting::land_card_open(&self.state, player, card)
            {
                legal.lands.push(card);
            }
            let alt_exile = casting::alt_cast_zone_spell_open(&self.state, player, card);
            match casting::can_cast(&self.state, &self.lookup, player, card) {
                Ok(()) if alt_exile || self.has_a_legal_target(player, card) => {
                    legal.castable.push(card);
                }
                Err(casting::CastError::NotEnoughMana) => legal.payable.push(card),
                _ => {}
            }
        }
        // "You may play that card this turn" (Dauthi Voidwalker, Expressive
        // Iteration): a permission for one object, wherever it lies — an
        // opponent's exile for Dauthi, which is why this walks the
        // permissions rather than a zone. A land is a land drop like any
        // other (CR 305.2), asked by `casting::play_land` through
        // `land_card_open`, which reads the same permission.
        for permission in &self.state.play_permissions {
            let card = permission.card;
            if permission.player != player
                || casting::play_permission(&self.state, player, card).is_none()
            {
                continue;
            }
            let Some(obj) = self.state.object(card) else {
                continue;
            };
            if obj.zone == Zone::Hand {
                continue;
            }
            let plays_as_land = obj.characteristics().types.contains(TypeSet::LAND)
                || obj
                    .card
                    .and_then(|c| self.lookup.card(c.index))
                    .is_some_and(|def| def.land_faces_from_hand().next().is_some());
            // A permission to cast and not to play (Ragavan) opens no land
            // drop, and a land it names is not cast either (CR 305.9): the
            // castable probe below says so for it.
            if plays_as_land
                && !permission.cast_only
                && sorcery_timing
                && casting::has_a_land_drop_left(&self.state, player)
                && casting::land_card_open(&self.state, player, card)
                && !legal.lands.contains(&card)
            {
                legal.lands.push(card);
            }
            if !legal.castable.contains(&card) && !legal.payable.contains(&card) {
                match casting::can_cast(&self.state, &self.lookup, player, card) {
                    Ok(()) if self.has_a_legal_target(player, card) => legal.castable.push(card),
                    Err(casting::CastError::NotEnoughMana) => legal.payable.push(card),
                    _ => {}
                }
            }
        }
        // Commander (CR 903.8): your own commanders in the command zone.
        // The emblems sharing that zone are filtered out by `can_cast`,
        // which asks the marker list rather than the zone.
        for &card in self.state.zones.list(ZoneLocation::Command(player)) {
            match casting::can_cast(&self.state, &self.lookup, player, card) {
                Ok(()) if self.has_a_legal_target(player, card) => legal.castable.push(card),
                Err(casting::CastError::NotEnoughMana) => legal.payable.push(card),
                _ => {}
            }
        }
        // Flashback (CR 702.34) and disturb (CR 702.146): a card in your own
        // graveyard is castable when a grant or a printed face says so, and
        // `can_cast` asks both of those itself — for a graveyard card it is
        // exactly `flashback_ok || disturb_ok` that keeps it out of
        // `CastError::NotInHand`. So this sweep asks nothing. The pre-check
        // it used to carry was not a fast path, it was a second opinion:
        // it recognised only the `EffectFilter::ObjectIs` shape of a grant
        // and hid every filtered one from the offer.
        for &card in self.state.zones.list(ZoneLocation::Graveyard(player)) {
            match casting::can_cast(&self.state, &self.lookup, player, card) {
                Ok(()) if self.has_a_legal_target(player, card) => legal.castable.push(card),
                Err(casting::CastError::NotEnoughMana) => legal.payable.push(card),
                _ => {}
            }
        }
        // Opponents' graveyards when a continuous play grant (e.g. `ZonePlayGrant`
        // targeting `Filter::OwnedBy(PlayerRel::Opponent)`) can reach them, and
        // the player's own cards outside the game (`AltCastZones::OwnGraveyardOrOutside`).
        if self.state.effects.may_grant_graveyard_or_top_play() {
            for seat in 0..self.state.players.len() {
                let seat = PlayerId::new(seat as u8);
                // Whoever decides for this player (CR 724.5) does not see their
                // cards outside the game (CR 724.4). The rules say no more:
                // that they therefore cannot choose one of them is our
                // conclusion, here as for a wish.
                if seat == player && self.controlled_actor(player) != player {
                    continue;
                }
                let place = if seat == player {
                    ZoneLocation::OutsideGame(seat)
                } else {
                    ZoneLocation::Graveyard(seat)
                };
                for &card in self.state.zones.list(place) {
                    let Some(obj) = self.state.object(card) else {
                        continue;
                    };
                    let plays_as_land = obj.characteristics().types.contains(TypeSet::LAND)
                        || obj
                            .card
                            .and_then(|c| self.lookup.card(c.index))
                            .is_some_and(|def| def.land_faces_from_hand().next().is_some());
                    if plays_as_land
                        && sorcery_timing
                        && casting::has_a_land_drop_left(&self.state, player)
                        && casting::land_card_open(&self.state, player, card)
                        && !legal.lands.contains(&card)
                    {
                        legal.lands.push(card);
                    }
                    if casting::alt_cast_zone_spell_open(&self.state, player, card)
                        && !legal.castable.contains(&card)
                        && !legal.payable.contains(&card)
                    {
                        match casting::can_cast(&self.state, &self.lookup, player, card) {
                            Ok(()) => legal.castable.push(card),
                            Err(casting::CastError::NotEnoughMana) => legal.payable.push(card),
                            _ => {}
                        }
                    }
                }
            }
        }
        // The grants are collected once rather than asked of the whole
        // effect table per permanent (`effects::grants`): an Ally board
        // carries thousands of "until end of turn" effects and grants
        // through one or two of them.
        let grants: smallvec::SmallVec<[&crate::effects::ContinuousEffect; 4]> =
            crate::effects::grants(&self.state).collect();
        let activation_locks: SmallVec<[&crate::effects::ContinuousEffect; 4]> = self
            .state
            .effects
            .iter()
            .filter(|fx| {
                matches!(
                    fx.modifier,
                    baylee_cards_dsl::Modifier::CantActivateArtifacts
                        | baylee_cards_dsl::Modifier::CantActivate
                        | baylee_cards_dsl::Modifier::OpponentsCantActivate
                )
            })
            .collect();
        // A phased-out permanent is treated as though it does not exist
        // (CR 702.26b): nothing it has is offered, a mana ability included.
        for id in self.state.battlefield_seen() {
            if !self.state.object_in_range(player, id) {
                continue;
            }
            // Karn's lock, asked on the offering side too. It stops every
            // activated ability of the permanent, a mana ability included —
            // CR 605.1 makes a mana ability a kind of activated ability, not
            // an exception to one. What it does *not* stop is a cast, which
            // is why this is two guards and not a `continue`: the Prepared
            // rider below offers a spell.
            let locked =
                self.state
                    .activations_locked_by(player, id, activation_locks.iter().copied());
            if !locked
                && !casting::intrinsic_mana_choices(&self.state, &self.lookup, player, id)
                    .is_empty()
            {
                legal.mana_abilities.push(id);
            }
            // Activated abilities of controlled permanents.
            let Some(obj) = self.state.object(id) else {
                continue;
            };
            if obj.controller == player
                && let Some(cost) = self.disguise_cost(id)
            {
                if self.can_pay_mana(
                    player,
                    casting::SpendFor::Special(
                        baylee_core::ids::DamageSourceRef {
                            object: id,
                            version: obj.version,
                        },
                        casting::PaidAction::TurnFaceUp,
                    ),
                    &cost.with_x(0),
                ) {
                    legal.abilities.push((id, crate::choice::TURN_FACE_UP));
                } else {
                    legal.abilities.push((id, crate::choice::TURN_FACE_UP));
                    legal
                        .unpaid_abilities
                        .push((id, crate::choice::TURN_FACE_UP, cost));
                }
            }
            // CR 709.5e: a locked door, as a sorcery, for its mana cost.
            if obj.controller == player && sorcery_timing {
                for half in 0..2_u8 {
                    let Some(cost) = self.unlock_cost(id, half) else {
                        continue;
                    };
                    if self.can_pay_mana(
                        player,
                        casting::SpendFor::Special(
                            baylee_core::ids::DamageSourceRef {
                                object: id,
                                version: obj.version,
                            },
                            casting::PaidAction::UnlockDoor,
                        ),
                        &cost,
                    ) {
                        legal.abilities.push((id, crate::choice::unlock_door(half)));
                    } else if cost != baylee_core::mana::ManaCost::ZERO {
                        legal.abilities.push((id, crate::choice::unlock_door(half)));
                        legal
                            .unpaid_abilities
                            .push((id, crate::choice::unlock_door(half), cost));
                    }
                }
            }
            // A token's abilities come from its definition rather than from a
            // card; everything below reads the same `AbilityDef`s either way.
            let offered = if locked {
                crate::copiable_abilities::AbilityDefs::EMPTY
            } else {
                obj.abilities(&self.lookup)
            };
            let granted =
                crate::effects::granted_activated_among(&self.state, grants.iter().copied(), id)
                    .filter(|_| !locked)
                    .map(|grant| (grant.id, grant.definition));
            for (i, ability) in offered
                .iter()
                .enumerate()
                .map(|(index, definition)| (index as u32, *definition))
                .chain(granted)
            {
                if crate::choice::granted_slot(i).is_none()
                    && crate::layers::ability_is_lost(&self.state, obj, i)
                {
                    continue;
                }
                let Some(ability) = self.activation_offer_definition(player, id, i, &ability)
                else {
                    continue;
                };
                let ability = &ability;
                if ability.is_intrinsic_mana_ability()
                    && casting::intrinsic_mana_colors(&self.state, id).is_empty()
                {
                    continue;
                }
                match ability {
                    AbilityDef::Activated {
                        cost,
                        timing,
                        zone,
                        targets,
                        second_targets,
                        third_targets,
                        limit,
                        cost_reduction,
                        ..
                    } => {
                        if !match zone {
                            ActivationZone::Battlefield | ActivationZone::BattlefieldOrCommand => {
                                obj.controller == player
                            }
                            ActivationZone::BattlefieldOwner => obj.owner == player,
                            ActivationZone::BattlefieldAnyPlayer => true,
                            ActivationZone::BattlefieldOpponent => {
                                self.state.is_opponent(player, obj.controller)
                            }
                            ActivationZone::BattlefieldAttachedController => {
                                crate::eval::controller_of_attached(&self.state, id) == Some(player)
                            }
                            _ => false,
                        } {
                            continue; // hand-zone abilities are scanned below
                        }
                        if *timing == ActivationTiming::SorcerySpeed
                            && !sorcery_timing
                            && !(baylee_cards_dsl::ActivatedAbilityKind::Equip.names(ability)
                                && crate::static_rules::equips_as_an_instant(&self.state, player))
                        {
                            continue;
                        }
                        if self.activation_limit_spent(player, id, i, *limit) {
                            continue;
                        }
                        if !self.source_cost_parts_ready(id, cost.parts) {
                            continue;
                        }
                        let cost = self.activation_price(player, id, i, cost, *cost_reduction);
                        let payable = self.activation_affordable(
                            player,
                            id,
                            &cost,
                            &[],
                            self.mana_activation_life(id, i),
                        );
                        self.offer_activation_payment(
                            player,
                            id,
                            i,
                            &cost,
                            payable,
                            *targets,
                            *second_targets,
                            *third_targets,
                            &mut legal,
                        );
                    }
                    AbilityDef::ActivatedConditional {
                        cost,
                        timing,
                        zone,
                        condition,
                        targets,
                        second_targets,
                        third_targets,
                        limit,
                        cost_reduction,
                        ..
                    } => {
                        if !match zone {
                            ActivationZone::Battlefield | ActivationZone::BattlefieldOrCommand => {
                                obj.controller == player
                            }
                            ActivationZone::BattlefieldOwner => obj.owner == player,
                            ActivationZone::BattlefieldAnyPlayer => true,
                            ActivationZone::BattlefieldOpponent => {
                                self.state.is_opponent(player, obj.controller)
                            }
                            ActivationZone::BattlefieldAttachedController => {
                                crate::eval::controller_of_attached(&self.state, id) == Some(player)
                            }
                            _ => false,
                        } {
                            continue;
                        }
                        if *timing == ActivationTiming::SorcerySpeed && !sorcery_timing {
                            continue;
                        }
                        if self.activation_limit_spent(player, id, i, *limit) {
                            continue;
                        }
                        if !self.source_cost_parts_ready(id, cost.parts) {
                            continue;
                        }
                        if !crate::eval::condition_holds_with_context(
                            &self.state,
                            player,
                            self.ability_rule_context(id, i),
                            *condition,
                        ) {
                            continue;
                        }
                        let cost = self.activation_price(player, id, i, cost, *cost_reduction);
                        let payable = self.activation_affordable(
                            player,
                            id,
                            &cost,
                            &[],
                            self.mana_activation_life(id, i),
                        );
                        self.offer_activation_payment(
                            player,
                            id,
                            i,
                            &cost,
                            payable,
                            *targets,
                            *second_targets,
                            *third_targets,
                            &mut legal,
                        );
                    }
                    AbilityDef::Loyalty {
                        cost,
                        targets,
                        second_targets,
                        third_targets,
                        effects,
                    } => {
                        // Loyalty abilities: sorcery timing (unless granted
                        // instant timing), once per turn per walker, enough
                        // loyalty for negative costs.
                        let loyalty_timing =
                            sorcery_timing || self.may_activate_loyalty_as_instant(player, id);
                        if obj.controller != player
                            || !loyalty_timing
                            || self.loyalty_used(id)
                            || !crate::resolve::lane_mixed2::activation_allowed(
                                &self.state,
                                player,
                                id,
                                effects,
                            )
                        {
                            continue;
                        }
                        let loyalty = obj.counters.get(baylee_cards_dsl::CounterKind::Loyalty);
                        let adj_cost = self.loyalty_cost(id, i).unwrap_or(*cost);
                        if adj_cost < 0 && loyalty < (-i16::from(adj_cost)) as u16 {
                            continue;
                        }
                        if adj_cost > 0 && !self.takes_loyalty(player, id) {
                            continue;
                        }
                        let price = self.activation_price(player, id, i, &Cost::FREE, None);
                        let payable = self.activation_affordable(player, id, &price, &[], 0);
                        self.offer_activation_payment(
                            player,
                            id,
                            i,
                            &price,
                            payable,
                            *targets,
                            *second_targets,
                            *third_targets,
                            &mut legal,
                        );
                    }
                    _ => {}
                }
            }
            if obj.controller != player {
                continue;
            }
            // Keep the permanent's prepared-spell button as a shortcut to the
            // same exile copy and casting wizard used by ordinary spell offers.
            if obj.riders.contains(&crate::object::Rider::Prepared)
                && let Some(copy) = self.state.prepared_copy(id)
                && casting::can_cast(&self.state, &self.lookup, player, copy).is_ok()
                && self.has_a_legal_target(player, copy)
            {
                legal.abilities.push((id, crate::choice::PREPARED_CAST));
            }
        }
        // Hand-zone activations (cycling) and suspensions, and the
        // graveyard's (eternalize): the same arms, each ability asked
        // whether the zone it is in is the zone it works from.
        for (from_zone, from) in [
            (ZoneLocation::Command(player), ActivationZone::Command),
            (ZoneLocation::Hand(player), ActivationZone::Hand),
            (ZoneLocation::Graveyard(player), ActivationZone::Graveyard),
            (ZoneLocation::Exile(player), ActivationZone::Exile),
        ] {
            for &card in self.state.zones.list(from_zone) {
                let Some(obj) = self.state.object(card) else {
                    continue;
                };
                if obj.is_merged_component()
                    || (from == ActivationZone::Exile && !self.works_from_exile(player, card))
                {
                    continue;
                }
                // Command-zone emblems may carry their own abilities without
                // a printed card. The activation path reads this same list.
                let granted = if matches!(
                    from,
                    ActivationZone::Hand | ActivationZone::Graveyard | ActivationZone::Exile
                ) {
                    Some(
                        crate::effects::granted_activated_among(
                            &self.state,
                            grants.iter().copied(),
                            card,
                        )
                        .map(|grant| (grant.id, grant.definition)),
                    )
                } else {
                    None
                };
                for (i, ability) in obj
                    .abilities(&self.lookup)
                    .iter()
                    .enumerate()
                    .map(|(idx, def)| (idx as u32, *def))
                    .chain(granted.into_iter().flatten())
                {
                    if crate::choice::granted_slot(i).is_none()
                        && crate::layers::ability_is_lost(&self.state, obj, i)
                    {
                        continue;
                    }
                    let Some(ability) = self.activation_offer_definition(player, card, i, &ability)
                    else {
                        continue;
                    };
                    match &ability {
                        AbilityDef::Activated {
                            cost,
                            timing,
                            zone,
                            targets,
                            second_targets,
                            third_targets,
                            limit,
                            cost_reduction,
                            ..
                        } => {
                            if *zone != from
                                && !(from == ActivationZone::Command
                                    && matches!(
                                        *zone,
                                        ActivationZone::BattlefieldOrCommand
                                            | ActivationZone::HandOrCommand
                                    ))
                                && !(from == ActivationZone::Hand
                                    && *zone == ActivationZone::HandOrCommand)
                                && !(matches!(
                                    from,
                                    ActivationZone::Graveyard | ActivationZone::Exile
                                ) && *zone == ActivationZone::GraveyardOrExile)
                            {
                                continue;
                            }
                            if *timing == ActivationTiming::SorcerySpeed && !sorcery_timing {
                                continue;
                            }
                            if self.activation_limit_spent(player, card, i, *limit) {
                                continue;
                            }
                            if !self.source_cost_parts_ready(card, cost.parts) {
                                continue;
                            }
                            // The same probe as the battlefield arms, for the
                            // reason `ability_has_a_target` gives. This arm once
                            // asked only about the turn and the price, so
                            // Rustic Clachan's reinforce was offered on a board
                            // with no creature and then refused with "no legal
                            // targets". The source is the card in hand, so a
                            // filter saying "another" still reads it right.
                            let cost =
                                self.activation_price(player, card, i, cost, *cost_reduction);
                            let payable = self.activation_affordable(
                                player,
                                card,
                                &cost,
                                &[],
                                self.mana_activation_life(card, i),
                            );
                            self.offer_activation_payment(
                                player,
                                card,
                                i,
                                &cost,
                                payable,
                                *targets,
                                *second_targets,
                                *third_targets,
                                &mut legal,
                            );
                        }
                        AbilityDef::ActivatedConditional {
                            cost,
                            timing,
                            zone,
                            condition,
                            targets,
                            second_targets,
                            third_targets,
                            limit,
                            cost_reduction,
                            ..
                        } => {
                            // The same ability with a precondition on it — the
                            // battlefield scan above has both arms, and this one
                            // had only the first, so a cycling ability behind an
                            // "activate only if…" clause would never be offered
                            // at all. No card in the pool prints one today; the
                            // hole is closed rather than recorded, because the
                            // arm is four lines longer than the note would be.
                            if *zone != from
                                && !(from == ActivationZone::Command
                                    && matches!(
                                        *zone,
                                        ActivationZone::BattlefieldOrCommand
                                            | ActivationZone::HandOrCommand
                                    ))
                                && !(from == ActivationZone::Hand
                                    && *zone == ActivationZone::HandOrCommand)
                                && !(matches!(
                                    from,
                                    ActivationZone::Graveyard | ActivationZone::Exile
                                ) && *zone == ActivationZone::GraveyardOrExile)
                            {
                                continue;
                            }
                            if *timing == ActivationTiming::SorcerySpeed && !sorcery_timing {
                                continue;
                            }
                            if self.activation_limit_spent(player, card, i, *limit) {
                                continue;
                            }
                            if !self.source_cost_parts_ready(card, cost.parts) {
                                continue;
                            }
                            if !crate::eval::condition_holds_with_context(
                                &self.state,
                                player,
                                self.ability_rule_context(card, i),
                                *condition,
                            ) {
                                continue;
                            }
                            let cost =
                                self.activation_price(player, card, i, cost, *cost_reduction);
                            let payable = self.activation_affordable(
                                player,
                                card,
                                &cost,
                                &[],
                                self.mana_activation_life(card, i),
                            );
                            self.offer_activation_payment(
                                player,
                                card,
                                i,
                                &cost,
                                payable,
                                *targets,
                                *second_targets,
                                *third_targets,
                                &mut legal,
                            );
                        }
                        // Suspend's first ability is an activated one with a cost
                        // and "activate only as a sorcery" on it (CR 702.62a) —
                        // "rather than cast this card from your hand, **pay
                        // {U}** and exile it", as Ancestral Vision's reminder
                        // text puts it. So it is offered on the same two
                        // conditions as every other activation above, and this
                        // was the one branch here that asked only about the
                        // turn: a card with suspend was offered as suspendable
                        // off an empty pool, and `actions.rs` — which *does* pay
                        // the cost — then refused it. An offer the answer
                        // disagrees with is worse than no offer, because the
                        // client draws it as something to click.
                        //
                        // A suspend whose mana the pool does not hold yet is
                        // the planner's (`unpaid_suspend`), as an unpaid
                        // foretell is: without it no seat that taps first
                        // could ever suspend a card that prints no mana cost
                        // (Carbon block 3, Ancestral Vision).
                        AbilityDef::Suspend { cost, .. }
                            if from == ActivationZone::Hand
                                && casting::can_begin_suspend(
                                    &self.state,
                                    &self.lookup,
                                    player,
                                    card,
                                ) =>
                        {
                            if self.can_pay_mana(
                                player,
                                casting::SpendFor::OtherFrom(baylee_core::ids::DamageSourceRef {
                                    object: card,
                                    version: obj.version,
                                }),
                                cost,
                            ) {
                                legal.suspendable.push(card);
                            } else {
                                legal.unpaid_suspend.push((card, *cost));
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        self.offer_granted_actions(player, &mut legal);
        self.offer_reveal(player, &mut legal);
        // After every mana offer, which `unpaid_foretell` asks after, and
        // `unpaid_suspend` too: a hint only while there is mana to make it
        // with (CR 605.3a).
        self.offer_foretell(player, &mut legal);
        self.offer_plot(player, &mut legal);
        if !legal.unpaid_suspend.is_empty() && !self.offers_mana(&legal) {
            legal.unpaid_suspend.clear();
        }
        self.settle_payable(player, &mut legal, check_assist);
        self.narrow_under_chosen_names(player, &mut legal);
        self.narrow_under_split_second(&mut legal);
        self.narrow_to_mana_window(player, &mut legal);
        if self.commanded_player() == Some(player) {
            self.narrow_to_mana(&mut legal);
            crate::engine::constrained_mana::ManaActivationScope::ControlledLands.narrow(
                &self.state,
                player,
                &mut legal,
            );
        }
        // Planning hints obey every final lock too. They passed through the
        // same narrowing as actual offers, then leave the actionable list.
        legal
            .unpaid_abilities
            .retain(|(source, index, _)| legal.abilities.contains(&(*source, *index)));
        // Except an ability with {X} in its mana cost, while the mana this
        // seat could make reaches its cost at its least X: its X is
        // announced before the mana is made and the mana is made in its
        // payment window (CR 602.2b, by 601.2b and 601.2g), so no amount
        // made beforehand is the right one to plan. It is offered as a cast
        // paid in its window is (`payable`), and an activation the window
        // leaves short is reversed (CR 734.1). One whose least cost no mana
        // here could make is not offered: Ballista Squad's `{X}{W}` beside
        // an Island alone (`activation_reach`).
        let deferred: Vec<(ObjectId, u32)> = legal
            .unpaid_abilities
            .iter()
            .filter(|(source, index, mana)| {
                !crate::choice::is_special_action(*index) && mana.has_variable() && {
                    let least = self.activation_x_minimum(player, *source, *index);
                    let least_mana = if least > 0 {
                        self.activation_price_at_x(player, *source, *index, least)
                            .map_or_else(|| mana.with_x(least), |p| p.mana)
                    } else {
                        mana.with_x(least)
                    };
                    self.reaches_activation_mana(player, &legal, *source, *index, &least_mana)
                }
            })
            .map(|&(source, index, _)| (source, index))
            .collect();
        legal
            .unpaid_abilities
            .retain(|(source, index, _)| !deferred.contains(&(*source, *index)));
        legal.abilities.retain(|(source, index)| {
            !legal
                .unpaid_abilities
                .iter()
                .any(|(s, i, _)| s == source && i == index)
        });
        // Only now is `abilities` the list a payment window narrows.
        self.settle_granted_offers(player, &mut legal);
        if check_assist {
            self.offer_cast_ways(player, &mut legal);
        }
        self.offer_restricted_mana(player, &mut legal);
        legal
    }

    /// `LegalActions::cast_ways`: the wizard's own list with the mana left
    /// out, so the hint and the question cannot disagree about what is legal.
    /// Asked of a card that prints such a way, and of every card cast from
    /// anywhere but the hand or the command zone, and of no other: this runs
    /// on every offer.
    ///
    /// A card cast from a graveyard or from exile is as often as not cast at
    /// a price that is not its mana cost — its flashback (CR 702.34a), its
    /// escape (CR 702.138a), its disturb face's (CR 702.146a), its foretell
    /// cost (CR 702.143a) — and which of them reaches it is a fact of the
    /// game: the grant, the permission, the turn it was foretold on. So the
    /// engine names each way at its whole price, and a planner taps for that
    /// rather than for a cost it read off the card. A foretold Doomskar was
    /// priced at its printed {3}{W}{W} and stayed dark beside the three
    /// Plains that pay {1}{W}{W}; a Benevolent Geist was lit at its front's
    /// {1}{U} beside two Islands that do not pay {2}{U}.
    fn offer_cast_ways(&self, player: PlayerId, legal: &mut LegalActions) {
        for &card in legal.castable.iter().chain(&legal.payable) {
            let Some(object) = self.state.object(card) else {
                continue;
            };
            let elsewhere = !matches!(
                object.zone,
                crate::zone::Zone::Hand | crate::zone::Zone::Command
            );
            let def = object.card.and_then(|c| self.lookup.card(c.index));
            let priced = elsewhere
                || def.is_some_and(casting::has_priced_ways)
                || (self.state.effects.may_change_or_forbid_abilities()
                    && casting::sneak_cost_for(&self.state, player, card, def, 0).is_some())
                || (self.state.effects.may_change_spell_costs()
                    && (def.is_some_and(|d| {
                        casting::effective_blitz_cost(&self.state, player, card, &d.faces[0], 0)
                            .is_some()
                            || casting::effective_warp_cost(&self.state, object, &d.faces[0])
                                .is_some()
                            || !casting::effective_emerge_costs(
                                &self.state,
                                player,
                                card,
                                &d.faces[0],
                                0,
                            )
                            .is_empty()
                    }) || !casting::granted_stack_alternatives(&self.state, player, card, 0)
                        .is_empty()))
                || casting::has_alt_cast_grant(&self.state, &self.lookup, player, card);
            if !priced || self.commanded_card(card) {
                continue;
            }
            if let Ok(ways) = self.cast_options(player, card, true) {
                legal
                    .cast_ways
                    .extend(ways.into_iter().map(|way| (card, way)));
            }
        }
    }

    fn activation_price_at_x(
        &self,
        player: PlayerId,
        source: ObjectId,
        index: u32,
        x: u32,
    ) -> Option<ActivationPrice> {
        let (AbilityDef::Activated {
            cost: printed,
            cost_reduction: reduction,
            ..
        }
        | AbilityDef::ModalActivated {
            cost: printed,
            cost_reduction: reduction,
            ..
        }
        | AbilityDef::ActivatedConditional {
            cost: printed,
            cost_reduction: reduction,
            ..
        }) = self.activation_definition(source, index)?
        else {
            return None;
        };
        Some(self.activation_price(
            player,
            source,
            index,
            &Cost {
                mana: printed.mana.with_x(x),
                parts: printed.parts,
            },
            reduction,
        ))
    }

    /// Check non-mana costs with the same reader as activation. An unpaid
    /// hint does not grant permission to activate or manufacture any mana.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn offer_activation_payment(
        &self,
        player: PlayerId,
        source: ObjectId,
        index: u32,
        cost: &ActivationPrice,
        payable: bool,
        targets: Option<baylee_cards_dsl::TargetReq>,
        second_targets: Option<baylee_cards_dsl::TargetReq>,
        third_targets: Option<baylee_cards_dsl::TargetReq>,
        legal: &mut LegalActions,
    ) {
        let minimum = self.activation_x_minimum(player, source, index);
        if self
            .activation_resource_x_max(player, source, cost)
            .is_some_and(|max| minimum > max)
        {
            return;
        }
        let minimum_cost = if minimum > 0 && cost.mana.has_variable() {
            self.activation_price_at_x(player, source, index, minimum)
                .unwrap_or_else(|| cost.with_mana(cost.mana.with_x(minimum)))
        } else {
            cost.with_mana(cost.mana.with_x(minimum))
        };
        let payable = payable
            && (minimum == 0
                || self.activation_affordable(
                    player,
                    source,
                    &minimum_cost,
                    &[],
                    self.mana_activation_life(source, index),
                ));
        if payable {
            if self.ability_has_targets(
                player,
                source,
                index,
                targets,
                second_targets,
                third_targets,
            ) {
                legal.abilities.push((source, index));
            }
        } else if cost.mana != baylee_core::mana::ManaCost::ZERO
            && self.activation_affordable(
                player,
                source,
                &cost.with_mana(baylee_core::mana::ManaCost::ZERO),
                &[],
                self.mana_activation_life(source, index),
            )
            && self.ability_has_targets(
                player,
                source,
                index,
                targets,
                second_targets,
                third_targets,
            )
        {
            legal.abilities.push((source, index));
            legal.unpaid_abilities.push((source, index, cost.mana));
        }
    }
}
