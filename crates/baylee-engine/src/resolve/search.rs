//! Searching a library, revealing until, and putting what was found.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary
use super::*;
use crate::zone::Zone;

/// One library search, as the three search effects describe it.
#[derive(Clone, Copy)]
pub(super) struct Search {
    /// Whose library.
    pub(super) library: PlayerId,
    /// Who chooses, and who gets what is found.
    pub(super) searcher: PlayerId,
    /// What may be found.
    pub(super) filter: &'static baylee_cards_dsl::Filter,
    /// A mana-value bound the resolution computed, on top of `filter`.
    pub(super) bound: Option<(baylee_cards_dsl::ManaValueCmp, u32)>,
    /// Where each find goes. A search that may find more cards than the
    /// list is long sends every card past its end where the last one goes.
    pub(super) finds: &'static [baylee_cards_dsl::effect::Find],
    /// How many cards may be found, when that is a number the resolution
    /// read rather than `finds.len()` (Nylea's Intervention's "up to X").
    pub(super) count: Option<u8>,
    /// "With different names": one card of each name is offered, so every
    /// answer has the property.
    pub(super) distinct_names: bool,
    /// See [`AwaitingOp::SearchLibrary`]'s `split`.
    pub(super) split: Option<u8>,
    /// Whether fewer than the most may be found.
    pub(super) optional: bool,
}

/// Whether a card's mana value meets a bound the resolution computed
/// ([`baylee_cards_dsl::ManaValueBound`]); no bound is met by every card.
pub(super) fn within(
    o: &crate::object::GameObject,
    bound: Option<(baylee_cards_dsl::ManaValueCmp, u32)>,
) -> bool {
    bound.is_none_or(|(cmp, n)| {
        let mv = o.characteristics().mana_value();
        match cmp {
            baylee_cards_dsl::ManaValueCmp::AtMost => mv <= n,
            baylee_cards_dsl::ManaValueCmp::Exactly => mv == n,
        }
    })
}

/// How many cards a search may find: a count the resolution read
/// (`SearchLibraryUpTo`), as many as match for "any number of" (a repeating
/// last find), and otherwise one per find.
///
/// Never more than match: a player told to find two cards finds as many as
/// possible when the zone doesn't contain enough (CR 701.23d), and a menu of
/// one that demands two has no answer.
pub(super) fn most_found(
    count: Option<u8>,
    finds: &[baylee_cards_dsl::effect::Find],
    matching: usize,
) -> usize {
    let most = if let Some(n) = count {
        usize::from(n)
    } else if finds.last().is_some_and(|f| f.repeats) {
        matching
    } else {
        finds.len()
    };
    most.min(matching)
}

/// Whether a continuous effect stops `searcher` from searching `library` as an
/// effect of `cause` tells them to.
///
/// Ashiok reaches only a search by an opposing spell/ability's own controller;
/// "can't search libraries" reaches the player who searches, whoever asks.
pub(crate) fn forbidden(
    state: &GameState,
    cause: PlayerId,
    library: PlayerId,
    searcher: PlayerId,
) -> bool {
    crate::static_rules::cant_search_libraries(state, searcher)
        || (searcher == cause
            && library == cause
            && state.effects.iter().any(|fx| {
                matches!(fx.modifier, baylee_cards_dsl::Modifier::OpponentsCantSearch)
                    && state.is_opponent(fx.controller, cause)
            }))
}

/// Whether the search `res` asks of `searcher` can happen at all.
///
/// "May search ..., then shuffle" is an offer that a player who can't search
/// can't take (CR 608.2d): it is not made, and nobody shuffles either.
/// "Search ..., then shuffle" shuffles all the same (CR 101.3), which
/// [`begin_search`] sees to. The rulings on Leonin Arbiter say both.
pub(super) fn allowed(
    state: &GameState,
    res: &Resolution,
    library: PlayerId,
    searcher: PlayerId,
) -> bool {
    if state.has_left(searcher) || state.has_left(library) {
        return false;
    }
    !forbidden(state, res.controller, library, searcher)
}

pub(super) fn basic_land(
    state: &mut GameState,
    res: &mut Resolution,
    player: PlayerId,
    count: u8,
) -> Option<Pending> {
    begin_search(
        state,
        res,
        Search {
            library: player,
            searcher: player,
            filter: &baylee_cards_dsl::Filter::BASIC_LAND,
            bound: None,
            finds: &[baylee_cards_dsl::Find::BATTLEFIELD_TAPPED],
            count: Some(count),
            distinct_names: false,
            split: None,
            optional: true,
        },
    )
}

pub(super) fn search_matches(
    state: &GameState,
    res: &Resolution,
    searcher: PlayerId,
    filter: &baylee_cards_dsl::Filter,
    bound: Option<(baylee_cards_dsl::ManaValueCmp, u32)>,
    id: ObjectId,
) -> bool {
    state.object(id).is_some_and(|o| {
        let ctx = res.rule_context();
        let matched = res.x.map_or_else(
            || eval::matches_with_context(filter, state, o, searcher, ctx),
            |x| eval::matches_for_x(filter, state, o, searcher, ctx, Some(x)),
        );
        matched && within(o, bound)
    })
}

fn graveyard_matches(
    state: &GameState,
    res: &Resolution,
    filter: &baylee_cards_dsl::Filter,
) -> Vec<ObjectId> {
    let you = res.controller;
    state
        .zones
        .list(ZoneLocation::Graveyard(you))
        .iter()
        .copied()
        .filter(|&id| search_matches(state, res, you, filter, None, id))
        .collect()
}

pub(super) fn inspected_cards(
    state: &GameState,
    library: PlayerId,
    searcher: PlayerId,
) -> Vec<ObjectId> {
    let library_cards = state.zones.list(ZoneLocation::Library(library));
    let limit = state
        .effects
        .iter()
        .filter_map(|fx| {
            if let baylee_cards_dsl::Modifier::OpponentsSearchTop(n) = fx.modifier {
                state
                    .is_opponent(fx.controller, searcher)
                    .then_some(usize::from(n))
            } else {
                None
            }
        })
        .min()
        .unwrap_or(library_cards.len());
    library_cards.iter().rev().take(limit).copied().collect()
}

/// Opens a search and exposes exactly the permitted library segment.
/// Empty libraries and prohibited searches need no inspection acknowledgement.
pub(super) fn begin_search(
    state: &mut GameState,
    res: &mut Resolution,
    search: Search,
) -> Option<Pending> {
    begin_search_in_zones(state, res, search, None)
}

struct GraveyardSearch {
    options: Vec<ObjectId>,
    mandatory: bool,
}

#[allow(clippy::too_many_lines)] // Inspection, restrictions and the pending find are one search.
fn begin_search_in_zones(
    state: &mut GameState,
    res: &mut Resolution,
    search: Search,
    graveyard: Option<GraveyardSearch>,
) -> Option<Pending> {
    res.subject.found.clear();
    let Search {
        library,
        searcher,
        filter,
        bound,
        finds,
        count,
        distinct_names,
        split,
        optional,
    } = search;
    if state.has_left(library) || state.has_left(searcher) {
        return None;
    }
    let can_search_library = allowed(state, res, library, searcher);
    if !can_search_library && graveyard.is_none() {
        // CR 609.3: prohibiting the search does not prohibit the separate
        // shuffle instruction. Optional searches reject consent before here.
        finish_shuffle(state, res, library);
        return None;
    }
    let continuing = res.subject.inspected_library.take();
    if can_search_library && continuing.is_none() {
        // COMPAT(rules_revision 6): earlier journals did not distinguish ownership.
        state
            .journal
            .record(if searcher != library && state.rules_revision >= 6 {
                GameEvent::OtherLibrarySearched { player: searcher }
            } else {
                GameEvent::LibrarySearched { player: searcher }
            });
    }
    // Opposition Agent: an opponent of the searching player takes the
    // search over — they choose, and the find goes to exile playable by
    // them. That is controlling the searching player (CR 724.2), which a
    // player who has left the game does not (CR 800.4b). The card reaches a
    // player searching *their* library, so a search through somebody
    // else's is left alone.
    let takeover = (can_search_library && searcher == library)
        .then(|| taken_over_by(state, searcher))
        .flatten();
    let inspected = if can_search_library {
        continuing.map_or_else(
            || inspected_cards(state, library, searcher),
            |mut inspected| {
                inspected.retain(|id| {
                    state
                        .zones
                        .list(ZoneLocation::Library(library))
                        .contains(id)
                });
                inspected
            },
        )
    } else {
        Vec::new()
    };
    if matches!(
        res.effects.get(res.pc),
        Some(Effect::SearchLibraryBeforeShuffle { .. })
    ) && matches!(
        res.effects.get(res.pc + 1),
        Some(Effect::SearchLibraryAndGraveyard { .. })
    ) {
        res.subject.inspected_library = Some(inspected.clone());
    }
    let mut options: Vec<ObjectId> = inspected
        .iter()
        .rev()
        .copied()
        .filter(|&id| search_matches(state, res, searcher, filter, bound, id))
        .collect();
    if distinct_names {
        let mut seen: Vec<baylee_core::ids::NameRef> = Vec::new();
        options.retain(|id| {
            let Some(name) = state.object(*id).map(|o| o.characteristics().name) else {
                return false;
            };
            if seen.contains(&name) {
                return false;
            }
            seen.push(name);
            true
        });
    }
    let require_graveyard_find = graveyard
        .as_ref()
        .is_some_and(|search| search.mandatory && !search.options.is_empty());
    let require_unfiltered_library_find = graveyard.is_some()
        && matches!(filter, baylee_cards_dsl::Filter::Any)
        && !options.is_empty();
    let prompt = if let Some(graveyard) = graveyard {
        options.extend(graveyard.options);
        if can_search_library {
            ChoicePrompt::SearchLibraryOrGraveyard
        } else {
            ChoicePrompt::FromGraveyard
        }
    } else {
        search_prompt(finds, split)
    };
    if inspected.is_empty() && options.is_empty() {
        finish_shuffle(state, res, library);
        return None;
    }
    let want = u8::try_from(most_found(count, finds, options.len())).unwrap_or(u8::MAX);
    // CR 701.23b: a hidden-zone search with a stated quality may fail to find.
    let least = if require_graveyard_find || require_unfiltered_library_find {
        1
    } else if optional || !matches!(filter, baylee_cards_dsl::Filter::Any) {
        0
    } else {
        want
    };
    let reveal = reveals(filter, finds);
    let player = if let Some(agent) = takeover {
        res.awaiting = Some(AwaitingOp::SearchTakeover {
            inspected,
            agent,
            finds,
            reveal,
            library,
            split,
        });
        agent
    } else {
        res.awaiting = Some(AwaitingOp::SearchLibrary {
            inspected,
            finds,
            reveal,
            library,
            receiver: searcher,
            split,
        });
        searcher
    };
    Some(Pending::ChooseCards {
        player,
        options,
        min: least,
        max: want,
        prompt,
        total: None,
    })
}

fn search_prompt(finds: &[baylee_cards_dsl::Find], split: Option<u8>) -> ChoicePrompt {
    if split.is_none()
        && finds
            == [
                baylee_cards_dsl::Find::BATTLEFIELD_TAPPED,
                baylee_cards_dsl::Find::HAND,
            ]
    {
        ChoicePrompt::SearchLibraryTappedAndHand
    } else {
        ChoicePrompt::SearchLibrary
    }
}

/// Whether a search shows what it found.
///
/// The printed cards agree on a rule rather than deciding one by one: a
/// search narrower than "a card" reveals its find on the way to a hidden
/// zone, and a search that ends somewhere public does not — the card is
/// about to be visible anyway. Of the 1015 printed searches in the scripts
/// reference, none reveals where this says it should not, so the flag a
/// card file would carry could only ever be wrong.
pub(super) fn reveals(
    filter: &'static baylee_cards_dsl::Filter,
    finds: &[baylee_cards_dsl::effect::Find],
) -> bool {
    // A fork's other destination counts: Archdruid's Charm's creature goes
    // to the hand, and the card says "reveal it".
    fn hidden(find: &baylee_cards_dsl::effect::Find) -> bool {
        matches!(find.dest, SearchDest::Hand | SearchDest::TopOfLibrary)
            || find.instead_if.is_some_and(|(_, then)| hidden(then))
    }
    !matches!(filter, baylee_cards_dsl::Filter::Any) && finds.iter().any(hidden)
}

/// Where one found card goes: the find its position names — the last one
/// again past the end — and then, if that find forks on the card, the
/// branch the card matches. `None` only for a search with no finds.
pub(super) fn find_for(
    state: &GameState,
    res: &Resolution,
    receiver: PlayerId,
    finds: &'static [baylee_cards_dsl::effect::Find],
    at: usize,
    card: ObjectId,
) -> Option<baylee_cards_dsl::effect::Find> {
    // Past the end the last find again: for a repeating find ("any number
    // of"), and for a search whose count the resolution read
    // (`SearchLibraryUpTo`), which lists one find for every card. Any other
    // search offers no more cards than it has finds.
    let find = *finds.get(at).or_else(|| finds.last())?;
    Some(resolve_find(state, res, receiver, find, card))
}

/// Evaluate destination and entry-counter alternatives before the card moves.
pub(super) fn resolve_find(
    state: &GameState,
    res: &Resolution,
    receiver: PlayerId,
    mut find: baylee_cards_dsl::Find,
    card: ObjectId,
) -> baylee_cards_dsl::Find {
    while let Some((filter, then)) = find.instead_if {
        let matched = state.object(card).is_some_and(|o| {
            eval::matches_with_context(filter, state, o, receiver, res.rule_context())
        });
        if !matched {
            break;
        }
        find = *then;
    }
    find
}

/// Puts a card a player found in their library where the text sends it:
/// their hand, the top of their library, or the battlefield.
///
/// One door for the search (after its shuffle) and for a revealed top card
/// (Coiling Oracle), so a card put onto the battlefield from the library
/// becomes a permanent the same way whichever sentence put it there.
pub(super) fn put_found(state: &mut GameState, player: PlayerId, card: ObjectId, dest: SearchDest) {
    let to = match dest {
        SearchDest::Exile | SearchDest::ExileFaceDown => {
            ZoneLocation::Exile(state.object(card).map_or(player, |o| o.owner))
        }
        SearchDest::Graveyard => {
            ZoneLocation::Graveyard(state.object(card).map_or(player, |o| o.owner))
        }
        SearchDest::Hand => ZoneLocation::Hand(player),
        SearchDest::TopOfLibrary => ZoneLocation::Library(player),
        SearchDest::Battlefield => {
            if let Some(obj) = state.object_mut(card) {
                obj.kind = ObjectKind::Permanent;
                // "Put it onto the battlefield" names no controller, so it
                // is the player told to put it there (CR 110.2a), written
                // where it arrives rather than inherited from the last time
                // the card was on the battlefield.
                obj.set_controller(player);
            }
            ZoneLocation::Battlefield
        }
    };
    let _ = state.move_object(card, to, ZonePosition::Top, Cause::Effect);
}

/// Place a find that can explicitly link its exiled result to its source.
pub(super) fn put_found_with_link(
    state: &mut GameState,
    res: &Resolution,
    player: PlayerId,
    card: ObjectId,
    find: baylee_cards_dsl::Find,
) {
    if find.dest == SearchDest::ExileFaceDown {
        super::hidden_exile::exile_found(state, res, player, card);
        return;
    }
    let link = if find.linked_exile && find.dest == SearchDest::Exile {
        state
            .source_identity(card)
            .zip(super::hidden_exile::link(state, res))
    } else {
        None
    };
    put_found(state, player, card, find.dest);
    if let Some((before, link)) = link
        && let Some(object) = state.object_mut(card)
        && object.zone == crate::zone::Zone::Exile
        && object.version != before.version
        && !object.riders.contains(&link)
    {
        object.riders.push(link);
    }
}

/// "Reveal cards from the top of your library until you reveal a [filter]
/// card. Put that card [`found`] and the rest on the bottom of your library
/// in a random order." Every card turned over is shown to every player
/// (CR 701.20a) before anything moves; the match goes where `found` says,
/// and the rest are ordered by the table's generator and put on the bottom.
/// Returns the match, if the library held one.
pub(super) fn reveal_until(
    state: &mut GameState,
    you: PlayerId,
    context: crate::text_changes::RuleContext,
    filter: &'static baylee_cards_dsl::Filter,
    found: SearchDest,
) -> Option<ObjectId> {
    let (revealed, hit) = reveal_until_first(state, you, context, filter);
    if let Some(card) = hit {
        put_found(state, you, card, found);
    }
    let rest: Vec<ObjectId> = revealed.into_iter().filter(|c| Some(*c) != hit).collect();
    bottom_in_random_order(state, you, rest);
    hit
}

/// Reveal through the first match, recording the whole reveal before moving
/// anything. The top card is the last entry in the library's zone list.
fn reveal_until_first(
    state: &mut GameState,
    you: PlayerId,
    context: crate::text_changes::RuleContext,
    filter: &'static baylee_cards_dsl::Filter,
) -> (Vec<ObjectId>, Option<ObjectId>) {
    let mut revealed = Vec::new();
    let mut hit = None;
    for &card in state.zones.list(ZoneLocation::Library(you)).iter().rev() {
        revealed.push(card);
        if state
            .object(card)
            .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
        {
            hit = Some(card);
            break;
        }
    }
    if !revealed.is_empty() {
        state.journal.record(GameEvent::Revealed {
            player: you,
            cards: revealed.clone(),
        });
    }
    (revealed, hit)
}

/// The general reveal-until operation with independently chosen destinations
/// for the first match and every other card revealed before it.
pub(super) fn reveal_until_matching(
    state: &mut GameState,
    you: PlayerId,
    context: crate::text_changes::RuleContext,
    filter: &'static baylee_cards_dsl::Filter,
    matched: SearchDest,
    otherwise: SearchDest,
) {
    let (revealed, hit) = reveal_until_first(state, you, context, filter);
    for card in revealed {
        let dest = if Some(card) == hit {
            matched
        } else {
            otherwise
        };
        // Revealing cards from a library leaves them in that library unless
        // moved elsewhere (CR 701.20a); skip redundant library-to-library moves.
        if dest == SearchDest::TopOfLibrary {
            continue;
        }
        put_found(state, you, card, dest);
    }
}

/// "…on the bottom of your library in a random order": the table's
/// generator orders the cards, and nobody is asked.
pub(super) fn bottom_in_random_order(state: &mut GameState, you: PlayerId, cards: Vec<ObjectId>) {
    // Cascade's uncast cards really do move there from exile.
    state.put_on_bottom_in_random_order(you, cards);
}

/// Choose whether to search the library before inspecting any of its cards.
/// When it cannot be searched, the remaining instruction searches the graveyard.
#[allow(clippy::trivially_copy_pass_by_ref)]
pub(super) fn begin_optional_mixed_search(
    state: &GameState,
    res: &mut Resolution,
    filter: &'static baylee_cards_dsl::Filter,
    find: &'static baylee_cards_dsl::effect::Find,
) -> Option<Pending> {
    res.subject.found.clear();
    let you = res.controller;
    if !allowed(state, res, you, you) {
        return graveyard_only(state, res, filter, find);
    }
    res.awaiting = Some(AwaitingOp::ConfirmLibrarySearch { filter, find });
    Some(Pending::YesNo {
        player: you,
        prompt: YesNoPrompt::SearchLibrary,
        source: resolving_ability(state, res),
    })
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn graveyard_only(
    state: &GameState,
    res: &mut Resolution,
    filter: &'static baylee_cards_dsl::Filter,
    find: &'static baylee_cards_dsl::Find,
) -> Option<Pending> {
    if state.has_left(res.controller) {
        return None;
    }
    let options = graveyard_matches(state, res, filter);
    if options.is_empty() {
        return None;
    }
    res.awaiting = Some(AwaitingOp::GraveyardFind { find });
    Some(Pending::ChooseCards {
        player: res.controller,
        options,
        min: 1,
        max: 1,
        prompt: ChoicePrompt::FromGraveyard,
        total: None,
    })
}

/// Resolve one mixed-zone search, with consent already given when optional.
#[allow(clippy::trivially_copy_pass_by_ref)]
pub(super) fn begin_mixed_search(
    state: &mut GameState,
    res: &mut Resolution,
    filter: &'static baylee_cards_dsl::Filter,
    find: &'static baylee_cards_dsl::Find,
    mandatory: bool,
) -> Option<Pending> {
    let you = res.controller;
    let graveyard = graveyard_matches(state, res, filter);
    begin_search_in_zones(
        state,
        res,
        Search {
            library: you,
            searcher: you,
            filter,
            bound: None,
            finds: core::slice::from_ref(find),
            count: None,
            distinct_names: false,
            split: None,
            optional: !mandatory,
        },
        Some(GraveyardSearch {
            options: graveyard,
            mandatory,
        }),
    )
}

/// A few spells explicitly postpone the shuffle past another instruction.
pub(super) fn finish_shuffle(state: &mut GameState, res: &Resolution, library: PlayerId) {
    let once_at_the_end = res
        .effects
        .iter()
        .skip(res.pc)
        .any(|effect| matches!(effect, Effect::ShuffleSearched));
    if once_at_the_end {
        return;
    }
    if !matches!(
        res.effects.get(res.pc),
        Some(
            Effect::SearchLibraryBeforeShuffle { .. }
                | Effect::EachPlayerSearchBeforeShuffle { .. }
                // Everybody shuffles once all cards have moved.
                | Effect::PlayersSearch { .. }
                | Effect::SearchWithManaDifference { .. }
                | Effect::SearchAndReveal { .. }
        )
    ) {
        state.shuffle_library(library);
    }
}

/// One card taken from a foreign library, before the move attempts entry.
#[derive(Clone, Copy, Debug, Hash)]
pub struct BattlefieldFind {
    pub(super) object: ObjectId,
    pub(super) version: u32,
    pub(super) controller: PlayerId,
    pub(super) base_controller: PlayerId,
    pub(super) kind: ObjectKind,
    pub(super) tapped: bool,
}

/// Whether this search puts a single foreign card into play, then shuffles.
/// Searches that put the find on top use the opposite order.
pub(super) fn is_foreign_battlefield_find(
    res: &Resolution,
    library: PlayerId,
    searcher: PlayerId,
    finds: &[baylee_cards_dsl::Find],
) -> bool {
    library != searcher
        && matches!(finds, [find] if *find == baylee_cards_dsl::Find::BATTLEFIELD)
        && matches!(
            res.effects.get(res.pc),
            Some(Effect::SearchLibraryOf {
                library: PlayerRel::Chosen | PlayerRel::ControllerOfTarget,
                owner_searches: false,
                ..
            })
        )
}

/// True when entry work must finish before this search resumes.
pub(super) fn put_foreign_battlefield_find(
    state: &mut GameState,
    res: &mut Resolution,
    library: PlayerId,
    searcher: PlayerId,
    found: Option<ObjectId>,
) -> bool {
    let Some(object) = found.and_then(|id| state.object_mut(id)) else {
        finish_shuffle(state, res, library);
        return false;
    };
    let find = BattlefieldFind {
        object: object.id,
        version: object.version,
        controller: object.controller,
        base_controller: object.base_controller,
        kind: object.kind,
        tapped: object.status.contains(crate::object::Status::TAPPED),
    };
    object.kind = ObjectKind::Permanent;
    object.set_controller(searcher);
    state.begin_team_search(library);
    state.entries.set_putter(searcher);
    let _ = state.move_object(
        find.object,
        ZoneLocation::Battlefield,
        ZonePosition::Top,
        Cause::Effect,
    );
    state.finish_team_search(library);
    if state.entries.contains(find.object) {
        res.awaiting = Some(AwaitingOp::Entry {
            next: None,
            after: Some(super::after_entry::AfterEntry::ShuffleAfterForeignFind {
                library,
                searcher,
                find,
            }),
        });
        return true;
    }
    finish_battlefield_find(state, res, library, find);
    false
}

pub(super) fn finish_battlefield_find(
    state: &mut GameState,
    res: &mut Resolution,
    library: PlayerId,
    find: BattlefieldFind,
) {
    if let Some(object) = state.object_mut(find.object) {
        if object.zone == Zone::Library && object.version == find.version {
            object.controller = find.controller;
            object.base_controller = find.base_controller;
            object.kind = find.kind;
            state.restore_tapped(find.object, find.tapped);
        } else if object.zone == Zone::Battlefield && object.version == find.version.wrapping_add(1)
        {
            res.subject.found.push(baylee_core::ids::DamageSourceRef {
                object: find.object,
                version: object.version,
            });
        }
    }
    finish_shuffle(state, res, library);
}

/// Consent precedes inspection; declining never shuffles the library.
pub(super) fn resume_consent(
    state: &mut GameState,
    res: &mut Resolution,
    answer: bool,
) -> Option<Flow> {
    let since = state.journal.last_seq();
    let pending = match res.awaiting {
        Some(AwaitingOp::MaySearchBasicLand { player, count }) => {
            res.awaiting = None;
            if answer {
                basic_land(state, res, player, count)
            } else {
                None
            }
        }
        Some(AwaitingOp::ConfirmLibrarySearch { filter, find }) => {
            res.awaiting = None;
            let you = res.controller;
            if answer && allowed(state, res, you, you) {
                begin_mixed_search(state, res, filter, find, false)
            } else {
                graveyard_only(state, res, filter, find)
            }
        }
        Some(AwaitingOp::ConfirmOptionalSearch { filter, finds }) => {
            res.awaiting = None;
            // The chosen player (or the current player of the loop) owns
            // the decision and the library, even under Opposition Agent.
            let you = match res.effects.get(res.pc) {
                Some(Effect::SearchLibraryOf {
                    library,
                    owner_searches: true,
                    ..
                }) => *players_of(*library, state, res.controller, res).first()?,
                _ => res.controller,
            };
            if answer {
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
                        optional: true,
                    },
                )
            } else {
                None
            }
        }
        _ => return None,
    };
    if let Some(pending) = pending {
        return Some(next_choice(state, res, since, pending));
    }
    Some(finish_choice(state, res, since))
}

/// Whether the search that `offer` begins with can be chosen ([`allowed`]);
/// `None` when it begins with something else.
pub(super) fn offer_possible(
    state: &GameState,
    res: &Resolution,
    offer: &[Effect],
) -> Option<bool> {
    let you = res.controller;
    let (library, searcher) = match offer.first()? {
        Effect::SearchLibrary { .. }
        | Effect::SearchLibraryBeforeShuffle { .. }
        | Effect::SearchLibraryUpTo { .. }
        | Effect::SearchLibraryEach { .. }
        | Effect::SearchLibraryDistinctNames { .. } => (you, you),
        Effect::SearchLibraryOf {
            library,
            owner_searches,
            ..
        } => {
            let library = players_of(*library, state, you, res).first().copied()?;
            (library, if *owner_searches { library } else { you })
        }
        _ => return None,
    };
    Some(allowed(state, res, library, searcher))
}

/// The opponent whose Opposition Agent takes `searcher`'s search of their
/// own library over, if one does (CR 724.2). Multiple player-control effects
/// overwrite in timestamp order; the newest Agent gets the searching
/// player's choices.
pub(super) fn taken_over_by(state: &GameState, searcher: PlayerId) -> Option<PlayerId> {
    state
        .effects
        .iter()
        .filter(|fx| {
            matches!(fx.modifier, baylee_cards_dsl::Modifier::SearchTakeover)
                && state.is_opponent(fx.controller, searcher)
                && !state.has_left(fx.controller)
        })
        .max_by_key(|fx| fx.timestamp)
        .map(|fx| fx.controller)
}

/// "You may search your library" while an opponent's Opposition Agent will
/// make the search's choices: whether to search at all is still the
/// searching player's, decided before the search begins and so before the
/// Agent controls anything (CR 724.2). The Agent's controller was handed
/// the whole search, with "find nothing" the only way left to decline, and
/// Spellseeker's controller was never asked (report 01a234ee).
///
/// This is the question of a definition that has the "may" in the search's own
/// `optional`. Without an Agent such a search begins unasked, which is not
/// what "may search" says: who declines has not searched, sees no card of the
/// library and does not shuffle it. A definition asks with
/// [`Effect::MayDo`](baylee_cards_dsl::Effect::MayDo) around a search that is
/// not `optional`; the older ones have not all been changed.
/// From rules revision 1 (`HouseRules::rules_revision`): below it (every
/// record from before the fix) the Agent's controller is handed the search
/// at once, as it was played.
pub(super) fn begin_optional_search_under_takeover(
    state: &GameState,
    res: &mut Resolution,
    filter: &'static baylee_cards_dsl::Filter,
    finds: &'static [baylee_cards_dsl::effect::Find],
) -> Option<Pending> {
    let you = res.controller;
    // COMPAT(rules_revision 1): below it, Opposition Agent and its kin are
    // not asked first; the search goes on as before 06.12.2026.
    if state.rules_revision < 1
        || taken_over_by(state, you).is_none()
        || !allowed(state, res, you, you)
    {
        return None;
    }
    res.awaiting = Some(AwaitingOp::ConfirmOptionalSearch { filter, finds });
    Some(Pending::YesNo {
        player: you,
        prompt: YesNoPrompt::SearchLibrary,
        source: resolving_ability(state, res),
    })
}
