//! The effects that ask a question before they can be carried out.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary
use super::*;

fn offer_life_payment(
    state: &mut GameState,
    res: &mut Resolution,
    player: PlayerRel,
    life: Amount,
    outcome: LifePaymentOutcome,
) -> Option<Pending> {
    let you = res.controller;
    let player = players_of(player, state, you, res).first().copied()?;
    let amount = amount2(&life, state, you, res);
    if i32::try_from(amount)
        .ok()
        .is_none_or(|amount| !state.can_pay_life(player, amount))
    {
        return match outcome {
            LifePaymentOutcome::Or(effect) => run_nested(state, res, std::slice::from_ref(effect)),
            LifePaymentOutcome::Then(_) => None,
        };
    }
    res.awaiting = Some(AwaitingOp::PlayerMayPayLife {
        player,
        amount,
        outcome,
    });
    Some(Pending::YesNo {
        player,
        prompt: YesNoPrompt::PayLife {
            amount,
            permanent: None,
        },
        source: resolving_ability(state, res),
    })
}

pub(super) fn counter_choice_recipients(
    state: &GameState,
    res: &Resolution,
    you: PlayerId,
    target: TargetSpec,
) -> (Vec<baylee_core::ids::DamageSourceRef>, Vec<PlayerId>) {
    let valid_targets = |list: &[ObjectId]| -> Vec<baylee_core::ids::DamageSourceRef> {
        list.iter()
            .filter_map(|&id| {
                subjects::target(state, res, id).filter(|&r| subjects::is_current(state, r))
            })
            .collect()
    };
    let live_players = |set: baylee_core::ids::SeatSet| -> Vec<PlayerId> {
        set.iter().filter(|&p| !state.has_left(p)).collect()
    };
    match target {
        TargetSpec::Player(rel) => (
            Vec::new(),
            players_of(rel, state, you, res)
                .into_iter()
                .filter(|&p| !state.has_left(p))
                .collect(),
        ),
        TargetSpec::AnyPlayer
        | TargetSpec::AnyOpponent
        | TargetSpec::PlayerWhoAttackedThisTurn
        | TargetSpec::ActiveOpponent
        | TargetSpec::AnyTeammate
        | TargetSpec::OpponentWithMoreThanActivePlayer(_)
        | TargetSpec::OpponentWithMoreThanPlayer(..) => {
            (Vec::new(), live_players(res.target_players))
        }
        TargetSpec::AnyTarget | TargetSpec::OpponentOrObject(_) | TargetSpec::PlayerOrObject(_) => {
            (
                valid_targets(&res.targets),
                live_players(res.target_players),
            )
        }
        TargetSpec::ThisObject => (
            subjects::this(state, res)
                .filter(|r| subjects::is_current(state, *r))
                .into_iter()
                .collect(),
            Vec::new(),
        ),
        TargetSpec::EventObject => {
            let objs = if res.targets.is_empty() {
                subjects::event(state, res)
                    .filter(|r| subjects::is_current(state, *r))
                    .into_iter()
                    .collect()
            } else {
                valid_targets(&res.targets)
            };
            (objs, Vec::new())
        }
        TargetSpec::ObjectOfFirstTargetsPlayer(_) | TargetSpec::CardInFirstTargetsGraveyard(_) => {
            (valid_targets(&res.second_targets), Vec::new())
        }
        TargetSpec::Object(_)
        | TargetSpec::ObjectOfEachOpponent(_)
        | TargetSpec::ObjectControlledBy(..)
        | TargetSpec::ObjectOfEventPlayer(_)
        | TargetSpec::Spell(_)
        | TargetSpec::StackOrBattlefield(_)
        | TargetSpec::ObjectOrCardInAnyGraveyard(_)
        | TargetSpec::CardInGraveyard(..)
        | TargetSpec::CardInPlayersGraveyard(..)
        | TargetSpec::CardInGraveyardBelowEvent(..)
        | TargetSpec::CardInGraveyardBelowValue(..)
        | TargetSpec::AbilityOnStack(_)
        | TargetSpec::SpellOrAbility(_) => {
            let objs = if subjects::names_targets(state, res) {
                valid_targets(&res.targets)
            } else {
                subjects::this(state, res)
                    .filter(|r| subjects::is_current(state, *r))
                    .into_iter()
                    .collect()
            };
            (objs, Vec::new())
        }
    }
}

/// Operations that suspend on a player choice.
#[allow(clippy::too_many_lines)] // the choice-op dispatch table is naturally flat
pub(super) fn exec_choice(
    state: &mut GameState,
    res: &mut Resolution,
    op: Effect,
) -> Option<Pending> {
    let you = res.controller;
    match op {
        Effect::ChooseCardName {
            player,
            types,
            excluded_types,
            excluded_supertypes,
            remember,
        } => {
            let player = players_of(player, state, you, res).first().copied()?;
            res.awaiting = Some(AwaitingOp::ChooseCardName { remember });
            Some(Pending::ChooseCardName {
                player,
                types,
                excluded_types,
                excluded_supertypes,
            })
        }
        Effect::ChooseCreatureType { exclude } => Some(super::creature_type::choose(res, exclude)),
        Effect::ChooseBasicLandType => Some(super::wave18c::choose_basic_land(res, you)),
        Effect::ChooseNonbasicLandType => Some(super::landwalk::choose_nonbasic_type(res, you)),
        Effect::AnyPlayerMayPayManaAmount {
            mana,
            on_payment,
            effects,
        } => {
            let n = amount2(&mana, state, you, res);
            let cost = baylee_core::mana::ManaCost::from_symbol_generic(n);
            super::wave18c::any_player_pay_mana_amount_offer(
                state, res, cost, on_payment, effects, 0,
            )
        }
        Effect::AnyPlayerMayPayCost {
            cost,
            on_payment,
            effects,
        } => super::wave18c::any_player_pay_cost_offer(state, res, cost, on_payment, effects),
        Effect::PutCounterChoice {
            target,
            choices,
            amount,
        } => {
            let n = u16::try_from(amount2(&amount, state, you, res)).unwrap_or(u16::MAX);
            if n == 0 {
                return None;
            }
            let (objects, players) = counter_choice_recipients(state, res, you, target);
            if objects.is_empty() && players.is_empty() {
                return None;
            }
            let own_kinds: Vec<baylee_cards_dsl::CounterKind>;
            let choices = if choices.is_empty() {
                own_kinds = match (objects.as_slice(), players.as_slice()) {
                    ([only], []) => state
                        .object(only.object)?
                        .counters
                        .iter()
                        .filter(|(_, count)| *count > 0)
                        .map(|(kind, _)| kind)
                        .collect(),
                    ([], [only]) => state.players[usize::from(only.get())]
                        .counters()
                        .into_iter()
                        .filter(|(_, count)| *count > 0)
                        .map(|(kind, _)| kind)
                        .collect(),
                    _ => return None,
                };
                if own_kinds.is_empty() {
                    return None;
                }
                own_kinds.as_slice()
            } else {
                choices
            };
            let mut unique_choices = Vec::with_capacity(choices.len());
            for &kind in choices {
                if !unique_choices.contains(&kind) {
                    unique_choices.push(kind);
                }
            }
            res.awaiting = Some(AwaitingOp::PutCounterChoice {
                objects,
                players,
                amount: n,
            });
            Some(Pending::ChooseCounterKind {
                player: you,
                choices: unique_choices,
            })
        }
        Effect::GuessChosenNameInHand { who, guesser } => {
            let hand_owner = players_of(who, state, you, res).first().copied()?;
            let guesser = players_of(guesser, state, you, res).first().copied()?;
            let (printed, name) = res.subject.named?;
            let actual = state
                .zones
                .list(ZoneLocation::Hand(hand_owner))
                .iter()
                .filter_map(|&card| state.object(card))
                .any(|card| card.characteristics().name == name);
            res.awaiting = Some(AwaitingOp::GuessNamedCardInHand {
                guesser,
                card: printed.card(),
                face: printed.face(),
                actual,
            });
            Some(Pending::YesNo {
                player: guesser,
                prompt: YesNoPrompt::GuessNamedCardInHand {
                    holder: hand_owner,
                    card: printed.card(),
                    face: printed.face(),
                },
                source: resolving_ability(state, res),
            })
        }
        Effect::RevealHandForGuess => {
            res.subject.guess.as_mut()?.revealed = true;
            zones::exec(
                state,
                res,
                Effect::RevealHand {
                    who: PlayerRel::You,
                },
            )
        }
        Effect::DrawIfGuessWrong => {
            static DRAW: &[Effect] = &[Effect::draw(1)];
            if res
                .subject
                .guess
                .is_some_and(|guess| guess.revealed && guess.actual != guess.claimed)
            {
                return super::run_nested(state, res, DRAW);
            }
            None
        }
        Effect::ChooseNumber { min, max } => {
            res.awaiting = Some(AwaitingOp::ChooseNumber);
            Some(Pending::ChooseNumber {
                player: you,
                min: u32::from(min),
                max: u32::from(max),
                reason: crate::choice::NumberPrompt::Choice,
            })
        }
        Effect::ChooseNumberEx {
            chooser,
            min,
            max,
            pay_cost,
            then,
            ..
        } => super::wave14f::choose_number_ex_start(state, res, chooser, min, max, pay_cost, then),
        Effect::ChoosePlayerEx {
            chooser,
            filter,
            random,
            remember,
            if_none,
            then,
        } => super::player_number_choices::choose_player_ex_start(
            state, res, chooser, filter, random, remember, if_none, then,
        ),
        Effect::SecretChooseNumbers(spec) => {
            super::player_number_choices::secret_choose_numbers_exec(state, res, op, spec)
        }
        Effect::SecretNumberGuess {
            min,
            max,
            track_used_on_source,
            guesser,
            on_correct,
            on_wrong,
        } => super::player_number_choices::secret_number_guess_start(
            state,
            res,
            min,
            max,
            track_used_on_source,
            guesser,
            on_correct,
            on_wrong,
        ),
        Effect::RepeatEachPlayerPayUntilNone {
            kind,
            max_per_player,
            then_per_player,
        } => super::player_number_choices::repeat_pay_until_none_exec(
            state,
            res,
            op,
            kind,
            Some(max_per_player),
            then_per_player,
        ),
        Effect::MoveAttachment {
            attachment,
            recipient_filter,
            must_change_recipient,
            optional,
            then_if_moved,
        } => super::wave14f::move_attachment_start(
            state,
            res,
            attachment,
            recipient_filter,
            must_change_recipient,
            optional,
            then_if_moved,
        ),
        Effect::AttachChosen {
            filter,
            to,
            max,
            optional,
        } => super::wave15b::attach_chosen(state, res, filter, to, max, optional),
        Effect::MoveAllAttachments {
            attachments,
            from,
            recipient_filter,
            must_change_recipient,
            optional,
        } => super::attachments::move_all_attachments(
            state,
            res,
            attachments,
            from,
            recipient_filter,
            must_change_recipient,
            optional,
        ),
        Effect::AttachChosenThen {
            filter,
            to,
            max,
            optional,
            then_if_attached,
        } => super::attachments::attach_chosen_then(
            state,
            res,
            filter,
            to,
            max,
            optional,
            then_if_attached,
        ),
        Effect::RelocateAttachment {
            attachment,
            chooser,
            recipient_filter,
            must_change_recipient,
            optional,
            then_if_moved,
        } => super::attachments::relocate_attachment(
            state,
            res,
            attachment,
            chooser,
            recipient_filter,
            must_change_recipient,
            optional,
            then_if_moved,
        ),
        Effect::DestroyWeakest { filter, no_regen } => {
            super::weakest::start(state, res, filter, no_regen)
        }
        Effect::ExchangeGreatestManaValue { filter, with } => {
            super::greatest_exchange::start(state, res, filter, with)
        }
        Effect::Explore { target } => super::explore::start(state, res, target),
        Effect::MayBehold { filter, then } => super::behold::start(state, res, filter, then),
        Effect::ChooseOne { choices } => {
            // CR 608.2d and 701.26b: an optional untap cannot replace a scry
            // when the original permanent is gone or already untapped.
            let choices: Vec<_> = choices
                .iter()
                .filter(|effect| {
                    !matches!(effect, Effect::UntapSelf)
                        || subjects::source(state, res).is_some_and(|source| {
                            subjects::on_battlefield(state, source)
                                && state.object(source.object).is_some_and(|object| {
                                    object.status.contains(crate::object::Status::TAPPED)
                                })
                        })
                })
                .collect();
            if choices.is_empty() {
                return None;
            }
            let pending = Pending::ChooseCastMode {
                player: you,
                object: res.source,
                options: choices
                    .iter()
                    .enumerate()
                    .map(|(i, _)| crate::choice::CastModeDesc {
                        index: u32::try_from(i).expect("at most 256 choices"),
                        kind: crate::choice::CastModeKind::Mode(i),
                        cost: baylee_core::mana::ManaCost::ZERO,
                    })
                    .collect(),
            };
            res.awaiting = Some(AwaitingOp::ChooseEffect { choices });
            Some(pending)
        }
        Effect::PlayerMayPayTogether(price) => super::price_together::offer(state, res, price),
        Effect::PlayerMayPayOneOfCostsOr {
            player,
            costs,
            otherwise,
        } => {
            let player = players_of(player, state, you, res).first().copied()?;
            if state.has_left(player) {
                return None;
            }
            let payable: Vec<&'static baylee_cards_dsl::CostPart> = costs
                .iter()
                .filter(|cost| match cost {
                    baylee_cards_dsl::CostPart::PayLife(amount) => {
                        state.can_pay_life(player, i32::from(*amount))
                    }
                    _ => !resolution_cost_options(state, res, player, cost).is_empty(),
                })
                .collect();
            if payable.is_empty() {
                return run_nested(state, res, otherwise);
            }
            let options = (0..=payable.len())
                .map(|i| crate::choice::CastModeDesc {
                    index: u32::try_from(i).expect("cost choices fit u32"),
                    kind: crate::choice::CastModeKind::Mode(i),
                    cost: baylee_core::mana::ManaCost::ZERO,
                })
                .collect();
            res.awaiting = Some(AwaitingOp::ChoosePayCostOrDecline {
                player,
                costs: payable,
                otherwise,
            });
            Some(Pending::ChooseCastMode {
                player,
                object: res.source,
                options,
            })
        }
        Effect::PlayersChooseMode(spec) => {
            let after_len = res.instructions_left();
            if res
                .subject
                .repeat_frames
                .last()
                .is_some_and(|frame| frame.tail_from_end == after_len)
            {
                return super::wave3_ops::advance_repeat_frame(state, res, &[], op);
            }
            if spec.labels.is_empty() {
                return None;
            }
            // Who is asked may be known to this resolution alone: its target,
            // or the player its event was about.
            let mut seats = eval::players(spec.players, state, you)
                .unwrap_or_else(|| players_of(spec.players, state, you, res));
            seats.sort_by_key(|p| crate::battle::sba::apnap_distance(state, *p));
            seats.retain(|&p| !state.has_left(p));
            let (&first, rest) = seats.split_first()?;
            let mut remaining = rest.to_vec();
            remaining.reverse();
            let options = (0..spec.labels.len())
                .map(|i| crate::choice::CastModeDesc {
                    index: u32::try_from(i).expect("mode choices fit u32"),
                    kind: crate::choice::CastModeKind::Mode(i),
                    cost: baylee_core::mana::ManaCost::ZERO,
                })
                .collect();
            res.awaiting = Some(AwaitingOp::PlayersChooseMode {
                spec,
                current: first,
                remaining,
                chosen: Vec::new(),
            });
            Some(Pending::ChooseCastMode {
                player: first,
                object: res.source,
                options,
            })
        }
        Effect::CreepingDread { damage } => super::wave18b::exec_creeping_dread(state, res, damage),
        Effect::PhyrexianGrimoire { chooser } => {
            super::wave18b::exec_phyrexian_grimoire(state, res, chooser)
        }
        Effect::TaintedPact => super::wave18b::step_tainted_pact(state, res, Vec::new()),
        Effect::SearchLibraryAttachedToEvent { filter, optional } => {
            super::wave18b::exec_search_library_attached_to_event(state, res, filter, optional)
        }
        Effect::ChooseOneRestricted {
            choices,
            restriction,
        } => {
            let source = subjects::source(state, res);
            let ability_index = state
                .object(res.on_stack)
                .and_then(|o| o.ability)
                .map_or(0, |a| a.index);
            let used_mask = match (restriction, source) {
                (
                    baylee_cards_dsl::ModalRestriction::None
                    | baylee_cards_dsl::ModalRestriction::AtRandomUnless(_),
                    _,
                )
                | (_, None) => 0,
                (baylee_cards_dsl::ModalRestriction::OncePerTurn, Some(src)) => state
                    .per_turn
                    .modal_modes_this_turn
                    .0
                    .get(&(src, ability_index))
                    .copied()
                    .unwrap_or(0),
                (baylee_cards_dsl::ModalRestriction::OncePerPermanent, Some(src)) => state
                    .modal_modes_used
                    .get(&(src, ability_index))
                    .copied()
                    .unwrap_or(0),
            };
            // CR 700.2i / CR 608.2d: omit already-chosen modes under the
            // restriction and impossible `UntapSelf` choices.
            let filtered: Vec<(u8, &'static Effect)> = choices
                .iter()
                .enumerate()
                .filter(|&(orig_idx, effect)| {
                    if orig_idx < 64 && (used_mask & (1u64 << orig_idx)) != 0 {
                        return false;
                    }
                    !matches!(effect, Effect::UntapSelf)
                        || source.is_some_and(|src| {
                            subjects::on_battlefield(state, src)
                                && state.object(src.object).is_some_and(|object| {
                                    object.status.contains(crate::object::Status::TAPPED)
                                })
                        })
                })
                .filter_map(|(orig_idx, effect)| u8::try_from(orig_idx).ok().map(|i| (i, effect)))
                .collect();
            if filtered.is_empty() {
                return None;
            }
            let pending = Pending::ChooseCastMode {
                player: you,
                object: res.source,
                options: filtered
                    .iter()
                    .enumerate()
                    .map(|(pos, &(orig_idx, _))| crate::choice::CastModeDesc {
                        index: u32::try_from(pos).expect("at most 256 choices"),
                        kind: crate::choice::CastModeKind::Mode(usize::from(orig_idx)),
                        cost: baylee_core::mana::ManaCost::ZERO,
                    })
                    .collect(),
            };
            res.awaiting = Some(AwaitingOp::ChooseEffectRestricted {
                choices: filtered,
                restriction,
                source,
                ability_index,
            });
            Some(pending)
        }
        Effect::PayManaToPreventDamage { player, amount } => {
            let player = players_of(player, state, you, res).first().copied()?;
            let amount = amount2(&amount, state, you, res);
            res.awaiting = Some(AwaitingOp::ManaForDamage { player, amount });
            // The driver fills this mana-only offer before exposing it.
            Some(Pending::Priority {
                player,
                legal: Box::default(),
            })
        }
        Effect::SacrificeChosenByOpponent { player, filter } => {
            let player = players_of(player, state, you, res).first().copied()?;
            chosen::opponent_sacrifice(state, res, player, filter)
        }
        Effect::SearchSharedLandType => shared_land::begin(state, res),
        Effect::SearchWithManaDifference { filter, value } => {
            upgrade::begin(state, res, filter, value)
        }
        Effect::TargetedGraveyardToTop => graveyard_top::begin(state, res),
        Effect::EachPlayerSearchBeforeShuffle { filter, find } => {
            search_group::begin(state, res, filter, find)
        }
        Effect::SearchLibraryEach {
            filters,
            find,
            optional,
        } => each_search::begin(state, res, filters, find, optional),
        Effect::SearchAndReveal {
            library,
            graveyard,
            filter,
            count,
            distinct,
            reveal,
        } => search_revealed::begin(
            state, res, library, graveyard, filter, count, distinct, reveal,
        ),
        Effect::SearchLibrary {
            filter,
            finds,
            optional,
        }
        | Effect::SearchLibraryBeforeShuffle {
            filter,
            finds,
            optional,
        } => (if optional {
            search::begin_optional_search_under_takeover(state, res, filter, finds)
        } else {
            None
        })
        .or_else(|| {
            begin_search(
                state,
                res,
                Search {
                    library: you,
                    searcher: you,
                    filter,
                    bound: None,
                    finds,
                    count: None,
                    distinct_names: false,
                    split: None,
                    optional,
                },
            )
        }),
        Effect::SearchLibraryUpTo {
            filter,
            count,
            find,
        } => {
            // Read once as the search begins, as `SearchLibraryOf`'s bound
            // is; an X of nought finds nothing and still searches, so the
            // library is shuffled all the same.
            let count = u8::try_from(amount2(&count, state, you, res)).unwrap_or(u8::MAX);
            begin_search(
                state,
                res,
                Search {
                    library: you,
                    searcher: you,
                    filter,
                    bound: None,
                    finds: core::slice::from_ref(find),
                    count: Some(count),
                    distinct_names: false,
                    split: None,
                    optional: true,
                },
            )
        }
        Effect::SearchLibraryDistinctNames {
            filter,
            count,
            find,
        } => super::wave15b::search_library_distinct_names(state, res, filter, count, find),
        Effect::SearchOpponentSplits {
            filter,
            up_to,
            chosen,
        } => begin_search(
            state,
            res,
            Search {
                library: you,
                searcher: you,
                filter,
                bound: None,
                // Placed by the split, never by a find; a taken-over search
                // (Opposition Agent) exiles whatever it finds either way.
                finds: &[baylee_cards_dsl::effect::Find::HAND],
                count: Some(up_to),
                distinct_names: true,
                split: Some(chosen),
                optional: true,
            },
        ),
        Effect::SearchLibraryOf {
            library,
            owner_searches,
            filter,
            mana_value,
            finds,
            optional,
        } => {
            // Partner with and "any number of target players may each
            // search". Other searches use 'optional' for "up to" as well,
            // which still instructs the player to search (CR 701.23).
            // COMPAT(rules_revision 9): these offers began as searches.
            let ask = state.rules_revision >= 9
                && owner_searches
                && optional
                && mana_value.is_none()
                && match (library, filter, finds) {
                    (PlayerRel::Chosen, baylee_cards_dsl::Filter::Named(_), [find]) => {
                        *find == baylee_cards_dsl::Find::HAND
                    }
                    (PlayerRel::EventPlayer, baylee_cards_dsl::Filter::And(parts), [find]) => {
                        *find == baylee_cards_dsl::Find::BATTLEFIELD
                            && *parts
                                == [
                                    baylee_cards_dsl::Filter::LAND,
                                    baylee_cards_dsl::Filter::HasSupertype(
                                        baylee_core::types::SupertypeSet::BASIC,
                                    ),
                                ]
                    }
                    _ => false,
                };
            // A player the relation cannot name (a target that has gone)
            // searches nothing.
            let library = players_of(library, state, you, res).first().copied()?;
            // Ours to search and to take, or theirs to do both.
            let searcher = if owner_searches { library } else { you };
            if ask {
                if !super::search::allowed(state, res, library, searcher) {
                    return None;
                }
                res.awaiting = Some(AwaitingOp::ConfirmOptionalSearch { filter, finds });
                return Some(Pending::YesNo {
                    player: searcher,
                    prompt: YesNoPrompt::SearchAndShuffle,
                    source: resolving_ability(state, res),
                });
            }
            // The number is the resolution's, read once as the search
            // begins: the sacrifice was paid before any of this, and a
            // search does not change it.
            let bound = mana_value.map(|b| (b.cmp, amount2(&b.amount, state, you, res)));
            begin_search(
                state,
                res,
                Search {
                    library,
                    searcher,
                    filter,
                    bound,
                    finds,
                    count: None,
                    distinct_names: false,
                    split: None,
                    optional,
                },
            )
        }
        Effect::ScryFor { player, amount } => {
            let player = players_of(player, state, you, res).first().copied()?;
            let n = eval::amount_with_context(&amount, state, player, res.rule_context(), res.x)
                as usize;
            let looked: Vec<ObjectId> = state
                .zones
                .list(ZoneLocation::Library(player))
                .iter()
                .rev()
                .take(n)
                .copied()
                .collect();
            if looked.is_empty() {
                return None;
            }
            res.awaiting = Some(AwaitingOp::Scry {
                player,
                scried_count: None,
            });
            // Two players, two roles. Jace's +2 prints "Look at the top card
            // of **target player's** library. **You** may put that card on
            // the bottom of **that player's** library" — so the library is
            // the target's and the decision is the controller's. Asking
            // `player` handed the opponent the choice of whether to keep
            // their own card, which is the opposite of what the card does.
            Some(look_question(you, looked, ArrangePlace::LibraryBottom))
        }
        Effect::Scry { amount } => {
            let raw = amount2(&amount, state, you, res);
            super::ask_players::scry(state, res, you, raw)
        }
        Effect::Surveil { amount } => {
            let raw = eval::amount_with_context(&amount, state, you, res.rule_context(), res.x);
            if raw == 0 {
                return None;
            }
            let count = u8::try_from(raw).unwrap_or(u8::MAX);
            let n = raw as usize;
            let looked: Vec<ObjectId> = state
                .zones
                .list(ZoneLocation::Library(you))
                .iter()
                .rev()
                .take(n)
                .copied()
                .collect();
            if looked.is_empty() {
                // CR 701.25c–d: surveil 0 emits no event, whereas surveilling
                // N >= 1 on an empty library still completes a surveil action.
                state.record_player_surveilled(you, count);
                return None;
            }
            res.awaiting = Some(AwaitingOp::Surveil {
                surveilled_count: count,
            });
            Some(look_question(you, looked, ArrangePlace::Graveyard))
        }
        Effect::PutFromHandOnTop { count } => {
            let hand = state.zones.list(ZoneLocation::Hand(you)).clone();
            let n = (count as usize).min(hand.len());
            if n == 0 {
                return None;
            }
            res.awaiting = Some(AwaitingOp::PutBackOnTop);
            Some(Pending::ChooseCards {
                player: you,
                options: hand,
                min: n as u8,
                max: n as u8,
                prompt: ChoicePrompt::PutBackOnTop,
                total: None,
            })
        }
        Effect::PutFromHandOntoBattlefield { .. }
        | Effect::MayPutFromHandOntoBattlefieldAttachIfEquipment { .. } => {
            let (tapped, filter, mana_value, optional, attach_to_source_if_equipment) = match op {
                Effect::PutFromHandOntoBattlefield {
                    tapped,
                    filter,
                    mana_value,
                    optional,
                } => (tapped, filter, mana_value, optional, false),
                Effect::MayPutFromHandOntoBattlefieldAttachIfEquipment { filter } => {
                    (false, filter, None, true, true)
                }
                _ => unreachable!("matched PutFromHandOntoBattlefield"),
            };
            let bound = mana_value.map(|b| (b.cmp, amount2(&b.amount, state, you, res)));
            let options: Vec<ObjectId> = state
                .zones
                .list(ZoneLocation::Hand(you))
                .iter()
                .copied()
                .filter(|id| {
                    state.object(*id).is_some_and(|o| {
                        eval::matches_with_context(filter, state, o, you, res.rule_context())
                            && within(o, bound)
                    })
                })
                .collect();
            // A hand is not a hidden zone to its owner, so "put a creature
            // card" with one in hand is not a search that may fail; an empty
            // menu is simply nothing to put.
            if options.is_empty() {
                return None;
            }
            res.awaiting = Some(AwaitingOp::PutOntoBattlefield {
                tapped,
                attach_to_source_if_equipment,
            });
            Some(Pending::ChooseCards {
                player: you,
                options,
                min: u8::from(!optional),
                max: 1,
                prompt: ChoicePrompt::Generic,
                total: None,
            })
        }
        Effect::PlayerMayPayOr {
            player: rel,
            mana,
            effect,
        } => {
            // COMPAT(rules_revision 9): only the first opponent used to
            // have a chance to pay for "unless an opponent pays".
            if rel == PlayerRel::Opponent && state.rules_revision >= 9 {
                let mana = u16::try_from(amount2(&mana, state, you, res)).unwrap_or(u16::MAX);
                return super::any_player_payment::opponent(state, res, mana, effect, 0);
            }
            // `players_of`, not `eval::players`: ward names the *caster*
            // (`ControllerOfTarget`), which the state alone cannot answer.
            let player = payment_player(state, res, rel, op)?;
            // Evaluated here rather than written into the card, because
            // Esper Sentinel's tax is its own power and a creature's power
            // is not known until the ability resolves. `u16` is what the
            // prompt and the suspended op carry; the clamp is a formality
            // (no power in the pool is near it) and not a rules choice.
            let mana = u16::try_from(amount2(&mana, state, you, res)).unwrap_or(u16::MAX);
            // The question is put whether or not the mana is already
            // floating, because CR 605.3a lets the player make it now: a
            // mana ability may be activated "whenever a rule or effect asks
            // for a mana payment, even if it's in the middle of casting or
            // resolving a spell". This used to run the fallback outright
            // against an empty pool and never ask at all, which is the
            // wrong outcome for the six cards in this pool that tax an
            // opponent — an opponent who has usually just tapped out to
            // cast the very spell being taxed. Three tests worked around it
            // by seating extra lands and said so in their own comments.
            //
            // Whether the pool covers it is decided when the answer comes
            // back, in `Engine::apply`, which is where a window can be
            // opened; nothing here can open one, because a `Resolution` has
            // no access to the engine's priority machinery.
            res.awaiting = Some(AwaitingOp::PlayerMayPay {
                player,
                cost: baylee_core::mana::ManaCost::from_symbol_generic(u32::from(mana)),
                outcome: ManaPaymentOutcome::Effects {
                    effects: std::slice::from_ref(effect),
                    on_payment: false,
                },
            });
            Some(Pending::YesNo {
                player,
                prompt: YesNoPrompt::PayTax { mana },
                source: resolving_ability(state, res),
            })
        }
        Effect::PlayerMayWaterbendOr {
            player: rel,
            mana,
            effect,
        } => {
            let player = payment_player(state, res, rel, op)?;
            let mana = u16::try_from(amount2(&mana, state, you, res)).unwrap_or(u16::MAX);
            res.awaiting = Some(AwaitingOp::PlayerMayWaterbendConfirm {
                player,
                mana,
                effect,
            });
            Some(Pending::YesNo {
                player,
                prompt: YesNoPrompt::PayWaterbend { mana },
                source: resolving_ability(state, res),
            })
        }
        // The tax above with a printed, coloured price: the same question,
        // put for the same reason (CR 605.3a) whether or not the mana is
        // floating, and the same answer checked against the pool in
        // `Engine::apply`. Only the prompt differs, because "Pay {2}?" is a
        // number and "Pay {U}?" is not.
        Effect::PlayerMayPayManaOr {
            player,
            cost,
            effect,
        } => {
            let player = players_of(player, state, you, res).first().copied()?;
            res.awaiting = Some(AwaitingOp::PlayerMayPay {
                player,
                cost,
                outcome: ManaPaymentOutcome::Effects {
                    effects: std::slice::from_ref(effect),
                    on_payment: false,
                },
            });
            Some(Pending::YesNo {
                player,
                prompt: YesNoPrompt::PayMana { cost },
                source: resolving_ability(state, res),
            })
        }
        // "Pay", where the tax above says "may": a pool that covers it is
        // spent without a word. An empty one is not a refusal, because the
        // mana can still be made (CR 605.3a), so the player is warned first,
        // whatever else they have: the answer that loses the game is theirs
        // to give. `source: None`, so that no standing answer can give it.
        Effect::PayManaOrLose { cost } => {
            let what = super::payment_for(state, res);
            if crate::casting::pay_mana_for(state, you, what, &cost).is_some() {
                return None;
            }
            res.awaiting = Some(AwaitingOp::PlayerMayPay {
                player: you,
                cost,
                outcome: ManaPaymentOutcome::Effects {
                    effects: &[Effect::LoseGame],
                    on_payment: false,
                },
            });
            Some(Pending::YesNo {
                player: you,
                prompt: YesNoPrompt::PayPact { cost },
                source: None,
            })
        }
        Effect::PlayerMayPayManaThen {
            player,
            cost,
            effects,
        } => {
            let player = players_of(player, state, you, res).first().copied()?;
            res.awaiting = Some(AwaitingOp::PlayerMayPay {
                player,
                cost,
                outcome: ManaPaymentOutcome::Effects {
                    effects,
                    on_payment: true,
                },
            });
            Some(Pending::YesNo {
                player,
                prompt: YesNoPrompt::PayMana { cost },
                source: resolving_ability(state, res),
            })
        }
        // The same question and the same payment as the tax above, with the
        // effects on the other answer: "you may pay {1}. If you do, you gain
        // 1 life." A player who cannot pay is still asked, for the tax's
        // reason (CR 605.3a lets them make the mana now), and one who says
        // yes and then cannot pay has not paid.
        Effect::PlayerMayPayThenElse {
            player,
            mana,
            paid,
            unpaid,
        } => {
            let player = players_of(player, state, you, res).first().copied()?;
            let mana = u16::try_from(amount2(&mana, state, you, res)).unwrap_or(u16::MAX);
            let cost = baylee_core::mana::ManaCost::from_symbol_generic(u32::from(mana));
            res.awaiting = Some(AwaitingOp::PlayerMayPay {
                player,
                cost,
                outcome: ManaPaymentOutcome::Branches { paid, unpaid },
            });
            Some(Pending::YesNo {
                player,
                prompt: YesNoPrompt::PayTax { mana },
                source: resolving_ability(state, res),
            })
        }
        // Magnetic Mountain: the choice first, then one payment for all.
        Effect::UntapChosenPayingEach { who, filter, each } => {
            let player = players_of(who, state, you, res).first().copied()?;
            let options: Vec<ObjectId> = state
                .battlefield_seen()
                .filter(|id| {
                    state.object(*id).is_some_and(|o| {
                        o.controller == player
                            && o.status.contains(crate::object::Status::TAPPED)
                            && eval::matches_with_context(filter, state, o, you, res.rule_context())
                    })
                })
                .collect();
            if options.is_empty() {
                return None;
            }
            let max = u8::try_from(options.len()).unwrap_or(u8::MAX);
            res.awaiting = Some(AwaitingOp::UntapPayingEach { player, each });
            Some(Pending::ChooseCards {
                player,
                options,
                min: 0,
                max,
                prompt: ChoicePrompt::Untap,
                total: None,
            })
        }
        // Cyclone's "{G} for each wind counter": the printed price repeated,
        // asked and paid as `PlayerMayPayManaOr`'s is. Nothing to pay is paid.
        Effect::PlayerMayPayManaEachThenElse {
            player,
            each,
            times,
            paid,
            unpaid,
        } => {
            let player = players_of(player, state, you, res).first().copied()?;
            let times = amount2(&times, state, you, res);
            if times == 0 {
                return run_nested(state, res, paid);
            }
            let cost = (0..times.min(u32::from(u8::MAX)))
                .fold(baylee_core::mana::ManaCost::ZERO, |total, _| {
                    total.combine(&each)
                });
            res.awaiting = Some(AwaitingOp::PlayerMayPay {
                player,
                cost,
                outcome: ManaPaymentOutcome::Branches { paid, unpaid },
            });
            Some(Pending::YesNo {
                player,
                prompt: YesNoPrompt::PayMana { cost },
                source: resolving_ability(state, res),
            })
        }
        Effect::PlayerMayPayThen {
            player,
            mana,
            effects,
        } => {
            let player = players_of(player, state, you, res).first().copied()?;
            let mana = u16::try_from(amount2(&mana, state, you, res)).unwrap_or(u16::MAX);
            res.awaiting = Some(AwaitingOp::PlayerMayPay {
                player,
                cost: baylee_core::mana::ManaCost::from_symbol_generic(u32::from(mana)),
                outcome: ManaPaymentOutcome::Effects {
                    effects,
                    on_payment: true,
                },
            });
            Some(Pending::YesNo {
                player,
                prompt: YesNoPrompt::PayTax { mana },
                source: resolving_ability(state, res),
            })
        }
        Effect::PayAnyNumberOfTimes { cost, most, then } => {
            super::repeated_payment::offer(state, res, cost, 0, most, then)
        }
        Effect::MayPayEnergyOr { amount, effect } => {
            if state.players[usize::from(you.get())].energy < amount {
                return run_nested(state, res, std::slice::from_ref(effect));
            }
            res.awaiting = Some(AwaitingOp::PayEnergy { amount, effect });
            Some(Pending::YesNo {
                player: you,
                prompt: YesNoPrompt::PayEnergy { amount },
                source: resolving_ability(state, res),
            })
        }
        Effect::PlayerMayPayLifeOr {
            player,
            life,
            effect,
        } => offer_life_payment(state, res, player, life, LifePaymentOutcome::Or(effect)),
        Effect::PlayerMayPayLifeThen {
            player,
            life,
            effects,
        } => offer_life_payment(state, res, player, life, LifePaymentOutcome::Then(effects)),
        Effect::PlayerMayGetPoisonOr {
            player,
            poison,
            effect,
        } => {
            let player = players_of(player, state, you, res).first().copied()?;
            let amount = amount2(&poison, state, you, res);
            res.awaiting = Some(AwaitingOp::PlayerMayGetPoison {
                player,
                amount,
                effect,
            });
            Some(Pending::YesNo {
                player,
                prompt: YesNoPrompt::Generic,
                source: resolving_ability(state, res),
            })
        }
        Effect::MayExileFromYourGraveyardThen {
            count,
            filter,
            then,
        } => {
            let options: Vec<ObjectId> = state
                .zones
                .list(ZoneLocation::Graveyard(you))
                .iter()
                .copied()
                .filter(|id| {
                    state.object(*id).is_some_and(|o| {
                        eval::matches_with_context(filter, state, o, you, res.rule_context())
                    })
                })
                .collect();
            if options.len() < usize::from(count) {
                return None;
            }
            res.awaiting = Some(AwaitingOp::MayExileFromGraveyardThen {
                options,
                count,
                then,
            });
            Some(Pending::YesNo {
                player: you,
                prompt: YesNoPrompt::MayDo,
                source: resolving_ability(state, res),
            })
        }
        Effect::ReturnChosenLinkedToBattlefield {
            filter,
            other_to_hand,
        } => {
            let version = super::source_version(state, res);
            let all_linked = eval::linked_exile_cards(
                state,
                you,
                res.rule_context(),
                version,
                &baylee_cards_dsl::Filter::Any,
            );
            let options = eval::linked_exile_cards(state, you, res.rule_context(), version, filter);
            if options.is_empty() {
                if other_to_hand {
                    for card in all_linked {
                        if let Some(owner) = state.object(card).map(|o| o.owner) {
                            let _ = state.move_object(
                                card,
                                ZoneLocation::Hand(owner),
                                ZonePosition::Top,
                                Cause::Effect,
                            );
                        }
                    }
                }
                return None;
            }
            res.awaiting = Some(AwaitingOp::ReturnChosenLinked {
                all_linked,
                other_to_hand,
            });
            Some(Pending::ChooseCards {
                player: you,
                options,
                min: 1,
                max: 1,
                prompt: ChoicePrompt::Generic,
                total: None,
            })
        }
        Effect::PlayerMaySacrificeNOr {
            player,
            filter,
            count,
            effect,
        } => super::sacrifices::offer_payment(state, res, player, filter, count, effect, false),
        Effect::PlayerMaySacrificeNThen {
            player,
            filter,
            count,
            effect,
        } => super::sacrifices::offer_payment(state, res, player, filter, count, effect, true),
        Effect::SacrificeAndIf {
            filter,
            check,
            effect,
        } => super::sacrifices::offer_conditional(state, res, filter, check, effect),
        Effect::PlayerMayPayCostOr {
            player,
            cost,
            effect,
        }
        | Effect::PlayerMayPayCostThen {
            player,
            cost,
            effect,
        } => {
            let on_payment = matches!(op, Effect::PlayerMayPayCostThen { .. });
            // `players_of` for `PlayerMayPayOr`'s reason: the payer is named
            // relative to the ability, and a Karoo names its own controller
            // where a ward names the caster.
            let player = players_of(player, state, you, res).first().copied()?;
            if let baylee_cards_dsl::CostPart::DealDamageToYou(damage) = cost {
                res.awaiting = Some(AwaitingOp::PlayerMayPayDamageToYou {
                    on_payment,
                    player,
                    damage: *damage,
                    effect,
                });
                return Some(Pending::YesNo {
                    player,
                    prompt: YesNoPrompt::Generic,
                    source: resolving_ability(state, res),
                });
            }
            if matches!(
                cost,
                baylee_cards_dsl::CostPart::SacrificeX(_)
                    | baylee_cards_dsl::CostPart::TapX(_)
                    | baylee_cards_dsl::CostPart::DiscardX(_)
                    | baylee_cards_dsl::CostPart::RevealFromHandX(_)
                    | baylee_cards_dsl::CostPart::ExileFromGraveyardX(_)
            ) {
                let options = resolution_cost_options(state, res, player, cost);
                let fixed_x = if !on_payment {
                    Some(res.x.unwrap_or(0))
                } else if res.x.is_some_and(|x| x > 0)
                    || stack_object_announces_x(state, res.on_stack)
                {
                    res.x
                } else {
                    None
                };
                if let Some(announced_x) = fixed_x {
                    if announced_x == 0 {
                        let zero_mana = baylee_core::mana::ManaCost::ZERO;
                        res.awaiting = Some(AwaitingOp::PlayerMayPay {
                            player,
                            cost: zero_mana,
                            outcome: ManaPaymentOutcome::Effects {
                                effects: std::slice::from_ref(effect),
                                on_payment,
                            },
                        });
                        return Some(Pending::YesNo {
                            player,
                            prompt: YesNoPrompt::Generic,
                            source: resolving_ability(state, res),
                        });
                    }
                    let Ok(required) = u8::try_from(announced_x) else {
                        return if on_payment {
                            None
                        } else {
                            run_nested(state, res, std::slice::from_ref(effect))
                        };
                    };
                    if options.len() < usize::from(required) {
                        return if on_payment {
                            None
                        } else {
                            run_nested(state, res, std::slice::from_ref(effect))
                        };
                    }
                    res.awaiting = Some(AwaitingOp::ConfirmCountedCost {
                        on_payment,
                        player,
                        cost,
                        required,
                        effect,
                    });
                    return Some(Pending::YesNo {
                        player,
                        prompt: YesNoPrompt::Generic,
                        source: resolving_ability(state, res),
                    });
                }
                if options.is_empty() {
                    res.x = Some(0);
                    return if on_payment {
                        None
                    } else {
                        run_nested(state, res, std::slice::from_ref(effect))
                    };
                }
                let max = u8::try_from(options.len()).unwrap_or(u8::MAX);
                res.awaiting = Some(AwaitingOp::PlayerMayPayCountedCost {
                    on_payment,
                    player,
                    cost,
                    required: None,
                    effect,
                });
                return Some(Pending::ChooseCards {
                    player,
                    options,
                    min: 0,
                    max,
                    prompt: cost_wizard::prompt(cost),
                    total: None,
                });
            }
            if let baylee_cards_dsl::CostPart::TapN { count, .. } = cost {
                if *count == 0 {
                    // Paying nothing is still optional, so retain both answers.
                    let cost = baylee_core::mana::ManaCost::ZERO;
                    res.awaiting = Some(AwaitingOp::PlayerMayPay {
                        player,
                        cost,
                        outcome: ManaPaymentOutcome::Effects {
                            effects: std::slice::from_ref(effect),
                            on_payment,
                        },
                    });
                    return Some(Pending::YesNo {
                        player,
                        prompt: YesNoPrompt::PayMana { cost },
                        source: resolving_ability(state, res),
                    });
                }
                let pending = super::tap_group::offer(state, res, player, cost, on_payment, effect);
                return if pending.is_none() && !on_payment {
                    run_nested(state, res, std::slice::from_ref(effect))
                } else {
                    pending
                };
            }
            let options = resolution_cost_options(state, res, player, cost);
            if options.is_empty() {
                // No legal answer, so no question: a Karoo under a player
                // with no other land to return sacrifices itself, and
                // asking would be a prompt with one button on it. The
                // fallback runs inline through the same door a declined
                // payment takes.
                return if on_payment {
                    None
                } else {
                    run_nested(state, res, std::slice::from_ref(effect))
                };
            }
            res.awaiting = Some(AwaitingOp::PlayerMayPayCost {
                on_payment,
                player,
                cost,
                effect,
            });
            Some(Pending::ChooseCards {
                player,
                options,
                min: 0,
                max: 1,
                prompt: cost_wizard::prompt(cost),
                total: None,
            })
        }
        Effect::ReorderTopLibrary { .. } | Effect::ReorderTopLibraryOf { .. } => {
            let (library, count) = match op {
                Effect::ReorderTopLibraryOf { who, count } => {
                    (players_of(who, state, you, res).first().copied()?, count)
                }
                Effect::ReorderTopLibrary { count } => (you, count),
                _ => unreachable!("the arm's two variants"),
            };
            let options: Vec<ObjectId> = state
                .zones
                .list(ZoneLocation::Library(library))
                .iter()
                .rev()
                .take(count as usize)
                .copied()
                .collect();
            // One card has no order to choose and is asked anyway: a card
            // is shown to its player only while a question about it is open,
            // and a look the card prints is not skipped for being short.
            // None has nothing to put back.
            if options.is_empty() {
                return None;
            }
            res.awaiting = Some(AwaitingOp::ReorderTopLibrary { player: library });
            let n = u32::try_from(options.len()).unwrap_or(u32::MAX);
            Some(Pending::Arrange {
                player: you,
                cards: options,
                piles: vec![ArrangePile::all_of(ArrangePlace::LibraryTop, n)],
                prompt: ArrangePrompt::Order,
            })
        }
        Effect::TopToBottomInAnyOrder { count } => {
            let cards = super::top_cards::top(state, you, count);
            if cards.is_empty() {
                return None;
            }
            res.awaiting = Some(AwaitingOp::DigBottom);
            let n = u32::try_from(cards.len()).unwrap_or(u32::MAX);
            Some(Pending::Arrange {
                player: you,
                cards,
                piles: vec![ArrangePile::all_of(ArrangePlace::LibraryBottom, n)],
                prompt: ArrangePrompt::Order,
            })
        }
        Effect::ChaosOfRevealedPlanes { count } => {
            super::planes2009::chaos_of_revealed_planes(state, res, count)
        }
        Effect::OptionalBasicLandSearchFor { player } => {
            let player = players_of(player, state, you, res).first().copied()?;
            if !search::allowed(state, res, player, player) {
                return None;
            }
            res.awaiting = Some(AwaitingOp::MaySearchBasicLand { player, count: 1 });
            Some(Pending::YesNo {
                player,
                prompt: YesNoPrompt::MayDo,
                source: resolving_ability(state, res),
            })
        }
        Effect::AddManaUnlessAnyPlayerPays { .. } | Effect::AddMana { .. } => {
            mana::exec(state, res, op)
        }
        Effect::MayDo { effects } | Effect::MayDoFor { effects, .. } => {
            let player = match op {
                Effect::MayDoFor { player, .. } => {
                    players_of(player, state, you, res).first().copied()?
                }
                _ => you,
            };
            if !may_clause_possible(state, res, effects)
                || !lane_effects2::draw_can_be_offered(state, res, player, effects)
                || !super::milling::can_be_offered(state, res, player, effects)
            {
                return None;
            }
            res.awaiting = Some(AwaitingOp::MayDo {
                effects,
                once_each_turn: None,
            });
            let prompt = match (effects.first(), res.subject.guess) {
                (Some(Effect::RevealHandForGuess), Some(guess)) => {
                    YesNoPrompt::RevealHandForGuess {
                        guesser: guess.guesser,
                        card: guess.card,
                        face: guess.face,
                        guessed_in_hand: guess.claimed,
                    }
                }
                _ => YesNoPrompt::MayDo,
            };
            Some(Pending::YesNo {
                player,
                prompt,
                source: resolving_ability(state, res),
            })
        }
        Effect::MayDoElse { then, otherwise } => {
            let gone = matches!(then, [Effect::AddCounterSource { .. }, ..])
                && !subjects::source(state, res)
                    .is_some_and(|source| subjects::on_battlefield(state, source));
            if gone
                || !may_clause_possible(state, res, then)
                || !super::milling::can_be_offered(state, res, you, then)
            {
                return run_nested(state, res, otherwise);
            }
            res.awaiting = Some(AwaitingOp::MayDo {
                effects: then,
                once_each_turn: None,
            });
            Some(Pending::YesNo {
                player: you,
                prompt: YesNoPrompt::MayDo,
                source: resolving_ability(state, res),
            })
        }
        Effect::OwnerPutsOnTopOrBottom { target }
        | Effect::OwnerPutsSecondFromTopOrBottom { target } => {
            // The chosen target (or event object inside ForEachRemembered);
            // CR 608.2b has already dropped the ability if a target is gone.
            let card = match target {
                TargetSpec::EventObject => res.event_object?,
                TargetSpec::ThisObject => res.source,
                _ => res.targets.first().copied()?,
            };
            let obj = state.object(card)?;
            if !matches!(
                obj.zone,
                crate::zone::Zone::Stack | crate::zone::Zone::Battlefield
            ) {
                return None;
            }
            let owner = obj.owner;
            // CR 903.9b before the end is picked: a commander its owner
            // sends home goes to the command zone, and which end of the
            // library it would have gone to is no longer a question.
            if let Some(pending) =
                ask_commander_replace(state, res, &[(card, ZoneLocation::Library(owner))])
            {
                return Some(pending);
            }
            if state
                .commander_redirect
                .iter()
                .any(|(o, home)| *o == card && *home)
            {
                if let Some(obj) = state.object_mut(card) {
                    obj.kind = ObjectKind::Card;
                }
                let _ = state.move_object(
                    card,
                    ZoneLocation::Library(owner),
                    ZonePosition::Top,
                    Cause::Effect,
                );
                return None;
            }
            res.awaiting = Some(AwaitingOp::TopOrBottom { card, owner });
            // No handle a standing answer could be filed under: the owner is
            // answering about somebody else's ability, and "always the top"
            // for a card they do not control is not an answer they gave.
            Some(Pending::YesNo {
                player: owner,
                prompt: YesNoPrompt::TopOfLibrary { card },
                source: None,
            })
        }
        Effect::MayDoOnceEachTurn { effects } => {
            // Nothing to copy is an impossible option (CR 608.2d): not asked,
            // and the turn's go stays (Calix, Guided by Fate). Said here and
            // not in `may_clause_possible`, whose plain "you may" asks of a
            // choice like this in every recorded game.
            if let [Effect::ChooseAndCreateTokenCopy { filter, .. }, ..] = effects
                && !tokens::copy_tokens::any_choice(state, res, filter)
            {
                return None;
            }
            // Adding no mana is not adding mana: nothing to ask, and the
            // turn's go stays (Carpet of Flowers against no Islands).
            if let [Effect::AddMana { amount, .. }, ..] = effects
                && amount2(amount, state, you, res) == 0
            {
                return None;
            }
            // The ability on the stack names its source and its index; a
            // spell has neither, and no spell prints the sentence.
            let key = state
                .object(res.on_stack)
                .and_then(|o| o.ability)
                .map(|loc| {
                    (
                        baylee_core::ids::DamageSourceRef {
                            object: loc.source,
                            version: source_version(state, res).unwrap_or_else(|| {
                                state.object(loc.source).expect("ability source").version
                            }),
                        },
                        loc.index,
                    )
                });
            if key.is_some_and(|key| state.once_each_turn_taken(key, you))
                || !may_clause_possible(state, res, effects)
                || !lane_effects2::draw_can_be_offered(state, res, you, effects)
                || !super::milling::can_be_offered(state, res, you, effects)
            {
                return None;
            }
            res.awaiting = Some(AwaitingOp::MayDo {
                effects,
                once_each_turn: key,
            });
            Some(Pending::YesNo {
                player: you,
                prompt: YesNoPrompt::MayDo,
                source: resolving_ability(state, res),
            })
        }
        Effect::PayLifeOrEnterTapped { amount } => {
            // Not payable at all → no choice, enters tapped (CR 614.1c).
            if !state.can_pay_life(you, i32::from(amount)) {
                state.set_tapped(res.source, true);
                return None;
            }
            res.awaiting = Some(AwaitingOp::PayLifeOrTapSelf { amount });
            Some(Pending::YesNo {
                player: you,
                prompt: YesNoPrompt::PayLifeOrEnterTapped { amount },
                source: state.object(res.source).and_then(|o| o.card).map(|c| {
                    baylee_core::ids::AbilityRef::new(c.index, baylee_core::ids::AbilityRef::ENTERS)
                }),
            })
        }
        Effect::MayRemoveCountersSelfCreateTokens { kind, token } => {
            let source = subjects::source(state, res)
                .filter(|source| subjects::on_battlefield(state, *source))?;
            let max = u32::from(state.object(source.object)?.counters.get(kind));
            if max == 0 {
                return None;
            }
            res.awaiting = Some(AwaitingOp::RemoveCountersSelfCreateTokens {
                source,
                kind,
                token,
            });
            Some(Pending::ChooseNumber {
                player: you,
                min: 0,
                max,
                reason: crate::choice::NumberPrompt::Counters {
                    target: source.object,
                    kind,
                },
            })
        }
        Effect::MayExileTokensCreatedWithThisForCounters { kind } => {
            let source = subjects::source(state, res)?;
            let options: Vec<ObjectId> = state
                .battlefield_seen()
                .filter(|&id| {
                    state.object(id).is_some_and(|o| {
                        o.card.is_none()
                            && o.riders.contains(&crate::object::Rider::CreatedBy(source))
                    })
                })
                .collect();
            if options.is_empty() {
                return None;
            }
            let max = u8::try_from(options.len()).unwrap_or(u8::MAX);
            res.awaiting = Some(AwaitingOp::ExileTokensCreatedWithThisForCounters { source, kind });
            Some(Pending::ChooseCards {
                player: you,
                options,
                min: 0,
                max,
                prompt: ChoicePrompt::Generic,
                total: None,
            })
        }
        Effect::EachPlayerMayPutFromHandOntoBattlefieldRepeatUntilNone { filter } => {
            let initial_round = super::player_number_choices::turn_order_starting_with(state, you);
            advance_eureka(state, res, initial_round, false, filter)
        }
        Effect::PlayerMayMillOr {
            player,
            count,
            effect,
        } => {
            let player = players_of(player, state, you, res).first().copied()?;
            if state.zones.list(ZoneLocation::Library(player)).len() < usize::from(count) {
                return run_nested(state, res, std::slice::from_ref(effect));
            }
            res.awaiting = Some(AwaitingOp::PlayerMayMill {
                player,
                count,
                effect,
            });
            Some(Pending::YesNo {
                player,
                prompt: YesNoPrompt::MayDo,
                source: resolving_ability(state, res),
            })
        }
        Effect::RaidingParty => {
            let remaining =
                eval::players(PlayerRel::EachPlayer, state, state.turn.active).unwrap_or_default();
            advance_raiding_party(state, res, remaining, Vec::new())
        }
        Effect::ChoosePhaseToSkipThisTurn => {
            let player = players_of(PlayerRel::EventPlayer, state, you, res)
                .first()
                .copied()?;
            res.awaiting = Some(AwaitingOp::ChoosePhaseToSkipThisTurn);
            Some(Pending::ChooseNumber {
                player,
                min: 0,
                max: 2,
                reason: crate::choice::NumberPrompt::Choice,
            })
        }
        Effect::SoulbondPair { with_event_object } => {
            let src_ver = source_version(state, res);
            if with_event_object {
                let partner = res.event_object?;
                let partner_ver = event_object_identity(state, res).map(|(v, _)| v);
                if !state.can_soulbond_pair(you, res.source, src_ver, partner, partner_ver) {
                    return None;
                }
                res.awaiting = Some(AwaitingOp::SoulbondConfirmPair {
                    source: res.source,
                    source_version: src_ver,
                    partner,
                    partner_version: partner_ver,
                });
                Some(Pending::YesNo {
                    player: you,
                    prompt: YesNoPrompt::MayDo,
                    source: resolving_ability(state, res),
                })
            } else {
                if !state.is_unpaired_creature_controlled_by(res.source, src_ver, you) {
                    return None;
                }
                let options: Vec<ObjectId> = state
                    .battlefield_seen()
                    .filter(|&id| {
                        id != res.source && state.is_unpaired_creature_controlled_by(id, None, you)
                    })
                    .collect();
                if options.is_empty() {
                    return None;
                }
                res.awaiting = Some(AwaitingOp::SoulbondChoosePartner {
                    source: res.source,
                    source_version: src_ver,
                });
                Some(Pending::ChooseCards {
                    player: you,
                    options,
                    min: 0,
                    max: 1,
                    prompt: ChoicePrompt::Generic,
                    total: None,
                })
            }
        }
        Effect::Clash { on_win, on_loss } => super::clash::begin(state, res, on_win, on_loss),
        _ => unreachable!("not a choice op"),
    }
}

pub(super) fn advance_raiding_party(
    state: &mut GameState,
    res: &mut Resolution,
    mut remaining: Vec<PlayerId>,
    protected: Vec<ObjectId>,
) -> Option<Pending> {
    while !remaining.is_empty() {
        let asked = remaining.remove(0);
        if state.has_left(asked) {
            continue;
        }
        let options: Vec<ObjectId> = state
            .battlefield_seen()
            .filter(|&id| {
                state.object(id).is_some_and(|o| {
                    o.controller == asked
                        && !o.status.contains(crate::object::Status::TAPPED)
                        && o.characteristics()
                            .types
                            .contains(baylee_core::types::TypeSet::CREATURE)
                        && o.characteristics()
                            .colors
                            .contains(baylee_core::color::Color::White)
                })
            })
            .collect();
        if !options.is_empty() {
            let max = u8::try_from(options.len()).unwrap_or(u8::MAX);
            res.awaiting = Some(AwaitingOp::RaidingParty {
                asked,
                remaining,
                step: 0,
                tap_count: 0,
                protected,
            });
            return Some(Pending::ChooseCards {
                player: asked,
                options,
                min: 0,
                max,
                prompt: ChoicePrompt::CostTap,
                total: None,
            });
        }
    }
    let to_destroy: Vec<ObjectId> = state
        .battlefield_seen()
        .filter(|&id| {
            !protected.contains(&id)
                && state.object(id).is_some_and(|o| {
                    o.characteristics()
                        .subtypes
                        .contains(baylee_core::generated::subtypes::land::PLAINS)
                })
        })
        .collect();
    if !to_destroy.is_empty() {
        crate::sba::destroy_all(state, &to_destroy, false);
    }
    None
}

pub(super) fn advance_eureka(
    state: &mut GameState,
    res: &mut Resolution,
    mut remaining_in_round: Vec<PlayerId>,
    mut any_put_this_round: bool,
    filter: &'static baylee_cards_dsl::Filter,
) -> Option<Pending> {
    loop {
        while let Some(player) = remaining_in_round.first().copied() {
            remaining_in_round.remove(0);
            if state.has_left(player) {
                continue;
            }
            let options: Vec<ObjectId> = state
                .zones
                .list(ZoneLocation::Hand(player))
                .iter()
                .copied()
                .filter(|&id| {
                    state.object(id).is_some_and(|o| {
                        o.is_card()
                            && o.characteristics().types.is_permanent()
                            && eval::matches_with_context(
                                filter,
                                state,
                                o,
                                player,
                                res.rule_context(),
                            )
                    })
                })
                .collect();
            if !options.is_empty() {
                res.awaiting = Some(AwaitingOp::Eureka {
                    player,
                    remaining_in_round,
                    any_put_this_round,
                    filter,
                });
                return Some(Pending::ChooseCards {
                    player,
                    options,
                    min: 0,
                    max: 1,
                    prompt: ChoicePrompt::Generic,
                    total: None,
                });
            }
        }
        if !any_put_this_round {
            return None;
        }
        remaining_in_round =
            super::player_number_choices::turn_order_starting_with(state, res.controller);
        any_put_this_round = false;
        if remaining_in_round.is_empty() {
            return None;
        }
    }
}

/// A group keeps its own queue across suspended nested fallback instructions.
/// The enclosing operation includes its fallback, so a finite nested operation
/// is distinct from its parent. A final continuation restores the outer event.
#[derive(Clone, Debug, Hash)]
pub(super) struct PaymentBatch {
    operation: Effect,
    remaining: Vec<PlayerId>,
    previous_player: Option<PlayerId>,
}

fn stack_object_announces_x(state: &GameState, on_stack: ObjectId) -> bool {
    let Some(obj) = state.object(on_stack) else {
        return false;
    };
    if obj.kind == crate::object::ObjectKind::Spell {
        return obj.base.mana_cost.has_variable();
    }
    let Some(loc) = obj.ability else {
        return false;
    };
    let abilities = if obj.own_abilities.is_some() {
        Some(obj.abilities(state.bases.as_ref()))
    } else {
        state
            .object(loc.source)
            .map(|src| src.abilities(state.bases.as_ref()))
    };
    let Some(def) = abilities
        .as_ref()
        .and_then(|list| list.get(loc.index as usize))
    else {
        return false;
    };
    let (baylee_cards_dsl::AbilityDef::Activated { cost, .. }
    | baylee_cards_dsl::AbilityDef::ModalActivated { cost, .. }
    | baylee_cards_dsl::AbilityDef::ActivatedConditional { cost, .. }) = def
    else {
        return false;
    };
    cost.mana.has_variable()
        || cost.parts.iter().any(|p| {
            matches!(
                p,
                baylee_cards_dsl::CostPart::PayLifeX
                    | baylee_cards_dsl::CostPart::PayEnergyX
                    | baylee_cards_dsl::CostPart::SacrificeX(_)
                    | baylee_cards_dsl::CostPart::TapX(_)
                    | baylee_cards_dsl::CostPart::DiscardX(_)
                    | baylee_cards_dsl::CostPart::RevealFromHandX(_)
                    | baylee_cards_dsl::CostPart::ExileFromGraveyardX(_)
                    | baylee_cards_dsl::CostPart::RemoveCounterSelfX { .. }
                    | baylee_cards_dsl::CostPart::RemoveAnyCounterX { .. }
            )
        })
}

fn payment_player(
    state: &GameState,
    res: &mut Resolution,
    relation: PlayerRel,
    operation: Effect,
) -> Option<PlayerId> {
    if !matches!(
        relation,
        PlayerRel::EachOpponent | PlayerRel::EachPlayer | PlayerRel::EachOtherPlayer
    ) {
        return players_of(relation, state, res.controller, res)
            .first()
            .copied();
    }
    if res
        .subject
        .payment_batches
        .last()
        .is_none_or(|batch| batch.operation != operation)
    {
        let mut remaining = players_of(relation, state, res.controller, res);
        // CR 101.4: active player first, then the other players in turn order.
        remaining.sort_by_key(|player| state.apnap_distance(*player));
        remaining.reverse();
        let previous_player = res.subject.event_player();
        res.subject.payment_batches.push(PaymentBatch {
            operation,
            remaining,
            previous_player,
        });
    }
    let batch = res
        .subject
        .payment_batches
        .last_mut()
        .expect("batch initialized");
    while let Some(player) = batch.remaining.pop() {
        if state.has_left(player) {
            continue;
        }
        res.subject.set_event_player(Some(player));
        // Also schedule the final empty continuation: the last fallback may
        // suspend, and its event context must last until it has finished.
        res.effects.insert(res.pc + 1, operation);
        return Some(player);
    }
    let batch = res
        .subject
        .payment_batches
        .pop()
        .expect("batch initialized");
    res.subject.set_event_player(batch.previous_player);
    None
}

fn filter_names_this(filter: &baylee_cards_dsl::Filter) -> bool {
    use baylee_cards_dsl::Filter;
    match filter {
        Filter::This => true,
        Filter::And(parts) | Filter::Or(parts) => parts.iter().any(filter_names_this),
        Filter::Not(inner) => filter_names_this(inner),
        _ => false,
    }
}

pub(super) fn cost_part_names_this(part: &baylee_cards_dsl::CostPart) -> bool {
    use baylee_cards_dsl::CostPart;
    match part {
        CostPart::Sacrifice(f)
        | CostPart::SacrificeX(f)
        | CostPart::SacrificeAll(f)
        | CostPart::ExilePermanent(f)
        | CostPart::Discard(f)
        | CostPart::DiscardX(f)
        | CostPart::RevealFromHand(f)
        | CostPart::RevealFromHandX(f)
        | CostPart::TapN { filter: f, .. }
        | CostPart::TapOther(f)
        | CostPart::TapX(f)
        | CostPart::ReturnToHand(f)
        | CostPart::ExileFromGraveyard(f)
        | CostPart::MoveCard(baylee_cards_dsl::MoveCost { filter: f, .. })
        | CostPart::UntapOther(f)
        | CostPart::ExileFromGraveyardX(f)
        | CostPart::ExileFromSingleGraveyard { filter: f, .. } => filter_names_this(f),
        _ => false,
    }
}

pub(super) fn resolution_cost_options(
    state: &GameState,
    res: &Resolution,
    player: PlayerId,
    cost: &baylee_cards_dsl::CostPart,
) -> Vec<ObjectId> {
    let mut options = cost_wizard::options_with_context(state, player, res.rule_context(), cost);
    if cost_part_names_this(cost)
        && !super::subjects::source(state, res)
            .is_some_and(|source| super::subjects::is_current(state, source))
    {
        options.retain(|&id| id != res.source);
    }
    options
}

#[cfg(test)]
mod payment_group_tests;
