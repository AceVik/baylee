//! Token creation: plain tokens, copies, per-count sizing, Amass, and
//! the shared token factory.

#[allow(clippy::wildcard_imports)] // family modules share the resolve vocabulary
use super::*;
use crate::text_changes::TextChangeMap;
use baylee_core::ids::DamageSourceRef;

pub(in crate::resolve) mod copy_tokens;
mod instead;

#[derive(Clone, Copy, Default)]
struct TokenEntry {
    tapped: bool,
    temporary_haste_source: Option<ObjectId>,
    attach: Option<baylee_core::ids::TargetRef>,
}

/// Records tokens created by the current instruction in `res.subject.found`
/// (`Token.RememberTokens`) so follow-up instructions (`RepeatEachObject {
/// only_found: true }`, `ChooseCardEx { zone: ChooseZone::Found }`,
/// `UntapFound`, etc.) can act on them without altering `ThisWay` counters or
/// clobbering `res.event_object`.
pub(super) fn remember_created_tokens(state: &GameState, res: &mut Resolution, made: &[ObjectId]) {
    res.subject.found.clear();
    for &id in made {
        if let Some(reference) = crate::entry::battlefield_reference(state, id) {
            res.subject.found.push(reference);
        }
    }
}

/// Executes one token-creation effect.
#[allow(clippy::too_many_lines)] // the family is one flat table
pub(super) fn exec(state: &mut GameState, res: &mut Resolution, op: Effect) -> Option<Pending> {
    let you = res.controller;
    match op {
        Effect::CreateTokenForTargetController { token } => {
            if let Some(&target_id) = res.targets.first() {
                // Crib Swap and An Offer You Can't Refuse hand the tokens to
                // the player whose permanent or spell was answered, so the
                // replacement is read off *them*: CR 614.1 asks whose control
                // the tokens would be created under, not whose spell is
                // creating them. My Doubling Season must not double the
                // Shapeshifter my own removal hands them, and theirs must.
                //
                // "Its controller" once the sentence before has exiled it:
                // the controller it had as it last existed on the
                // battlefield (CR 608.2h), not the field on the exiled card.
                let controller = state.last_known_controller(target_id).unwrap_or(you);
                let made = create_tokens_with_text(state, controller, token, None, 1, res.text);
                remember_created_tokens(state, res, &made);
            } else {
                res.subject.found.clear();
            }
            None
        }
        Effect::Amass {
            token,
            subtype,
            amount,
        } => super::amass::start(state, res, token, subtype, amount),
        Effect::CreateTokenCopyOf {
            target,
            kicked_bonus,
        } => {
            let original = match target {
                Some(_) => res
                    .targets
                    .first()
                    .and_then(|&id| state.source_identity(id)),
                None => subjects::source(state, res),
            };
            let kicked = state
                .object(res.on_stack)
                .is_some_and(crate::object::GameObject::kicked);
            let count = 1 + if kicked { u32::from(kicked_bonus) } else { 0 };
            // Copiable values, not `base`: a token copy of a Cursed Mirror
            // that became an Elf is a copy of the Elf (CR 707.2), and `base`
            // is the artifact underneath it.
            if let Some(reference) = original {
                let made = create_modified_token_copies_for(state, res, you, reference, &[], count);
                remember_created_tokens(state, res, &made);
            } else {
                res.subject.found.clear();
            }
            None
        }
        Effect::Populate => {
            let options: Vec<ObjectId> = state
                .battlefield_seen()
                .filter(|id| {
                    state.object(*id).is_some_and(|o| {
                        o.card.is_none()
                            && o.controller == you
                            && o.characteristics()
                                .types
                                .contains(baylee_core::types::TypeSet::CREATURE)
                    })
                })
                .collect();
            if options.is_empty() {
                res.subject.found.clear();
                return None;
            }
            res.awaiting = Some(AwaitingOp::Populate);
            Some(Pending::ChooseCards {
                player: you,
                options,
                min: 1,
                max: 1,
                prompt: ChoicePrompt::Generic,
                total: None,
            })
        }
        Effect::CreateTokenCopyOfFirstToken => {
            let token = state.battlefield_seen().find(|id| {
                state.object(*id).is_some_and(|o| {
                    o.card.is_none()
                        && o.controller == you
                        && o.characteristics()
                            .types
                            .contains(baylee_core::types::TypeSet::CREATURE)
                })
            });
            if let Some(id) = token
                && let Some(base) = crate::layers::copiable_values(state, id)
            {
                let made = create_token_copies(state, you, id, &base, 1);
                remember_created_tokens(state, res, &made);
            } else {
                res.subject.found.clear();
            }
            None
        }
        Effect::CreateTokenCopyOfTarget {
            mods,
            sacrifice_at_next_end_step,
        } => {
            if let Some(original) = res.targets.first().copied() {
                let made = create_modified_token_copies(state, res, original, mods, 1);
                remember_created_tokens(state, res, &made);
                // One delayed trigger per token, naming that token and no
                // other object: a token that has left and been replaced is
                // not "it" (CR 400.7), and the version says so.
                if sacrifice_at_next_end_step {
                    copy_tokens::sacrifice_at_next_end_step(state, res, you, &made);
                }
            } else {
                res.subject.found.clear();
            }
            None
        }
        Effect::CreateTokenCopiesOfGraveyard {
            player,
            filter,
            mods,
        } => {
            let mut originals = Vec::new();
            for owner in players_of(player, state, you, res) {
                originals.extend(
                    state
                        .zones
                        .list(crate::zone::ZoneLocation::Graveyard(owner))
                        .iter()
                        .copied()
                        .filter(|id| {
                            state.object(*id).is_some_and(|object| {
                                object.zone == crate::zone::Zone::Graveyard
                                    && eval::matches_with_context(
                                        filter,
                                        state,
                                        object,
                                        you,
                                        res.rule_context(),
                                    )
                            })
                        }),
                );
            }
            // COMPAT(rules_revision 9): each graveyard card used to make
            // its own token before the next card was copied.
            if state.rules_revision >= 9 && originals.len() > 1 {
                let copies: Vec<_> = originals
                    .iter()
                    .filter_map(|&id| state.source_identity(id).map(|r| (r, you)))
                    .collect();
                let made = copy_group(state, res, copies, mods, 1);
                remember_created_tokens(state, res, &made);
                return None;
            }
            let mut all_made = Vec::new();
            for original in originals {
                all_made.extend(create_modified_token_copies(state, res, original, mods, 1));
            }
            remember_created_tokens(state, res, &all_made);
            None
        }
        Effect::CreateTokenCopyOfSource { mods } => {
            if let Some(original) = subjects::source(state, res) {
                let made = create_modified_token_copies_for(state, res, you, original, mods, 1);
                remember_created_tokens(state, res, &made);
            } else {
                res.subject.found.clear();
            }
            None
        }
        Effect::CreateTokenCopyOfEquipped { kicked_bonus, mods } => {
            let kicked = state
                .object(res.on_stack)
                .is_some_and(crate::object::GameObject::kicked);
            let count = 1 + if kicked { u32::from(kicked_bonus) } else { 0 };
            if let Some(equipped) = state.object(res.source).and_then(|o| o.attached_to) {
                let made = create_modified_token_copies(state, res, equipped, mods, count);
                remember_created_tokens(state, res, &made);
            } else {
                res.subject.found.clear();
            }
            None
        }
        Effect::CreateTokensFor {
            player,
            token,
            amount,
        } => {
            // Each player's own number, all of them counted before the first
            // token is there ("its controller creates" one for each of them).
            let counts: smallvec::SmallVec<[(PlayerId, u32); 4]> =
                players_of(player, state, you, res)
                    .into_iter()
                    .map(|who| (who, amount_for_player(&amount, state, you, res, who)))
                    .collect();
            let mut all_made = Vec::new();
            for (controller, count) in counts {
                all_made.extend(create_tokens_with_text(
                    state, controller, token, None, count, res.text,
                ));
            }
            remember_created_tokens(state, res, &all_made);
            None
        }
        Effect::CreateTokenN { token, amount } => {
            let count = amount2(&amount, state, you, res);
            // The reader writes repeated investigations as a count of the
            // standard Clue. Each one is a separate creation for replacements
            // such as Peregrin Took (CR 701.16a, 614.5). Read X just once.
            // COMPAT(rules_revision 9): earlier games made one batch.
            let made = if state.rules_revision >= 9
                && count > 1
                && token.subtypes == [baylee_core::generated::subtypes::artifact::CLUE]
                && token.name == "Clue"
            {
                let mut made = Vec::new();
                for _ in 0..count {
                    made.extend(create_tokens_with_text(
                        state, you, token, None, 1, res.text,
                    ));
                    if state.numeric_failure.is_some() || state.has_left(you) {
                        break;
                    }
                }
                made
            } else {
                create_tokens_with_text(state, you, token, None, count, res.text)
            };
            remember_created_tokens(state, res, &made);
            None
        }
        Effect::CreateTokenModified {
            token,
            amount,
            tapped,
            haste,
        } => {
            let count = amount2(&amount, state, you, res);
            let made = create_tokens_entering(
                state,
                you,
                token,
                None,
                count,
                res.text,
                TokenEntry {
                    tapped,
                    temporary_haste_source: haste.then_some(res.source),
                    attach: None,
                },
            );
            remember_created_tokens(state, res, &made);
            None
        }
        Effect::CreateTokenAttacking {
            token,
            amount,
            sacrifice_at_next_end_step,
        } => create_attacking_tokens(state, res, you, token, &amount, sacrifice_at_next_end_step),
        Effect::Mobilize(amount) => create_attacking_tokens(
            state,
            res,
            you,
            &baylee_cards_dsl::WARRIOR_1_1_RED,
            &amount,
            true,
        ),
        Effect::Fabricate { count, token } => {
            super::token_choices::fabricate(state, res, count, token)
        }
        Effect::Endure(amount) => super::token_choices::endure(state, res, &amount),
        Effect::CreateTokenThenAttachSelf { token } => {
            super::token_choices::living_weapon(state, res, token)
        }
        Effect::CreateTokenThenCounters {
            token,
            kind,
            amount,
        } => {
            let created = create_tokens_with_text(state, you, token, None, 1, res.text);
            remember_created_tokens(state, res, &created);
            let n = u16::try_from(amount2(&amount, state, you, res)).unwrap_or(u16::MAX);
            for id in created {
                crate::entry::put_counters(state, res.controller, id, kind, n);
            }
            None
        }
        Effect::CreateTokenPtPerCount {
            token,
            filter,
            p,
            t,
        } => {
            // One effect per token: `EffectFilter::ObjectIs` names exactly
            // one object, so a doubled token that shared its twin's effect
            // would be the printed 0/0 the definition leaves behind.
            let created = create_tokens_with_text(state, you, token, None, 1, res.text);
            remember_created_tokens(state, res, &created);
            for id in created {
                let modifier = baylee_cards_dsl::Modifier::ModifyPTPerCount { filter, p, t };
                let list = state
                    .printed_ability_list(id)
                    .expect("new token has its rules");
                let index = list.abilities.len() + list.runtime_statics().len();
                let list = list.with_runtime_static(crate::copiable_abilities::RuntimeStatic {
                    modifier,
                    base_text: res.text,
                });
                state
                    .object_mut(id)
                    .expect("new token exists")
                    .take_abilities(list);
                let ts = state.next_timestamp();
                let effect = state.effects.register(crate::effects::ContinuousEffect {
                    id: baylee_core::ids::EffectId::new(0),
                    source: Some(id),
                    controller: you,
                    origin: crate::effects::EffectOrigin::Static,
                    layer: baylee_cards_dsl::Layer::PtModify,
                    timestamp: ts,
                    duration: baylee_cards_dsl::Duration::WhileSourceOnBattlefield,
                    filter: crate::effects::EffectFilter::object(state, id),
                    modifier,
                });
                state.effect_text_overrides.push((
                    effect,
                    crate::text_changes::TextOrigin::Ability {
                        source: state.source_identity(id).expect("new token identity"),
                        index: u32::try_from(index).expect("ability index fits u32"),
                        base: res.text,
                    },
                ));
            }
            None
        }
        Effect::CreateToken { token } => {
            let made = create_tokens_with_text(state, res.controller, token, None, 1, res.text);
            remember_created_tokens(state, res, &made);
            None
        }
        Effect::Incubate { who, count } => {
            let n = u16::try_from(amount2(&count, state, you, res)).unwrap_or(u16::MAX);
            let mut all_made = Vec::new();
            for controller in players_of(who, state, you, res) {
                let created = create_tokens_with_text(
                    state,
                    controller,
                    &baylee_cards_dsl::INCUBATOR_TOKEN,
                    None,
                    1,
                    res.text,
                );
                for &id in &created {
                    crate::entry::put_entry_counters(
                        state,
                        id,
                        baylee_cards_dsl::CounterKind::P1P1,
                        n,
                    );
                }
                all_made.extend(created);
            }
            remember_created_tokens(state, res, &all_made);
            None
        }
        Effect::CreateTokenCopyOfDeparted { amount, mods } => {
            copy_tokens::create_of_departed(state, res, amount, mods)
        }
        Effect::CreateTokenCopy {
            target,
            controller,
            amount,
            mods,
            tapped,
            attacking,
            haste_until_eot,
            cleanup,
        } => copy_tokens::create_for_target(
            state,
            res,
            target,
            controller,
            amount,
            copy_tokens::TokenCopySpec {
                mods,
                tapped,
                attacking,
                haste_until_eot,
                cleanup,
            },
        ),
        Effect::ChooseAndCreateTokenCopy {
            filter,
            amount,
            mods,
            tapped,
            attacking,
            haste_until_eot,
            cleanup,
        } => copy_tokens::choose_and_create(
            state,
            res,
            filter,
            amount,
            copy_tokens::TokenCopySpec {
                mods,
                tapped,
                attacking,
                haste_until_eot,
                cleanup,
            },
        ),
        Effect::CreateTokenFromLinked { token } => {
            if state.rules_revision >= 9 {
                let made = tokens_from_linked_cards(state, res, token);
                remember_created_tokens(state, res, &made);
                return None;
            }
            // COMPAT(rules_revision 9): only the first card linked by the
            // source's arena id counted, even across a blink.
            let mut owner = None;
            let mut cmc = 0;
            'scan: for seat in 0..state.players.len() {
                let p = PlayerId::new(seat as u8);
                for &card in state.zones.list(ZoneLocation::Exile(p)) {
                    if state.object(card).is_some_and(|o| {
                        o.riders
                            .iter()
                            .any(|r| matches!(r, crate::object::Rider::Linked { host, .. } if *host == res.source))
                    }) {
                        owner = Some(p);
                        cmc = state
                            .object(card)
                            .map_or(0, |o| o.characteristics().mana_value());
                        break 'scan;
                    }
                }
            }
            if let Some(owner) = owner {
                let made =
                    create_tokens_with_text(state, owner, token, Some(cmc as i16), 1, res.text);
                remember_created_tokens(state, res, &made);
            } else {
                res.subject.found.clear();
            }
            None
        }
        Effect::CreateTokenSized {
            token,
            amount,
            power,
            toughness,
            who,
            tapped,
            attacking,
            haste_until_eot,
            cleanup,
        } => {
            let count = amount2(&amount, state, you, res);
            if count == 0 {
                res.subject.found.clear();
                return None;
            }
            let p = i16::try_from(amount2(&power, state, you, res)).unwrap_or(i16::MAX);
            let t = i16::try_from(amount2(&toughness, state, you, res)).unwrap_or(i16::MAX);
            let entry = TokenEntry {
                tapped,
                temporary_haste_source: haste_until_eot.then_some(res.source),
                attach: None,
            };
            let has_size = token.types.contains(baylee_core::types::TypeSet::CREATURE)
                || token.power.is_some()
                || token.toughness.is_some();
            let mut all_made = Vec::new();
            let mut attacking_made = Vec::new();
            for recipient in players_of(who, state, you, res) {
                let made = create_tokens_entering_pt(
                    state,
                    recipient,
                    token,
                    has_size.then_some((p, t)),
                    count,
                    res.text,
                    entry,
                );
                copy_tokens::schedule_cleanup(state, res, recipient, &made, cleanup);
                all_made.extend(made.iter().copied());
                if attacking && recipient == you {
                    attacking_made.extend(made);
                }
            }
            remember_created_tokens(state, res, &all_made);
            if attacking && !attacking_made.is_empty() {
                super::attacking_tokens::start(state, res, attacking_made)
            } else {
                None
            }
        }
        _ => unreachable!("not a token effect"),
    }
}

/// Copies the incarnation selected from the battlefield or graveyard.
fn create_modified_token_copies(
    state: &mut GameState,
    res: &Resolution,
    original: ObjectId,
    mods: &[baylee_cards_dsl::CopyMod],
    count: u32,
) -> Vec<ObjectId> {
    let Some(reference) = state.source_identity(original) else {
        return Vec::new();
    };
    create_modified_token_copies_for(state, res, res.controller, reference, mods, count)
}

fn copy_abilities(
    state: &GameState,
    res: &Resolution,
    copied: crate::object::AbilityList,
    mods: &[baylee_cards_dsl::CopyMod],
) -> crate::object::AbilityList {
    let own = state
        .printed_ability_list(res.source)
        .unwrap_or_else(|| copied.clone());
    let index = state
        .object(res.on_stack)
        .and_then(|o| o.ability)
        .map_or(0, |a| a.index);
    crate::copiable_abilities::compose(copied, &own, index, mods, None)
}

pub(super) fn create_modified_token_copies_for(
    state: &mut GameState,
    res: &Resolution,
    controller: PlayerId,
    reference: DamageSourceRef,
    mods: &[baylee_cards_dsl::CopyMod],
    count: u32,
) -> Vec<ObjectId> {
    let Some((base, copied)) = crate::copiable_abilities::copy_snapshot(state, reference) else {
        return Vec::new();
    };
    if mods.is_empty() {
        return create_token_copies_from(state, controller, reference, &base, count);
    }
    let mut modified = (*base).clone();
    for modifier in mods {
        apply_copy_mod_with_names(&mut modified, modifier, res.text, Some(&mut state.names));
    }
    let types = modified.types;
    let modified = std::sync::Arc::new(modified);
    let made = create_token_copies_from(state, controller, reference, &modified, count);
    // What a replacement created beside the copies or instead of them is no
    // copy and has none of the exceptions' abilities (CR 614.1a, 707.9a).
    // COMPAT(rules_revision 6): below it every token made here took them.
    let copies: Vec<ObjectId> = made
        .iter()
        .copied()
        .filter(|id| {
            state.rules_revision < 6
                || state
                    .object(*id)
                    .is_some_and(|object| std::sync::Arc::ptr_eq(&object.base, &modified))
        })
        .collect();
    // Copy exceptions also suppress the abilities defining the replaced values
    // (CR 707.9d), before the next projection or entry trigger scan.
    let abilities = copy_abilities(state, res, copied, mods);
    for id in &copies {
        if let Some(object) = state.object_mut(*id) {
            object.take_abilities(abilities.clone());
        }
    }
    // No rules processing intervenes before these entry counters are placed.
    // Each token receives them through the replacement path, independently of
    // the token multiplier. They must not enter the copied base or ability list.
    for &id in &made {
        for modifier in mods {
            if matches!(modifier, baylee_cards_dsl::CopyMod::EnterTapped) {
                state.set_tapped(id, true);
            }
            if let Some((kind, amount)) =
                crate::copiable_abilities::copy_entry_counter(modifier, types, res.x.unwrap_or(0))
                && amount > 0
            {
                crate::entry::put_counters(state, controller, id, kind, amount);
            }
        }
    }
    made
}

#[cfg(test)]
pub(super) fn apply_copy_mod_with_text(
    base: &mut Characteristics,
    modifier: &baylee_cards_dsl::CopyMod,
    text: TextChangeMap,
) {
    apply_copy_mod_with_names(base, modifier, text, None);
}

pub(super) fn apply_copy_mod_with_names(
    base: &mut Characteristics,
    modifier: &baylee_cards_dsl::CopyMod,
    text: TextChangeMap,
    names: Option<&mut crate::state::Names>,
) {
    let previous = base.clone();
    crate::copiable_abilities::apply_characteristic_exceptions_with_names(
        base,
        &previous,
        std::slice::from_ref(modifier),
        text,
        names,
    );
}

/// The door every token-creating effect goes through, and the only place
/// CR 614.1 is read.
///
/// `count` is what the effect asks for; what arrives is that many times the
/// recipient's multiplier, because "if one or more tokens would be created
/// under **your** control" is a statement about who ends up with them and
/// says nothing about whose effect is creating them. So `controller` is the
/// player the tokens are created under — the exiled creature's controller
/// for Crib Swap, the exiled card's owner for Skyclave Apparition — and not
/// the resolving effect's own.
///
/// `size` is for a token the effect measures rather than the definition
/// printing it. Skyclave Apparition's Illusion is "X/X, where X is the
/// exiled card's mana value": the definition deliberately leaves power and
/// toughness unset and this is what fills them in. Overriding here rather
/// than copying the definition and editing it is what keeps the token's
/// identity — a copy is a different `TokenDef` with no registry entry, and
/// the art key would be lost.
#[doc(hidden)]
pub fn create_tokens(
    state: &mut GameState,
    controller: PlayerId,
    token: &'static baylee_cards_dsl::TokenDef,
    size: Option<i16>,
    count: u32,
) -> Vec<ObjectId> {
    create_tokens_with_text(
        state,
        controller,
        token,
        size,
        count,
        TextChangeMap::IDENTITY,
    )
}

/// "For each [of those permanents], its controller creates [tokens]": one
/// creation for each player, of all the tokens that are theirs, so a
/// replacement sees them all. `false`, and nothing done, for instructions
/// that say anything else.
pub(super) fn create_for_each_remembered(
    state: &mut GameState,
    res: &mut Resolution,
    effects: &[Effect],
    steps: &[super::wave3_ops::RepeatStep],
) -> bool {
    let [
        Effect::CreateTokensFor {
            player: PlayerRel::EventPlayer | PlayerRel::ControllerOfEvent,
            token,
            amount: Amount::Fixed(each),
        },
    ] = effects
    else {
        return false;
    };
    let mut counts: smallvec::SmallVec<[(PlayerId, u32); 4]> = smallvec::SmallVec::new();
    for step in steps {
        let super::wave3_ops::RepeatStep::Remembered(permanent) = step else {
            continue;
        };
        let player = permanent.lki.controller;
        match counts.iter_mut().find(|(who, _)| *who == player) {
            Some((_, count)) => *count = count.saturating_add(*each),
            None => counts.push((player, *each)),
        }
    }
    counts.sort_by_key(|(player, _)| state.apnap_distance(*player));
    let mut made = Vec::new();
    for (player, count) in counts {
        made.extend(create_tokens_with_text(
            state, player, token, None, count, res.text,
        ));
    }
    remember_created_tokens(state, res, &made);
    true
}

pub(super) fn create_tokens_with_text(
    state: &mut GameState,
    controller: PlayerId,
    token: &'static baylee_cards_dsl::TokenDef,
    size: Option<i16>,
    count: u32,
    text: TextChangeMap,
) -> Vec<ObjectId> {
    create_tokens_entering(
        state,
        controller,
        token,
        size,
        count,
        text,
        TokenEntry::default(),
    )
}

pub(super) fn create_tokens_attached(
    state: &mut GameState,
    controller: PlayerId,
    token: &'static baylee_cards_dsl::TokenDef,
    count: u32,
    text: TextChangeMap,
    attach: Option<baylee_core::ids::TargetRef>,
) -> Vec<ObjectId> {
    create_tokens_entering(
        state,
        controller,
        token,
        None,
        count,
        text,
        TokenEntry {
            attach,
            ..TokenEntry::default()
        },
    )
}

static GIFT_ANY_COLOR: &[baylee_core::mana::ManaColor] = &[
    baylee_core::mana::ManaColor::White,
    baylee_core::mana::ManaColor::Blue,
    baylee_core::mana::ManaColor::Black,
    baylee_core::mana::ManaColor::Red,
    baylee_core::mana::ManaColor::Green,
];

static GIFT_TREASURE_ABILITIES: &[baylee_cards_dsl::AbilityDef] =
    &[baylee_cards_dsl::mana_ability!(
        baylee_cards_dsl::cost!(TapSelf, SacrificeSelf),
        &[baylee_cards_dsl::Effect::mana_choice(GIFT_ANY_COLOR)]
    )];

static GIFT_FOOD_ABILITIES: &[baylee_cards_dsl::AbilityDef] = &[baylee_cards_dsl::activated!(
    baylee_cards_dsl::cost!("{2}", TapSelf, SacrificeSelf),
    &[baylee_cards_dsl::Effect::gain_life(3)]
)];

static GIFT_FOOD: baylee_cards_dsl::TokenDef = baylee_cards_dsl::TokenDef {
    name: "Food",
    types: baylee_core::types::TypeSet::ARTIFACT,
    subtypes: &[baylee_core::generated::subtypes::artifact::FOOD],
    abilities: GIFT_FOOD_ABILITIES,
    scryfall_id: "bf36408d-ed85-497f-8e68-d3a922c388a0",
    ..baylee_cards_dsl::TokenDef::DEFAULT
};

static GIFT_TREASURE: baylee_cards_dsl::TokenDef = baylee_cards_dsl::TokenDef {
    name: "Treasure",
    types: baylee_core::types::TypeSet::ARTIFACT,
    subtypes: &[baylee_core::generated::subtypes::artifact::TREASURE],
    abilities: GIFT_TREASURE_ABILITIES,
    scryfall_id: "0559f9f3-eff0-465d-93c1-e875a8afe87f",
    ..baylee_cards_dsl::TokenDef::DEFAULT
};

static GIFT_FISH_1_1_BLUE: baylee_cards_dsl::TokenDef = baylee_cards_dsl::TokenDef {
    name: "Fish",
    colors: baylee_core::color::ColorSet::from_slice(&[baylee_core::color::Color::Blue]),
    types: baylee_core::types::TypeSet::CREATURE,
    subtypes: &[baylee_core::generated::subtypes::creature::FISH],
    power: Some(1),
    toughness: Some(1),
    ..baylee_cards_dsl::TokenDef::DEFAULT
};

static GIFT_OCTOPUS_8_8_BLUE: baylee_cards_dsl::TokenDef = baylee_cards_dsl::TokenDef {
    name: "Octopus",
    colors: baylee_core::color::ColorSet::from_slice(&[baylee_core::color::Color::Blue]),
    types: baylee_core::types::TypeSet::CREATURE,
    subtypes: &[baylee_core::generated::subtypes::creature::OCTOPUS],
    power: Some(8),
    toughness: Some(8),
    ..baylee_cards_dsl::TokenDef::DEFAULT
};

/// Delivers the promised `kind` gift to [`super::gift_recipient_of_resolution`]
/// and records [`GameEvent::GiftGiven`] (`CR 702.174a–i`).
pub(super) fn deliver_gift(
    state: &mut GameState,
    res: &Resolution,
    kind: baylee_cards_dsl::GiftKind,
) {
    let Some(recipient) =
        super::gift_recipient_of_resolution(state, res).filter(|seat| !state.has_left(*seat))
    else {
        return;
    };
    match kind {
        baylee_cards_dsl::GiftKind::Card => {
            state.draw_cards(recipient, 1);
        }
        baylee_cards_dsl::GiftKind::Food => {
            create_tokens_with_text(state, recipient, &GIFT_FOOD, None, 1, res.text);
        }
        baylee_cards_dsl::GiftKind::TappedFish => {
            create_tokens_entering(
                state,
                recipient,
                &GIFT_FISH_1_1_BLUE,
                None,
                1,
                res.text,
                TokenEntry {
                    tapped: true,
                    ..TokenEntry::default()
                },
            );
        }
        baylee_cards_dsl::GiftKind::Treasure => {
            create_tokens_with_text(state, recipient, &GIFT_TREASURE, None, 1, res.text);
        }
        baylee_cards_dsl::GiftKind::Octopus => {
            create_tokens_with_text(state, recipient, &GIFT_OCTOPUS_8_8_BLUE, None, 1, res.text);
        }
        baylee_cards_dsl::GiftKind::ExtraTurn => {
            state.extra_turns.push_front(recipient);
        }
    }
    state.journal.record(crate::event::GameEvent::GiftGiven {
        giver: res.controller,
        recipient,
    });
}

fn create_tokens_entering(
    state: &mut GameState,
    controller: PlayerId,
    token: &'static baylee_cards_dsl::TokenDef,
    size: Option<i16>,
    count: u32,
    text: TextChangeMap,
    entry: TokenEntry,
) -> Vec<ObjectId> {
    create_tokens_entering_pt(
        state,
        controller,
        token,
        size.map(|s| (s, s)),
        count,
        text,
        entry,
    )
}

fn create_tokens_entering_pt(
    state: &mut GameState,
    controller: PlayerId,
    token: &'static baylee_cards_dsl::TokenDef,
    size: Option<(i16, i16)>,
    count: u32,
    text: TextChangeMap,
    entry: TokenEntry,
) -> Vec<ObjectId> {
    // The player a token is created under owns it (CR 111.2), and nothing
    // is created for a player who has left the game (CR 800.4b, 800.4d).
    if count == 0 || state.has_left(controller) {
        return Vec::new();
    }
    let batch = vec![ProspectiveToken::Def {
        token,
        size,
        text,
        entry,
        count,
    }];
    let Some((controller, batch)) = apply_token_replacements(state, controller, batch) else {
        state.numeric_failure = Some("token creation exceeds u32 objects");
        return Vec::new();
    };
    materialize_token_batch(state, controller, batch)
}

/// The same door for a token that is a **copy** of something already in
/// play, which has a set of characteristics where the others have a
/// definition.
///
/// A token copy is a token, so the same replacement applies: Rite of
/// Replication under a Doubling Season makes two copies, or ten when it was
/// kicked. It was the three copy branches reading no replacement at all
/// that made this a second door rather than one more argument — a
/// `TokenDef` and a copied set of characteristics are different inputs, and
/// a token built from the second carries no definition, which is the
/// engine's other notion of what a token is.
///
/// Carrying no card is not the same as carrying no rules text. CR 707.2
/// copies the original's abilities along with its characteristics, and
/// `original` is read for all three places those can live: a copy of a
/// Treasure keeps the definition, a copy of a copy keeps the list that copy
/// was given, and a copy of a card names the face whose printed abilities it
/// carries. The state's immutable rules cache supplies the current face's
/// definitions before any of the new objects is created.
/// Creates the copy of `token` that populate chose (CR 701.36a), from its
/// copiable values (CR 707.2).
pub(super) fn populate(state: &mut GameState, you: PlayerId, token: ObjectId) -> Vec<ObjectId> {
    if let Some(base) = crate::layers::copiable_values(state, token) {
        create_token_copies(state, you, token, &base, 1)
    } else {
        Vec::new()
    }
}

pub(super) fn create_token_copies(
    state: &mut GameState,
    controller: PlayerId,
    original: ObjectId,
    base: &std::sync::Arc<Characteristics>,
    count: u32,
) -> Vec<ObjectId> {
    let Some(reference) = state.source_identity(original) else {
        return Vec::new();
    };
    create_token_copies_from(state, controller, reference, base, count)
}

/// `count` tokens that would be created as copies of `reference`, which has
/// the copiable values `base`.
fn prospective_copy(
    state: &GameState,
    reference: DamageSourceRef,
    base: &std::sync::Arc<Characteristics>,
    count: u32,
) -> Option<ProspectiveToken> {
    let object = state.source_object(reference)?;
    Some(ProspectiveToken::copy_of(state, object, base, count))
}

fn create_token_copies_from(
    state: &mut GameState,
    controller: PlayerId,
    reference: DamageSourceRef,
    base: &std::sync::Arc<Characteristics>,
    count: u32,
) -> Vec<ObjectId> {
    // As `create_tokens` (CR 800.4b, 800.4d).
    if count == 0 || state.has_left(controller) {
        return Vec::new();
    }
    let Some(copy) = prospective_copy(state, reference, base, count) else {
        return Vec::new();
    };
    let batch = vec![copy];
    let Some((controller, batch)) = apply_token_replacements(state, controller, batch) else {
        state.numeric_failure = Some("token creation exceeds u32 objects");
        return Vec::new();
    };
    materialize_token_batch(state, controller, batch)
}

/// `Effect::CreateCopyOfEachRemembered`: one batch, so that all of the tokens
/// are created and enter at the same time.
pub(super) fn copy_each_remembered(state: &mut GameState, res: &mut Resolution) {
    let remembered: Vec<_> = state
        .object(res.on_stack)
        .into_iter()
        .flat_map(|ability| &ability.riders)
        .filter_map(|rider| match *rider {
            crate::object::Rider::DelayedReturnObject(reference) => Some(reference),
            _ => None,
        })
        .collect();
    let you = res.controller;
    let made = copy_group(state, res, remembered.into_iter().map(|r| (r, you)), &[], 1);
    remember_created_tokens(state, res, &made);
}

/// A copy per object, possibly followed by an instruction about all the
/// tokens just created ("Those tokens gain haste").
pub(super) struct CopyIteration {
    controller: PlayerRel,
    spec: copy_tokens::TokenCopySpec,
    follow_up: Option<Effect>,
}

pub(super) fn copy_iteration(body: &[Effect]) -> Option<CopyIteration> {
    let (copy, follow_up) = match body {
        [
            Effect::Sequence(
                [
                    copy,
                    after @ Effect::RepeatEachObject {
                        only_found: true,
                        then: [Effect::PumpEventObject { .. }],
                        ..
                    },
                ],
            ),
        ] => (copy, Some(*after)),
        [copy] => (copy, None),
        _ => return None,
    };
    let Effect::CreateTokenCopy {
        target: TargetSpec::EventObject,
        controller: controller @ (PlayerRel::You | PlayerRel::EventPlayer),
        amount: Amount::Fixed(1),
        mods,
        tapped,
        attacking,
        haste_until_eot,
        cleanup,
    } = *copy
    else {
        return None;
    };
    let spec = copy_tokens::TokenCopySpec {
        mods,
        tapped,
        attacking,
        haste_until_eot,
        cleanup,
    };
    spec.can_group().then_some(CopyIteration {
        controller,
        spec,
        follow_up,
    })
}

impl CopyIteration {
    pub(super) fn enters_attacking(&self) -> bool {
        self.spec.attacking
    }

    pub(super) fn create(
        self,
        state: &mut GameState,
        res: &mut Resolution,
        originals: impl IntoIterator<Item = (DamageSourceRef, PlayerId)>,
    ) -> Option<Pending> {
        if let Some(after) = self.follow_up {
            res.effects.insert(res.pc + 1, after);
        }
        let you = res.controller;
        let copies = originals.into_iter().map(|(r, player)| {
            (
                r,
                if self.controller == PlayerRel::You {
                    you
                } else {
                    player
                },
            )
        });
        self.spec.create_group(state, res, copies, 1)
    }
}

/// Snapshot all originals, then apply replacements once per recipient
/// before any new permanent can affect another recipient (CR 608.2f, 614.5).
fn copy_group(
    state: &mut GameState,
    res: &Resolution,
    originals: impl IntoIterator<Item = (DamageSourceRef, PlayerId)>,
    mods: &[baylee_cards_dsl::CopyMod],
    count: u32,
) -> Vec<ObjectId> {
    let mut groups: Vec<(PlayerId, Vec<ProspectiveToken>)> = Vec::new();
    for (reference, player) in originals {
        let Some((mut base, copied)) = crate::copiable_abilities::copy_snapshot(state, reference)
        else {
            continue;
        };
        for modifier in mods {
            apply_copy_mod_with_names(
                std::sync::Arc::make_mut(&mut base),
                modifier,
                res.text,
                Some(&mut state.names),
            );
        }
        let Some(mut item) = prospective_copy(state, reference, &base, count) else {
            continue;
        };
        if !mods.is_empty()
            && let ProspectiveToken::Copy { own, .. } = &mut item
        {
            *own = Some(copy_abilities(state, res, copied, mods));
        }
        if let Some((_, batch)) = groups.iter_mut().find(|(p, _)| *p == player) {
            batch.push(item);
        } else if !state.has_left(player) {
            groups.push((player, vec![item]));
        }
    }
    create_groups(state, groups)
}

/// Only cards still in exile with this incarnation and this pair of
/// abilities count (CR 607.2a, 607.5). A copied trigger can give several
/// answers. Each distinct owner creates one token with the same total X
/// (CR 607.3).
fn tokens_from_linked_cards(
    state: &mut GameState,
    res: &Resolution,
    token: &'static baylee_cards_dsl::TokenDef,
) -> Vec<ObjectId> {
    let mut owners = baylee_core::ids::SeatSet::new();
    let mut total = 0u32;
    for link in hidden_exile::linked(state, res) {
        if let Some(card) = state.object(link.object).filter(|o| o.is_card()) {
            owners.insert(card.owner);
            total = total.saturating_add(card.characteristics().mana_value());
        }
    }
    let size = i16::try_from(total).unwrap_or(i16::MAX);
    let groups = owners
        .iter()
        .filter(|&owner| !state.has_left(owner))
        .map(|owner| {
            let item = ProspectiveToken::Def {
                token,
                size: Some((size, size)),
                text: res.text,
                entry: TokenEntry::default(),
                count: 1,
            };
            (owner, vec![item])
        })
        .collect();
    create_groups(state, groups)
}

/// Apply every player's replacements before any of the tokens enter.
fn create_groups(
    state: &mut GameState,
    mut groups: Vec<(PlayerId, Vec<ProspectiveToken>)>,
) -> Vec<ObjectId> {
    for (player, batch) in &mut groups {
        let Some(replaced) = apply_token_replacements(state, *player, std::mem::take(batch)) else {
            state.numeric_failure = Some("token creation exceeds u32 objects");
            return Vec::new();
        };
        (*player, *batch) = replaced;
    }
    let mut made = Vec::new();
    for (player, batch) in groups {
        made.extend(materialize_token_batch(state, player, batch));
    }
    made
}

/// Puts a freshly created token onto the battlefield, which is a permanent
/// **entering** it (CR 111.1).
///
/// The journal entry is the point. A token is not moved between zones — it
/// is created where it lands, which is why this is not
/// [`GameState::move_object`], the one other place a `ZoneChanged` is
/// recorded: that one begins by removing the object from the zone it was in,
/// and a token has never been in one. But CR 603.6a asks whether a permanent
/// entered the battlefield and not how it got there, and the engine reads
/// that question off exactly this event — so a battlefield full of tokens
/// was arriving without anything on the board being told. Nesting Dovehawk
/// watches for a creature token entering and had never once seen one.
///
/// `from` is [`crate::zone::Zone::OutsideGame`], the only variant that means *no zone at
/// all* (CR 400.1). That side of the event is read by the leaves-, dies- and
/// exiled-from-battlefield triggers, every one of which wants
/// `Zone::Battlefield` there, so naming a zone the token was never in would
/// be both a lie and a trigger.
///
/// The other reader is [`Engine::apply_enter_modifiers`], which scans the
/// same entries: a token now takes the as-it-enters half of its own rules
/// text too. Nothing in the pool's token definitions has any — no `TokenDef`
/// carries a triggered ability at all — so today that reaches only a token
/// **copy**, which is handed the original's list.
///
/// [`Engine::apply_enter_modifiers`]: crate::Engine::apply_enter_modifiers
fn arrive(state: &mut GameState, id: ObjectId) {
    if let Some(object) = state.object_mut(id) {
        object.zone = crate::zone::Zone::OutsideGame;
    }
    if crate::entry::defer(state, id, ZonePosition::Top, Cause::Effect) {
        return;
    }
    state
        .zones
        .insert(id, ZoneLocation::Battlefield, ZonePosition::Top, true);
    if let Some(obj) = state.object_mut(id) {
        obj.zone = crate::zone::Zone::Battlefield;
    }
    // A permanent that just arrived has never been projected: the anthem it
    // is standing under, and any counter about to be placed on it, are both
    // invisible until something asks for the pass.
    state.invalidate_projections();
    state.per_turn.entered_battlefield.push(id);
    state.note_entry_history(id, None);
    state.journal.record(crate::event::GameEvent::ZoneChanged {
        object: id,
        from: crate::zone::Zone::OutsideGame,
        to: crate::zone::Zone::Battlefield,
        cause: crate::event::Cause::Effect,
        place: None,
    });
    state.record_attachment(id);
}

fn create_token_entering(
    state: &mut GameState,
    controller: PlayerId,
    token: &'static baylee_cards_dsl::TokenDef,
    size: Option<(i16, i16)>,
    text: TextChangeMap,
    entry: TokenEntry,
) -> ObjectId {
    // Every Zombie of the same kind shares one printed face: the board this
    // has to survive is thousands of them.
    let mut base = state.token_base_pt(token, size);
    if text != TextChangeMap::IDENTITY {
        let changed = std::sync::Arc::make_mut(&mut base);
        changed.colors = text.color_words(changed.colors);
        changed.subtypes = text.land_types(changed.subtypes);
        changed.keywords = text.keywords(changed.keywords);
    }
    let rules =
        crate::object::AbilityList::from_static(token.abilities, None, None).with_base_text(text);
    let ts = state.next_timestamp();
    let id = state.arena.insert_with(|id| {
        let mut obj = GameObject::new_bare(id, controller, ObjectKind::Permanent, base);
        obj.timestamp = ts;
        obj.controlled_since = ts;
        // What makes this a Treasure rather than a blank artifact: the
        // definition is where the token's abilities live, and it is the only
        // record of which token this is once the characteristics are copied
        // out of it.
        obj.token = Some(token);
        if text != TextChangeMap::IDENTITY {
            obj.take_abilities(rules);
        }
        obj
    });
    match entry.attach {
        Some(baylee_core::ids::TargetRef::Object(host))
            if subjects::on_battlefield(state, host) =>
        {
            if let Some(obj) = state.object_mut(id) {
                obj.attached_to = Some(host.object);
            }
        }
        Some(baylee_core::ids::TargetRef::Player(player)) if !state.has_left(player) => {
            if let Some(obj) = state.object_mut(id) {
                obj.set_attached_player(Some(player));
            }
        }
        _ => {}
    }
    if entry.tapped {
        state.set_tapped(id, true);
    }
    if let Some(source) = entry.temporary_haste_source {
        let timestamp = state.next_timestamp();
        state.effects.register(crate::effects::ContinuousEffect {
            id: baylee_core::ids::EffectId::new(0),
            source: Some(source),
            controller,
            origin: crate::effects::EffectOrigin::Resolution,
            layer: baylee_cards_dsl::Layer::Ability,
            timestamp,
            duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
            filter: crate::effects::EffectFilter::object(state, id),
            modifier: baylee_cards_dsl::Modifier::AddKeyword(baylee_cards_dsl::KeywordSet::HASTE),
        });
    }
    arrive(state, id);
    id
}

fn create_attacking_tokens(
    state: &mut GameState,
    res: &mut Resolution,
    you: PlayerId,
    token: &'static baylee_cards_dsl::TokenDef,
    amount: &Amount,
    sacrifice_at_next_end_step: bool,
) -> Option<Pending> {
    let count = amount2(amount, state, you, res);
    let made = create_tokens_entering(
        state,
        you,
        token,
        None,
        count,
        res.text,
        TokenEntry {
            tapped: true,
            temporary_haste_source: None,
            attach: None,
        },
    );
    remember_created_tokens(state, res, &made);
    if sacrifice_at_next_end_step {
        copy_tokens::sacrifice_at_next_end_step(state, res, you, &made);
    }
    super::attacking_tokens::start(state, res, made)
}

#[derive(Clone)]
enum ProspectiveToken {
    Def {
        token: &'static baylee_cards_dsl::TokenDef,
        size: Option<(i16, i16)>,
        text: TextChangeMap,
        entry: TokenEntry,
        count: u32,
    },
    Copy {
        base: std::sync::Arc<Characteristics>,
        own: Option<crate::object::AbilityList>,
        token: Option<&'static baylee_cards_dsl::TokenDef>,
        token_face: u8,
        face: Option<(baylee_core::ids::CardIndex, u8)>,
        count: u32,
    },
}

impl ProspectiveToken {
    /// `count` tokens that are copies of `object`, with these copiable values.
    fn copy_of(
        state: &GameState,
        object: &GameObject,
        base: &std::sync::Arc<Characteristics>,
        count: u32,
    ) -> Self {
        let token = object.token;
        let dfc_token = object.card.is_none() && token.is_some_and(|t| t.back_face.is_some());
        Self::Copy {
            base: base.clone(),
            own: (!dfc_token || object.own_abilities.is_some())
                .then(|| object.printed_ability_list(state.bases.as_ref())),
            token,
            token_face: if dfc_token { object.face_index } else { 0 },
            face: object.card.map(|card| (card.index, object.face_index)),
            count,
        }
    }

    fn count(&self) -> u32 {
        match self {
            Self::Def { count, .. } | Self::Copy { count, .. } => *count,
        }
    }

    /// What these tokens are, for the player who is asked about them.
    fn kind(&self) -> super::token_offer::OfferedToken {
        use super::token_offer::OfferedToken;
        match self {
            Self::Copy { base, .. } if base.name == crate::state::NAMELESS => OfferedToken::Unnamed,
            Self::Def { token, .. }
            | Self::Copy {
                token: Some(token), ..
            } => OfferedToken::Def(token),
            Self::Copy {
                face: Some((card, face)),
                ..
            } => OfferedToken::Card(*card, *face),
            Self::Copy { .. } => OfferedToken::Unnamed,
        }
    }

    /// Whether these are the same tokens as `other`'s, however many.
    fn is_like(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::Def {
                    token, size, text, ..
                },
                Self::Def {
                    token: other,
                    size: other_size,
                    text: other_text,
                    ..
                },
            ) => std::ptr::eq(*token, *other) && size == other_size && text == other_text,
            (Self::Copy { base, .. }, Self::Copy { base: other, .. }) => {
                std::sync::Arc::ptr_eq(base, other)
            }
            _ => false,
        }
    }

    fn count_mut(&mut self) -> &mut u32 {
        match self {
            Self::Def { count, .. } | Self::Copy { count, .. } => count,
        }
    }

    fn entry_state(&self) -> TokenEntry {
        match self {
            Self::Def { entry, .. } => *entry,
            Self::Copy { .. } => TokenEntry::default(),
        }
    }

    fn types(&self) -> baylee_core::types::TypeSet {
        match self {
            Self::Def { token, .. } => token.types,
            Self::Copy { base, .. } => base.types,
        }
    }

    fn has_manufactor_subtype(&self, state: &mut GameState) -> bool {
        use baylee_core::generated::subtypes::artifact::{CLUE, FOOD, TREASURE};
        let base = self.characteristics_arc(state);
        base.subtypes.contains(CLUE)
            || base.subtypes.contains(FOOD)
            || base.subtypes.contains(TREASURE)
    }

    fn characteristics_arc(&self, state: &mut GameState) -> std::sync::Arc<Characteristics> {
        match self {
            Self::Def {
                token, size, text, ..
            } => {
                let mut base = state.token_base_pt(token, *size);
                if *text != TextChangeMap::IDENTITY {
                    let changed = std::sync::Arc::make_mut(&mut base);
                    changed.colors = text.color_words(changed.colors);
                    changed.subtypes = text.land_types(changed.subtypes);
                    changed.keywords = text.keywords(changed.keywords);
                }
                base
            }
            Self::Copy { base, .. } => base.clone(),
        }
    }

    fn matches_filter(
        &self,
        state: &mut GameState,
        controller: PlayerId,
        filter: &baylee_cards_dsl::Filter,
        rule_controller: PlayerId,
        rule_source: ObjectId,
    ) -> bool {
        let base = self.characteristics_arc(state);
        let mut probe =
            GameObject::new_bare(ObjectId::new(0, 0), controller, ObjectKind::Permanent, base);
        probe.zone = crate::zone::Zone::Battlefield;
        if let Self::Def { token, .. } = self {
            probe.token = Some(token);
        }
        eval::matches(filter, state, &probe, rule_controller, rule_source)
    }
}

fn token_rule_controller_matches(
    state: &GameState,
    recipient: PlayerId,
    source: ObjectId,
    rule_controller: PlayerId,
    controller_filter: &baylee_cards_dsl::Filter,
    condition: Option<baylee_cards_dsl::Condition>,
) -> bool {
    let Some(source_obj) = state.object(source) else {
        return false;
    };
    if source_obj.zone != crate::zone::Zone::Battlefield
        || source_obj
            .status
            .contains(crate::object::Status::PHASED_OUT)
    {
        return false;
    }
    eval::matches(controller_filter, state, source_obj, recipient, source)
        && condition.is_none_or(|c| eval::condition_holds(state, rule_controller, source, c))
}

fn apply_token_replacements(
    state: &mut GameState,
    mut controller: PlayerId,
    mut batch: Vec<ProspectiveToken>,
) -> Option<(PlayerId, Vec<ProspectiveToken>)> {
    let mut applied_steals: smallvec::SmallVec<[baylee_core::ids::EffectId; 2]> =
        smallvec::SmallVec::new();
    // Apply token-controller replacement effects (*Crafty Cutpurse*, CR 614.1a,
    // CR 614.5) in APNAP order from the active player so each effect applies at
    // most once before multipliers evaluate against the final controller.
    loop {
        let next_steal = state
            .effects
            .iter()
            .filter(|fx| {
                fx.modifier == baylee_cards_dsl::Modifier::StealOpponentTokens
                    && !applied_steals.contains(&fx.id)
                    && state.is_opponent(controller, fx.controller)
                    && !state.has_left(fx.controller)
            })
            .min_by_key(|fx| {
                (
                    crate::battle::sba::apnap_distance(state, fx.controller),
                    fx.timestamp,
                )
            })
            .map(|fx| (fx.id, fx.controller));
        let Some((fx_id, new_controller)) = next_steal else {
            break;
        };
        applied_steals.push(fx_id);
        controller = new_controller;
    }

    let mut applied = Applied::default();
    if super::token_offer::may_come(state) {
        instead::apply(state, controller, &mut batch, &mut applied)?;
    } else {
        apply_rules(state, controller, &mut batch, &mut applied)?;
    }
    Some((controller, batch))
}

/// The replacements one token creation has been through: each has one
/// opportunity at it (CR 614.5).
#[derive(Clone, Default)]
struct Applied {
    rules: smallvec::SmallVec<[(ObjectId, usize); 4]>,
    effects: smallvec::SmallVec<[baylee_core::ids::EffectId; 4]>,
    /// Only to see what would come of it: nothing is noted as having played,
    /// which is noted for tests alone.
    #[cfg_attr(not(any(test, feature = "test-support")), allow(dead_code))]
    trial: bool,
}

impl Applied {
    fn trial(&self) -> Self {
        Self {
            trial: true,
            ..self.clone()
        }
    }
}

/// Applies the replacements that ask nothing, each once, until none applies.
/// Whether one did; `None` when it is more tokens than the game can hold.
fn apply_rules(
    state: &mut GameState,
    controller: PlayerId,
    batch: &mut Vec<ProspectiveToken>,
    applied: &mut Applied,
) -> Option<bool> {
    let mut any = false;
    loop {
        let rules: Vec<crate::state::ReplacementEntry> = state.replacement_rules.clone();
        let mut progressed = false;
        for (rule_idx, entry) in rules.into_iter().enumerate() {
            let key = (entry.source, rule_idx);
            if applied.rules.contains(&key) {
                continue;
            }
            if apply_single_token_rule(state, controller, &entry, batch)? {
                #[cfg(any(test, feature = "test-support"))]
                if !applied.trial {
                    crate::ability_log::replaced(&entry);
                }
                applied.rules.push(key);
                progressed = true;
            }
        }
        let fx_multipliers: Vec<(baylee_core::ids::EffectId, u32)> = state
            .effects
            .iter()
            .filter_map(|fx| {
                if applied.effects.contains(&fx.id) {
                    return None;
                }
                let baylee_cards_dsl::Modifier::MultiplyTokensCreated { who, factor } = fx.modifier
                else {
                    return None;
                };
                if factor <= 1 {
                    return None;
                }
                let affects = eval::players_for_source(who, state, fx.controller, fx.source)
                    .is_some_and(|ps| ps.contains(&controller));
                affects.then_some((fx.id, factor))
            })
            .collect();
        for (fx_id, factor) in fx_multipliers {
            for item in batch.iter_mut() {
                *item.count_mut() = item.count().checked_mul(factor)?;
            }
            applied.effects.push(fx_id);
            progressed = true;
        }
        if !progressed {
            return Some(any);
        }
        any = true;
    }
}

fn apply_single_token_rule(
    state: &mut GameState,
    controller: PlayerId,
    entry: &crate::state::ReplacementEntry,
    batch: &mut Vec<ProspectiveToken>,
) -> Option<bool> {
    use baylee_cards_dsl::ReplacementRule;
    match entry.rule {
        ReplacementRule::DoubleTokenCreation { controller_filter } => {
            if !token_rule_controller_matches(
                state,
                controller,
                entry.source,
                entry.controller,
                controller_filter,
                None,
            ) {
                return Some(false);
            }
            for item in batch.iter_mut() {
                *item.count_mut() = item.count().checked_mul(2)?;
            }
            Some(true)
        }
        ReplacementRule::MultiplyTypedTokens {
            controller_filter,
            types: required,
            factor,
        } => {
            if !token_rule_controller_matches(
                state,
                controller,
                entry.source,
                entry.controller,
                controller_filter,
                None,
            ) || !batch.iter().any(|item| item.types().intersects(required))
            {
                return Some(false);
            }
            for item in batch.iter_mut() {
                if item.types().intersects(required) {
                    *item.count_mut() = item.count().checked_mul(factor)?;
                }
            }
            Some(true)
        }
        _ => apply_extended_token_rule(state, controller, entry, batch),
    }
}

#[allow(clippy::too_many_lines)]
fn apply_extended_token_rule(
    state: &mut GameState,
    controller: PlayerId,
    entry: &crate::state::ReplacementEntry,
    batch: &mut Vec<ProspectiveToken>,
) -> Option<bool> {
    use baylee_cards_dsl::ReplacementRule;
    match entry.rule {
        ReplacementRule::AdditionalTokenCreation {
            controller_filter,
            token_filter,
            bonus_token,
            match_count,
            condition,
        } => {
            if !token_rule_controller_matches(
                state,
                controller,
                entry.source,
                entry.controller,
                controller_filter,
                condition,
            ) {
                return Some(false);
            }
            let mut matched: u32 = 0;
            for item in batch.iter() {
                if item.matches_filter(
                    state,
                    controller,
                    token_filter,
                    entry.controller,
                    entry.source,
                ) {
                    matched = matched.checked_add(item.count())?;
                }
            }
            if matched == 0 {
                return Some(false);
            }
            batch.push(ProspectiveToken::Def {
                token: bonus_token,
                size: None,
                text: TextChangeMap::IDENTITY,
                entry: TokenEntry::default(),
                count: if match_count { matched } else { 1 },
            });
            Some(true)
        }
        ReplacementRule::SubstituteTokenCreation {
            controller_filter,
            token_filter,
            replacement,
            condition,
        } => {
            if !token_rule_controller_matches(
                state,
                controller,
                entry.source,
                entry.controller,
                controller_filter,
                condition,
            ) {
                return Some(false);
            }
            Some(substitute_matching_tokens(
                state,
                controller,
                entry,
                batch,
                token_filter,
                replacement,
            ))
        }
        ReplacementRule::ManufactorTokenCreation {
            controller_filter,
            clue,
            food,
            treasure,
        } => {
            if !token_rule_controller_matches(
                state,
                controller,
                entry.source,
                entry.controller,
                controller_filter,
                None,
            ) {
                return Some(false);
            }
            Some(expand_manufactor_tokens(state, batch, clue, food, treasure))
        }
        ReplacementRule::TokensBecomeOneOfEach {
            controller_filter,
            token_filter,
            tokens,
            condition,
        } => {
            if !token_rule_controller_matches(
                state,
                controller,
                entry.source,
                entry.controller,
                controller_filter,
                condition,
            ) {
                return Some(false);
            }
            Some(one_of_each(
                state,
                controller,
                entry,
                batch,
                token_filter,
                tokens,
            ))
        }
        // `MayCreateTokensInstead` among them, which is asked about in an
        // order of its own (`instead::apply`).
        _ => Some(false),
    }
}

fn substitute_matching_tokens(
    state: &mut GameState,
    controller: PlayerId,
    entry: &crate::state::ReplacementEntry,
    batch: &mut [ProspectiveToken],
    token_filter: &baylee_cards_dsl::Filter,
    replacement: &'static baylee_cards_dsl::TokenDef,
) -> bool {
    let mut any = false;
    for item in batch.iter_mut() {
        if item.matches_filter(
            state,
            controller,
            token_filter,
            entry.controller,
            entry.source,
        ) {
            *item = ProspectiveToken::Def {
                token: replacement,
                size: None,
                text: TextChangeMap::IDENTITY,
                entry: item.entry_state(),
                count: item.count(),
            };
            any = true;
        }
    }
    any
}

/// Each matching token of `batch` becomes one of each of `tokens`, entering
/// the way it would have.
fn one_of_each(
    state: &mut GameState,
    controller: PlayerId,
    entry: &crate::state::ReplacementEntry,
    batch: &mut Vec<ProspectiveToken>,
    token_filter: &baylee_cards_dsl::Filter,
    tokens: &'static [&'static baylee_cards_dsl::TokenDef],
) -> bool {
    let mut made = Vec::with_capacity(batch.len());
    let mut any = false;
    for item in batch.drain(..) {
        if !item.matches_filter(
            state,
            controller,
            token_filter,
            entry.controller,
            entry.source,
        ) {
            made.push(item);
            continue;
        }
        any = true;
        made.extend(tokens.iter().map(|&token| ProspectiveToken::Def {
            token,
            size: None,
            text: TextChangeMap::IDENTITY,
            entry: item.entry_state(),
            count: item.count(),
        }));
    }
    *batch = made;
    any
}

fn expand_manufactor_tokens(
    state: &mut GameState,
    batch: &mut Vec<ProspectiveToken>,
    clue: &'static baylee_cards_dsl::TokenDef,
    food: &'static baylee_cards_dsl::TokenDef,
    treasure: &'static baylee_cards_dsl::TokenDef,
) -> bool {
    let mut expanded = Vec::with_capacity(batch.len());
    let mut any = false;
    for item in batch.drain(..) {
        if item.has_manufactor_subtype(state) {
            any = true;
            let count = item.count();
            let entry_state = item.entry_state();
            for token in [clue, food, treasure] {
                expanded.push(ProspectiveToken::Def {
                    token,
                    size: None,
                    text: TextChangeMap::IDENTITY,
                    entry: entry_state,
                    count,
                });
            }
        } else {
            expanded.push(item);
        }
    }
    *batch = expanded;
    any
}

fn materialize_token_batch(
    state: &mut GameState,
    controller: PlayerId,
    batch: Vec<ProspectiveToken>,
) -> Vec<ObjectId> {
    let mut made = Vec::new();
    for item in batch {
        match item {
            ProspectiveToken::Def {
                token,
                size,
                text,
                entry,
                count,
            } => {
                for _ in 0..count {
                    made.push(create_token_entering(
                        state, controller, token, size, text, entry,
                    ));
                }
            }
            ProspectiveToken::Copy {
                base,
                own,
                token,
                token_face,
                face,
                count,
            } => {
                for _ in 0..count {
                    let ts = state.next_timestamp();
                    let id = state.arena.insert_with(|oid| {
                        let mut obj = GameObject::new_bare(
                            oid,
                            controller,
                            ObjectKind::Permanent,
                            base.clone(),
                        );
                        obj.timestamp = ts;
                        obj.controlled_since = ts;
                        if let Some(own) = &own {
                            obj.take_abilities(own.clone());
                        }
                        obj.token = token;
                        obj.face_index = token_face;
                        obj
                    });
                    if let Some((card, face)) = face {
                        state.pending_copied_faces.push((id, card, face));
                    }
                    arrive(state, id);
                    made.push(id);
                }
            }
        }
    }
    made
}

#[cfg(test)]
mod tests;
