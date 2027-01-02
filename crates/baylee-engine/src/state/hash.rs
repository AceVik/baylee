//! The snapshot hash and the loop signature, and everything they write.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary
use super::*;

mod arrival_history;
mod destruction;
mod draws;
mod mana;

impl GameState {
    /// Streaming xxh3 hash over the entire deterministic state.
    ///
    /// Every struct on the way is taken apart by name, here and in the
    /// helpers it calls, so a field added tomorrow does not compile until it
    /// is either hashed or bound to `_` beside the reason it is left out. The
    /// list this replaced was written by hand and went blind to every field
    /// added after it, among them the X, the kicker and the chosen mode of a
    /// spell on the stack (#122). A type whose every field counts derives
    /// `Hash` instead, which reaches a new field without being asked.
    ///
    /// Nothing here depends on the order a map iterates in (`hash_unordered`)
    /// or on an address: a `&'static` definition hashes what it says, or the
    /// printed face that names it (`hash_ability_list`).
    #[must_use]
    #[allow(clippy::too_many_lines)] // one line per field: the list is the guard
    pub fn snapshot_hash(&self) -> u64 {
        let Self {
            format,
            arena,
            zones,
            graveyard_order,
            entries,
            sba_legend_decisions,
            regeneration_choices,
            shield_choices,
            damage_clearing_choices,
            battle_sba_decisions,
            counter_choices,
            players,
            turn,
            combat,
            per_turn,
            play_permissions,
            delayed,
            counter_links,
            ltb_versions,
            damage_deaths,
            pending_miracle,
            miracle_draws,
            miracle_reveals,
            draws_to_offer,
            draw_front,
            draws_replaced,
            life_gains_to_offer,
            discard_answers,
            discards_on_top,
            extra_turns,
            game_facts,
            turn_controls,
            resume_after,
            skip_followups,
            reanimated_auras,
            reanimation_finishes,
            restriction_info,
            next_restriction_id,
            commander_casts,
            commander_redirect,
            pending_copied_faces,
            ltb_mana_values,
            ltb_trigger_grants,
            grants_held_at,
            ltb_controllers,
            ltb_powers,
            ltb_abilities,
            ltb_attachments,
            ltb_counters,
            ltb_characteristics,
            ltb_combat,
            // Empty again before any question is out; the field says why.
            ceased: _,
            trigger_rules,
            // Empty whenever a question is out, by a rule the build
            // enforces; the field says which.
            reflexive: _,
            // Transient scope bound only inside `resolve::run`; `None` at rest.
            resolution_chosen_color: _,
            resolution_chosen_number,
            resolution_remembered,
            resolution_remembered_players: _,
            active_exiler: _,
            linked_returns,
            discovered,
            ending,
            divided,
            synthetic_copies,
            commanders,
            monarch,
            initiative,
            goaded,
            game_end,
            day_night,
            previous_turn,
            last_turn_attacked_players,
            first_spells,
            starting_player,
            ability_fires,
            modal_modes_used,
            rng,
            // A record of what happened, not an input to what happens next.
            // The two rules that used to read this turn's entries now read
            // `per_turn` instead (#241). The engine's remaining readers are
            // anchored to state the `Engine` holds: `trigger_scan_seq`,
            // `entry_scan_seq`, and the resolution in progress
            // (`resolve::reflexive`). Hashing those is #238.
            journal: _,
            names,
            // Printed faces shared between objects. Each object's face is
            // hashed with the object, whether or not it is shared.
            bases: _,
            timestamp,
            effects,
            text_changes,
            effect_text_overrides,
            copy_snapshots,
            temporary_copy_origins,
            pending_skips,
            lasting_copies,
            face_down_copied_bases,
            numeric_failure,
            token_offer,
            owed_tokens,
            constrained_payments,
            replacement_rules,
            shields,
            granted_actions,
            endable_effect_groups,
            next_granted_action,
            planar,
            next_damage_batch,
            damage_sources,
            source_memory,
            characteristics_generation,
            // Derived from the pools, which the players hash.
            projected_mana: _,
            // Scratch, always left empty.
            projection_ids: _,
            // A cache flag, derived from the effects hashed below.
            projected_cross_zone: _,
            // Read off the cards at setup and never written again; each
            // object's card is hashed with the object.
            printed_pt_cda: _,
            // Derived from the immutable physical card definitions.
            offboard_static_candidates: _,
            // Sparse cleanup index derived from each source's linked riders.
            reanimation_sources: _,
            // A house rule, read off the preset; the engine's continuation
            // hash folds it in, and only when it is on.
            colorless_pays_generic_first: _,
            rules_revision: _,
            two_headed_giant: _,
            variant,
            // Drained by every pass, before anyone can look.
            token_cleanup: _,
            // This hash's cache of its own bytes, read below.
            snapshot_memo,
        } = self;
        // Contended only if two threads hash one state at once, and then
        // the second simply writes everything: the same bytes either way.
        let mut memo = snapshot_memo.0.try_lock().ok();
        let mut h = Hasher::new();
        h.u64(*timestamp);
        h.u64(*characteristics_generation);
        graveyard_order.hash(&mut h);
        entries.hash(&mut h);
        sba_legend_decisions.hash(&mut h);
        regeneration_choices.hash(&mut h);
        shield_choices.hash(&mut h);
        destruction::hash_choices(&mut h, damage_clearing_choices);
        battle_sba_decisions.hash(&mut h);
        counter_choices.hash(&mut h);
        hash_effects(&mut h, effects);
        text_changes.hash(&mut h);
        effect_text_overrides.hash(&mut h);
        numeric_failure.hash(&mut h);
        constrained_payments.hash(&mut h);
        h.usize(temporary_copy_origins.len());
        for (identity, object) in temporary_copy_origins {
            identity.hash(&mut h);
            hash_object(&mut h, object);
        }
        if !pending_skips.is_empty() {
            h.u8(255);
            h.u16(942);
            pending_skips.hash(&mut h);
        }
        if !lasting_copies.is_empty() {
            h.u8(255);
            h.u16(940);
            h.usize(lasting_copies.len());
            for lasting in lasting_copies {
                lasting.of.hash(&mut h);
                hash_object(&mut h, &lasting.before);
                h.usize(lasting.copies.len());
                for (effect, itself) in &lasting.copies {
                    effect.hash(&mut h);
                    hash_object(&mut h, itself);
                }
                if !lasting.ties.is_empty() {
                    h.u16(946);
                    h.usize(lasting.ties.len());
                    for tied in &lasting.ties {
                        tied.effect.hash(&mut h);
                        tied.tie.kind.hash(&mut h);
                        tied.tie.of.hash(&mut h);
                        h.u8(u8::from(tied.over.is_some()));
                        if let Some(over) = &tied.over {
                            hash_object(&mut h, over);
                        }
                    }
                }
            }
        }
        h.usize(copy_snapshots.len());
        for (id, characteristics) in copy_snapshots {
            id.hash(&mut h);
            hash_characteristics(&mut h, characteristics);
        }
        replacement_rules.hash(&mut h);
        shields.hash(&mut h);
        granted_actions.hash(&mut h);
        if !endable_effect_groups.is_empty() {
            h.u8(255);
            h.u16(536);
            endable_effect_groups.hash(&mut h);
        }
        next_granted_action.hash(&mut h);
        next_damage_batch.hash(&mut h);
        source_memory.hash(&mut h);
        h.usize(damage_sources.len());
        if let Some(memo) = memo.as_deref_mut() {
            hash_sources_remembering(&mut h, damage_sources, &mut memo.sources, &mut memo.tape);
        } else {
            let mut tape = Vec::new();
            for source in damage_sources {
                h.u64(digest_of(&mut tape, |written| hash_object(written, source)));
            }
        }
        turn.hash(&mut h);
        day_night.hash(&mut h);
        previous_turn.hash(&mut h);
        last_turn_attacked_players.hash(&mut h);
        if first_spells.tracked && !first_spells.items.is_empty() {
            h.u16(1063);
            first_spells.hash(&mut h);
        }
        monarch.hash(&mut h);
        if let Some(initiative) = initiative {
            h.u8(251);
            initiative.hash(&mut h);
        }
        if !goaded.is_empty() {
            goaded.hash(&mut h);
        }
        if let Some((src, number)) = resolution_chosen_number {
            h.u16(370);
            src.hash(&mut h);
            h.u32(*number);
        }
        if let Some((src, remembered)) = resolution_remembered {
            h.u16(431);
            src.hash(&mut h);
            remembered.as_ref().hash(&mut h);
        }
        // COMPAT(driver_draw): an agreement or loop left this field empty.
        // Its copy for the last Traitor view must not change a record's
        // final hash. Draws by effect or departure still count.
        game_end.filter(|_| !self.driver_draw()).hash(&mut h);
        format.hash(&mut h);
        starting_player.hash(&mut h);
        per_turn.hash(&mut h);
        play_permissions.hash(&mut h);
        delayed.hash(&mut h);
        counter_links.hash(&mut h);
        ltb_versions.hash(&mut h);
        damage_deaths.len().hash(&mut h);
        for death in damage_deaths {
            destruction::hash_death(&mut h, death);
        }
        pending_miracle.hash(&mut h);
        // Rules revision 1's miracle (CR 702.94a): written only while a draw
        // waits for its reveal or a reveal stands, so a game below the
        // revision, which never fills either, keeps every hash it recorded.
        if !miracle_draws.is_empty() {
            h.u16(607);
            miracle_draws.hash(&mut h);
        }
        if !miracle_reveals.is_empty() {
            h.u16(600);
            miracle_reveals.hash(&mut h);
        }
        draws_to_offer.hash(&mut h);
        draw_front.hash(&mut h);
        draws_replaced.hash(&mut h);
        // Written only while a gain waits: a `VecDeque` writes its length even
        // when empty, and a game that never contests a life gain must keep
        // every hash a record holds.
        if !life_gains_to_offer.is_empty() {
            life_gains_to_offer.hash(&mut h);
        }
        discard_answers.hash(&mut h);
        discards_on_top.hash(&mut h);
        extra_turns.hash(&mut h);
        game_facts.hash(&mut h);
        turn_controls.hash(&mut h);
        resume_after.hash(&mut h);
        skip_followups.hash(&mut h);
        reanimated_auras.hash(&mut h);
        reanimation_finishes.hash(&mut h);
        rng.hash(&mut h);
        // The interner's order is the game's history, and every object
        // hashes the `NameRef` it carries; the count keeps apart two
        // histories that interned a different number of names.
        h.usize(names.len());
        h.usize(players.len());
        for player in players {
            hash_player(&mut h, player);
        }
        if let Some(memo) = memo.as_deref_mut() {
            hash_arena_remembering(&mut h, arena, &mut memo.chunks, &mut memo.tape);
        } else {
            let mut tape = Vec::new();
            for view in arena.chunk_views() {
                h.u64(chunk_digest(&view, &mut tape));
            }
        }
        zones.hash(&mut h);
        combat.hash(&mut h);
        // The commander counters, which no zone can stand in for: a
        // commander cast and then returned leaves the command zone exactly
        // as it found it, and the only difference between the two states is
        // what the next cast costs (CR 903.8). `Commander::answered` rides
        // along: two states that differ only in whether the owner has said
        // no yet (CR 903.9a) are two states.
        commander_casts.hash(&mut h);
        commanders.hash(&mut h);
        // Answers taken but not yet spent (CR 903.9b), and copies created
        // but not yet handed the rules text they copied. A resolution can
        // suspend on a choice with either outstanding, which is a moment
        // this hash is taken at.
        commander_redirect.hash(&mut h);
        pending_copied_faces.hash(&mut h);
        // Lane "zones": empty but for a resolution that waits.
        if !linked_returns.is_empty() {
            h.u16(870);
            linked_returns.hash(&mut h);
        }
        // A discovered card waiting for the resolution that found it to end.
        discovered.hash(&mut h);
        // Lane "effects": only while the turn or the combat phase is ended.
        if let Some(ending) = ending {
            (782_u16, ending).hash(&mut h);
        }
        // How an ability on the stack divides its damage.
        divided.hash(&mut h);
        // The look-back lists are not scan bookkeeping that a priority
        // grant clears: an entry stays until its object moves again, and
        // `eval::matches` consults `ltb_attachments` in general.
        h.usize(ltb_abilities.len());
        for (object, list) in ltb_abilities {
            object.hash(&mut h);
            hash_ability_list(&mut h, &list.abilities, list.printed);
            list.token.hash(&mut h);
            list.acquisition.hash(&mut h);
        }
        ltb_attachments.hash(&mut h);
        ltb_counters.hash(&mut h);
        ltb_mana_values.hash(&mut h);
        if let Some(then) = trigger_rules.hashed(replacement_rules) {
            (691_u16, then).hash(&mut h);
        }
        // How far back, and not where in a journal, which is not hashed either.
        let events_since = |seq: u64| self.journal.last_seq().saturating_sub(seq);
        if !ltb_trigger_grants.is_empty() {
            h.usize(ltb_trigger_grants.len());
            for effect in ltb_trigger_grants {
                hash_effect(&mut h, effect);
            }
        }
        // COMPAT(rules_revision 8): earlier scans did not keep intervals.
        if self.rules_revision >= 8
            && (self.may_grant_or_repeat_triggers() || !trigger_rules.departures.is_empty())
        {
            (692_u16, events_since(*grants_held_at)).hash(&mut h);
            h.usize(trigger_rules.departures.len());
            for span in &trigger_rules.departures {
                events_since(span.after).hash(&mut h);
                span.until.map(events_since).hash(&mut h);
                span.rules.hash(&mut h);
                h.usize(span.grants.len());
                for grant in &span.grants {
                    hash_effect(&mut h, &grant.effect);
                    (grant.grantor, grant.text, &grant.recipients).hash(&mut h);
                }
            }
        }
        h.usize(ltb_characteristics.len());
        for (object, was) in ltb_characteristics {
            object.hash(&mut h);
            hash_characteristics(&mut h, was);
        }
        ltb_controllers.hash(&mut h);
        ltb_powers.hash(&mut h);
        ltb_combat.hash(&mut h);
        synthetic_copies.hash(&mut h);
        hash_unordered(&mut h, restriction_info.iter(), |(id, provenance)| {
            debug_assert_eq!(
                provenance.digest,
                provenance_digest(*id, provenance, self.rules_revision),
                "a kept mana provenance was written"
            );
            provenance.digest
        });
        next_restriction_id.hash(&mut h);
        // Seventeen bytes an entry, digested in one call: a streaming state
        // set up per entry costs more than the entry does.
        hash_unordered(&mut h, ability_fires.iter(), |((object, index), uses)| {
            let mut entry = [0u8; 17];
            entry[..4].copy_from_slice(&object.object.slot().to_le_bytes());
            entry[4] = object.object.generation();
            entry[5..9].copy_from_slice(&object.version.to_le_bytes());
            entry[9..13].copy_from_slice(&index.to_le_bytes());
            entry[13..].copy_from_slice(&uses.to_le_bytes());
            xxhash_rust::xxh3::xxh3_64(&entry)
        });
        if !modal_modes_used.is_empty() {
            h.u8(255);
            h.u16(362);
            modal_modes_used.hash(&mut h);
        }
        if !face_down_copied_bases.is_empty() {
            h.u8(255);
            h.u16(526);
            h.usize(face_down_copied_bases.len());
            for (identity, base) in face_down_copied_bases {
                identity.hash(&mut h);
                hash_characteristics(&mut h, base);
            }
        }
        // Lane "effects": who was attacked, once that is not who is.
        if combat.was_reselected() {
            h.u8(255);
            h.u16(784);
            combat.declared_against_players.hash(&mut h);
        }
        if per_turn.track_last_combat_attacked.0 {
            if !combat.declared_against_players.is_empty() {
                h.u8(255);
                h.u16(555);
                h.u8(3);
                combat.declared_against_players.hash(&mut h);
            }
            for p in players {
                if !p.last_combat_attacked.is_empty() {
                    h.u8(255);
                    h.u16(555);
                    h.u8(2);
                    h.u8(p.id.get());
                    p.last_combat_attacked.hash(&mut h);
                }
            }
        }
        if let Some(offer) = token_offer {
            h.u16(1380);
            offer.hash(&mut h);
        }
        if !owed_tokens.is_empty() {
            h.u16(1383);
            owed_tokens.hash(&mut h);
        }
        // A game without planes writes nothing, so its hash is the one it had.
        if let Some(planar) = planar {
            h.u16(1384);
            planar.hash(&mut h);
        }
        // COMPAT(game_type): ordinary presets contribute no tag or value.
        if let Some(variant) = variant {
            variant.hash_into(&mut h);
        }
        h.finish()
    }

    /// A hash of the *rules-visible situation*, blind to object identity and
    /// to time.
    ///
    /// [`Self::snapshot_hash`] answers "is this the same game state?" — it is
    /// what resync and replay compare, and it deliberately hashes object
    /// slots, generations and timestamps. That makes it useless for the
    /// question the loop detector asks. Slots are never recycled and
    /// timestamps only go up, so a permanent that dies and comes back is a
    /// different object at a later time: a genuine endless loop never hashes
    /// the same twice.
    ///
    /// This hashes what a player would see instead — who is where, with what
    /// characteristics, counters, damage and status — and reduces every
    /// object reference (attachments, targets, combat, an ability's source)
    /// to a position in a canonical ordering of the zones, so that a
    /// re-created permanent looks like the one it replaced.
    ///
    /// The turn *number* is left out for the same reason: a loop that spans a
    /// turn boundary would otherwise look different every time round.
    ///
    /// See [`crate::loops`] for how the detector uses it.
    #[must_use]
    pub fn loop_signature(&self) -> u64 {
        let zones = self.signature_zones();

        // Canonical position of every object, so references can be hashed
        // without their ids. Sorted by slot for a binary search; slots are
        // unique, so the mapping is exact.
        let mut by_slot: Vec<(u32, u32)> = Vec::new();
        for loc in &zones {
            for id in self.zones.list(*loc) {
                let position = by_slot.len() as u32;
                by_slot.push((id.slot(), position));
            }
        }
        by_slot.sort_unstable_by_key(|(slot, _)| *slot);
        let position = |id: ObjectId| -> u32 {
            by_slot
                .binary_search_by_key(&id.slot(), |(slot, _)| *slot)
                .map_or(u32::MAX, |i| by_slot[i].1)
        };

        let mut h = Hasher::new();
        h.u8(self.turn.active.get());
        h.u8(self.turn.phase as u8);
        h.u8(self.turn.step as u8);
        // A later effect can read this historical count even when the
        // present battlefield is identical, so it distinguishes situations.
        h.u32(self.per_turn.untapped_lands_at_start);
        h.u32(self.per_turn.hand_size_at_start);
        self.per_turn.other_head.hash(&mut h);
        self.live_damage_pairs(&position).hash(&mut h);
        let mut damaged_deaths: Vec<_> = self
            .per_turn
            .damaged_creature_deaths
            .iter()
            .map(|death| {
                (
                    position(death.source.object),
                    moves_since(
                        self.object_or_departed(death.source.object),
                        death.source.version,
                    ),
                    position(death.returned.object),
                    moves_since(
                        self.object_or_departed(death.returned.object),
                        death.returned.version,
                    ),
                )
            })
            .collect();
        damaged_deaths.sort_unstable();
        damaged_deaths.dedup();
        damaged_deaths.hash(&mut h);
        self.hash_turn_history(&mut h, &position);
        draws::hash(&mut h, self, &position);
        h.u8(self.monarch.map_or(255, PlayerId::get));
        if let Some(initiative) = self.initiative {
            h.u8(251);
            h.u8(initiative.get());
        }
        // The designation is rules-visible and a loop that flips it is a
        // loop that changes what daybound permanents are (CR 732). The
        // previous turn belongs here for a subtler reason: it is what the
        // *next* untap step will read, so two states alike in everything
        // else but disagreeing about it are not the same state.
        h.u8(self.day_night.map_or(255, |d| d as u8));
        h.u8(self.previous_turn.map_or(255, |p| p.active.get()));
        h.u32(self.previous_turn.map_or(0, |p| p.spells_cast));
        h.u32(self.previous_turn.map_or(0, |p| p.spells_by_all));
        h.u32(self.previous_turn.map_or(0, |p| p.most_by_one));
        self.hash_loop_players(&mut h, &position);
        for loc in &zones {
            let list = self.zones.list(*loc);
            h.usize(list.len());
            for id in list {
                match self.object(*id) {
                    Some(obj) => hash_object_situation(&mut h, obj, self, &position),
                    None => h.u8(0),
                }
            }
        }
        self.hash_loop_copy_overlays(&mut h, &position);
        self.hash_loop_combat(&mut h, &position);
        // What has already been used this turn, which is rules-visible: an
        // ability that prints "activate only once each turn" is *offered* in
        // one of these states and not in the other, so two boards alike in
        // everything else are not the same state. Left out, a loop detector
        // would call them one and could declare a draw on a game that still
        // had a move in it.
        //
        // Sorted, because iterating the map in its own order would make the
        // signature depend on insertion — the rule this engine keeps
        // everywhere for determinism. The object is hashed by its canonical
        // position for the reason every other reference here is.
        hash_ability_tallies(self, &mut h, &position);
        // Prevention shields are what damage will do next, so two states
        // that differ only in what is shielded are two states.
        hash_shields(&mut h, self, &position);
        hash_granted_actions(&mut h, self, &position);
        hash_planar(&mut h, self, &position);
        hash_waiting_turn_effects(&mut h, self, &position);
        hash_attack_tap_rules(&mut h, self, &position);
        hash_source_references(&mut h, self, &position);
        // A land already cleaned by this incarnation is not eligible again,
        // even if the visible board and counter totals are identical.
        self.counter_links.hash(&mut h);
        if !self.goaded.is_empty() {
            h.usize(self.goaded.len());
            for entry in &self.goaded.0 {
                h.u32(position(entry.creature.object));
                entry.goader.hash(&mut h);
            }
        }
        // A private binding must not change when the detector stops play.
        // Only a public reveal changes the sides for this comparison.
        if self.hidden_teams().is_some() {
            h.u16(1404);
            for player in &self.players {
                h.u8(self.revealed_team(player.id).unwrap_or_default());
            }
        } else if let Some(variant) = &self.variant {
            variant.hash_into(&mut h);
        }
        h.finish()
    }

    fn hash_loop_copy_overlays(&self, h: &mut Hasher, position: &impl Fn(ObjectId) -> u32) {
        h.usize(
            self.temporary_copy_origins
                .iter()
                .filter(|(identity, _)| {
                    self.object(identity.object)
                        .is_some_and(|object| object.version == identity.version)
                })
                .count(),
        );
        for (identity, original) in &self.temporary_copy_origins {
            if self
                .object(identity.object)
                .is_some_and(|object| object.version == identity.version)
            {
                h.u32(position(identity.object));
                hash_object_situation(h, original, self, position);
            }
        }
        for lasting in &self.lasting_copies {
            if self
                .object(lasting.of.object)
                .is_none_or(|object| object.version != lasting.of.version)
            {
                continue;
            }
            h.u8(255);
            h.u16(941);
            h.u32(position(lasting.of.object));
            hash_object_situation(h, &lasting.before, self, position);
            for (_, itself) in &lasting.copies {
                hash_object_situation(h, itself, self, position);
            }
            for tied in &lasting.ties {
                h.u16(947);
                tied.tie.kind.hash(h);
                h.u32(position(tied.tie.of.object));
                if let Some(over) = &tied.over {
                    hash_object_situation(h, over, self, position);
                }
            }
        }
        if !self.face_down_copied_bases.is_empty() {
            let mut live: Vec<_> = self
                .face_down_copied_bases
                .iter()
                .filter(|(identity, _)| {
                    self.object(identity.object)
                        .is_some_and(|object| object.version == identity.version)
                })
                .collect();
            if !live.is_empty() {
                live.sort_unstable_by_key(|(identity, _)| position(identity.object));
                h.u8(255);
                h.u16(526);
                h.usize(live.len());
                for (identity, base) in live {
                    h.u32(position(identity.object));
                    hash_characteristics(h, base);
                }
            }
        }
    }

    fn hash_loop_combat(&self, h: &mut Hasher, position: &impl Fn(ObjectId) -> u32) {
        h.usize(self.combat.participants.len());
        for &(id, version) in &self.combat.participants {
            h.u32(position(id));
            h.boolean(self.object(id).is_some_and(|o| o.version == version));
        }
        let mut contexts: Vec<_> = self.combat.defender_contexts().collect();
        contexts.sort_unstable_by_key(|context| position(context.attacker.object));
        h.usize(contexts.len());
        for context in contexts {
            h.u32(position(context.attacker.object));
            h.u8(moves_since(
                self.object_or_departed(context.attacker.object),
                context.attacker.version,
            ));
            h.boolean(context.target.is_some());
            if let Some(target) = context.target {
                h.u32(position(target.object));
                h.u8(moves_since(
                    self.object_or_departed(target.object),
                    target.version,
                ));
            }
            context.defending_player.hash(h);
            context.controller.hash(h);
            context.types.hash(h);
            context.active.hash(h);
        }
        h.usize(self.combat.attackers().len());
        for a in self.combat.attackers() {
            h.u32(position(a.creature));
            hash_defender(h, a.defending, position);
            h.boolean(a.blocked);
            let sole = self
                .source_identity(a.creature)
                .and_then(|attacker| self.combat.sole_blocker(attacker))
                .filter(|blocker| {
                    self.object(blocker.object)
                        .is_some_and(|object| object.version == blocker.version)
                });
            h.boolean(sole.is_some());
            if let Some(blocker) = sole {
                h.u32(position(blocker.object));
            }
        }
        h.usize(self.combat.blockers.len());
        for b in &self.combat.blockers {
            h.u32(position(b.blocker));
            h.u32(position(b.attacker));
        }
        if (self.per_turn.track_last_combat_attacked.0 || self.combat.was_reselected())
            && !self.combat.declared_against_players.is_empty()
        {
            let mut pairs: Vec<_> = self
                .combat
                .declared_against_players
                .iter()
                .filter(|(reference, _)| {
                    self.object(reference.object)
                        .is_some_and(|object| object.version == reference.version)
                })
                .map(|(reference, opp)| (position(reference.object), opp.get()))
                .collect();
            pairs.sort_unstable();
            if !pairs.is_empty() {
                h.u8(255);
                h.u16(555);
                h.u8(3);
                pairs.hash(h);
            }
        }
    }

    fn hash_loop_players(&self, h: &mut Hasher, position: &impl Fn(ObjectId) -> u32) {
        if !self.pending_skips.is_empty() {
            h.u8(255);
            h.u16(943);
            self.pending_skips.hash(h);
        }
        h.usize(self.players.len());
        for p in &self.players {
            h.u8(p.id.get());
            h.i32(p.life);
            h.u32(p.turns_to_skip);
            h.u32(p.combats_to_skip);
            h.u16(p.poison);
            h.u16(p.energy);
            h.u8(p.speed);
            h.u16(p.rad);
            if p.experience != 0 {
                h.u16(944);
                h.u16(p.experience);
            }
            if !p.named_counters.is_empty() {
                h.u16(1029);
                p.named_counters.hash(h);
            }
            h.boolean(p.enduring_story);
            h.boolean(p.citys_blessing);
            h.i8(p.hand_modifier);
            h.boolean(p.has_lost());
            mana::pool(h, self, &p.mana_pool, position);
            // The commander tax belongs here even though nothing else that
            // only grows does. It is rules-visible — a player can see what
            // the next cast costs — and it only ever rises (CR 903.8), so a
            // "loop" that casts a commander is a game still making progress
            // and must not be called a draw. The ids need no canonical
            // position: the list is fixed for the whole game, so its order
            // already identifies each commander.
            //
            // Commander damage belongs here for the same reason and by the
            // same argument (CR 903.10a): it is rules-visible, it only ever
            // rises, and a "loop" that lands another swing from a commander
            // is a game walking towards a loss rather than standing still.
            // The order is the order it was first dealt in, which is the
            // same on every machine.
            h.usize(p.commander_damage.len());
            for (source, amount) in &p.commander_damage {
                h.u32(source.slot());
                h.u16(*amount);
            }
            // `Commander::answered` deliberately does *not* join it, in
            // either form. As a timestamp it would be the tax bug in
            // reverse — a number that only grows makes every situation
            // unique and no loop detectable — and as a "has this arrival
            // been offered" bit it is a constant here: this hash is taken
            // at priority grants, the SBA fixpoint has finished by then,
            // and a commander sitting in a graveyard has therefore always
            // been offered already. `commander_redirect` stays out for the
            // second of those reasons: it is filled and spent inside one
            // resolution, so it is empty every time this hash is taken.
            // `snapshot_hash` carries it because that one runs at any
            // moment, including a suspended one.
            let seat = p.id.get() as usize;
            h.u32(self.commander_casts.get(seat).copied().unwrap_or(0));
            for c in self.commanders.get(seat).into_iter().flatten() {
                h.u32(c.casts);
            }
            if p.ring_temptations != 0 {
                h.u8(p.ring_temptations.min(4));
            }
            if let Some(bearer) = p.ring_bearer {
                h.u32(position(bearer));
            }
        }
    }

    fn hash_previous_combat_history(&self, h: &mut Hasher, position: &impl Fn(ObjectId) -> u32) {
        for player in &self.players {
            let mut attackers: Vec<_> = player
                .last_turn_attackers
                .iter()
                .filter(|reference| {
                    self.object(reference.object)
                        .is_some_and(|object| object.version == reference.version)
                })
                .map(|reference| position(reference.object))
                .collect();
            attackers.sort_unstable();
            attackers.hash(h);
            for (window, references) in [
                (&player.blocked_since_upkeep, 0_u8),
                (&player.blocked_before_upkeep, 1_u8),
            ] {
                let mut blocked: Vec<_> = window
                    .iter()
                    .filter(|reference| {
                        self.object(reference.object)
                            .is_some_and(|object| object.version == reference.version)
                    })
                    .map(|reference| position(reference.object))
                    .collect();
                blocked.sort_unstable();
                if !blocked.is_empty() {
                    0x7570_6b65_u32.hash(h);
                    references.hash(h);
                    blocked.hash(h);
                }
            }
            if self.per_turn.track_last_combat_attacked.0 && !player.last_combat_attacked.is_empty()
            {
                let mut pairs: Vec<_> = player
                    .last_combat_attacked
                    .iter()
                    .filter(|(reference, _)| {
                        self.object(reference.object)
                            .is_some_and(|object| object.version == reference.version)
                    })
                    .map(|(reference, opp)| (position(reference.object), opp.get()))
                    .collect();
                pairs.sort_unstable();
                if !pairs.is_empty() {
                    h.u8(255);
                    h.u16(555);
                    h.u8(2);
                    pairs.hash(h);
                }
            }
        }
        if self.per_turn.attacked_players.tracked
            && !self.per_turn.attacked_players.items.is_empty()
        {
            h.u8(255);
            h.u16(555);
            h.u8(1);
            self.per_turn.attacked_players.items.hash(h);
        }
    }

    fn hash_turn_history(&self, h: &mut Hasher, position: &impl Fn(ObjectId) -> u32) {
        self.hash_previous_combat_history(h, position);
        let last_turn = &self.per_turn.life_lost_last_turn;
        if last_turn.tracked
            && (!last_turn.items.is_empty() || self.per_turn.life_lost.contains(&true))
        {
            h.u16(615);
            last_turn.items.hash(h);
            self.per_turn.life_lost.hash(h);
        }
        self.per_turn.revolt.hash(h);
        self.per_turn.put_nontoken_permanent.hash(h);
        self.per_turn.improvise_next_spell.hash(h);
        self.per_turn.next_spell_cost_reduction.hash(h);
        self.per_turn.main_phases_begun.hash(h);
        self.per_turn.descended.hash(h);
        self.per_turn.speed_triggered.hash(h);
        self.per_turn.sacrificed_subtypes.hash(h);
        self.per_turn.instant_or_sorcery_cast.hash(h);
        self.per_turn.instants_cast.hash(h);
        self.per_turn.entered_subtypes.hash(h);
        let arrival_bound = arrival_history::bound(self);
        h.usize(self.per_turn.creatures_entered.len());
        for &count in &self.per_turn.creatures_entered {
            h.u32(arrival_bound.map_or(count, |bound| count.min(bound)));
        }
        for reference in &self.per_turn.pending_entry_history {
            h.u32(position(reference.object));
            h.u8(moves_since(
                self.object_or_departed(reference.object),
                reference.version,
            ));
        }
        h.usize(self.per_turn.pending_entry_history.len());
        let mut discards: Vec<_> = self
            .per_turn
            .discarded_to_graveyard
            .iter()
            .filter(|(reference, _)| {
                self.object(reference.object)
                    .is_some_and(|o| o.version == reference.version && o.zone == Zone::Graveyard)
            })
            .map(|(reference, player)| (*player, position(reference.object)))
            .collect();
        discards.sort_unstable();
        discards.dedup();
        discards.hash(h);
        let mut attacked: Vec<_> = self
            .per_turn
            .attacked
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .map(|(id, version, player)| {
                (
                    player,
                    position(id),
                    moves_since(self.object_or_departed(id), version),
                )
            })
            .collect();
        attacked.sort_unstable();
        attacked.hash(h);
        let mut damaged: Vec<_> = self
            .per_turn
            .player_damage
            .iter()
            .filter(|(source, _)| {
                self.object(source.object)
                    .is_some_and(|object| object.version == source.version)
            })
            .map(|(source, player)| (position(source.object), *player))
            .collect();
        damaged.sort_unstable();
        damaged.hash(h);
        let mut placements: Vec<_> = self
            .per_turn
            .counter_placements
            .iter()
            .filter(|(source, _)| {
                self.object(source.object)
                    .is_some_and(|o| o.version == source.version)
            })
            .map(|(source, kind)| (position(source.object), *kind))
            .collect();
        placements.sort_unstable();
        placements.hash(h);
        self.hash_must_block_pairs(h, position);
        self.hash_tapped_this_turn(h, position);
        self.hash_extra_turn_tallies(h, position);
        self.game_facts.hash_by_place(h, position);
    }

    fn hash_extra_turn_tallies(&self, h: &mut Hasher, position: &impl Fn(ObjectId) -> u32) {
        if !self.per_turn.spells_warped.is_empty() {
            self.per_turn.spells_warped.0.as_slice().hash(h);
        }
        if self.per_turn.crimes_committed.tracked
            && !self.per_turn.crimes_committed.items.is_empty()
        {
            self.per_turn.crimes_committed.items.as_slice().hash(h);
        }
        if self.per_turn.mana_expended_on_spells.tracked
            && !self.per_turn.mana_expended_on_spells.items.is_empty()
        {
            self.per_turn
                .mana_expended_on_spells
                .items
                .as_slice()
                .hash(h);
        }
        if self.per_turn.phase_stack_active.0 {
            true.hash(h);
            self.per_turn.extra_phases.0.as_slice().hash(h);
            self.per_turn.extra_phases_created.0.hash(h);
        }
        if !self.per_turn.graveyard_allowances_used.is_empty() {
            self.per_turn.graveyard_allowances_used.as_slice().hash(h);
        }
        if self.per_turn.cards_discarded.tracked && !self.per_turn.cards_discarded.items.is_empty()
        {
            self.per_turn.cards_discarded.items.as_slice().hash(h);
        }
        if self.per_turn.sacrificed_permanents.tracked
            && !self.per_turn.sacrificed_permanents.items.is_empty()
        {
            let records = &self.per_turn.sacrificed_permanents.items;
            h.usize(records.len());
            for record in records {
                h.u8(record.controller.get());
                h.u32(position(record.source.object));
                hash_object_situation(h, &record.snapshot, self, position);
            }
        }
        self.hash_turn_activity_logs(h, position);
    }

    #[allow(clippy::too_many_lines)]
    fn hash_turn_activity_logs(&self, h: &mut Hasher, position: &impl Fn(ObjectId) -> u32) {
        if self.per_turn.zone_changes.tracked && !self.per_turn.zone_changes.items.is_empty() {
            let records = &self.per_turn.zone_changes.items;
            h.u16(371);
            h.usize(records.len());
            for record in records {
                h.u32(position(record.object.object));
                h.u8(moves_since(
                    self.object_or_departed(record.object.object),
                    record.object.version,
                ));
                record.from.hash(h);
                record.to.hash(h);
                h.u8(record.owner.get());
                h.u8(record.controller.get());
                h.boolean(record.snapshot.is_some());
                if let Some(snapshot) = &record.snapshot {
                    hash_object_situation(h, snapshot, self, position);
                }
            }
        }
        if self.per_turn.spells_cast_log.tracked && !self.per_turn.spells_cast_log.items.is_empty()
        {
            let records = &self.per_turn.spells_cast_log.items;
            h.u16(372);
            h.usize(records.len());
            for record in records {
                h.u32(position(record.spell.object));
                h.u8(moves_since(
                    self.object_or_departed(record.spell.object),
                    record.spell.version,
                ));
                h.u8(record.caster.get());
                hash_object_situation(h, &record.snapshot, self, position);
            }
        }
        if self.per_turn.counter_placers.tracked && !self.per_turn.counter_placers.items.is_empty()
        {
            let mut placers: Vec<_> = self
                .per_turn
                .counter_placers
                .items
                .iter()
                .map(|record| {
                    (
                        position(record.target.object),
                        moves_since(
                            self.object_or_departed(record.target.object),
                            record.target.version,
                        ),
                        record.kind,
                        record.by,
                    )
                })
                .collect();
            placers.sort_unstable();
            h.u16(373);
            placers.hash(h);
        }
        let facts = &self.per_turn.counter_placement_facts;
        if facts.tracked && !facts.items.is_empty() {
            let mut placements: Vec<_> = facts
                .items
                .iter()
                .map(|fact| {
                    (
                        position(fact.target.object),
                        moves_since(
                            self.object_or_departed(fact.target.object),
                            fact.target.version,
                        ),
                        fact.kind,
                        fact.by,
                        fact.controller,
                        fact.was_creature,
                    )
                })
                .collect();
            placements.sort_unstable();
            h.u16(616);
            placements.hash(h);
        }
        if self.per_turn.cast_spells_this_turn.tracked
            && !self.per_turn.cast_spells_this_turn.items.is_empty()
        {
            let records = &self.per_turn.cast_spells_this_turn.items;
            h.u16(374);
            h.usize(records.len());
            for record in records {
                h.u8(record.controller.get());
                h.u32(position(record.source.object));
                hash_object_situation(h, &record.snapshot, self, position);
            }
        }
        if self.per_turn.surveilled_seats.tracked
            && !self.per_turn.surveilled_seats.items.is_empty()
        {
            h.u16(612);
            h.usize(self.per_turn.surveilled_seats.items.len());
            for &seat in &self.per_turn.surveilled_seats.items {
                h.u8(seat.get());
            }
        }
        if self.per_turn.surveilled_cards.tracked
            && !self.per_turn.surveilled_cards.items.is_empty()
        {
            let records = &self.per_turn.surveilled_cards.items;
            h.u16(486);
            h.usize(records.len());
            for &(reference, player) in records {
                h.u32(position(reference.object));
                h.u8(moves_since(
                    self.object_or_departed(reference.object),
                    reference.version,
                ));
                h.u8(player.get());
            }
        }
        if self.per_turn.cards_foretold.tracked && !self.per_turn.cards_foretold.items.is_empty() {
            let mut items: Vec<_> = self.per_turn.cards_foretold.items.clone();
            items.sort_unstable();
            h.u16(487);
            items.hash(h);
        }
        if self.per_turn.discard_history.tracked && !self.per_turn.discard_history.items.is_empty()
        {
            let records = &self.per_turn.discard_history.items;
            h.u16(488);
            h.usize(records.len());
            for record in records {
                h.u8(record.player.get());
                h.boolean(record.known);
                h.u32(position(record.object.object));
                h.u8(moves_since(
                    self.object_or_departed(record.object.object),
                    record.object.version,
                ));
                hash_object_situation(h, &record.snapshot, self, position);
            }
        }
        if self.per_turn.extra_draw_occurred.tracked
            && !self.per_turn.extra_draw_occurred.seats.is_empty()
        {
            let mut seats = self.per_turn.extra_draw_occurred.seats.clone();
            seats.sort_unstable();
            h.u16(581);
            seats.hash(h);
        }
        if self.per_turn.energy_removed.tracked && !self.per_turn.energy_removed.items.is_empty() {
            let records = &self.per_turn.energy_removed.items;
            h.u16(601);
            h.usize(records.len());
            for record in records {
                h.u8(record.player.get());
                h.u32(record.amount);
            }
        }
        if self.per_turn.opponents_attacked.tracked
            && !self.per_turn.opponents_attacked.items.is_empty()
        {
            let records = &self.per_turn.opponents_attacked.items;
            h.u16(602);
            h.usize(records.len());
            for record in records {
                h.u8(record.attacker.get());
                h.u8(record.defender.get());
            }
        }
        // Lane mixed2: 680 to 699.
        if self.per_turn.attack_powers.tracked && !self.per_turn.attack_powers.items.is_empty() {
            h.u16(688);
            self.per_turn.attack_powers.items.hash(h);
        }
        if self.per_turn.activated_abilities_this_turn.tracked
            && !self.per_turn.activated_abilities_this_turn.items.is_empty()
        {
            let records = &self.per_turn.activated_abilities_this_turn.items;
            h.u16(603);
            h.usize(records.len());
            for record in records {
                h.u8(record.activator.get());
                h.u32(position(record.source.object));
                h.u8(moves_since(
                    self.object_or_departed(record.source.object),
                    record.source.version,
                ));
                h.usize(record.target_snapshots.len());
                for snap in &record.target_snapshots {
                    h.u32(position(snap.id));
                    hash_object_situation(h, snap, self, position);
                }
            }
        }
        if self.per_turn.keyword_activations.tracked
            && !self.per_turn.keyword_activations.items.is_empty()
        {
            let records = &self.per_turn.keyword_activations.items;
            h.u16(980);
            h.usize(records.len());
            for record in records {
                h.u8(record.player.get());
                h.u8(record.kind as u8);
            }
        }
        if self.last_turn_attacked_players.tracked
            && !self.last_turn_attacked_players.items.is_empty()
        {
            let records = &self.last_turn_attacked_players.items;
            h.u16(604);
            h.usize(records.len());
            for record in records {
                h.u8(record.attacker.get());
                h.u8(record.defender.get());
            }
        }
        if self.per_turn.targeted_this_turn.tracked
            && !self.per_turn.targeted_this_turn.items.is_empty()
        {
            let records = &self.per_turn.targeted_this_turn.items;
            h.u16(605);
            h.usize(records.len());
            for record in records {
                h.u32(position(record.target.object));
                h.u8(moves_since(
                    self.object_or_departed(record.target.object),
                    record.target.version,
                ));
                h.u8(record.source_controller.get());
                h.boolean(record.by_spell);
            }
        }
        let dilemmas = &self.per_turn.dilemmas_faced.0;
        if dilemmas.tracked && !dilemmas.items.is_empty() {
            h.u16(1020);
            h.usize(dilemmas.items.len());
            for player in &dilemmas.items {
                h.u8(player.get());
            }
        }
        self.hash_noncombat_damage_last_turn(h);
        // Lane "triggers2".
        if self.per_turn.deeds.tracked && !self.per_turn.deeds.items.is_empty() {
            h.u16(1064);
            self.per_turn.deeds.items.as_slice().hash(h);
        }
        // Lane "effects2": empty once triggers have been looked for.
        let exiles = &self.per_turn.library_exiles.0;
        if exiles.tracked && !exiles.items.is_empty() {
            h.u16(827);
            h.usize(exiles.items.len());
            for (_, by, card) in &exiles.items {
                h.u8(by.get());
                h.u32(position(card.object));
                h.u8(moves_since(
                    self.object_or_departed(card.object),
                    card.version,
                ));
            }
        }
        if self.first_spells.tracked && !self.first_spells.items.is_empty() {
            h.u16(1065);
            h.usize(self.first_spells.items.len());
            for (player, cast) in &self.first_spells.items {
                h.u8(player.get());
                h.u32(position(cast.object));
                h.u8(moves_since(
                    self.object_or_departed(cast.object),
                    cast.version,
                ));
            }
        }
    }

    /// What has become tapped this turn, while a card asks for the first
    /// time. Lane "effects2".
    fn hash_tapped_this_turn(&self, h: &mut Hasher, position: &impl Fn(ObjectId) -> u32) {
        let tapped = &self.per_turn.tapped_this_turn;
        if !tapped.tracked || tapped.items.is_empty() {
            return;
        }
        h.u16(821);
        h.usize(tapped.items.len());
        for object in &tapped.items {
            h.u32(position(object.object));
            h.u8(moves_since(
                self.object_or_departed(object.object),
                object.version,
            ));
        }
    }

    /// Whom the last turn's noncombat damage was dealt to, and this turn's,
    /// which is asked about on the next one.
    fn hash_noncombat_damage_last_turn(&self, h: &mut Hasher) {
        let last_turn = &self.per_turn.noncombat_damage_last_turn.0;
        if !last_turn.tracked {
            return;
        }
        let this_turn = self.per_turn.dealt_noncombat_damage();
        if last_turn.items.is_empty() && this_turn.is_empty() {
            return;
        }
        h.u16(1021);
        for seats in [&last_turn.items, &this_turn] {
            h.usize(seats.len());
            for player in seats {
                h.u8(player.get());
            }
        }
    }

    fn hash_must_block_pairs(&self, h: &mut Hasher, position: &impl Fn(ObjectId) -> u32) {
        if self.per_turn.must_block_pairs.is_empty() {
            return;
        }
        let mut must_block: Vec<_> = self
            .per_turn
            .must_block_pairs
            .iter()
            .filter(|req| {
                self.object(req.blocker.object)
                    .is_some_and(|b| b.version == req.blocker.version)
                    && self
                        .object(req.attacker.object)
                        .is_some_and(|a| a.version == req.attacker.version)
            })
            .map(|req| {
                (
                    position(req.blocker.object),
                    position(req.attacker.object),
                    req.this_combat_only,
                )
            })
            .collect();
        must_block.sort_unstable();
        must_block.hash(h);
    }

    /// Every zone, in a fixed order — the canonical ordering object
    /// positions in [`Self::loop_signature`] are taken from.
    fn signature_zones(&self) -> Vec<ZoneLocation> {
        let mut locs = Vec::with_capacity(2 + self.players.len() * 6);
        locs.push(ZoneLocation::Battlefield);
        locs.push(ZoneLocation::Stack);
        for p in &self.players {
            locs.push(ZoneLocation::Library(p.id));
            locs.push(ZoneLocation::Hand(p.id));
            locs.push(ZoneLocation::Graveyard(p.id));
            locs.push(ZoneLocation::Exile(p.id));
            locs.push(ZoneLocation::Command(p.id));
            locs.push(ZoneLocation::OutsideGame(p.id));
        }
        locs
    }
}

/// A loss as [`GameState::snapshot_hash`] folds it in: `0` for none, which
/// is what the boolean it replaced wrote for `false`, and one value per
/// reason after it.
///
/// Spelled out rather than `reason as u8`, so reordering the enum cannot
/// move a hash and a new reason has to be given a byte here on purpose.
const fn loss_byte(loss: Option<LossReason>) -> u8 {
    match loss {
        None => 0,
        Some(LossReason::Life) => 1,
        Some(LossReason::EmptyDraw) => 2,
        Some(LossReason::Poison) => 3,
        Some(LossReason::CommanderDamage) => 4,
        Some(LossReason::Conceded) => 5,
        Some(LossReason::Effect) => 6,
        Some(LossReason::Emperor) => 7,
    }
}

/// The shields as [`GameState::loop_signature`] hashes them: every object
/// they name by its canonical `position`, like every other reference there,
/// and by how far it has moved on since the shield named it
/// ([`moves_since`]): a shield on a permanent protects only the object it
/// was made on (CR 400.7), and a chosen source is the source only as that
/// object or, chosen as a spell, the permanent it became (CR 609.7a). The
/// version itself is identity, which the signature is blind to; how far the
/// object has moved on from it is what the shield reads.
fn hash_shields(h: &mut Hasher, state: &GameState, position: &dyn Fn(ObjectId) -> u32) {
    h.usize(state.shields.len());
    for shield in &state.shields {
        match shield.protects {
            crate::prevention::Shielded::Player(p) => {
                h.u8(0);
                h.u8(p.get());
            }
            crate::prevention::Shielded::Object(id, version) => {
                h.u8(1);
                h.u32(position(id));
                h.u8(moves_since(state.object(id), version));
            }
            crate::prevention::Shielded::Everything => h.u8(2),
            crate::prevention::Shielded::PlayerOrControlledPermanents(p) => {
                h.u8(255);
                h.u16(584);
                h.u8(1);
                h.u8(p.get());
            }
        }
        hash_shield_kind(h, state, &shield.kind, position);
        h.u8(shield.controller.get());
    }
}

#[allow(clippy::too_many_lines)] // Flat variant-by-variant hash over ShieldKind.
fn hash_shield_kind(
    h: &mut Hasher,
    state: &GameState,
    kind: &crate::prevention::ShieldKind,
    position: &dyn Fn(ObjectId) -> u32,
) {
    match *kind {
        crate::prevention::ShieldKind::RedirectSource { source, to, next } => {
            h.u8(6);
            hash_chosen_source(h, state, &source, position);
            hash_redirect_dest(h, state, to, position);
            h.boolean(next);
        }
        crate::prevention::ShieldKind::ReflectNextSource { source, reflection } => {
            h.u8(7);
            hash_chosen_source(h, state, &source, position);
            h.u32(position(reflection.object));
            h.u8(moves_since(
                state.object(reflection.object),
                reflection.version,
            ));
            hash_damage_source(h, state, reflection.object, reflection.version);
        }
        crate::prevention::ShieldKind::TargetingCauses => h.u8(8),
        crate::prevention::ShieldKind::RedirectCombat {
            sources,
            to,
            context,
        } => {
            h.u8(9);
            filter_hash(h, sources);
            context.text.hash(h);
            h.u32(position(context.source));
            context.resolved_name.hash(h);
            context.reference.map(position).hash(h);
            hash_redirect_dest(h, state, to, position);
        }
        crate::prevention::ShieldKind::Next(n) => {
            h.u8(0);
            h.u32(n);
        }
        crate::prevention::ShieldKind::RedirectNext { remaining, to } => {
            h.u8(4);
            h.u32(remaining);
            h.u8(to.get());
        }
        crate::prevention::ShieldKind::AllCombat => h.u8(1),
        crate::prevention::ShieldKind::AllFrom { source } => {
            h.u8(5);
            hash_chosen_source(h, state, &source, position);
        }
        crate::prevention::ShieldKind::NextFrom {
            source,
            all_but,
            gain_life,
            combat_only,
        } => {
            h.u8(2);
            hash_chosen_source(h, state, &source, position);
            h.u32(all_but);
            h.boolean(gain_life);
            h.boolean(combat_only);
        }
        crate::prevention::ShieldKind::RedirectNextFrom { source, to } => {
            h.u8(3);
            hash_chosen_source(h, state, &source, position);
            h.u8(to.get());
        }
        crate::prevention::ShieldKind::NextMatching {
            sources,
            combat_only,
            chosen_color,
            chosen_subtype,
            text,
            this,
        }
        | crate::prevention::ShieldKind::AllMatching {
            sources,
            combat_only,
            chosen_color,
            chosen_subtype,
            text,
            this,
        } => {
            h.u8(
                if matches!(kind, crate::prevention::ShieldKind::NextMatching { .. }) {
                    10
                } else {
                    11
                },
            );
            filter_hash(h, sources);
            h.boolean(combat_only);
            chosen_color.hash(h);
            chosen_subtype.hash(h);
            text.hash(h);
            h.u32(position(this));
        }
        crate::prevention::ShieldKind::NextAmountWithThen {
            remaining,
            then,
            origin_source,
            origin_version,
            text,
        } => {
            h.u8(255);
            h.u16(945);
            h.u32(remaining);
            then.hash(h);
            h.u32(position(origin_source));
            h.u8(origin_version.map_or(3, |ver| {
                moves_since(state.object_or_departed(origin_source), ver)
            }));
            text.hash(h);
        }
        crate::prevention::ShieldKind::NextWithThen {
            source,
            combat_only,
            then,
            origin_source,
            origin_version,
            text,
            chosen_subtype,
            chosen_color,
        } => {
            h.u8(255);
            h.u16(350);
            match source {
                crate::prevention::ShieldSourceFilter::Exact(chosen) => {
                    h.u8(0);
                    hash_chosen_source(h, state, &chosen, position);
                }
                crate::prevention::ShieldSourceFilter::Matching {
                    sources,
                    chosen_color: sc,
                    chosen_subtype: ss,
                    text: st,
                    this,
                } => {
                    h.u8(1);
                    filter_hash(h, sources);
                    sc.hash(h);
                    ss.hash(h);
                    st.hash(h);
                    h.u32(position(this));
                }
            }
            h.boolean(combat_only);
            then.hash(h);
            h.u32(position(origin_source));
            h.u8(origin_version.map_or(3, |ver| {
                moves_since(state.object_or_departed(origin_source), ver)
            }));
            text.hash(h);
            chosen_subtype.hash(h);
            chosen_color.hash(h);
        }
        crate::prevention::ShieldKind::AllFromWithLifeCondition {
            source,
            gain_life_sources,
        } => {
            h.u8(255);
            h.u16(351);
            hash_chosen_source(h, state, &source, position);
            filter_hash(h, gain_life_sources);
        }
        crate::prevention::ShieldKind::RedirectNextTo {
            remaining,
            to,
            to_version,
            source,
        } => {
            h.u8(255);
            h.u16(584);
            h.u8(2);
            h.u32(remaining);
            match to {
                crate::event::DamageTarget::Player(p) => {
                    h.u8(0);
                    h.u8(p.get());
                }
                crate::event::DamageTarget::Object(id) => {
                    h.u8(1);
                    h.u32(position(id));
                    h.u8(moves_since(state.object(id), to_version.unwrap_or(0)));
                }
            }
            h.boolean(source.is_some());
            if let Some(src) = source {
                hash_chosen_source(h, state, &src, position);
            }
        }
    }
}

fn hash_redirect_dest(
    h: &mut Hasher,
    state: &GameState,
    to: crate::prevention::RedirectDestination,
    position: &dyn Fn(ObjectId) -> u32,
) {
    match to {
        crate::prevention::RedirectDestination::Object(reference) => {
            h.u8(0);
            h.u32(position(reference.object));
            h.u8(moves_since(
                state.object(reference.object),
                reference.version,
            ));
        }
        crate::prevention::RedirectDestination::SourceController => h.u8(1),
    }
}

/// A chosen source as [`hash_shields`] hashes it: everything
/// `ChosenSource::deals_as` reads when the damage comes.
fn hash_chosen_source(
    h: &mut Hasher,
    state: &GameState,
    source: &crate::prevention::ChosenSource,
    position: &dyn Fn(ObjectId) -> u32,
) {
    h.u32(position(source.id));
    h.u8(moves_since(
        state.object_or_departed(source.id),
        source.version,
    ));
    h.boolean(source.was_spell);
    h.boolean(state.object(source.id).is_some_and(|current| {
        state.is_resolved_source(
            baylee_core::ids::DamageSourceRef {
                object: source.id,
                version: source.version,
            },
            baylee_core::ids::DamageSourceRef {
                object: current.id,
                version: current.version,
            },
        )
    }));
    filter_hash(h, source.filter);
    source.text.hash(h);
    h.u8(source.you.get());
    h.u32(position(source.this));
    if let Some(color) = source.chosen_color {
        h.u8(1);
        color.hash(h);
    }
    if let Some(subtype) = source.chosen_subtype {
        h.u8(2);
        subtype.hash(h);
    }
    hash_damage_source(h, state, source.id, source.version);
}

// Exact referenced identities affect future choices even when every visible
// permanent is identical. Canonical ordinal labels keep absolute generations
// and monotonically increasing choice IDs out of loop equivalence.
fn hash_source_references(h: &mut Hasher, state: &GameState, position: &dyn Fn(ObjectId) -> u32) {
    let mut rows: Vec<_> = state
        .source_memory
        .stack
        .iter()
        .filter(|(holder, _)| {
            state
                .object(holder.object)
                .is_some_and(|o| o.version == holder.version && o.zone == Zone::Stack)
        })
        .flat_map(|(holder, refs)| {
            refs.iter()
                .map(move |(slot, reference)| (position(holder.object), *slot, *reference))
        })
        .collect();
    rows.sort_unstable_by_key(|(holder, slot, _)| (*holder, *slot));
    let mut identities = Vec::new();
    h.usize(rows.len());
    for (holder, slot, reference) in rows {
        h.u32(holder);
        slot.hash(h);
        let label = identities
            .iter()
            .position(|r| *r == reference)
            .unwrap_or_else(|| {
                identities.push(reference);
                identities.len() - 1
            });
        h.usize(label);
        h.u32(position(reference.object));
        h.u8(moves_since(
            state.object(reference.object),
            reference.version,
        ));
        hash_damage_source(h, state, reference.object, reference.version);
        if let Some(source) = state.source_object(reference)
            && source.kind == ObjectKind::Spell
        {
            hash_spell_source_decisions(h, source);
        }
        if let Some(shares) = state.source_memory.divisions.get(&reference) {
            h.usize(shares.len());
            for (target, amount) in shares {
                match target {
                    baylee_core::ids::TargetRef::Object(reference) => {
                        h.u8(0);
                        h.u32(position(reference.object));
                        h.u8(moves_since(
                            state.object(reference.object),
                            reference.version,
                        ));
                    }
                    baylee_core::ids::TargetRef::Player(player) => {
                        h.u8(1);
                        h.u8(player.get());
                    }
                }
                h.u32(*amount);
            }
        } else {
            h.usize(0);
        }
    }
}

fn hash_spell_source_decisions(h: &mut Hasher, source: &crate::object::GameObject) {
    // A surviving copy trigger observes these announcement decisions
    // even after the original spell has left the stack.
    h.u32(source.x_value);
    source.kicked().hash(h);
    hash_times_kicked(h, source.times_kicked);
    if let Some(mask) = source.kicked_mask() {
        h.u8(95);
        h.u8(mask);
    }
    if source.riders.contains(&crate::object::Rider::CasualtyPaid) {
        h.u8(162);
    }
    if source.riders.contains(&crate::object::Rider::ImpendingPaid) {
        h.u8(181);
    }
    for rider in &source.riders {
        if let crate::object::Rider::GiftPromisedTo(player) = rider {
            h.u8(182);
            h.u8(player.get());
        } else if let crate::object::Rider::RepeatedModes(packed) = rider {
            h.u8(255);
            h.u16(306);
            h.u32(*packed);
        } else if matches!(rider, crate::object::Rider::OptionalCostPaid) {
            h.u8(255);
            h.u16(307);
        } else if let crate::object::Rider::ControlledSubtypeOnCast(sub) = rider {
            h.u8(255);
            h.u16(464);
            h.u16(sub.get());
        } else if let crate::object::Rider::BeheldCostPower(src, power, mv) = rider {
            h.u8(255);
            h.u16(462);
            src.hash(h);
            h.i32(*power);
            h.u32(*mv);
        } else if let crate::object::Rider::CastOriginZone(zone) = rider {
            h.u8(255);
            h.u16(468);
            h.u8(*zone as u8);
        } else if matches!(rider, crate::object::Rider::Emerged) {
            h.u8(255);
            h.u16(1101);
        }
    }
    source.replicated.hash(h);
    source.mode_index.hash(h);
    source.modes.hash(h);
    h.u8(source.face_index);
}

fn hash_damage_source(h: &mut Hasher, state: &GameState, id: ObjectId, version: u32) {
    if let Some(source) = state.damage_source(id, Some(version)) {
        h.u8(1);
        h.u8(source.controller.get());
        source.cast_history.hash(h);
        if let Some(mask) = source.kicked_mask() {
            h.u8(95);
            h.u8(mask);
        }
        hash_characteristics(h, source.characteristics());
    } else {
        h.u8(0);
    }
}

/// How far `obj` has moved on from `version`, in the steps a shield tells
/// apart: 0 is the same object, 1 the next one (the permanent a chosen spell
/// became), 2 any later one, and 3 none at all. Capped, so an object that
/// keeps moving settles, and a loop that blinks it is still a repeat.
fn hash_ability_tallies(state: &GameState, h: &mut Hasher, position: &impl Fn(ObjectId) -> u32) {
    let mut used: Vec<(u32, u8, u32, u32)> = state
        .ability_fires
        .iter()
        .filter(|((id, _), _)| {
            state.source_identity(id.object) == Some(*id) || state.is_source_referenced(*id)
        })
        .map(|((id, index), n)| {
            (
                position(id.object),
                moves_since(state.object(id.object), id.version),
                *index,
                *n,
            )
        })
        .collect();
    used.sort_unstable();
    h.usize(used.len());
    for (obj, age, index, n) in used {
        h.u32(obj);
        h.u8(age);
        h.u32(index);
        h.u32(n);
    }
    if !state.per_turn.modal_modes_this_turn.0.is_empty() {
        let mut turn_masks: Vec<(u32, u8, u32, u64)> = state
            .per_turn
            .modal_modes_this_turn
            .0
            .iter()
            .filter(|((id, _), mask)| {
                **mask != 0
                    && (state.source_identity(id.object) == Some(*id)
                        || state.is_source_referenced(*id))
            })
            .map(|((id, index), mask)| {
                (
                    position(id.object),
                    moves_since(state.object(id.object), id.version),
                    *index,
                    *mask,
                )
            })
            .collect();
        if !turn_masks.is_empty() {
            turn_masks.sort_unstable();
            h.u8(255);
            h.u16(361);
            turn_masks.hash(h);
        }
    }
    if !state.modal_modes_used.is_empty() {
        let mut perm_masks: Vec<(u32, u8, u32, u64)> = state
            .modal_modes_used
            .iter()
            .filter(|((id, _), mask)| {
                **mask != 0
                    && (state.source_identity(id.object) == Some(*id)
                        || state.is_source_referenced(*id))
            })
            .map(|((id, index), mask)| {
                (
                    position(id.object),
                    moves_since(state.object(id.object), id.version),
                    *index,
                    *mask,
                )
            })
            .collect();
        if !perm_masks.is_empty() {
            perm_masks.sort_unstable();
            h.u8(255);
            h.u16(362);
            perm_masks.hash(h);
        }
    }
}

fn hash_attack_tap_rules(h: &mut Hasher, state: &GameState, position: &impl Fn(ObjectId) -> u32) {
    if !state.effects.may_change_attack_tapping() {
        Vec::<(PlayerId, u32)>::new().hash(h);
        return;
    }
    let mut rules: Vec<_> = state
        .effects
        .iter()
        .filter_map(|effect| {
            let baylee_cards_dsl::Modifier::AttackWithoutTappingWhileSourceUntapped {
                source_version,
            } = effect.modifier
            else {
                return None;
            };
            let source = state.object(effect.source?)?;
            (source.version == source_version && source.zone == crate::zone::Zone::Battlefield)
                .then_some((effect.controller, position(source.id)))
        })
        .collect();
    rules.sort_unstable();
    rules.dedup();
    rules.hash(h);
}

// Compare obligations by their rules meaning; allocation IDs merely link the
// unique payment offer to its debt and must not conceal a repeating position.
fn hash_waiting_turn_effects(
    h: &mut Hasher,
    state: &GameState,
    position: &impl Fn(ObjectId) -> u32,
) {
    for delayed in &state.delayed {
        match delayed.action {
            crate::state::DelayedAction::TriggerAbout {
                source,
                source_version,
                effects,
                text,
                object,
                version,
                subject,
            } if delayed.when == crate::state::DelayedWhen::NextYourEndStep => {
                h.u8(2);
                delayed.controller.hash(h);
                delayed.when.hash(h);
                effects.hash(h);
                text.hash(h);
                h.u32(position(source));
                moves_since(state.object_or_departed(source), source_version).hash(h);
                h.u32(position(object));
                moves_since(state.object_or_departed(object), version).hash(h);
                subject
                    .map(|r| {
                        (
                            position(r.object),
                            moves_since(state.object_or_departed(r.object), r.version),
                        )
                    })
                    .hash(h);
            }
            crate::state::DelayedAction::DrawStepLifeLoss {
                source,
                controller,
                amount,
                ..
            } => {
                h.u8(0);
                delayed.controller.hash(h);
                controller.hash(h);
                amount.hash(h);
                h.u32(position(source.object));
                moves_since(state.object_or_departed(source.object), source.version).hash(h);
            }
            crate::state::DelayedAction::RestrictAttacksForTurn { affected, .. }
                if state.object(affected.object).is_some_and(|object| {
                    object.zone == crate::zone::Zone::Battlefield
                        && object.version == affected.version
                }) =>
            {
                h.u8(1);
                delayed.controller.hash(h);
                h.u32(position(affected.object));
            }
            crate::state::DelayedAction::FlickerformReturn {
                source,
                host,
                ref auras,
            } => {
                h.u8(255);
                h.u16(513);
                delayed.controller.hash(h);
                delayed.when.hash(h);
                h.u32(position(source.object));
                moves_since(state.object_or_departed(source.object), source.version).hash(h);
                h.u32(position(host.object));
                moves_since(state.object_or_departed(host.object), host.version).hash(h);
                auras.len().hash(h);
                for aura in auras {
                    h.u32(position(aura.object));
                    moves_since(state.object_or_departed(aura.object), aura.version).hash(h);
                }
            }
            crate::state::DelayedAction::RulesForTurn { source, during } => {
                h.u8(255);
                h.u16(1301);
                delayed.controller.hash(h);
                delayed.when.hash(h);
                h.u32(position(source.object));
                moves_since(state.object_or_departed(source.object), source.version).hash(h);
                during.hash(h);
            }
            _ => {}
        }
    }
    h.u8(255);
}

/// The planes as part of the rules-visible situation: which one is face up,
/// under whom, what the next roll costs and what a planeswalk turns up next.
/// Nothing without the mode.
fn hash_planar(h: &mut Hasher, state: &GameState, position: &impl Fn(ObjectId) -> u32) {
    let Some(planar) = &state.planar else {
        return;
    };
    h.u8(255);
    h.u16(1384);
    planar.deck.hash(h);
    h.u32(planar.face_up.map_or(u32::MAX, position));
    planar.controller.hash(h);
    planar.rolls.hash(h);
}

fn hash_granted_actions(h: &mut Hasher, state: &GameState, position: &impl Fn(ObjectId) -> u32) {
    state.granted_actions.len().hash(h);
    for grant in &state.granted_actions {
        h.u8(grant.player.get());
        grant.offer.cost.hash(h);
        grant.offer.timing.hash(h);
        grant.offer.ability.hash(h);
        // Source/recipient versions are rules identities, not UI labels.
        h.u32(position(grant.offer.source.object));
        h.u32(grant.offer.source.version);
        match grant.offer.effect {
            crate::choice::GrantedActionKind::CancelDelayedLifeLoss { amount } => {
                h.u8(2);
                amount.hash(h);
            }
            crate::choice::GrantedActionKind::AddMana { color, amount } => {
                h.u8(0);
                color.hash(h);
                amount.hash(h);
            }
            crate::choice::GrantedActionKind::PreventNextDamage { target, amount } => {
                h.u8(1);
                amount.hash(h);
                match target {
                    baylee_core::ids::TargetRef::Player(player) => {
                        h.u8(0);
                        h.u8(player.get());
                    }
                    baylee_core::ids::TargetRef::Object(reference) => {
                        h.u8(1);
                        h.u32(position(reference.object));
                        h.u32(reference.version);
                    }
                }
            }
            crate::choice::GrantedActionKind::EndContinuousEffects { target } => {
                h.u8(255);
                h.u16(535);
                h.u32(position(target.object));
                h.u32(target.version);
            }
            // Never stored: the roll is offered on the spot. Its tag keeps
            // the two apart should it ever be.
            crate::choice::GrantedActionKind::RollPlanarDie => {
                h.u8(255);
                h.u16(1385);
            }
            crate::choice::GrantedActionKind::RevealTraitor { choice, counter } => {
                h.u8(255);
                h.u16(1402);
                choice.hash(h);
                counter.hash(h);
            }
            crate::choice::GrantedActionKind::ForcedTraitor { choice, counter } => {
                h.u8(255);
                h.u16(1403);
                choice.hash(h);
                counter.hash(h);
            }
        }
    }
    hash_endable_effect_groups(h, state, position);
}

fn hash_endable_effect_groups(
    h: &mut Hasher,
    state: &GameState,
    position: &impl Fn(ObjectId) -> u32,
) {
    if state.endable_effect_groups.is_empty() {
        return;
    }
    h.u8(255);
    h.u16(536);
    let mut groups: Vec<_> = state
        .endable_effect_groups
        .iter()
        .map(|group| {
            let live_effects: Vec<usize> = group
                .effects
                .iter()
                .filter_map(|&eid| state.effects.as_slice().iter().position(|fx| fx.id == eid))
                .collect();
            (
                position(group.target.object),
                moves_since(state.object(group.target.object), group.target.version),
                live_effects,
            )
        })
        .collect();
    groups.sort_unstable();
    groups.hash(h);
}

fn moves_since(obj: Option<&GameObject>, version: u32) -> u8 {
    match obj.map(|o| o.version.wrapping_sub(version)) {
        Some(0) => 0,
        Some(1) => 1,
        Some(_) => 2,
        None => 3,
    }
}

/// Hashes a defender. `locate` maps an object to whatever identity the
/// caller's hash is built on — the arena slot for the snapshot, a
/// canonical position for the loop signature.
///
/// The discriminant is hashed first so that a planeswalker in slot 3 and
/// the player with id 3 cannot collide.
fn hash_defender(h: &mut Hasher, defender: Defender, locate: impl Fn(ObjectId) -> u32) {
    match defender {
        Defender::Player(p) => {
            h.u8(0);
            h.u32(u32::from(p.get()));
        }
        Defender::Planeswalker(id) => {
            h.u8(1);
            h.u32(locate(id));
        }
        Defender::Battle(id) => {
            h.u8(2);
            h.u32(locate(id));
        }
    }
}

/// The cards exiled for the price, which the ability may name.
fn exiled_situation(
    h: &mut Hasher,
    state: &GameState,
    paid: &crate::object::PaidRecord,
    position: &impl Fn(ObjectId) -> u32,
) {
    if paid.exiled.is_empty() {
        return;
    }
    // Lane statics.
    h.u16(989);
    h.usize(paid.exiled.len());
    for card in &paid.exiled {
        h.u32(position(card.object));
        hash_damage_source(h, state, card.object, card.version);
    }
}

/// Hashes one object as a *situation*: everything a player could observe
/// about it, with object references reduced to canonical positions.
///
/// The identity fields `hash_object` includes — slot, generation — are
/// exactly what has to be left out here; see
/// [`GameState::loop_signature`].
fn hash_object_situation(
    h: &mut Hasher,
    obj: &GameObject,
    state: &GameState,
    position: &impl Fn(ObjectId) -> u32,
) {
    h.u8(1);
    h.u8(obj.owner.get());
    h.u8(obj.controller.get());
    // Two boards that look identical but differ in who gets the permanent
    // back when a control effect ends are different situations.
    h.u8(obj.base_controller.get());
    h.u8(obj.zone as u8);
    h.u8(obj.zone_owner.map_or(255, PlayerId::get));
    h.u8(obj.kind as u8);
    h.u8(obj.face_index);
    obj.cast_history.hash(h);
    obj.physical_rules.hash(h);
    obj.deck_choices.hash(h);
    hash_copy_decisions(h, obj);
    h.u8(obj.doors.bits());
    h.u8(obj.chosen_opponent_for_rules().map_or(255, PlayerId::get));
    h.boolean(obj.prototyped);
    match &obj.card {
        Some(c) => {
            h.u8(1);
            h.u32(c.index.get());
        }
        None => h.u8(0),
    }
    let b = &obj.base;
    h.u32(b.name.get());
    hash_mana_cost(h, &b.mana_cost);
    h.u8(b.colors.bits());
    h.u16(b.types.bits());
    h.u8(b.supertypes.bits());
    for word in b.subtypes.words() {
        h.u64(*word);
    }
    h.u128(b.keywords.bits());
    h.option_u32(b.power.map(|v| v as u32));
    h.option_u32(b.toughness.map(|v| v as u32));
    h.option_u32(b.loyalty.map(u32::from));
    h.option_u32(b.defense.map(u32::from));
    let counters: Vec<_> = obj.counters.iter().collect();
    h.usize(counters.len());
    for (kind, n) in counters {
        hash_counter(h, kind);
        h.u16(n);
    }
    h.u16(obj.damage);
    // Status and the deathtouch mark share one word; bit 8 is out of the
    // status byte, so packing them cannot collide.
    h.u16(u16::from(obj.status.bits()) | (u16::from(obj.deathtouched) << 8));
    // Its own byte rather than a third thing packed into the word above:
    // a shield is a count and not a flag, so there is no width to argue
    // about, and two boards that differ only in how many destructions a
    // creature will survive are different situations.
    h.u8(obj.regeneration_shields);
    h.option_u32(obj.source_power_lki.map(|p| p as u32));
    hash_rider_situation(h, obj, state, position);
    // What was paid is part of what the spell will do: Neoform after a
    // two-drop and after a five-drop are two different futures.
    let sacrificed = obj.paid.as_ref().and_then(|p| p.sacrificed_lki);
    h.option_u32(sacrificed.map(|s| s.mana_value));
    h.u32(sacrificed.map_or(0, |s| s.power as u32));
    h.u32(sacrificed.map_or(0, |s| s.toughness as u32));
    h.u32(obj.paid.as_ref().map_or(0, |p| p.mana_spent));
    h.u8(obj.paid.as_ref().map_or(0, |p| p.colors_spent.bits()));
    for amount in obj.paid.as_ref().map_or([0; 6], |p| p.mana_types_spent) {
        h.u32(amount);
    }
    for amount in obj
        .paid
        .as_ref()
        .map_or([0; 6], |p| p.mana_types_spent_on_x)
    {
        h.u32(amount);
    }
    h.boolean(obj.paid.is_some());
    if let Some(paid) = &obj.paid {
        h.usize(paid.discarded.len());
        for reference in &paid.discarded {
            h.u32(position(reference.object));
            hash_damage_source(h, state, reference.object, reference.version);
        }
        mana::pool(h, state, &paid.mana_paid, position);
        mana::riders(h, state, paid, position);
        paid.fixed_mana_cost.hash(h);
        paid.mana_spending.hash(h);
        exiled_situation(h, state, paid, position);
        // Lane mixed2.
        if let Some(helper) = paid.helped_by {
            h.u16(690);
            h.u8(helper.get());
        }
    }
    // And which creature station tapped: its power is what the counters
    // will be.
    let followed = obj.paid.as_ref().and_then(|p| p.source_after_cost);
    h.option_u32(followed.map(|r| position(r.object)));
    if let Some(r) = followed {
        hash_damage_source(h, state, r.object, r.version);
    }
    let sacrificed = obj.paid.as_ref().and_then(|p| p.sacrificed);
    h.option_u32(sacrificed.map(|(id, _)| position(id)));
    if let Some((id, version)) = sacrificed {
        hash_damage_source(h, state, id, version);
    }
    let tapped = obj.paid.as_ref().and_then(|p| p.tapped);
    h.option_u32(tapped.map(|(id, _)| position(id)));
    h.option_u32(tapped.map(|(_, version)| version));
    h.option_u32(obj.attached_to.map(position));
    hash_target_situation(h, obj, position);
    hash_ability_situation(h, obj, position);
}

fn hash_target_situation(h: &mut Hasher, obj: &GameObject, position: &impl Fn(ObjectId) -> u32) {
    h.usize(obj.targets.len());
    for t in &obj.targets {
        h.u32(position(*t));
    }
    obj.second_target_players().hash(h);
    h.usize(obj.second_targets().len());
    for t in obj.second_targets() {
        h.u32(position(*t));
    }
    if !obj.extra_target_instances().is_empty() {
        h.usize(obj.extra_target_instances().len());
        for inst in obj.extra_target_instances() {
            inst.players.hash(h);
            h.usize(inst.targets.len());
            for t in &inst.targets {
                h.u32(position(*t));
            }
        }
    }
}

fn hash_ability_situation(h: &mut Hasher, obj: &GameObject, position: &impl Fn(ObjectId) -> u32) {
    match &obj.ability {
        Some(loc) => {
            h.u8(1);
            h.option_u32(loc.card.map(baylee_core::ids::CardIndex::get));
            h.u32(loc.index);
            h.u32(position(loc.source));
        }
        None => h.u8(0),
    }
}

fn hash_copy_decisions(h: &mut Hasher, obj: &GameObject) {
    // Copies of spells retain announcement decisions, and temporary copies
    // can restore a different rules bundle on otherwise identical boards.
    obj.x_value.hash(h);
    obj.kicked().hash(h);
    hash_times_kicked(h, obj.times_kicked);
    if let Some(mask) = obj.kicked_mask() {
        h.u8(95);
        h.u8(mask);
    }
    obj.replicated.hash(h);
    obj.alt_cast.hash(h);
    obj.mode_index.hash(h);
    obj.modes.hash(h);
    obj.chosen_player.hash(h);
    obj.target_players.hash(h);
    obj.own_abilities.hash(h);
    obj.own_origin.hash(h);
    obj.own_abilities_until_eot.hash(h);
}

/// A spell's kick count, written only where there is one: a game record
/// already written carries hashes of objects with no such field, and it must
/// go on replaying exactly (`gamehost::record`).
fn hash_times_kicked(h: &mut Hasher, times_kicked: u8) {
    if times_kicked != 0 {
        times_kicked.hash(h);
    }
}

/// Hash identity-sensitive riders by whether their remembered incarnation
/// still exists, rather than by the counter value of its version.
fn hash_rider_situation(
    h: &mut Hasher,
    obj: &GameObject,
    state: &GameState,
    position: &impl Fn(ObjectId) -> u32,
) {
    let departure = obj.riders.iter().find_map(|r| match r {
        crate::object::Rider::EventDeparture(p, t) => Some((*p, *t)),
        _ => None,
    });
    departure.hash(h);
    for rider in &obj.riders {
        match rider {
            crate::object::Rider::AbilitySourceVersion(version) => {
                h.u8(21);
                h.boolean(
                    obj.ability
                        .and_then(|a| state.object(a.source))
                        .is_some_and(|source| source.version == *version),
                );
                if let Some(ability) = obj.ability {
                    hash_damage_source(h, state, ability.source, *version);
                }
            }
            crate::object::Rider::GrantedSource(reference) => {
                h.u8(94);
                h.u32(position(reference.object));
                hash_damage_source(h, state, reference.object, reference.version);
            }
            crate::object::Rider::DelvedCard(reference) => {
                hash_delved_card(h, state, *reference, position);
            }
            crate::object::Rider::EventManaValue(value) => {
                h.u8(76);
                value.hash(h);
            }
            crate::object::Rider::ReanimatedCreature {
                creature,
                acquisition,
            } => {
                if state.object(creature.object).is_some_and(|object| {
                    object.version == creature.version
                        && object.zone == crate::zone::Zone::Battlefield
                }) {
                    h.u8(77);
                    acquisition.hash(h);
                    h.u32(position(creature.object));
                }
            }
            crate::object::Rider::EventAbility(reference) => {
                h.u8(75);
                hash_live_stack_reference(h, state, *reference);
            }
            crate::object::Rider::EventFoundObject(reference) => {
                hash_event_found_object(h, state, *reference, position);
            }
            crate::object::Rider::EventObjectIdentity(version, power) => {
                h.u8(22);
                let still_here = obj
                    .event_object
                    .and_then(|id| state.object(id))
                    .is_some_and(|event| event.version == *version);
                h.boolean(still_here);
                if !still_here {
                    h.u16(*power as u16);
                }
                if let Some(id) = obj.event_object {
                    hash_damage_source(h, state, id, *version);
                }
            }
            crate::object::Rider::SourceAttachmentLki(id) => {
                h.u8(23);
                h.u32(position(*id));
                h.boolean(state.object(*id).is_some_and(|o| {
                    obj.riders
                        .contains(&crate::object::Rider::SourceAttachmentVersion(o.version))
                }));
            }
            crate::object::Rider::AttachmentHostLeft => h.u8(24),
            crate::object::Rider::PairedWith(partner, _) => {
                h.u8(151);
                h.u32(position(*partner));
            }
            crate::object::Rider::EventAmount(amount) => {
                h.u8(26);
                h.u32(*amount);
            }
            crate::object::Rider::ActivationManaNote {
                acquisition,
                mana_types,
                last_exile,
            } => {
                h.u8(92);
                (acquisition, mana_types).hash(h);
                h.boolean(last_exile.is_some());
                if let Some(exile) = last_exile {
                    h.u32(position(exile.object));
                    h.u8(moves_since(state.object(exile.object), exile.version));
                    hash_damage_source(h, state, exile.object, exile.version);
                }
            }
            _ => hash_acquired_rider(h, rider),
        }
    }
}

fn hash_delved_card(
    h: &mut Hasher,
    state: &GameState,
    reference: baylee_core::ids::DamageSourceRef,
    position: &impl Fn(ObjectId) -> u32,
) {
    h.u8(255);
    h.u16(517);
    h.u32(position(reference.object));
    hash_damage_source(h, state, reference.object, reference.version);
}

fn hash_event_found_object(
    h: &mut Hasher,
    state: &GameState,
    reference: baylee_core::ids::DamageSourceRef,
    position: &impl Fn(ObjectId) -> u32,
) {
    h.u8(255);
    h.u16(317);
    h.u32(position(reference.object));
    h.u8(moves_since(
        state.object(reference.object),
        reference.version,
    ));
}

fn hash_acquired_rider(h: &mut Hasher, rider: &crate::object::Rider) {
    match rider {
        crate::object::Rider::ChosenName {
            acquisition,
            printed,
            name,
        } => {
            67u8.hash(h);
            (acquisition, printed, name).hash(h);
        }
        crate::object::Rider::LinkedExile {
            source,
            acquisition,
        } => {
            69u8.hash(h);
            (source, acquisition).hash(h);
        }
        crate::object::Rider::ExileVisibility {
            seen,
            follow_source,
        } => {
            70u8.hash(h);
            (seen, follow_source).hash(h);
        }
        crate::object::Rider::HideawayHost(version) => {
            71u8.hash(h);
            version.hash(h);
        }
        crate::object::Rider::RulesAcquisition(acquisition) => {
            68u8.hash(h);
            acquisition.hash(h);
        }
        crate::object::Rider::ChosenNumber {
            acquisition,
            number,
        } => {
            66u8.hash(h);
            (acquisition, number).hash(h);
        }
        crate::object::Rider::EntryTappingApplied => 74u8.hash(h),
        crate::object::Rider::EntryCopyApplied => 65u8.hash(h),
        crate::object::Rider::EntrySacrifices(count) => {
            64u8.hash(h);
            count.hash(h);
        }
        crate::object::Rider::SecondChosenSubtype(subtype) => {
            h.u8(90);
            subtype.hash(h);
        }
        crate::object::Rider::ChosenCardType(card_type) => {
            h.u8(91);
            card_type.hash(h);
        }
        crate::object::Rider::ExhaustedAbility(index) => {
            h.u8(63);
            index.hash(h);
        }
        crate::object::Rider::GrantedActivated => h.u8(62),
        crate::object::Rider::AbilityCopy => h.u8(80),
        crate::object::Rider::MiracleTrigger => {
            h.u8(255);
            h.u16(606);
        }
        crate::object::Rider::CounterJustPut(kind, n) => {
            h.u8(255);
            h.u16(1028);
            kind.hash(h);
            h.u16(*n);
        }
        crate::object::Rider::BattleProtector(player) => {
            h.u8(79);
            player.hash(h);
        }
        crate::object::Rider::SyntheticCondition(condition) => {
            h.u8(96);
            condition.hash(h);
        }
        _ => hash_expansion_acquired_rider(h, rider),
    }
}

fn hash_expansion_acquired_rider(h: &mut Hasher, rider: &crate::object::Rider) {
    match rider {
        crate::object::Rider::Bestowed => h.u8(101),
        crate::object::Rider::MustAttackPlayerThisTurn(player) => {
            h.u8(102);
            player.hash(h);
        }
        crate::object::Rider::MustAttackPlayerThisCombat(player) => {
            h.u8(255);
            h.u16(461);
            player.hash(h);
        }
        crate::object::Rider::CastOriginZone(zone) => {
            h.u8(255);
            h.u16(468);
            h.u8(*zone as u8);
        }
        crate::object::Rider::SuspendHaste(player) => {
            h.u8(103);
            player.hash(h);
        }
        crate::object::Rider::Blitzed => h.u8(104),
        crate::object::Rider::Bargained => h.u8(105),
        crate::object::Rider::AttachedToPlayer(player) => {
            h.u8(121);
            player.hash(h);
        }
        crate::object::Rider::SourceAttachmentPlayerLki(player) => {
            h.u8(122);
            player.hash(h);
        }
        crate::object::Rider::BattleProtector(player) => {
            h.u8(79);
            player.hash(h);
        }
        crate::object::Rider::SyntheticCondition(condition) => {
            h.u8(96);
            condition.hash(h);
        }
        _ => hash_cast_keyword_rider(h, rider),
    }
}

#[allow(clippy::too_many_lines)] // one arm per cast/trigger rider
fn hash_cast_keyword_rider(h: &mut Hasher, rider: &crate::object::Rider) {
    match rider {
        crate::object::Rider::SquadPaid(n) => {
            h.u8(131);
            h.u8(*n);
        }
        crate::object::Rider::OffspringPaid => h.u8(132),
        crate::object::Rider::Fused => h.u8(133),
        crate::object::Rider::Manifested => h.u8(134),
        crate::object::Rider::Plotted => h.u8(5),
        crate::object::Rider::PlottedOnTurn(turn) => {
            h.u8(161);
            turn.hash(h);
        }
        crate::object::Rider::CasualtyPaid => h.u8(162),
        crate::object::Rider::Renowned => h.u8(171),
        crate::object::Rider::ImpendingPaid => h.u8(181),
        crate::object::Rider::GiftPromisedTo(player) => {
            h.u8(182);
            player.hash(h);
        }
        crate::object::Rider::AbilitySourceFace(face) => {
            h.u8(191);
            h.u8(*face);
        }
        crate::object::Rider::CraftMaterial(mat) => {
            h.u8(192);
            mat.hash(h);
        }
        crate::object::Rider::WarpedSpell => h.u8(201),
        crate::object::Rider::WarpedInExile(turn) => {
            h.u8(202);
            turn.hash(h);
        }
        crate::object::Rider::SnowManaSpent(count) => {
            h.u8(203);
            count.hash(h);
        }
        crate::object::Rider::TreasureManaSpent(count) => {
            h.u8(255);
            h.u16(551);
            count.hash(h);
        }
        crate::object::Rider::SecondChosenPlayer(p) => {
            h.u8(255);
            h.u16(551);
            h.u8(2);
            h.u8(p.get());
        }
        crate::object::Rider::SecretChosenPlayer { player, revealed } => {
            h.u8(255);
            h.u16(551);
            h.u8(3);
            h.u8(player.get());
            revealed.hash(h);
        }
        crate::object::Rider::SecretChosenNumber { number, revealed } => {
            h.u8(255);
            h.u16(551);
            h.u8(4);
            h.u8(*number);
            revealed.hash(h);
        }
        crate::object::Rider::UsedChosenNumbers(mask) => {
            h.u8(255);
            h.u16(551);
            h.u8(5);
            h.u32(*mask);
        }
        crate::object::Rider::Monstrous => h.u8(211),
        crate::object::Rider::ClassLevel(level) => {
            h.u8(255);
            h.u16(267);
            h.u8(*level);
        }
        crate::object::Rider::Suspected => h.u8(212),
        crate::object::Rider::Harnessed => {
            h.u8(255);
            h.u16(824);
        }
        crate::object::Rider::Solved => {
            h.u8(255);
            h.u16(610);
        }
        crate::object::Rider::RiotHaste => h.u8(213),
        crate::object::Rider::RevealedFromOpeningHand => h.u8(241),
        crate::object::Rider::Sneaked => h.u8(251),
        crate::object::Rider::Spliced { card, face } => {
            h.u8(255);
            h.u16(261);
            card.hash(h);
            h.u8(*face);
        }
        crate::object::Rider::Awakened(count) => {
            h.u8(255);
            h.u16(262);
            h.u16(*count);
        }
        crate::object::Rider::ConspirePaid(count) => {
            h.u8(255);
            h.u16(263);
            h.u8(*count);
        }
        crate::object::Rider::CipherEncodedOn { host, version } => {
            h.u8(255);
            h.u16(264);
            host.hash(h);
            version.hash(h);
        }
        crate::object::Rider::Haunting(creature) => {
            h.u8(255);
            h.u16(981);
            creature.hash(h);
        }
        crate::object::Rider::CompleatedWithLife(symbols) => {
            h.u8(255);
            h.u16(986);
            h.u8(*symbols);
        }
        crate::object::Rider::Paradigm(card, face) => {
            h.u8(255);
            h.u16(988);
            h.u32(card.index.get());
            h.u8(*face);
        }
        crate::object::Rider::ChampionedBy { host, version } => {
            h.u8(255);
            h.u16(265);
            host.hash(h);
            version.hash(h);
        }
        crate::object::Rider::TributePaid => {
            h.u8(255);
            h.u16(266);
        }
        crate::object::Rider::RepeatedModes(packed) => {
            h.u8(255);
            h.u16(306);
            h.u32(*packed);
        }
        crate::object::Rider::OptionalCostPaid => {
            h.u8(255);
            h.u16(307);
        }
        crate::object::Rider::CastUsingTeamwork => {
            h.u8(255);
            h.u16(626);
        }
        crate::object::Rider::OncePerPermanentUsedMask { word, mask } => {
            h.u8(255);
            h.u16(363);
            h.u16(*word);
            h.u64(*mask);
        }
        crate::object::Rider::ManaTypesSpent(types) => {
            h.u8(255);
            h.u16(438);
            types.hash(h);
        }
        crate::object::Rider::ConvokedCount(count) => {
            h.u8(255);
            h.u16(439);
            h.u16(*count);
        }
        crate::object::Rider::EventManaSpent(spent) => {
            h.u8(255);
            h.u16(440);
            h.u32(*spent);
        }
        crate::object::Rider::SpellCostExile(exiled) => {
            h.u8(255);
            h.u16(460);
            exiled.hash(h);
        }
        crate::object::Rider::ControlledSubtypeOnCast(sub) => {
            h.u8(255);
            h.u16(464);
            h.u16(sub.get());
        }
        crate::object::Rider::BeheldCostPower(src, power, mv) => {
            h.u8(255);
            h.u16(462);
            src.hash(h);
            h.i32(*power);
            h.u32(*mv);
        }
        crate::object::Rider::EncoreAbility => {
            h.u8(255);
            h.u16(463);
        }
        crate::object::Rider::CastOriginZone(zone) => {
            h.u8(255);
            h.u16(468);
            h.u8(*zone as u8);
        }
        crate::object::Rider::MayhemPaid => {
            h.u8(255);
            h.u16(475);
        }
        // --- lane hand (22.12.2026) ---
        crate::object::Rider::Emerged => {
            h.u8(255);
            h.u16(1101);
        }
        crate::object::Rider::HasDealtDamage => {
            h.u8(255);
            h.u16(1103);
        }
        crate::object::Rider::UnearthAbility => {
            h.u8(255);
            h.u16(490);
        }
        crate::object::Rider::GrantedForetellReduce(reduce) => {
            h.u8(255);
            h.u16(567);
            h.u32(*reduce);
        }
        crate::object::Rider::GrantedMadness => {
            h.u8(255);
            h.u16(568);
        }
        crate::object::Rider::ExiledBy(player) => {
            h.u8(255);
            h.u16(569);
            h.u8(player.get());
        }
        crate::object::Rider::EvokedGrant => {
            h.u8(255);
            h.u16(570);
        }
        crate::object::Rider::GrantDeathExileAndGainLife(life) => {
            h.u8(255);
            h.u16(571);
            h.u32(*life);
        }
        crate::object::Rider::GrantLeaveExileReplacement => {
            h.u8(255);
            h.u16(572);
        }
        crate::object::Rider::TurnedFaceDown => {
            h.u8(255);
            h.u16(525);
        }
        _ => {}
    }
}

fn hash_live_stack_reference(
    h: &mut Hasher,
    state: &GameState,
    reference: baylee_core::ids::DamageSourceRef,
) {
    let live = state.object(reference.object).is_some_and(|object| {
        object.version == reference.version && object.zone == crate::zone::Zone::Stack
    });
    h.boolean(live);
    if live {
        hash_damage_source(h, state, reference.object, reference.version);
    }
}

/// Hashes a map's entries without depending on the order it iterates in.
///
/// `digest` hashes one entry on its own and the digests are summed, so any
/// iteration order gives one total and nothing is allocated. Sorting the
/// entries first would put a `Vec` on every call, and the harness takes
/// this hash after every action (#213).
fn hash_unordered<T>(
    h: &mut Hasher,
    entries: impl ExactSizeIterator<Item = T>,
    digest: impl Fn(T) -> u64,
) {
    h.usize(entries.len());
    let sum = entries.fold(0u64, |sum, entry| sum.wrapping_add(digest(entry)));
    h.u64(sum);
}

/// What the snapshot hash takes an entry of `restriction_info` as
/// ([`crate::mana_provenance::ManaProvenance::digest`]).
pub(crate) fn provenance_digest(
    id: u32,
    provenance: &crate::mana_provenance::ManaProvenance,
    rules_revision: u16,
) -> u64 {
    let mut one = Hasher::new();
    id.hash(&mut one);
    provenance.context.hash(&mut one);
    provenance.source_version.hash(&mut one);
    provenance.controller.hash(&mut one);
    provenance.timestamp.hash(&mut one);
    provenance.chosen_subtype.hash(&mut one);
    provenance.source_watermark.hash(&mut one);
    // Decides which spell this mana pays for, and writes nothing for the mana
    // of every other restriction.
    if let Some(exile) = provenance.last_linked_exile {
        exile.hash(&mut one);
    }
    let restriction = provenance.restriction;
    filter_hash(&mut one, restriction.filter);
    restriction.ability_filter.hash(&mut one);
    restriction.uses.hash(&mut one);
    restriction.rider.hash(&mut one);
    restriction.restricts.hash(&mut one);
    restriction.until_end_of_turn.hash(&mut one);
    if provenance.from_treasure {
        255_u8.hash(&mut one);
        556_u16.hash(&mut one);
        true.hash(&mut one);
    }
    // COMPAT(rules_revision 3): below it the creature that made the mana is
    // left out, so the mana of every record from before keeps its hash. The
    // fact is kept at every revision and read the same; a game below 3 only
    // hashes without it.
    if provenance.from_creature && rules_revision >= 3 {
        254_u8.hash(&mut one);
        557_u16.hash(&mut one);
        true.hash(&mut one);
    }
    one.finish()
}

/// Hashes an ability list by what names it, which is never its address.
///
/// A printed list is named by its face: [`AbilityList`] carries the two
/// together, and every place that builds one takes both from the same face,
/// so the face stands for the list. A token's or an emblem's has no face,
/// and there the list's content is hashed, because an address is no name:
/// it differs between builds, and the compiler merges identical lists into
/// one ([`PrintedFace`]).
///
/// [`AbilityList`]: crate::object::AbilityList
fn hash_ability_list(
    h: &mut Hasher,
    abilities: impl Into<crate::copiable_abilities::AbilityDefs>,
    printed: Option<PrintedFace>,
) {
    printed.hash(h);
    abilities.into().hash(h);
}

fn hash_effects(h: &mut Hasher, table: &crate::effects::EffectTable) {
    let (effects, parked, next_id, generation) = table.hashed_parts();
    table.grants.hash(h);
    next_id.hash(h);
    generation.hash(h);
    h.usize(effects.len());
    for fx in effects {
        hash_effect(h, fx);
    }
    // The statics parked while their sources are phased out. Nothing is
    // written while nothing is parked, so a game without phasing hashes as
    // it did before the table could park; the length above already moves
    // when an effect is parked.
    if !parked.is_empty() {
        h.usize(parked.len());
        for fx in parked {
            hash_effect(h, fx);
        }
    }
    // Written only while grants share their uses.
    if !table.shared_uses().is_empty() {
        h.u16(864);
        table.shared_uses().hash(h);
    }
}

fn hash_effect(h: &mut Hasher, fx: &crate::effects::ContinuousEffect) {
    let crate::effects::ContinuousEffect {
        id,
        source,
        controller,
        origin,
        layer,
        timestamp,
        duration,
        filter,
        modifier,
    } = fx;
    id.hash(h);
    source.hash(h);
    controller.hash(h);
    origin.hash(h);
    layer.hash(h);
    timestamp.hash(h);
    duration.hash(h);
    match filter {
        crate::effects::EffectFilter::Dsl(filter) => {
            h.u8(0);
            filter_hash(h, filter);
        }
        crate::effects::EffectFilter::ObjectIs(id, version) => {
            h.u8(1);
            id.hash(h);
            version.hash(h);
        }
        crate::effects::EffectFilter::DslAbout(filter, id, version) => {
            h.u8(2);
            filter_hash(h, filter);
            id.hash(h);
            version.hash(h);
        }
        crate::effects::EffectFilter::DslControlledBy(filter, seats) => {
            h.u8(3);
            filter_hash(h, filter);
            seats.hash(h);
        }
        crate::effects::EffectFilter::DslWithSubtype(filter, subtype, seats) => {
            h.u8(4);
            filter_hash(h, filter);
            subtype.hash(h);
            seats.hash(h);
        }
    }
    hash_modifier(h, modifier);
}

fn hash_player(h: &mut Hasher, player: &Player) {
    let Player {
        id,
        life,
        // Preset-constant, like team: it cannot distinguish two game states.
        starting_life: _,
        starting_deck: _,
        poison,
        energy,
        speed,
        rad,
        experience,
        named_counters,
        enduring_story,
        citys_blessing,
        mana_pool,
        hand_modifier,
        lands_played_this_turn,
        turn_start_timestamp,
        turns_started,
        turns_to_skip,
        combats_to_skip,
        last_turn_attackers,
        last_combat_attacked: _,
        blocked_since_upkeep,
        blocked_before_upkeep,
        // Read off the turn clock as an upkeep begins, so they follow from
        // the inputs that clock already covers and tell no two states of one
        // game apart. Left out for what they would cost: every hash of every
        // written record, games with no echo in them included.
        upkeep_began: _,
        last_upkeep_began: _,
        last_turn_acted,
        tried_empty_draw,
        commander_damage,
        loss,
        // Preset-constant, so it tells no two states of one game apart
        // (`docs/engine-internals.md`).
        team: _,
        dungeon,
        dungeon_room,
        dungeons_completed,
        ring_temptations,
        ring_bearer,
    } = player;
    id.hash(h);
    life.hash(h);
    poison.hash(h);
    energy.hash(h);
    speed.hash(h);
    rad.hash(h);
    if *experience != 0 {
        h.u16(944);
        experience.hash(h);
    }
    if !named_counters.is_empty() {
        h.u16(1029);
        named_counters.hash(h);
    }
    enduring_story.hash(h);
    citys_blessing.hash(h);
    mana_pool.hash(h);
    hand_modifier.hash(h);
    lands_played_this_turn.hash(h);
    turn_start_timestamp.hash(h);
    turns_started.hash(h);
    turns_to_skip.hash(h);
    combats_to_skip.hash(h);
    last_turn_attackers.hash(h);
    if !blocked_since_upkeep.is_empty() || !blocked_before_upkeep.is_empty() {
        0x7570_6b65_u32.hash(h);
        blocked_since_upkeep.hash(h);
        blocked_before_upkeep.hash(h);
    }
    last_turn_acted.hash(h);
    if *dungeon_room != 0 || *dungeons_completed != 0 {
        dungeon.hash(h);
        dungeon_room.hash(h);
        dungeons_completed.hash(h);
    }
    if *ring_temptations != 0 {
        0x7269_6e67_u32.hash(h);
        ring_temptations.hash(h);
    }
    if let Some(bearer) = ring_bearer {
        0x7262_7272_u32.hash(h);
        bearer.hash(h);
    }
    tried_empty_draw.hash(h);
    // Commander damage (CR 903.10a), which no life total records: two
    // seats on the same life with twelve and twenty points from the same
    // commander are one attack apart from different games.
    commander_damage.hash(h);
    // Why, and not only whether: two engines that eliminated the same seat
    // by different state-based actions ran different rules, and once that
    // seat's objects have left the game the reason is the only trace of
    // which one fired.
    h.u8(loss_byte(*loss));
}

/// Canonical characteristics hash for a held resolution's target snapshot.
pub(crate) fn characteristics_fingerprint(characteristics: &Characteristics) -> u64 {
    let mut hash = Hasher::new();
    hash_characteristics(&mut hash, characteristics);
    hash.finish()
}

fn hash_characteristics(h: &mut Hasher, characteristics: &Characteristics) {
    let Characteristics {
        name,
        mana_cost,
        colors,
        types,
        supertypes,
        subtypes,
        keywords,
        power,
        toughness,
        loyalty,
        defense,
        color_identity,
        produced_colors,
        produced_colorless,
        produced_chosen,
        has_mana_ability,
        rules_text_lost,
        abilities_lost,
        front_mana_value,
        x_on_stack,
        base_pt,
    } = characteristics;
    name.hash(h);
    hash_mana_cost(h, mana_cost);
    colors.hash(h);
    types.hash(h);
    supertypes.hash(h);
    // `[u64; N]`'s own `Hash`, word by word: its length, then each word's
    // native bytes, as fixed-size writes instead of one of runtime length.
    h.words(subtypes.words());
    keywords.hash(h);
    power.hash(h);
    toughness.hash(h);
    loyalty.hash(h);
    defense.hash(h);
    color_identity.hash(h);
    produced_colors.hash(h);
    produced_colorless.hash(h);
    produced_chosen.hash(h);
    has_mana_ability.hash(h);
    rules_text_lost.hash(h);
    abilities_lost.hash(h);
    front_mana_value.hash(h);
    x_on_stack.hash(h);
    // Only where layers 7c and 7d moved them and a card asks.
    if let Some(base) = base_pt {
        (680_u16, base).hash(h);
    }
}

/// What [`GameState::snapshot_hash`] last digested of each arena chunk: the
/// chunk's key and the digest of the bytes its slots make.
///
/// The hash takes the arena in as one digest per chunk rather than as the
/// slots' bytes, so that a chunk nobody wrote costs eight bytes and not a
/// few hundred. A game is hashed after every input its record keeps, and
/// between two inputs most chunks are not written at all. A chunk whose key
/// still matches has the same slots ([`crate::arena::ChunkKey`] says why),
/// and its slots' bytes depend on nothing else, so its digest is fed again
/// instead of made again. The stream is the one digesting every chunk would
/// make; `the_remembered_hash_is_the_written_hash` holds the two together
/// over whole games.
///
/// A clone starts with an empty memo: a decision checkpoint is a clone, and
/// a memo's keys would hold its chunks shared for nothing.
///
/// The retained damage sources are remembered the same way, each by its
/// `Arc`: nothing writes one once it is retained, and the memo's reference
/// would make a write copy it anyway.
#[derive(Default)]
pub(crate) struct SnapshotMemo(pub(super) std::sync::Mutex<MemoTables>);

#[derive(Default)]
pub(super) struct MemoTables {
    chunks: Vec<Option<ChunkDigest>>,
    /// In `damage_sources` order, which only ever drops entries or adds
    /// them at the end.
    sources: Vec<(Arc<GameObject>, u64)>,
    /// The bytes of the part being digested, kept for its allocation.
    tape: Vec<u8>,
}

/// One chunk's key and digest.
struct ChunkDigest {
    key: crate::arena::ChunkKey<GameObject>,
    digest: u64,
}

impl Clone for SnapshotMemo {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl std::fmt::Debug for SnapshotMemo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SnapshotMemo")
    }
}

/// One arena slot as the snapshot hash writes it.
fn hash_slot(h: &mut Hasher, slot: u32, generation: u8, value: Option<&GameObject>) {
    h.u32(slot);
    h.u8(generation);
    h.boolean(value.is_some());
    if let Some(obj) = value {
        hash_object(h, obj);
    }
}

/// The digest of what `write` writes, on `tape`'s allocation.
fn digest_of(tape: &mut Vec<u8>, write: impl FnOnce(&mut Hasher)) -> u64 {
    let mut written = Hasher::tape_into(Some(std::mem::take(tape)));
    write(&mut written);
    *tape = written.into_tape();
    xxhash_rust::xxh3::xxh3_64(tape)
}

/// The digest of one arena chunk's slots.
fn chunk_digest(view: &crate::arena::ChunkView<'_, GameObject>, tape: &mut Vec<u8>) -> u64 {
    digest_of(tape, |written| {
        for (slot, generation, value) in view.slots() {
            hash_slot(written, slot, generation, value);
        }
    })
}

/// The arena's chunks in order, each one's digest taken from `memo` while
/// the chunk is the one it was made of, and made (and kept) otherwise.
fn hash_arena_remembering(
    h: &mut Hasher,
    arena: &Arena<GameObject>,
    memo: &mut Vec<Option<ChunkDigest>>,
    tape: &mut Vec<u8>,
) {
    let mut chunks = 0;
    for (i, view) in arena.chunk_views().enumerate() {
        chunks = i + 1;
        if memo.len() <= i {
            memo.push(None);
        }
        match &mut memo[i] {
            Some(kept) if view.is(&kept.key) => h.u64(kept.digest),
            entry => {
                let digest = chunk_digest(&view, tape);
                h.u64(digest);
                *entry = Some(ChunkDigest {
                    key: view.key(),
                    digest,
                });
            }
        }
    }
    memo.truncate(chunks);
}

/// The retained damage sources in order, each one's digest taken from
/// `memo` while it is the same allocation it was made of. The list only
/// loses entries or gains them at its end, so one cursor through the memo
/// finds every one still there.
fn hash_sources_remembering(
    h: &mut Hasher,
    sources: &[Arc<GameObject>],
    memo: &mut Vec<(Arc<GameObject>, u64)>,
    tape: &mut Vec<u8>,
) {
    let mut old = std::mem::take(memo).into_iter();
    let mut next = old.next();
    for source in sources {
        // Past every remembered entry the list has since dropped. Were the
        // order ever different, an entry would only be digested again: a
        // remembered entry is used for the very allocation it was made of.
        let mut found = None;
        while let Some((kept, digest)) = next.take() {
            next = old.next();
            if Arc::ptr_eq(&kept, source) {
                found = Some(digest);
                break;
            }
        }
        let digest =
            found.unwrap_or_else(|| digest_of(tape, |written| hash_object(written, source)));
        h.u64(digest);
        memo.push((Arc::clone(source), digest));
    }
}

pub(super) fn sacrifice_snapshot_digest(snapshot: &GameObject) -> u64 {
    let mut hash = Hasher::new();
    hash_object(&mut hash, snapshot);
    hash.finish()
}

#[allow(clippy::too_many_lines)] // one line per field: the list is the guard
fn hash_object(h: &mut Hasher, obj: &GameObject) {
    let GameObject {
        id,
        owner,
        controller,
        base_controller,
        zone,
        zone_owner,
        kind,
        card,
        physical_rules,
        deck_choices,
        base,
        // The layer projection of `base` under the effect table, both of
        // which are hashed; it is recomputed whenever the table moves.
        cache: _,
        counters,
        damage,
        deathtouched,
        regeneration_shields,
        status,
        attached_to,
        timestamp,
        controlled_since,
        version,
        riders,
        targets,
        target_req,
        second,
        original_base,
        ability,
        source_power_lki,
        paid,
        x_value,
        times_kicked,
        replicated,
        alt_cast,
        prototyped,
        chosen_player,
        target_players,
        mode_index,
        modes,
        chosen_subtype,
        chosen_color,
        chosen_name,
        doors,
        face_index,
        own_abilities,
        own_abilities_until_eot,
        own_origin,
        token,
        pending_face_change,
        event_object,
        cast_history,
    } = obj;
    id.hash(h);
    owner.hash(h);
    controller.hash(h);
    // Not derivable from the projected controller: it is who the permanent
    // goes back to when a control effect ends, so a resync that lost it
    // would hand the permanent to the wrong seat later.
    base_controller.hash(h);
    zone.hash(h);
    zone_owner.hash(h);
    kind.hash(h);
    physical_rules.hash(h);
    deck_choices.hash(h);
    card.hash(h);
    // Base characteristics (copiable values), and the ones a copy gives
    // back when it changes zones (CR 400.7).
    hash_characteristics(h, base);
    h.boolean(original_base.is_some());
    if let Some(original) = original_base {
        hash_characteristics(h, original);
    }
    counters.hash(h);
    damage.hash(h);
    deathtouched.hash(h);
    regeneration_shields.hash(h);
    status.hash(h);
    attached_to.hash(h);
    timestamp.hash(h);
    controlled_since.hash(h);
    version.hash(h);
    // Exile riders.
    h.usize(riders.len());
    for rider in riders {
        match rider {
            Rider::DelayedReturnObject(reference) => {
                h.u8(73);
                reference.hash(h);
            }
            Rider::EventSubject(reference) => {
                h.u8(78);
                reference.hash(h);
            }
            Rider::Linked { host, until } => {
                h.u8(1);
                host.hash(h);
                match until {
                    None => h.u8(0),
                    Some(crate::object::LinkUntil::HostLeaves) => h.u8(1),
                    Some(crate::object::LinkUntil::HostLeavesToHand) => h.u8(3),
                    Some(crate::object::LinkUntil::HostLeavesToGraveyard) => h.u8(4),
                    Some(crate::object::LinkUntil::OpponentBecomesMonarch { of }) => {
                        h.u8(2);
                        h.u8(of.get());
                    }
                }
            }
            Rider::CounterSourceVersion(version) => {
                h.u8(18);
                version.hash(h);
            }
            Rider::EventManaValue(value) => {
                h.u8(76);
                value.hash(h);
            }
            Rider::ReanimatedCreature {
                creature,
                acquisition,
            } => {
                h.u8(77);
                (creature, acquisition).hash(h);
            }
            Rider::EventAbility(reference) => {
                h.u8(75);
                reference.hash(h);
            }
            Rider::EventObjectIdentity(version, power) => {
                h.u8(22);
                version.hash(h);
                power.hash(h);
            }
            Rider::ChosenName {
                acquisition,
                printed,
                name,
            } => {
                67u8.hash(h);
                (acquisition, printed, name).hash(h);
            }
            Rider::LinkedExile {
                source,
                acquisition,
            } => {
                69u8.hash(h);
                (source, acquisition).hash(h);
            }
            Rider::ExileVisibility {
                seen,
                follow_source,
            } => {
                70u8.hash(h);
                (seen, follow_source).hash(h);
            }
            Rider::HideawayHost(version) => {
                71u8.hash(h);
                version.hash(h);
            }
            Rider::RulesAcquisition(acquisition) => {
                68u8.hash(h);
                acquisition.hash(h);
            }
            Rider::ChosenNumber {
                acquisition,
                number,
            } => {
                66u8.hash(h);
                (acquisition, number).hash(h);
            }
            Rider::EntryTappingApplied => 74u8.hash(h),
            Rider::EntryCopyApplied => 65u8.hash(h),
            Rider::EntrySacrifices(count) => {
                64u8.hash(h);
                count.hash(h);
            }
            Rider::SecondChosenSubtype(subtype) => {
                h.u8(90);
                subtype.hash(h);
            }
            Rider::ChosenCardType(card_type) => {
                h.u8(91);
                card_type.hash(h);
            }
            Rider::ExhaustedAbility(index) => {
                h.u8(63);
                index.hash(h);
            }
            Rider::GrantedActivated => h.u8(62),
            Rider::BattleProtector(player) => {
                h.u8(79);
                player.hash(h);
            }
            Rider::AbilitySourceVersion(version) => {
                h.u8(21);
                version.hash(h);
            }
            Rider::TriggerSourceVersion(version) => {
                h.u8(20);
                version.hash(h);
            }
            Rider::SourceAttachmentLki(id) => {
                h.u8(23);
                id.hash(h);
            }
            Rider::SourceAttachmentVersion(version) => {
                h.u8(25);
                version.hash(h);
            }
            Rider::SourceAuraSuccessor(version) => {
                h.u8(60);
                version.hash(h);
            }
            Rider::AttachmentHostLeft => h.u8(24),
            Rider::Rebound => h.u8(2),
            Rider::Adventure(player) => {
                h.u8(3);
                h.u8(player.get());
            }
            Rider::Foretold { turn } => {
                h.u8(4);
                turn.hash(h);
            }
            Rider::Plotted => h.u8(5),
            Rider::PlottedOnTurn(turn) => {
                h.u8(161);
                turn.hash(h);
            }
            Rider::CasualtyPaid => h.u8(162),
            Rider::ImpendingPaid => h.u8(181),
            Rider::GiftPromisedTo(p) => {
                h.u8(182);
                h.u8(p.get());
            }
            Rider::Monstrous => h.u8(211),
            Rider::ClassLevel(level) => {
                h.u8(255);
                h.u16(267);
                h.u8(*level);
            }
            Rider::Suspected => h.u8(212),
            Rider::Harnessed => {
                h.u8(255);
                h.u16(824);
            }
            Rider::Solved => {
                h.u8(255);
                h.u16(610);
            }
            Rider::RiotHaste => h.u8(213),
            Rider::RevealedFromOpeningHand => h.u8(241),
            Rider::Suspend => h.u8(6),
            Rider::Flashback => h.u8(7),
            Rider::Uncounterable => h.u8(8),
            Rider::PlayableFromExileFor(p) => {
                h.u8(9);
                h.u8(p.get());
            }
            Rider::Prepared => h.u8(10),
            Rider::Saddled => h.u8(43),
            Rider::PrepareSpellFace(face) => {
                h.u8(42);
                h.u8(*face);
            }
            Rider::SpellCopy => h.u8(11),
            Rider::AbilityCopy => h.u8(80),
            Rider::MiracleTrigger => {
                h.u8(255);
                h.u16(606);
            }
            Rider::CounterJustPut(kind, n) => {
                h.u8(255);
                h.u16(1028);
                kind.hash(h);
                h.u16(*n);
            }
            Rider::ExileInsteadOfGraveyard => h.u8(12),
            Rider::BottomInsteadOfGraveyard => {
                h.u8(255);
                h.u16(865);
            }
            Rider::LinkedPermanent(source) => {
                h.u8(255);
                h.u16(875);
                source.hash(h);
            }
            Rider::Buyback => h.u8(92),
            Rider::GrantedSource(reference) => {
                h.u8(94);
                reference.hash(h);
            }
            Rider::DelvedCard(reference) => {
                h.u8(255);
                h.u16(517);
                reference.hash(h);
            }
            Rider::KickedMask(mask) => {
                h.u8(95);
                h.u8(*mask);
            }
            Rider::Bestowed => h.u8(101),
            Rider::MustAttackPlayerThisTurn(p) => {
                h.u8(102);
                h.u8(p.get());
            }
            Rider::SuspendHaste(p) => {
                h.u8(103);
                h.u8(p.get());
            }
            Rider::Blitzed => h.u8(104),
            Rider::Bargained => h.u8(105),
            Rider::AttachedToPlayer(p) => {
                h.u8(121);
                h.u8(p.get());
            }
            Rider::SourceAttachmentPlayerLki(p) => {
                h.u8(122);
                h.u8(p.get());
            }
            Rider::SquadPaid(n) => {
                h.u8(131);
                h.u8(*n);
            }
            Rider::OffspringPaid => h.u8(132),
            Rider::Fused => h.u8(133),
            Rider::Manifested => h.u8(134),
            Rider::Renowned => h.u8(171),
            Rider::PairedWith(partner, version) => {
                h.u8(151);
                partner.hash(h);
                version.hash(h);
            }
            Rider::ExiledWith { host, version } => {
                h.u8(13);
                host.hash(h);
                version.hash(h);
            }
            Rider::EntryP1P1(amount) => {
                h.u8(61);
                amount.hash(h);
            }
            Rider::EntryCounters(kind, amount) => {
                h.u8(255);
                h.u16(1702);
                kind.hash(h);
                amount.hash(h);
            }
            Rider::ExiledAsItResolves { by, source, what } => {
                h.u8(255);
                h.u16(1703);
                h.u8(by.get());
                source.hash(h);
                what.hash(h);
            }
            Rider::EntryFinality => h.u8(72),
            Rider::Dashed => h.u8(14),
            Rider::EventDeparture(p, toughness) => {
                h.u8(19);
                p.hash(h);
                toughness.hash(h);
            }
            Rider::EventPlayer(p) => {
                h.u8(15);
                h.u8(p.get());
            }
            Rider::EventAmount(amount) => {
                h.u8(26);
                amount.hash(h);
            }
            Rider::Escaped => h.u8(16),
            Rider::Masked => h.u8(41),
            Rider::ChosenOpponent(p) => {
                h.u8(17);
                h.u8(p.get());
            }
            Rider::PhasedOutUntilHostLeaves {
                host,
                tap_on_phase_in,
            } => {
                h.u8(81);
                (host, tap_on_phase_in).hash(h);
            }
            Rider::CreatedBy(source) => {
                h.u8(82);
                source.hash(h);
            }
            Rider::RevealedInHandCantPlayUntilTurn => h.u8(83),
            Rider::NotedCounter(kind, n) => {
                h.u8(84);
                (kind, n).hash(h);
            }
            Rider::ActivationManaNote {
                acquisition,
                mana_types,
                last_exile,
            } => {
                h.u8(93);
                (acquisition, mana_types, last_exile).hash(h);
            }
            Rider::MergedTop(id) => {
                h.u8(87);
                id.hash(h);
            }
            Rider::MergedInto(id) => {
                h.u8(88);
                id.hash(h);
            }
            Rider::MergedToken(token) => {
                h.u8(89);
                token.hash(h);
            }
            Rider::Mutating => h.u8(85),
            Rider::MergedComponent(comp) => {
                h.u8(86);
                comp.hash(h);
            }
            Rider::SyntheticCondition(condition) => {
                h.u8(96);
                condition.hash(h);
            }
            Rider::NinjutsuDefender(defender, version) => {
                h.u8(109);
                (defender, version).hash(h);
            }
            Rider::AbilitySourceFace(face) => {
                h.u8(191);
                h.u8(*face);
            }
            Rider::ChosenMode(mode) => {
                h.u8(255);
                h.u16(507);
                h.u8(*mode);
            }
            Rider::PlayerChosenMode(player, mode) => {
                h.u8(255);
                h.u16(508);
                h.u8(player.get());
                h.u8(*mode);
            }
            Rider::TreasureManaSpent(count) => {
                h.u8(255);
                h.u16(551);
                count.hash(h);
            }
            Rider::SecondChosenPlayer(p) => {
                h.u8(255);
                h.u16(551);
                h.u8(2);
                h.u8(p.get());
            }
            Rider::SecretChosenPlayer { player, revealed } => {
                h.u8(255);
                h.u16(551);
                h.u8(3);
                h.u8(player.get());
                revealed.hash(h);
            }
            Rider::SecretChosenNumber { number, revealed } => {
                h.u8(255);
                h.u16(551);
                h.u8(4);
                h.u8(*number);
                revealed.hash(h);
            }
            Rider::UsedChosenNumbers(mask) => {
                h.u8(255);
                h.u16(551);
                h.u8(5);
                h.u32(*mask);
            }
            Rider::CraftMaterial(mat) => {
                h.u8(192);
                mat.hash(h);
            }
            Rider::WarpedSpell => h.u8(201),
            Rider::WarpedInExile(turn) => {
                h.u8(202);
                turn.hash(h);
            }
            Rider::SnowManaSpent(count) => {
                h.u8(203);
                count.hash(h);
            }
            Rider::Sneaked => h.u8(251),
            Rider::Spliced { card, face } => {
                h.u8(255);
                h.u16(261);
                card.hash(h);
                h.u8(*face);
            }
            Rider::Awakened(count) => {
                h.u8(255);
                h.u16(262);
                h.u16(*count);
            }
            Rider::ConspirePaid(count) => {
                h.u8(255);
                h.u16(263);
                h.u8(*count);
            }
            Rider::CipherEncodedOn { host, version } => {
                h.u8(255);
                h.u16(264);
                host.hash(h);
                version.hash(h);
            }
            Rider::Haunting(creature) => {
                h.u8(255);
                h.u16(981);
                creature.hash(h);
            }
            Rider::CompleatedWithLife(symbols) => {
                h.u8(255);
                h.u16(986);
                h.u8(*symbols);
            }
            Rider::Paradigm(card, face) => {
                h.u8(255);
                h.u16(988);
                h.u32(card.index.get());
                h.u8(*face);
            }
            Rider::ChampionedBy { host, version } => {
                h.u8(255);
                h.u16(265);
                host.hash(h);
                version.hash(h);
            }
            Rider::TributePaid => {
                h.u8(255);
                h.u16(266);
            }
            Rider::RepeatedModes(packed) => {
                h.u8(255);
                h.u16(306);
                h.u32(*packed);
            }
            Rider::EventFoundObject(reference) => {
                h.u8(255);
                h.u16(317);
                reference.hash(h);
            }
            Rider::OptionalCostPaid => {
                h.u8(255);
                h.u16(307);
            }
            Rider::CastUsingTeamwork => {
                h.u8(255);
                h.u16(626);
            }
            Rider::OncePerPermanentUsedMask { word, mask } => {
                h.u8(255);
                h.u16(363);
                h.u16(*word);
                h.u64(*mask);
            }
            Rider::ManaTypesSpent(types) => {
                h.u8(255);
                h.u16(438);
                types.hash(h);
            }
            Rider::ConvokedCount(count) => {
                h.u8(255);
                h.u16(439);
                h.u16(*count);
            }
            Rider::EventManaSpent(spent) => {
                h.u8(255);
                h.u16(440);
                h.u32(*spent);
            }
            Rider::MustAttackPlayerThisCombat(p) => {
                h.u8(255);
                h.u16(461);
                h.u8(p.get());
            }
            Rider::SpellCostExile(exiled) => {
                h.u8(255);
                h.u16(460);
                exiled.hash(h);
            }
            Rider::ControlledSubtypeOnCast(sub) => {
                h.u8(255);
                h.u16(464);
                h.u16(sub.get());
            }
            Rider::BeheldCostPower(src, power, mv) => {
                h.u8(255);
                h.u16(462);
                src.hash(h);
                h.i32(*power);
                h.u32(*mv);
            }
            Rider::EncoreAbility => {
                h.u8(255);
                h.u16(463);
            }
            Rider::CastOriginZone(zone) => {
                h.u8(255);
                h.u16(468);
                h.u8(*zone as u8);
            }
            Rider::MayhemPaid => {
                h.u8(255);
                h.u16(475);
            }
            // --- lane hand (22.12.2026) ---
            Rider::Emerged => {
                h.u8(255);
                h.u16(1101);
            }
            Rider::HasDealtDamage => {
                h.u8(255);
                h.u16(1103);
            }
            Rider::UnearthAbility => {
                h.u8(255);
                h.u16(490);
            }
            Rider::GrantedForetellReduce(reduce) => {
                h.u8(255);
                h.u16(567);
                h.u32(*reduce);
            }
            Rider::GrantedMadness => {
                h.u8(255);
                h.u16(568);
            }
            Rider::ExiledBy(player) => {
                h.u8(255);
                h.u16(569);
                h.u8(player.get());
            }
            Rider::EvokedGrant => {
                h.u8(255);
                h.u16(570);
            }
            Rider::GrantDeathExileAndGainLife(life) => {
                h.u8(255);
                h.u16(571);
                h.u32(*life);
            }
            Rider::GrantLeaveExileReplacement => {
                h.u8(255);
                h.u16(572);
            }
            Rider::TurnedFaceDown => {
                h.u8(255);
                h.u16(525);
            }
        }
    }
    // What the spell or ability on the stack was cast or put there with:
    // its targets, what it may retarget to, which ability it is, and every
    // choice made on the way — two copies of one spell with X 3 and X 0 are
    // two different futures.
    targets.hash(h);
    target_req.hash(h);
    second.hash(h);
    ability.hash(h);
    source_power_lki.hash(h);
    paid.hash(h);
    x_value.hash(h);
    (*times_kicked > 0).hash(h);
    hash_times_kicked(h, *times_kicked);
    replicated.hash(h);
    alt_cast.hash(h);
    prototyped.hash(h);
    chosen_player.hash(h);
    target_players.hash(h);
    mode_index.hash(h);
    modes.hash(h);
    chosen_subtype.hash(h);
    chosen_color.hash(h);
    chosen_name.hash(h);
    doors.hash(h);
    face_index.hash(h);
    pending_face_change.hash(h);
    event_object.hash(h);
    cast_history.hash(h);
    // What the object can do when it is not what its card says: a copy's
    // list, an emblem's, an ability's captured one. `own_origin` names it.
    h.boolean(own_abilities.is_some());
    if let Some(list) = own_abilities {
        hash_ability_list(
            h,
            list,
            own_origin.and_then(crate::object::AbilityOrigin::printed),
        );
    }
    own_origin.hash(h);
    own_abilities_until_eot.hash(h);
    // A token's definition, hashed by what it says for the reason
    // `hash_ability_list` gives.
    token.hash(h);
}

/// Deterministic structural hash of a DSL filter (modifier payloads).
#[allow(clippy::too_many_lines)] // Exhaustive stable tag table for the filter vocabulary.
fn filter_hash(h: &mut Hasher, f: &baylee_cards_dsl::Filter) {
    use baylee_cards_dsl::Filter as F;
    match f {
        F::Any => h.u8(0),
        F::SpellTargetingAffected => h.u8(69),
        F::This => h.u8(1),
        F::Another => h.u8(2),
        F::And(parts) | F::Or(parts) => {
            h.u8(if matches!(f, F::And(_)) { 3 } else { 4 });
            for p in *parts {
                filter_hash(h, p);
            }
        }
        F::Not(inner) => {
            h.u8(5);
            filter_hash(h, inner);
        }
        F::HasType(t) => {
            h.u8(6);
            h.u16(t.bits());
        }
        F::LacksType(t) => {
            h.u8(7);
            h.u16(t.bits());
        }
        F::HasSupertype(s) => {
            h.u8(8);
            h.u8(s.bits());
        }
        F::HasSubtype(s) => {
            h.u8(9);
            h.u16(s.get());
        }
        F::HasColor(c) => {
            h.u8(10);
            h.u8(c.bits());
        }
        F::IsColorless => h.u8(11),
        F::Monocolored => h.u8(12),
        F::IsToken => h.u8(13),
        F::ControlledByYou => h.u8(14),
        F::ControlledByOpponent => h.u8(15),
        F::OwnedByYou => h.u8(16),
        F::OwnedBySourceOwner => h.u8(132),
        F::Tapped => h.u8(17),
        F::Untapped => h.u8(18),
        F::Attacking => h.u8(19),
        F::BandedWithSource => h.u8(50),
        F::NotTargetedByAnotherNamed(name) => {
            h.u8(69);
            h.u32(u32::try_from(name.len()).unwrap_or(u32::MAX));
            h.bytes(name.as_bytes());
        }
        F::Blocking => h.u8(47),
        F::Blocked => h.u8(143),
        F::Unblocked => h.u8(39),
        F::ControlledByActivePlayer => h.u8(40),
        F::ControlledByDefendingPlayer => h.u8(46),
        F::CmcExactlyX => h.u8(41),
        F::MatchesChosenTypeOfSource => h.u8(20),
        F::AttachedToBySource => h.u8(25),
        F::AttachedToSource => h.u8(49),
        F::IsAttached => h.u8(38),
        F::SharesSubtypeWithCommander => h.u8(27),
        F::ToughnessAtMost(n) => {
            h.u8(26);
            h.i16(*n);
        }
        // Three tags and not one with a direction byte: the hash is what
        // tells two continuous effects apart, and a shared tag would make
        // "power at least 4" and "power at most 4" the same effect to the
        // cache — which is the one pair of filters on this list that a
        // single board satisfies on opposite sides.
        F::ToughnessAtLeast(n) => {
            h.u8(31);
            h.i16(*n);
        }
        F::PowerAtLeast(n) => {
            h.u8(32);
            h.i16(*n);
        }
        F::PowerAtMost(n) => {
            h.u8(33);
            h.i16(*n);
        }
        F::HasKeyword(k) => {
            h.u8(21);
            h.u128(k.bits());
        }
        // Game state rather than a characteristic, and hashed all the same:
        // two continuous effects that differ only in this filter are two
        // different effects, and a tag table that left it out would make
        // them one.
        F::EnteredThisTurn => h.u8(30),
        F::PutIntoGraveyardThisTurn => h.u8(35),
        F::AttackedThisTurn => h.u8(44),
        F::ControlledSinceTurnBegan => h.u8(45),
        F::CountersAtLeast(kind, n) => {
            h.u8(51);
            hash_counter(h, *kind);
            h.u16(*n);
        }
        F::HasRampage => h.u8(56),
        F::IsCommander => h.u8(57),
        F::HasAdventure => h.u8(58),
        F::PowerAtMostSourcePower => h.u8(59),
        F::AttackingYou => h.u8(60),
        F::TargetsPermanentYouControl => h.u8(61),
        F::ActivatedAbilityFrom(filter) => {
            h.u8(62);
            filter_hash(h, filter);
        }
        F::HasAnyCounter => h.u8(52),
        F::Enchanted => h.u8(53),
        F::BlockingSource => h.u8(54),
        F::BlockedBySource => h.u8(55),
        F::HasCounter(kind) => {
            h.u8(36);
            hash_counter(h, *kind);
        }
        F::WithSingleTarget => h.u8(34),
        F::HasManaAbility => h.u8(48),
        // Its own tag rather than a payload on `CmcAtMost`: the bound is
        // read from the source at match time, so two filters that differ
        // only in *where* the number comes from are different filters.
        F::CmcAtMostX => h.u8(28),
        F::CmcAtMostColorsSpent => h.u8(37),
        F::PowerLessThanSourcePower => h.u8(42),
        F::ToughnessLessThanSourcePower => h.u8(43),
        F::CmcAtMost(n) | F::CmcAtLeast(n) => {
            h.u8(if matches!(f, F::CmcAtMost(_)) { 22 } else { 23 });
            h.u32(*n);
        }
        F::InZone(z) => {
            h.u8(24);
            h.u8(*z as u8);
        }
        // Length-prefixed, so `Named("a") + Named("bc")` inside an `And`
        // cannot hash as `Named("ab") + Named("c")`.
        F::NamedBySource => h.u8(63),
        F::Kicked => h.u8(64),
        F::CastFromHand => h.u8(65),
        F::HasWatermark => h.u8(66),
        F::SharesWatermarkWithSource => h.u8(67),
        F::UnCard => h.u8(68),
        F::Named(name) => {
            h.u8(29);
            h.u32(u32::try_from(name.len()).unwrap_or(u32::MAX));
            h.bytes(name.as_bytes());
        }
        // Relational filters (partials wave 2), tagged from 120 so a
        // neighbouring lane's next tag cannot collide.
        F::Reference => h.u8(120),
        F::BlockingReference => h.u8(121),
        F::BlockedByReferenceThisTurn => h.u8(122),
        F::BlockedReferenceThisTurn => h.u8(123),
        F::AttachedTo(inner) => {
            h.u8(124);
            filter_hash(h, inner);
        }
        F::SharesTypeWithReference(types) => {
            h.u8(125);
            h.u32(u32::from(types.bits()));
        }
        F::DealtDamageToSourceThisTurn => h.u8(126),
        F::BlockedThisTurnBy(inner) => {
            h.u8(127);
            filter_hash(h, inner);
        }
        F::SharesCreatureTypeWithOtherTarget => h.u8(130),
        F::OfSourceChosenColor => h.u8(128),
        F::SharesAColorWith(inner) => {
            h.u8(129);
            filter_hash(h, inner);
        }
        F::NameOriginallyPrintedIn(expansion) => {
            h.u8(131);
            h.u8(*expansion as u8);
        }
        F::BlockedByReference => h.u8(133),
        F::DealtDamageThisTurn => h.u8(134),
        F::BlockedThisTurn => h.u8(135),
        F::AttackedDuringControllersLastTurn => h.u8(136),
        F::TwiceCmcExactlyX => h.u8(137),
        F::CouldHaveAttackedThisTurn => h.u8(138),
        F::ControllerControls(inner) => {
            h.u8(139);
            filter_hash(h, inner);
        }
        F::TappedToPayForSourceThisTurn => h.u8(140),
        F::HasCumulativeUpkeep => h.u8(141),
        F::DealtDamageBySourceThisTurn => h.u8(142),
        F::Equipped => h.u8(149),
        F::CmcEqualsCountersOnSource(kind) => {
            h.u8(144);
            hash_counter(h, *kind);
        }
        F::NotControlledByReferenceController => h.u8(145),
        F::LowestManaValueOnBattlefield(inner) => {
            h.u8(146);
            filter_hash(h, inner);
        }
        F::SameNameAsLinkedExile => h.u8(147),
        F::CmcEqualsYourUnspentMana => h.u8(148),
        F::SharesColorWithExiledWithSource => h.u8(150),
        F::OfSourceChosenCardType => h.u8(151),
        F::FaceDown => h.u8(152),
        F::SharesCreatureTypeWith(inner) => {
            h.u8(153);
            filter_hash(h, inner);
        }
        F::ChosenColor => h.u8(154),
        F::Historic => h.u8(165),
        F::HasCounters(kind) => {
            h.u8(166);
            match kind {
                None => h.u8(0),
                Some(k) => {
                    h.u8(1);
                    hash_counter(h, *k);
                }
            }
        }
        F::AnyCountersAtLeast(n) => {
            h.u8(167);
            h.u16(*n);
        }
        F::ControlledByEnchantedPlayer => h.u8(168),
        F::PairedWithSource => h.u8(169),
        F::WarpedInExile => h.u8(201),
        F::CmcAtMostSnowManaSpent => h.u8(202),
        F::Monstrous => h.u8(186),
        F::Suspected => h.u8(187),
        F::Solved => {
            h.u8(255);
            h.u16(611);
        }
        F::RingBearer => h.u8(195),
        F::SameManaValueAsSource => h.u8(231),
        F::SharesColorWithSource => h.u8(232),
        F::Modified => h.u8(233),
        F::ControlledBy(rel) => {
            h.u8(234);
            std::hash::Hash::hash(rel, h);
        }
        F::ControlledByChooser => h.u8(235),
        F::CmcAtMostAmount(amt) => {
            h.u8(236);
            hash_filter_amount(h, amt);
        }
        F::CmcEqualsAmount(amt) => {
            h.u8(237);
            hash_filter_amount(h, amt);
        }
        F::PowerAtMostAmount(amt) => {
            h.u8(238);
            hash_filter_amount(h, amt);
        }
        F::PowerAtLeastAmount(amt) => {
            h.u8(239);
            hash_filter_amount(h, amt);
        }
        F::Saddled => h.u8(240),
        F::IsRemembered => {
            h.u8(255);
            h.u16(430);
        }
        F::NotRemembered => {
            h.u8(255);
            h.u16(431);
        }
        F::SharesCardTypeWithRemembered => {
            h.u8(255);
            h.u16(432);
        }
        F::SharesNameWithRemembered => {
            h.u8(255);
            h.u16(433);
        }
        F::SharesColorWithMostCommon(inner) => {
            h.u8(255);
            h.u16(434);
            filter_hash(h, inner);
        }
        F::SharesNameWithAnotherPermanent => {
            h.u8(255);
            h.u16(435);
        }
        F::HasNonManaActivatedAbility => {
            h.u8(255);
            h.u16(436);
        }
        F::TargetsYouControl(filter) => {
            h.u8(255);
            h.u16(437);
            filter_hash(h, filter);
        }
        F::PowerEqualsAmount(amt) => {
            h.u8(255);
            h.u16(438);
            hash_filter_amount(h, amt);
        }
        F::ToughnessEqualsAmount(amt) => {
            h.u8(255);
            h.u16(439);
            hash_filter_amount(h, amt);
        }
        F::CmcEqualsChosenNumber => {
            h.u8(255);
            h.u16(440);
        }
        F::PowerEqualsChosenNumber => {
            h.u8(255);
            h.u16(441);
        }
        F::ToughnessEqualsChosenNumber => {
            h.u8(255);
            h.u16(442);
        }
        F::WasCast => {
            h.u8(255);
            h.u16(465);
        }
        F::WasCastByYou => {
            h.u8(255);
            h.u16(466);
        }
        F::CastFromZone(zone) => {
            h.u8(255);
            h.u16(467);
            h.u8(*zone as u8);
        }
        F::SurveilledByYouThisTurn => {
            h.u8(255);
            h.u16(489);
        }
        F::AttackingYouOrYourPlaneswalker => {
            h.u8(255);
            h.u16(495);
        }
        F::DefendingPlayerIsYou => {
            h.u8(255);
            h.u16(496);
        }
        F::SharesCardTypeWithReference => {
            h.u8(255);
            h.u16(497);
        }
        F::CastForBlitz => {
            h.u8(255);
            h.u16(498);
        }
        F::FirstMatchingSpellThisTurn(inner) => {
            h.u8(255);
            h.u16(499);
            filter_hash(h, inner);
        }
        F::ControlledByYourTeam => {
            h.u8(255);
            h.u16(506);
        }
        F::ControlledByPlayerWhoChoseMode(mode) => {
            h.u8(255);
            h.u16(509);
            h.u8(*mode);
        }
        F::CreatedBySource => {
            h.u8(255);
            h.u16(510);
        }
        F::AttachedHostOfRemembered => {
            h.u8(255);
            h.u16(511);
        }
        F::BlockedByRemembered => {
            h.u8(255);
            h.u16(597);
        }
        F::OwnedBy(rel) => {
            h.u8(255);
            h.u16(512);
            rel.hash(h);
        }
        F::EnteredCurrentZoneThisTurn(from) => {
            h.u8(255);
            h.u16(565);
            from.hash(h);
        }
        F::ExiledByYou => {
            h.u8(255);
            h.u16(566);
        }
        F::HasMorph => {
            h.u8(255);
            h.u16(520);
        }
        F::DoubleFaced => {
            h.u8(255);
            h.u16(521);
        }
        F::CanTransform => {
            h.u8(255);
            h.u16(522);
        }
        F::Flipped => {
            h.u8(255);
            h.u16(523);
        }
        F::HasOmen => {
            h.u8(255);
            h.u16(524);
        }
        F::CastForFlashback => {
            h.u8(255);
            h.u16(595);
        }
        F::CastForDash => {
            h.u8(255);
            h.u16(596);
        }
        F::ManaCostIs(cost) => {
            h.u8(255);
            h.u16(613);
            hash_mana_cost(h, cost);
        }
        F::ByGift { ordinary, promised } => {
            h.u8(255);
            h.u16(615);
            filter_hash(h, ordinary);
            filter_hash(h, promised);
        }
        F::PowerAtMostReference => {
            h.u8(255);
            h.u16(700);
        }
        F::ManaFromSpentAtLeast(kind, count) => {
            h.u8(255);
            h.u16(614);
            kind.hash(h);
            h.u8(*count);
        }
        F::DealtDamageToPlayerThisTurn(who) => {
            h.u8(255);
            h.u16(616);
            who.hash(h);
        }
        F::HasToxic => {
            h.u8(255);
            h.u16(617);
        }
        // Lane filters: 620 and up.
        F::Goaded => {
            h.u8(255);
            h.u16(620);
        }
        F::Renowned => {
            h.u8(255);
            h.u16(621);
        }
        F::Suspended => {
            h.u8(255);
            h.u16(622);
        }
        F::Transformed => {
            h.u8(255);
            h.u16(623);
        }
        F::CastUsingTeamwork => {
            h.u8(255);
            h.u16(625);
        }
        F::AttackingAlone => {
            h.u8(255);
            h.u16(627);
        }
        F::HasAttached(inner) => {
            h.u8(255);
            h.u16(628);
            filter_hash(h, inner);
        }
        F::ColorInManaCost(color) => {
            h.u8(255);
            h.u16(629);
            color.hash(h);
        }
        F::HasDealtCombatDamage => {
            h.u8(255);
            h.u16(630);
        }
        F::SharesNameWithPermanent(inner) => {
            h.u8(255);
            h.u16(741);
            filter_hash(h, inner);
        }
        // Lane "triggers2".
        F::AttackingDefender(what) => {
            h.u8(255);
            h.u16(1060);
            std::hash::Hash::hash(what, h);
        }
        F::Prepared => {
            h.u8(255);
            h.u16(1061);
        }
        // League cards: 905 and up.
        F::ExertedThisTurn => {
            h.u8(255);
            h.u16(905);
        }
        F::ControllerIs(what) => {
            h.u8(255);
            h.u16(906);
            std::hash::Hash::hash(what, h);
        }
        F::CmcAtMostItsControllers(amount) => {
            h.u8(255);
            h.u16(908);
            hash_filter_amount(h, amount);
        }
        F::TargetsYou => {
            h.u8(255);
            h.u16(909);
        }
        F::NthMatchingSpellThisTurn(n, inner) => {
            h.u8(255);
            h.u16(1062);
            h.u8(*n);
            filter_hash(h, inner);
        }
        // Lane mixed2: 680 to 699.
        F::ToughnessAtMostAmount(amt) => {
            h.u8(255);
            h.u16(680);
            hash_filter_amount(h, amt);
        }
        F::ToughnessAtLeastAmount(amt) => {
            h.u8(255);
            h.u16(681);
            hash_filter_amount(h, amt);
        }
        F::AbilityFrom(filter) => {
            h.u8(255);
            h.u16(682);
            filter_hash(h, filter);
        }
        F::TriggeredAbilityFrom(filter) => {
            h.u8(255);
            h.u16(683);
            filter_hash(h, filter);
        }
        F::YouPutCounterOnThisTurn(kind) => {
            h.u8(255);
            h.u16(684);
            kind.hash(h);
        }
        F::BasePower(cmp, n) => {
            h.u8(255);
            h.u16(685);
            cmp.hash(h);
            n.hash(h);
        }
        F::BaseToughness(cmp, n) => {
            h.u8(255);
            h.u16(686);
            cmp.hash(h);
            n.hash(h);
        }
        F::PowerAgainstBase(cmp) => {
            h.u8(255);
            h.u16(687);
            cmp.hash(h);
        }
        F::ByOptionalCost { ordinary, paid } => {
            h.u8(255);
            h.u16(689);
            filter_hash(h, ordinary);
            filter_hash(h, paid);
        }
        F::HauntedBySource => {
            h.u8(255);
            h.u16(982);
        }
        F::LastResolved => {
            h.u8(255);
            h.u16(983);
        }
        F::SameNameAsSource => {
            h.u8(255);
            h.u16(985);
        }
        // Lane "effects": tags 780 to 819.
        F::GreatestPowerOfItsController(inner) => {
            h.u8(255);
            h.u16(786);
            filter_hash(h, inner);
        }
        F::GreatestManaValueOfItsController(inner) => {
            h.u8(255);
            h.u16(1701);
            filter_hash(h, inner);
        }
        F::WithAbility(named) => {
            h.u8(255);
            h.u16(1704);
            named.hash(h);
        }
        F::PowerAgainstToughness(cmp) => {
            h.u8(255);
            h.u16(1705);
            cmp.hash(h);
        }
        F::PowerPlusToughnessAtMost(n) => {
            h.u8(255);
            h.u16(1706);
            n.hash(h);
        }
        F::ManaSpentToCast(cmp, amt) => {
            h.u8(255);
            h.u16(1707);
            cmp.hash(h);
            hash_filter_amount(h, amt);
        }
        F::ManaSpentBelowItsManaValue => {
            h.u8(255);
            h.u16(1708);
        }
        F::ManaValueParity { odd } => {
            h.u8(255);
            h.u16(780);
            h.u8(u8::from(*odd));
        }
        // --- lane hand (22.12.2026) ---
        F::Emerged => {
            h.u8(255);
            h.u16(1100);
        }
        F::HasDealtDamage => {
            h.u8(255);
            h.u16(1102);
        }
        F::HasDealtDamageThisTurn => {
            h.u8(255);
            h.u16(1600);
        }
        // Lane effects2.
        F::PreparedSpell => {
            h.u8(255);
            h.u16(825);
        }
        F::XInManaCost => {
            h.u8(255);
            h.u16(822);
        }
        F::LoyaltyAbility => {
            h.u8(255);
            h.u16(826);
        }
        F::SharesNameWithReference => {
            h.u8(255);
            h.u16(747);
        }
        F::SharesNameWithCardInGraveyard(inner) => {
            h.u8(255);
            h.u16(748);
            filter_hash(h, inner);
        }
        F::AttachedToPlayer(who) => {
            h.u8(255);
            h.u16(1382);
            who.hash(h);
        }
    }
}

fn hash_filter_amount(h: &mut Hasher, amt: &baylee_cards_dsl::Amount) {
    if amount_filter_depth_exceeds(amt, 0) {
        h.u8(0xff);
    } else {
        std::hash::Hash::hash(amt, h);
    }
}

fn filter_amount_depth_exceeds(filter: &baylee_cards_dsl::Filter, depth: u8) -> bool {
    use baylee_cards_dsl::Filter as F;
    if depth >= 8 {
        return true;
    }
    match filter {
        F::CmcAtMostAmount(amt)
        | F::ManaSpentToCast(_, amt)
        | F::CmcEqualsAmount(amt)
        | F::PowerAtMostAmount(amt)
        | F::PowerAtLeastAmount(amt)
        | F::PowerEqualsAmount(amt)
        | F::ToughnessEqualsAmount(amt)
        | F::ToughnessAtMostAmount(amt)
        | F::ToughnessAtLeastAmount(amt)
        | F::CmcAtMostItsControllers(amt) => amount_filter_depth_exceeds(amt, depth + 1),
        F::ByGift { ordinary, promised } => {
            filter_amount_depth_exceeds(ordinary, depth)
                || filter_amount_depth_exceeds(promised, depth)
        }
        F::ByOptionalCost { ordinary, paid } => {
            filter_amount_depth_exceeds(ordinary, depth) || filter_amount_depth_exceeds(paid, depth)
        }
        F::And(parts) | F::Or(parts) => parts
            .iter()
            .any(|inner| filter_amount_depth_exceeds(inner, depth)),
        F::Not(inner)
        | F::AttachedTo(inner)
        | F::HasAttached(inner)
        | F::BlockedThisTurnBy(inner)
        | F::LowestManaValueOnBattlefield(inner)
        | F::GreatestPowerOfItsController(inner)
        | F::GreatestManaValueOfItsController(inner)
        | F::SharesAColorWith(inner)
        | F::SharesColorWithMostCommon(inner)
        | F::SharesCreatureTypeWith(inner)
        | F::ControllerControls(inner)
        | F::SharesNameWithPermanent(inner)
        | F::SharesNameWithCardInGraveyard(inner)
        | F::TargetsYouControl(inner)
        | F::FirstMatchingSpellThisTurn(inner)
        | F::NthMatchingSpellThisTurn(_, inner)
        | F::ActivatedAbilityFrom(inner)
        | F::AbilityFrom(inner)
        | F::TriggeredAbilityFrom(inner) => filter_amount_depth_exceeds(inner, depth),
        _ => false,
    }
}

fn amount_filter_depth_exceeds(amt: &baylee_cards_dsl::Amount, depth: u8) -> bool {
    use baylee_cards_dsl::{Amount as A, ThisWay as TW};
    if depth >= 8 {
        return true;
    }
    match amt {
        A::DistinctColorsAmong(f)
        | A::BasicLandTypesAmong(f)
        | A::SubtypesAmong { filter: f, .. }
        | A::CountOf { filter: f, .. }
        | A::ControlledCount { filter: f, .. }
        | A::DamageThisTurn { by: f, .. }
        | A::GreatestPowerAmong(f)
        | A::GreatestToughnessAmong(f)
        | A::GreatestManaValueAmong(f)
        | A::TotalPowerAmong(f)
        | A::TotalToughnessAmong(f)
        | A::TotalCountersAmong { filter: f, .. }
        | A::EnteredThisTurn { filter: f, .. }
        | A::TokensCreatedThisTurn { filter: f, .. }
        | A::LeftZoneThisTurn { filter: f, .. }
        | A::PermanentsSacrificedThisTurn { filter: f, .. }
        | A::SpellsCastMatchingThisTurn { filter: f, .. }
        | A::OtherSpellsCastThisTurn { filter: f, .. }
        | A::CreaturesAttackedThisTurn { filter: f, .. }
        | A::DistinctManaValuesInZone { filter: f, .. }
        | A::DistinctNames { filter: f, .. }
        | A::DistinctPowersAmong(f)
        | A::HighestControlledCount { filter: f, .. }
        | A::TotalManaValueInZone { filter: f, .. }
        | A::DistinctExactManaCostsInZone { filter: f, .. }
        | A::DistinctCardTypesInZone { filter: f, .. } => filter_amount_depth_exceeds(f, depth),
        A::ThisWay(tw)
        | A::ThisWayBy { what: tw, .. }
        | A::PlayersThisWay(tw)
        | A::HighestThisWay(tw) => match tw {
            TW::Died(f)
            | TW::Destroyed(f)
            | TW::ExiledFromBattlefield(f)
            | TW::ReturnedToHand(f)
            | TW::DiscardedMatching(f)
            | TW::ExiledFromLibrary(f)
            | TW::Milled(f)
            | TW::Revealed(f)
            | TW::ExiledFromGraveyard(f)
            | TW::Exiled(f) => filter_amount_depth_exceeds(f, depth),
            _ => false,
        },
        A::Half { base: a, .. }
        | A::Divided { base: a, .. }
        | A::Times { base: a, .. }
        | A::Plus { base: a, .. }
        | A::Negated(a)
        | A::SaturatingSub { base: a, .. }
        | A::ConstantMinus { subtract: a, .. } => amount_filter_depth_exceeds(a, depth + 1),
        A::Sum { left, right } | A::Difference { left, right } => {
            amount_filter_depth_exceeds(left, depth + 1)
                || amount_filter_depth_exceeds(right, depth + 1)
        }
        A::IfCondition {
            condition,
            then,
            otherwise,
        } => {
            condition_filter_depth_exceeds(condition, depth + 1)
                || amount_filter_depth_exceeds(then, depth + 1)
                || amount_filter_depth_exceeds(otherwise, depth + 1)
        }
        _ => false,
    }
}

fn condition_filter_depth_exceeds(cond: &baylee_cards_dsl::Condition, depth: u8) -> bool {
    use baylee_cards_dsl::Condition as C;
    if depth >= 8 {
        return true;
    }
    match cond {
        C::AmountAtLeast(a, _) | C::AmountIsEven(a) => amount_filter_depth_exceeds(a, depth),
        C::AmountCompare { left, right, .. } => {
            amount_filter_depth_exceeds(left, depth) || amount_filter_depth_exceeds(right, depth)
        }
        C::ControlCount(f, _)
        | C::ControlCountExceptEvent(f, _)
        | C::ControlCountAtMost(f, _)
        | C::BattlefieldCount(f, _)
        | C::BattlefieldCountAtMost(f, _)
        | C::ControlDistinctNames(f, _)
        | C::OpponentControlCount(f, _)
        | C::OpponentControlCountAtMost(f, _)
        | C::OpponentControlsMore(f)
        | C::OpponentControlsMoreBy(f, _)
        | C::ControlMoreThanEachOtherPlayer(f)
        | C::SomeDefendingPlayerControlsNone(f)
        | C::ChosenOpponentControls(f)
        | C::ChosenColorIsUniqueMostCommon(f)
        | C::AllMatchShareColor(f)
        | C::TargetSpellWouldDestroy(f)
        | C::GraveyardCardsAbove(f, _)
        | C::SourceMatches(f)
        | C::AttachedMatches(f)
        | C::CanSacrifice(f)
        | C::SacrificedForCost(f)
        | C::DiscardedForCost(f)
        | C::ObjectMatches { filter: f, .. } => filter_amount_depth_exceeds(f, depth),
        C::EventBlockedByOthers { some, none } => {
            filter_amount_depth_exceeds(some, depth) || filter_amount_depth_exceeds(none, depth)
        }
        C::Not(inner) | C::TriggerOnly(inner) => condition_filter_depth_exceeds(inner, depth + 1),
        C::All(parts) | C::Any(parts) => parts
            .iter()
            .any(|p| condition_filter_depth_exceeds(p, depth + 1)),
        _ => false,
    }
}

fn hash_modifier(h: &mut Hasher, modifier: &baylee_cards_dsl::Modifier) {
    // Derived Hash walks every modifier payload, including granted costs,
    // effects, triggers and counter kinds which the old tag table omitted.
    std::hash::Hash::hash(modifier, h);
}

/// Writes a counter kind into a hash.
///
/// A function rather than the one-byte tag it used to be, because a P/T
/// counter carries two numbers: `Plus { power: 0, toughness: 1 }` and
/// `Plus { power: 1, toughness: 0 }` are different counters and folding
/// them onto one byte would make two different boards hash alike.
fn hash_counter(h: &mut Hasher, kind: CounterKind) {
    match kind {
        CounterKind::Plus { power, toughness } => {
            h.u8(1);
            h.u8(power);
            h.u8(toughness);
        }
        CounterKind::Minus { power, toughness } => {
            h.u8(2);
            h.u8(power);
            h.u8(toughness);
        }
        CounterKind::Loyalty => h.u8(3),
        CounterKind::Lore => h.u8(4),
        CounterKind::Time => h.u8(5),
        CounterKind::Charge => h.u8(6),
        CounterKind::Poison => h.u8(7),
        CounterKind::Energy => h.u8(8),
        CounterKind::Bore => h.u8(19),
        CounterKind::Rad => h.u8(9),
        CounterKind::Lifelink => h.u8(10),
        CounterKind::Deathtouch => h.u8(22),
        CounterKind::Level => h.u8(11),
        CounterKind::Flying => h.u8(13),
        CounterKind::Shadow => h.u8(14),
        CounterKind::Indestructible => h.u8(15),
        CounterKind::Hone => h.u8(16),
        CounterKind::Stun => h.u8(17),
        CounterKind::Finality => h.u8(18),
        CounterKind::Shield => h.u8(20),
        CounterKind::Defense => h.u8(21),
        CounterKind::FirstStrike => h.u8(23),
        CounterKind::DoubleStrike => h.u8(24),
        CounterKind::Haste => h.u8(25),
        CounterKind::Hexproof => h.u8(26),
        CounterKind::Menace => h.u8(27),
        CounterKind::Reach => h.u8(28),
        CounterKind::Trample => h.u8(29),
        CounterKind::Vigilance => h.u8(30),
        // The id is hashed whole. Folding it modulo 100 was safe while every
        // tag was one byte and is not worth keeping now that the function
        // writes as many as it likes.
        CounterKind::Custom(id) => {
            h.u8(12);
            h.u16(id);
        }
    }
}

pub(crate) fn mana_cost_fingerprint(cost: &baylee_core::mana::ManaCost) -> u64 {
    let mut h = Hasher::new();
    hash_mana_cost(&mut h, cost);
    h.finish()
}

/// Fixed-width structural hashing for continuation state shared with wasm.
pub(crate) fn structural_fingerprint(value: &impl Hash) -> u64 {
    let mut h = Hasher::new();
    value.hash(&mut h);
    h.finish()
}

fn hash_mana_cost(h: &mut Hasher, cost: &baylee_core::mana::ManaCost) {
    // The cost is counted (`ManaCost`): how many kinds it holds, then one
    // five-byte record per kind, its tag, what names it and how many of it,
    // rather than one per symbol. The count fits a byte, and a byte is what
    // an empty cost, most objects' (tokens'), costs the stream: a wider
    // prefix measured 7 % slower on `snapshot_hash_3k_tokens`.
    h.u8(cost.kinds());
    cost.for_each_run(|symbol, count| {
        let [count_lo, count_hi] = count.to_le_bytes();
        let (tag, first, second) = match symbol {
            ManaSymbol::Generic(amount) => {
                // Always one generic symbol: its amount says it all.
                let [w0, w1, w2, w3] = amount.to_le_bytes();
                h.put([0, w0, w1, w2, w3]);
                return;
            }
            ManaSymbol::Colorless => (1, 0, 0),
            ManaSymbol::White => (2, 0, 0),
            ManaSymbol::Blue => (3, 0, 0),
            ManaSymbol::Black => (4, 0, 0),
            ManaSymbol::Red => (5, 0, 0),
            ManaSymbol::Green => (6, 0, 0),
            ManaSymbol::Hybrid(pair) => (7, pair.first() as u8, pair.second() as u8),
            ManaSymbol::TwoOrColor(color) => (8, color as u8, 0),
            ManaSymbol::Phyrexian(color) => (9, color as u8, 0),
            ManaSymbol::HybridPhyrexian(pair) => (10, pair.first() as u8, pair.second() as u8),
            ManaSymbol::Snow => (11, 0, 0),
            ManaSymbol::Variable(variable) => (12, variable as u8, 0),
            ManaSymbol::HalfGeneric => (13, 0, 0),
            ManaSymbol::Infinite => (14, 0, 0),
        };
        h.put([tag, first, second, count_lo, count_hi]);
    });
}
