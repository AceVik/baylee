//! Building a game from its preset, and the objects it is made of.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary
use super::*;

impl GameState {
    /// Builds a game from a preset: seats, decks, shuffles, opening hands,
    /// starting battlefield, emblems.
    ///
    /// # Errors
    /// [`SetupError::Preset`] for structural violations,
    /// [`SetupError::UnknownCard`] for unresolvable deck entries.
    ///
    /// # Panics
    /// Internal invariant violations (freshly created objects are always present).
    #[allow(clippy::too_many_lines)] // setup is a linear checklist; extraction would obscure it
    pub fn from_preset(preset: &GamePreset, lookup: &impl CardLookup) -> Result<Self, SetupError> {
        preset.validate()?;
        lookup.validate_rule_pack(preset)?;
        let rules: Vec<_> = preset.rules.prints.iter().cloned().map(Arc::new).collect();
        for placement in &preset.house_rules.starting_counters {
            for counter in &placement.counters {
                if CounterKind::from_setup_name(&counter.kind).is_none() {
                    return Err(SetupError::UnknownCounter(counter.kind.clone()));
                }
            }
        }
        let default_life = preset.default_starting_life();
        let seats = preset.seats.len() as u8;
        let mut rng = GameRng::new(preset.seed);
        let starting_player = preset.house_rules.starting_player.map_or_else(
            || PlayerId::new(rng.below(u64::from(seats)) as u8),
            PlayerId::new,
        );
        let starting_player = if preset.house_rules.two_headed_giant {
            let team = preset.seats[usize::from(starting_player.get())].team;
            let captain = preset
                .seats
                .iter()
                .position(|s| s.team == team)
                .expect("validated team");
            PlayerId::new(captain as u8)
        } else {
            starting_player
        };
        let mut state = Self {
            variant: preset
                .house_rules
                .game_type
                .as_ref()
                .map(|kind| {
                    variant::VariantState::from_type(kind, preset.seed, seats, starting_player)
                })
                .transpose()?,
            two_headed_giant: preset.house_rules.two_headed_giant,
            format: preset.format,
            arena: Arena::with_capacity(512),
            zones: Zones::new(preset.seats.len()),
            players: preset
                .seats
                .iter()
                .enumerate()
                .map(|(i, s)| Player {
                    id: PlayerId::new(i as u8),
                    life: s.starting_life.unwrap_or(default_life),
                    starting_life: s.starting_life.unwrap_or(default_life),
                    starting_deck: u32::try_from(s.deck.len() + s.commanders.len())
                        .unwrap_or(u32::MAX),
                    poison: 0,
                    energy: 0,
                    speed: 0,
                    rad: 0,
                    experience: 0,
                    named_counters: std::collections::BTreeMap::new(),
                    enduring_story: false,
                    citys_blessing: false,
                    mana_pool: ManaPool::new(),
                    // Preset validation bounds this to 1..=32 for native packs,
                    // and 1..=9 otherwise; subtracting seven fits in i8.
                    hand_modifier: preset.house_rules.opening_for(i as u8).maximum_hand as i8 - 7,
                    lands_played_this_turn: 0,
                    turn_start_timestamp: 0,
                    turns_started: 0,
                    turns_to_skip: 0,
                    combats_to_skip: 0,
                    last_turn_attackers: Vec::new(),
                    last_combat_attacked: Vec::new(),
                    blocked_since_upkeep: Vec::new(),
                    blocked_before_upkeep: Vec::new(),
                    upkeep_began: 0,
                    last_upkeep_began: 0,
                    last_turn_acted: false,
                    tried_empty_draw: false,
                    commander_damage: Vec::new(),
                    loss: None,
                    team: s.team,
                    dungeon: None,
                    dungeon_room: 0,
                    dungeons_completed: 0,
                    ring_temptations: 0,
                    ring_bearer: None,
                })
                .collect(),
            turn: TurnInfo::new(starting_player),
            combat: crate::combat::CombatState::default(),
            per_turn: PerTurn::new(preset.seats.len()),
            play_permissions: Vec::new(),
            graveyard_order: crate::graveyard_order::Ordering::default(),
            entries: crate::entry::Entries::default(),
            sba_legend_decisions: Vec::new(),
            battle_sba_decisions: Vec::new(),
            regeneration_choices: crate::sba::RegenerationChoices::default(),
            shield_choices: crate::sba::ShieldChoices::default(),
            damage_clearing_choices: crate::sba::DamageClearingChoices::default(),
            counter_choices: crate::replacement::counter_order::CounterChoices::default(),
            delayed: Vec::new(),
            counter_links: Vec::new(),
            ltb_versions: Vec::new(),
            damage_deaths: Vec::new(),
            pending_miracle: std::collections::VecDeque::new(),
            miracle_draws: std::collections::VecDeque::new(),
            miracle_reveals: Vec::new(),
            draws_to_offer: std::collections::VecDeque::new(),
            draw_front: super::FrontDraw::default(),
            draws_replaced: 0,
            life_gains_to_offer: std::collections::VecDeque::new(),
            discard_answers: Vec::new(),
            discards_on_top: Vec::new(),
            extra_turns: std::collections::VecDeque::new(),
            game_facts: super::game_facts::GameFacts::default(),
            turn_controls: Vec::new(),
            resume_after: None,
            skip_followups: Vec::new(),
            reanimated_auras: Vec::new(),
            reanimation_finishes: Vec::new(),
            restriction_info: rustc_hash::FxHashMap::default(),
            next_restriction_id: 1,
            commander_casts: vec![0; preset.seats.len()],
            commander_redirect: Vec::new(),
            pending_copied_faces: Vec::new(),
            ltb_mana_values: Vec::new(),
            ltb_trigger_grants: Vec::new(),
            grants_held_at: 0,
            ltb_controllers: Vec::new(),
            ltb_powers: Vec::new(),
            ltb_abilities: Vec::new(),
            ltb_counters: Vec::new(),
            ltb_characteristics: Vec::new(),
            ltb_combat: Vec::new(),
            ltb_attachments: Vec::new(),
            ceased: Vec::new(),
            trigger_rules: crate::trigger::rules_then::TriggerRules::default(),
            reflexive: Vec::new(),
            resolution_chosen_color: None,
            resolution_chosen_number: None,
            resolution_remembered: None,
            resolution_remembered_players: None,
            active_exiler: None,
            linked_returns: Vec::new(),
            discovered: Vec::new(),
            ending: None,
            divided: Vec::new(),
            synthetic_copies: Vec::new(),
            commanders: vec![Vec::new(); preset.seats.len()],
            monarch: None,
            initiative: None,
            goaded: super::per_turn::PerTurnVec::default(),
            game_end: None,
            day_night: None,
            previous_turn: None,
            last_turn_attacked_players: super::per_turn::PerTurnTracked::default(),
            first_spells: super::per_turn::PerTurnTracked::default(),
            starting_player,
            ability_fires: rustc_hash::FxHashMap::default(),
            modal_modes_used: std::collections::BTreeMap::new(),
            rng,
            journal: Journal::default(),
            names: Names::default(),
            bases: Arc::default(),
            timestamp: 0,
            effects: crate::effects::EffectTable::default(),
            text_changes: crate::text_changes::TextChanges::default(),
            effect_text_overrides: Vec::new(),
            copy_snapshots: Vec::new(),
            temporary_copy_origins: Vec::new(),
            pending_skips: Vec::new(),
            lasting_copies: Vec::new(),
            face_down_copied_bases: Vec::new(),
            numeric_failure: None,
            token_offer: None,
            owed_tokens: std::collections::VecDeque::new(),
            constrained_payments: Vec::new(),
            replacement_rules: Vec::new(),
            shields: crate::prevention::ShieldStore::default(),
            granted_actions: Vec::new(),
            endable_effect_groups: Vec::new(),
            next_granted_action: 0,
            // Planechase, lane A: the mode's deck, shuffled after the libraries.
            planar: None,
            next_damage_batch: 0,
            damage_sources: Vec::new(),
            source_memory: crate::sources::SourceMemory::default(),
            characteristics_generation: u64::MAX,
            projected_mana: 0,
            projection_ids: Vec::new(),
            projected_cross_zone: false,
            printed_pt_cda: Vec::new(),
            offboard_static_candidates: Vec::new(),
            reanimation_sources: Vec::new(),
            colorless_pays_generic_first: preset.house_rules.colorless_pays_generic_first,
            rules_revision: preset.house_rules.rules_revision,
            token_cleanup: Vec::new(),
            snapshot_memo: SnapshotMemo::default(),
        };
        if let Some(baylee_core::preset::SpecialGameType::Traitor(settings)) =
            &preset.house_rules.game_type
        {
            state.set_traitor_life(settings, default_life);
        }
        // Casting probes need the nameless face without mutating this interner.
        let nameless = state.names.intern("");
        debug_assert_eq!(nameless, NAMELESS);
        state.journal.record(GameEvent::GameStarted {
            seed: preset.seed,
            seats,
        });

        for (i, seat) in preset.seats.iter().enumerate() {
            let player = PlayerId::new(i as u8);
            // An `Open` seat is a human chair that no account has claimed yet,
            // not an absent player — every hosted game marks its human seat
            // `Open`, and that seat still needs a library and an opening hand.
            // Only a chair with nothing to set up is genuinely unoccupied,
            // which is the case `GamePreset::validate` allows an empty deck
            // for.
            let has_starting_graveyard = preset.house_rules.scenario.as_ref().is_some_and(|s| {
                s.starting_graveyards
                    .iter()
                    .any(|g| g.seat == i && !g.cards.is_empty())
            });
            let unoccupied = seat.deck.is_empty()
                && seat.starting_battlefield.is_empty()
                && seat.starting_hand.is_none()
                && seat.emblems.is_empty()
                && seat.commanders.is_empty()
                && !has_starting_graveyard;
            if unoccupied {
                continue;
            }
            // Emblems first (they exist from turn 0, CR 114.2).
            for emblem in &seat.emblems {
                let name = state.names.intern(emblem);
                state.create_bare(
                    player,
                    ObjectKind::Emblem,
                    name,
                    ZoneLocation::Command(player),
                );
            }
            // Commanders next (CR 903.6): they begin in the command zone,
            // and are never shuffled into the library — which is why they
            // are their own list on the seat and not a marked deck entry.
            for &entry in &seat.commanders {
                let id = state.create_card(player, entry, lookup, &rules)?;
                state
                    .move_object(
                        id,
                        ZoneLocation::Command(player),
                        ZonePosition::Top,
                        Cause::Setup,
                    )
                    .expect("freshly created object");
                state.commanders[i].push(Commander {
                    object: id,
                    casts: 0,
                    answered: 0,
                });
            }
            for (position, &entry) in seat.starting_battlefield.iter().enumerate() {
                let id = state.create_card(player, entry, lookup, &rules)?;
                state.object_mut(id).expect("freshly created object").kind = ObjectKind::Permanent;
                state
                    .move_object(
                        id,
                        ZoneLocation::Battlefield,
                        ZonePosition::Top,
                        Cause::Setup,
                    )
                    .expect("freshly created object");
                if preset.house_rules.scenario.as_ref().is_some_and(|s| {
                    s.starting_tapped
                        .contains(&baylee_core::preset::BattlefieldSlot {
                            seat: i,
                            permanent: position,
                        })
                }) {
                    state
                        .object_mut(id)
                        .expect("freshly created object")
                        .status
                        .insert(crate::object::Status::TAPPED);
                }
                for placement in &preset.house_rules.starting_counters {
                    if placement.seat == i && placement.permanent == position {
                        for counter in &placement.counters {
                            if let Some(kind) = CounterKind::from_setup_name(&counter.kind) {
                                crate::replacement::record_counters(
                                    &mut state,
                                    id,
                                    kind,
                                    counter.amount,
                                );
                            }
                        }
                    }
                }
            }
            if let Some(scenario) = &preset.house_rules.scenario {
                for gy in &scenario.starting_graveyards {
                    if gy.seat == i {
                        for &entry in &gy.cards {
                            let id = state.create_card(player, entry, lookup, &rules)?;
                            state
                                .move_object(
                                    id,
                                    ZoneLocation::Graveyard(player),
                                    ZonePosition::Top,
                                    Cause::Setup,
                                )
                                .expect("freshly created object");
                        }
                    }
                }
            }
            let ordered_library = preset
                .house_rules
                .scenario
                .as_ref()
                .is_some_and(|s| s.ordered_libraries);
            if ordered_library {
                for &entry in seat.deck.iter().rev() {
                    let id = state.create_card(player, entry, lookup, &rules)?;
                    state
                        .move_object(
                            id,
                            ZoneLocation::Library(player),
                            ZonePosition::Top,
                            Cause::Setup,
                        )
                        .expect("freshly created object");
                }
            } else {
                for &entry in &seat.deck {
                    let id = state.create_card(player, entry, lookup, &rules)?;
                    state
                        .move_object(
                            id,
                            ZoneLocation::Library(player),
                            ZonePosition::Top,
                            Cause::Setup,
                        )
                        .expect("freshly created object");
                }
                state.shuffle_library(player);
            }
            // The sideboard is created but never shuffled in. These cards are
            // outside the game (CR 400.11a) until a wish reaches them; folding
            // them into the library would silently make every deck bigger
            // than the one the player registered.
            for &entry in &seat.sideboard {
                let id = state.create_card(player, entry, lookup, &rules)?;
                state
                    .move_object(
                        id,
                        ZoneLocation::OutsideGame(player),
                        ZonePosition::Top,
                        Cause::Setup,
                    )
                    .expect("freshly created object");
            }
            match &seat.starting_hand {
                Some(hand) => {
                    for &entry in hand {
                        let id = state.create_card(player, entry, lookup, &rules)?;
                        state
                            .move_object(
                                id,
                                ZoneLocation::Hand(player),
                                ZonePosition::Top,
                                Cause::Setup,
                            )
                            .expect("freshly created object");
                    }
                }
                None => {
                    state.deal_opening(
                        player,
                        preset.house_rules.opening_for(player.get()).cards,
                        &preset.house_rules.adventure,
                    );
                }
            }
        }
        state.seed_adventure(&preset.house_rules.adventure, lookup)?;
        state.seed_supplies(&preset.house_rules.supplies, lookup)?;
        state.seed_extensions(preset.house_rules.rule_pack.as_ref(), lookup)?;
        Ok(state)
    }

    /// The shared printed card, interned on first use: its front face, or
    /// both halves of a split card (`Characteristics::of_card`, CR 709.4).
    ///
    /// A face of its own (an MDFC turned over, a half cast) goes through
    /// [`GameState::switch_face`], which builds it.
    pub(super) fn card_base(
        &mut self,
        def: &'static CardDef,
        index: CardIndex,
    ) -> Arc<Characteristics> {
        if let Some(base) = self.bases.cards.get(&index) {
            return Arc::clone(base);
        }
        Arc::make_mut(&mut self.bases).rules.insert(index, def);
        let name = self.names.intern(def.name());
        let base = Arc::new(Characteristics::of_card(def, name));
        Arc::make_mut(&mut self.bases)
            .cards
            .insert(index, Arc::clone(&base));
        base
    }

    /// The shared blank face behind every card-less, token-less object:
    /// an ability on the stack, an emblem. A name and nothing else.
    ///
    /// This is the one that carries the million-ability stack: a deck that
    /// puts six figures of triggers up puts up a handful of *distinct*
    /// ones, so they all end up pointing here.
    pub fn bare_base(&mut self, name: NameRef) -> Arc<Characteristics> {
        if let Some(base) = self.bases.bare.get(&name) {
            return Arc::clone(base);
        }
        let base = Arc::new(Characteristics {
            name,
            mana_cost: baylee_core::mana::ManaCost::ZERO,
            colors: baylee_core::color::ColorSet::EMPTY,
            types: baylee_core::types::TypeSet::EMPTY,
            supertypes: baylee_core::types::SupertypeSet::EMPTY,
            subtypes: baylee_core::types::SubtypeSet::EMPTY,
            keywords: baylee_cards_dsl::KeywordSet::EMPTY,
            power: None,
            toughness: None,
            loyalty: None,
            defense: None,
            color_identity: baylee_core::color::ColorSet::EMPTY,
            produced_colors: baylee_core::color::ColorSet::EMPTY,
            produced_colorless: false,
            produced_chosen: false,
            has_mana_ability: false,
            rules_text_lost: false,
            abilities_lost: None,
            front_mana_value: None,
            x_on_stack: 0,
            base_pt: None,
        });
        Arc::make_mut(&mut self.bases)
            .bare
            .insert(name, Arc::clone(&base));
        base
    }

    /// The shared printed face of a token, at the symmetric size the effect
    /// asked for.
    pub fn token_base(
        &mut self,
        token: &'static baylee_cards_dsl::TokenDef,
        size: Option<i16>,
    ) -> Arc<Characteristics> {
        self.token_base_pt(token, size.map(|s| (s, s)))
    }

    /// The shared printed face of a token, at an optional creation-time
    /// `(power, toughness)` override (`CR 111.3`).
    pub fn token_base_pt(
        &mut self,
        token: &'static baylee_cards_dsl::TokenDef,
        size: Option<(i16, i16)>,
    ) -> Arc<Characteristics> {
        let key = (std::ptr::from_ref(token) as usize, size);
        if let Some(base) = self.bases.tokens.get(&key) {
            return Arc::clone(base);
        }
        let name = self.names.intern(token.name);
        let (power, toughness) =
            size.map_or((token.power, token.toughness), |(p, t)| (Some(p), Some(t)));
        let base = Arc::new(Characteristics {
            name,
            mana_cost: token.mana_cost,
            colors: token.colors,
            types: token.types,
            supertypes: token.supertypes,
            subtypes: baylee_core::types::SubtypeSet::from_slice(token.subtypes),
            keywords: token.keywords,
            power,
            toughness,
            loyalty: token.loyalty,
            defense: token.defense,
            color_identity: baylee_core::color::ColorSet::EMPTY,
            produced_colors: baylee_core::color::ColorSet::EMPTY,
            produced_colorless: false,
            produced_chosen: false,
            has_mana_ability: false,
            rules_text_lost: false,
            abilities_lost: None,
            front_mana_value: None,
            x_on_stack: 0,
            base_pt: None,
        });
        Arc::make_mut(&mut self.bases)
            .tokens
            .insert(key, Arc::clone(&base));
        base
    }

    /// Preparation can refer to a spell that no deck contains. Admit its rules
    /// through the same lookup seam before resolution needs the immutable cache.
    fn admit_linked_rules(
        &mut self,
        def: &'static CardDef,
        lookup: &impl CardLookup,
    ) -> Result<(), SetupError> {
        if self.bases.rules.contains_key(&def.index) {
            return Ok(());
        }
        let mut pending = vec![def];
        while let Some(def) = pending.pop() {
            if Arc::make_mut(&mut self.bases)
                .rules
                .insert(def.index, def)
                .is_some()
            {
                continue;
            }
            self.per_turn.life_lost_last_turn.tracked |=
                super::reads::card_reads_life_lost_last_turn(def);
            self.per_turn.counter_placement_facts.tracked |=
                super::reads::card_reads_counter_placement_facts(def);
            self.game_facts.ask_for(def);
            self.per_turn.track_base_pt.0 |= super::reads::card_reads_base_pt(def);
            for face in 0..def.faces.len() {
                for ability in def.abilities_for_face(face) {
                    if let baylee_cards_dsl::AbilityDef::Prepared { card, .. } = ability
                        && !self.bases.rules.contains_key(card)
                    {
                        pending.push(lookup.card(*card).ok_or(SetupError::UnknownCard(*card))?);
                    }
                }
            }
        }
        Ok(())
    }

    fn create_card(
        &mut self,
        owner: PlayerId,
        entry: baylee_core::preset::DeckEntry,
        lookup: &impl CardLookup,
        rules: &[Arc<baylee_core::card_metadata::RulePrint>],
    ) -> Result<ObjectId, SetupError> {
        let def = lookup
            .card(entry.card)
            .ok_or(SetupError::UnknownCard(entry.card))?;
        self.admit_linked_rules(def, lookup)?;
        self.admit_conjured(def, lookup)?;
        self.graveyard_order.enabled |= crate::graveyard_order::card_reads_order(def);
        self.per_turn.crimes_committed.tracked |= super::reads::card_reads_crime(def);
        self.per_turn.mana_expended_on_spells.tracked |= super::reads::card_reads_expend(def);
        self.per_turn.cards_discarded.tracked |= super::reads::card_reads_discard_count(def);
        self.per_turn.sacrificed_permanents.tracked |=
            super::reads::card_reads_sacrificed_permanents(def);
        self.per_turn.zone_changes.tracked |=
            super::reads::card_reads_zone_changes(def, self.rules_revision);
        self.per_turn.combat_phases.tracked |= super::reads::card_reads_first_combat_phase(def);
        self.per_turn.spells_cast_log.tracked |= super::reads::card_reads_spells_cast_log(def);
        self.per_turn.counter_placers.tracked |= super::reads::card_reads_counter_placers(def);
        self.per_turn.cast_spells_this_turn.tracked |=
            super::reads::card_reads_first_spell_each_turn(def);
        self.per_turn.track_mana_types_spent.0 |= super::reads::card_reads_mana_types_spent(def);
        self.per_turn.track_cast_origin_zone.0 |= super::reads::card_reads_cast_origin_zone(def);
        self.per_turn.track_emerged.0 |= super::reads::card_reads_emerged(def);
        self.per_turn.track_has_dealt_damage.0 |= super::reads::card_reads_has_dealt_damage(def);
        self.per_turn.track_exilers.0 |= super::reads::card_reads_exiled_by(def);
        self.per_turn.track_helpers.0 |= super::reads::card_reads_spell_helpers(def);
        self.per_turn.track_base_pt.0 |= super::reads::card_reads_base_pt(def);
        self.per_turn.surveilled_cards.tracked |=
            super::reads::card_reads_surveilled_this_turn(def);
        self.per_turn.surveilled_seats.tracked |=
            super::reads::card_reads_first_surveil_each_turn(def);
        self.per_turn.cards_foretold.tracked |= super::reads::card_reads_foretold_count(def);
        self.per_turn.discard_history.tracked |= super::reads::card_reads_first_discard_batch(def);
        self.per_turn.extra_draw_occurred.tracked |= super::reads::card_reads_first_extra_draw(def);
        self.per_turn.attacked_players.tracked |= super::reads::card_reads_attacked_players(def);
        self.per_turn.track_last_combat_attacked.0 |=
            super::reads::card_reads_last_combat_attacked(def)
                || super::reads::card_reads_attacked_this_combat(def);
        self.per_turn.energy_removed.tracked |= super::reads::card_reads_energy_removed(def);
        let reads_last_turn_attacked = super::reads::card_reads_last_turn_attacked(def);
        self.per_turn.opponents_attacked.tracked |=
            super::reads::card_reads_opponents_attacked(def) || reads_last_turn_attacked;
        self.per_turn.attack_powers.tracked |= super::reads::card_reads_attack_powers(def);
        self.per_turn.activated_abilities_this_turn.tracked |=
            super::reads::card_reads_first_activated_each_turn(def);
        self.per_turn.keyword_activations.tracked |=
            super::reads::card_reads_first_keyword_activation(def);
        self.per_turn.targeted_this_turn.tracked |=
            super::reads::card_reads_first_targeted_each_turn(def);
        self.per_turn.tapped_this_turn.tracked |= super::reads::card_reads_first_tap_each_turn(def);
        self.last_turn_attacked_players.tracked |= reads_last_turn_attacked;
        self.per_turn.dilemmas_faced.0.tracked |= super::reads::card_reads_dilemmas(def);
        self.per_turn.deeds.tracked |= super::reads::card_reads_deeds(def);
        self.per_turn.library_exiles.0.tracked |= super::reads::card_reads_library_exiles(def);
        self.first_spells.tracked |= super::reads::card_reads_first_spell_of_game(def);
        self.per_turn.noncombat_damage_last_turn.0.tracked |=
            super::reads::card_reads_noncombat_damage_last_turn(def);
        let base = self.card_base(def, entry.card);
        let card = CardRef {
            index: entry.card,
            print: entry.print,
        };
        self.timestamp += 1;
        let ts = self.timestamp;
        let id = self.arena.insert_with(|id| {
            let mut obj = GameObject::new_card(id, owner, card, base);
            obj.physical_rules = entry
                .rule_print
                .and_then(|id| rules.get(usize::from(id.get())))
                .cloned();
            obj.deck_choices = entry.choices;
            obj.timestamp = ts;
            obj.controlled_since = ts;
            obj
        });
        if has_offboard_static(def) {
            self.offboard_static_candidates.push(id);
        }
        if let Some(modifier) = printed_pt_cda(def) {
            self.printed_pt_cda.push((id, modifier));
        }
        Ok(id)
    }

    /// Creates a card-less object (tokens, emblems).
    ///
    /// # Panics
    /// On zone insertion failure (internal invariant).
    pub fn create_bare(
        &mut self,
        owner: PlayerId,
        kind: ObjectKind,
        name: NameRef,
        loc: ZoneLocation,
    ) -> ObjectId {
        let base = self.bare_base(name);
        self.timestamp += 1;
        let ts = self.timestamp;
        let id = self.arena.insert_with(|id| {
            let mut obj = GameObject::new_bare(id, owner, kind, base);
            obj.timestamp = ts;
            obj.controlled_since = ts;
            obj
        });
        self.zones.insert(
            id,
            loc,
            ZonePosition::Top,
            kind != ObjectKind::AbilityOnStack,
        );
        {
            let obj = self.arena.get_mut(id).expect("fresh object");
            obj.zone = loc.zone();
            obj.zone_owner = loc.player();
        }
        // Same rule as `move_object`: a card-less object created straight
        // into a zone that is not the battlefield or the stack is a
        // cleanup candidate. Emblems are card-less and live in the command
        // zone, which is why `sba::run` — not this call — decides.
        if !matches!(loc.zone(), Zone::Battlefield | Zone::Stack) {
            self.watch_token_cleanup(id);
        }
        id
    }
}

/// A card admitted to a game as setup admits a deck entry, less the object:
/// what a fork dealing from a public prior prints a new card with
/// ([`GameState::admit_printed_card`]).
#[cfg(any(feature = "fork", test))]
pub(crate) struct PrintedCard {
    /// The printed front face, shared with every copy of the card.
    pub(crate) base: Arc<Characteristics>,
    /// Its own power and toughness, if it defines them (CR 604.3).
    pub(crate) cda: Option<baylee_cards_dsl::Modifier>,
    /// Whether a static ability of it works outside the battlefield.
    pub(crate) offboard: bool,
}

/// Whether some face of `def` has a static ability that works outside the
/// battlefield, which the static sync has to look for wherever the card is.
pub(super) fn has_offboard_static(def: &CardDef) -> bool {
    (0..def.faces.len()).any(|face| {
        def.abilities_for_face(face).iter().any(|ability| {
            matches!(ability, baylee_cards_dsl::AbilityDef::Static(sa) if sa.source_zone != baylee_cards_dsl::ZoneRef::Battlefield)
        })
    })
}

impl GameState {
    /// Admits the rules of `index` to this game through the door setup admits
    /// a deck entry by (`create_card`): its own and those it links to, and
    /// what the game has to keep count of from now on.
    ///
    /// # Errors
    /// [`SetupError::UnknownCard`] when the lookup lacks the card or one it
    /// links to.
    pub(super) fn admit_card(
        &mut self,
        index: CardIndex,
        lookup: &impl CardLookup,
    ) -> Result<&'static CardDef, SetupError> {
        let def = lookup.card(index).ok_or(SetupError::UnknownCard(index))?;
        self.admit_linked_rules(def, lookup)?;
        self.admit_conjured(def, lookup)?;
        self.graveyard_order.enabled |= crate::graveyard_order::card_reads_order(def);
        self.per_turn.crimes_committed.tracked |= super::reads::card_reads_crime(def);
        self.per_turn.mana_expended_on_spells.tracked |= super::reads::card_reads_expend(def);
        self.per_turn.cards_discarded.tracked |= super::reads::card_reads_discard_count(def);
        self.per_turn.sacrificed_permanents.tracked |=
            super::reads::card_reads_sacrificed_permanents(def);
        self.per_turn.zone_changes.tracked |=
            super::reads::card_reads_zone_changes(def, self.rules_revision);
        self.per_turn.combat_phases.tracked |= super::reads::card_reads_first_combat_phase(def);
        self.per_turn.spells_cast_log.tracked |= super::reads::card_reads_spells_cast_log(def);
        self.per_turn.counter_placers.tracked |= super::reads::card_reads_counter_placers(def);
        self.per_turn.cast_spells_this_turn.tracked |=
            super::reads::card_reads_first_spell_each_turn(def);
        self.per_turn.track_mana_types_spent.0 |= super::reads::card_reads_mana_types_spent(def);
        self.per_turn.track_cast_origin_zone.0 |= super::reads::card_reads_cast_origin_zone(def);
        self.per_turn.track_emerged.0 |= super::reads::card_reads_emerged(def);
        self.per_turn.track_has_dealt_damage.0 |= super::reads::card_reads_has_dealt_damage(def);
        self.per_turn.track_exilers.0 |= super::reads::card_reads_exiled_by(def);
        self.per_turn.track_helpers.0 |= super::reads::card_reads_spell_helpers(def);
        self.per_turn.track_base_pt.0 |= super::reads::card_reads_base_pt(def);
        self.per_turn.surveilled_cards.tracked |=
            super::reads::card_reads_surveilled_this_turn(def);
        self.per_turn.surveilled_seats.tracked |=
            super::reads::card_reads_first_surveil_each_turn(def);
        self.per_turn.cards_foretold.tracked |= super::reads::card_reads_foretold_count(def);
        self.per_turn.discard_history.tracked |= super::reads::card_reads_first_discard_batch(def);
        self.per_turn.extra_draw_occurred.tracked |= super::reads::card_reads_first_extra_draw(def);
        self.per_turn.attacked_players.tracked |= super::reads::card_reads_attacked_players(def);
        self.per_turn.track_last_combat_attacked.0 |=
            super::reads::card_reads_last_combat_attacked(def)
                || super::reads::card_reads_attacked_this_combat(def);
        self.per_turn.energy_removed.tracked |= super::reads::card_reads_energy_removed(def);
        let reads_last_turn_attacked = super::reads::card_reads_last_turn_attacked(def);
        self.per_turn.opponents_attacked.tracked |=
            super::reads::card_reads_opponents_attacked(def) || reads_last_turn_attacked;
        self.per_turn.attack_powers.tracked |= super::reads::card_reads_attack_powers(def);
        self.per_turn.activated_abilities_this_turn.tracked |=
            super::reads::card_reads_first_activated_each_turn(def);
        self.per_turn.keyword_activations.tracked |=
            super::reads::card_reads_first_keyword_activation(def);
        self.per_turn.targeted_this_turn.tracked |=
            super::reads::card_reads_first_targeted_each_turn(def);
        self.per_turn.tapped_this_turn.tracked |= super::reads::card_reads_first_tap_each_turn(def);
        self.last_turn_attacked_players.tracked |= reads_last_turn_attacked;
        self.per_turn.dilemmas_faced.0.tracked |= super::reads::card_reads_dilemmas(def);
        self.per_turn.deeds.tracked |= super::reads::card_reads_deeds(def);
        self.per_turn.library_exiles.0.tracked |= super::reads::card_reads_library_exiles(def);
        self.first_spells.tracked |= super::reads::card_reads_first_spell_of_game(def);
        self.per_turn.noncombat_damage_last_turn.0.tracked |=
            super::reads::card_reads_noncombat_damage_last_turn(def);
        Ok(def)
    }

    /// Admits `index` as [`GameState::admit_card`] does and prints its face,
    /// without creating an object. For a card that may be new to the game, as
    /// one dealt from a public prior is.
    ///
    /// # Errors
    /// [`SetupError::UnknownCard`] when the lookup lacks the card or one it
    /// links to.
    #[cfg(any(feature = "fork", test))]
    pub(crate) fn admit_printed_card(
        &mut self,
        index: CardIndex,
        lookup: &impl CardLookup,
    ) -> Result<PrintedCard, SetupError> {
        let def = self.admit_card(index, lookup)?;
        Ok(PrintedCard {
            base: self.card_base(def, index),
            cda: printed_pt_cda(def),
            offboard: has_offboard_static(def),
        })
    }
}
