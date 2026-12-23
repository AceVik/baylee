//! What this seat could do with each card right now: the offers `rebuild_board` lights.

#[allow(clippy::wildcard_imports)] // the parent's own vocabulary
use super::*;

/// Which permanents have an ability that can be activated right now.
///
/// Straight off `LegalActions`, both halves of it: `mana_abilities` names a
/// source once however many mana abilities it has, `abilities` names a
/// `(source, index)` pair per ability. The table only needs "does this card
/// have anything to do", so both collapse to the same set of sources — the
/// menu that asks *which* one is built later, from the same list, by
/// `abilities::options`.
///
/// And, while this seat declares attackers or blockers, the creatures the
/// declaration can take now ([`Interaction::is_selectable`], read off the
/// engine's `Pending`): a blocker only where it may block the attacker in
/// focus. A board of a dozen creatures blocking a flier lit nothing, and
/// the one card a click would take looked like the eleven it would refuse
/// (report 31). The other seats' creatures in the declaration (the attackers
/// aimed at, a planeswalker attacked) are left to the focus ring.
pub(super) fn activatable(duel: &Duel) -> std::collections::HashSet<ObjectId> {
    let mut lit = std::collections::HashSet::new();
    activatable_into(duel, &mut lit);
    lit
}

/// Writes the objects with an ability the player may activate now into `lit`, replacing what was there.
pub fn activatable_into<S: std::hash::BuildHasher>(
    duel: &Duel,
    lit: &mut std::collections::HashSet<ObjectId, S>,
) {
    lit.clear();
    if let Some(legal) = duel
        .interaction
        .as_ref()
        .and_then(Interaction::legal_actions)
    {
        lit.extend(
            legal
                .mana_abilities
                .iter()
                .copied()
                .chain(legal.abilities.iter().map(|(source, _)| *source)),
        );
    }
    let doors = outside_doors(duel);
    if !doors.is_empty() && shown_from_outside(duel).any(|card| offered_now(duel, card)) {
        lit.extend(doors);
    }
    if let Some(choice) = duel
        .interaction
        .as_ref()
        .filter(|i| i.is_mine() && i.is_combat())
    {
        // The declaration names the candidates, including the other head's
        // creatures. An attacker being aimed at is selectable too, but is
        // never one of the block candidates.
        lit.extend(
            choice
                .selectable()
                .iter()
                .copied()
                .filter(|id| choice.is_selectable(*id)),
        );
    }
}

/// The permanents that let this seat play cards from outside the game (The
/// Holodeck), while it may play one: a tap on one shows those cards, and it is
/// lit as they are, since they lie nowhere on the table.
pub(crate) fn outside_doors(duel: &Duel) -> Vec<ObjectId> {
    use baylee_cards_dsl::{AbilityDef, AltCastZones, Modifier};
    let opens = |permanent: &baylee_view::PublicObject| {
        let printed = permanent.rules?;
        let def = baylee_cards::by_index(printed.card)?;
        let mut abilities = def.abilities_for_face(usize::from(printed.face)).iter();
        abilities.find(|ability| {
            matches!(ability, AbilityDef::Static(it) if matches!(
                it.modifier,
                Modifier::ZonePlayGrant(grant)
                    if grant.zones == AltCastZones::OwnGraveyardOrOutside
            ))
        })
    };
    let Some(view) = duel.view.as_ref() else {
        return Vec::new();
    };
    if !baylee_client_core::browser::Browser::offers_the_shown(view, duel.interaction.as_ref()) {
        return Vec::new();
    }
    let me = baylee_client_core::decision::resource_player(view);
    view.battlefield
        .iter()
        .filter(|permanent| permanent.controller == me && opens(permanent).is_some())
        .map(|permanent| permanent.id)
        .collect()
}

/// The cards from outside the game this seat is shown at priority.
fn shown_from_outside(duel: &Duel) -> impl Iterator<Item = ObjectId> + '_ {
    let view = duel.view.as_ref();
    view.into_iter()
        .flat_map(|view| view.looking_at.iter())
        .map(|card| card.id)
}

/// Whether the engine offers to play `card` with what is floating.
fn offered_now(duel: &Duel, card: ObjectId) -> bool {
    let legal = duel
        .interaction
        .as_ref()
        .and_then(Interaction::legal_actions);
    legal.is_some_and(|legal| legal.lands.contains(&card) || legal.castable.contains(&card))
}

pub(super) fn ability_reach(duel: &Duel) -> std::collections::HashSet<ObjectId> {
    let Some(view) = &duel.view else {
        return std::collections::HashSet::new();
    };
    let Some(legal) = duel
        .interaction
        .as_ref()
        .and_then(Interaction::legal_actions)
    else {
        return std::collections::HashSet::new();
    };
    // The door to the cards from outside the game, where taps pay for one.
    let doors = outside_doors(duel)
        .into_iter()
        .filter(|_| shown_from_outside(duel).any(|card| duel.reachable.contains(&card)));
    legal
        .unpaid_abilities
        .iter()
        .filter_map(|&(source, index, _)| {
            abilities::mana_for(view, legal, source, index)
                .is_some()
                .then_some(source)
        })
        .chain(doors)
        .collect()
}

/// Whether the engine offers `card` only because 2 life pays its Phyrexian
/// symbols (CR 107.4f): the floating pool cannot pay them in mana. A click
/// on it would charge the life without a word, so where lands could pay the
/// mana it stays [`reachable`]; the click taps them first and the engine
/// asks which way to pay (`manaplan` rule 2: life is the player's decision).
pub(super) fn phyrexian_life_only(
    card: &baylee_view::HandObject,
    pool: &baylee_view::ManaPoolView,
) -> bool {
    manasources::hand_cost(card).is_some_and(|cost| {
        cost.phyrexian_count() > 0 && baylee_client_core::manaplan::plan(&cost, pool, &[]).is_none()
    })
}

/// Which cards a tap or two would make castable: in hand, in the command
/// zone, and in the seat's own graveyard.
///
/// The engine answers "castable" against the mana already floating, which is
/// the correct rules answer and a hand that looks empty to a player with five
/// untapped lands. This is the other half of that question, and the board
/// model draws it differently from `playable` on purpose: one is what the
/// game says, the other is what this client is offering to do about it.
///
/// Two questions, both of which have to be answered yes. "Can the lands pay
/// for it" is [`baylee_client_core::manaplan`]; "could it be cast at all right
/// now" is [`baylee_client_core::timing`], and it was missing — so a sorcery
/// was lit and clickable on an opponent's turn and over a stack that had not
/// resolved. The offer is not free: taking it taps the lands *first*, and the
/// engine then refuses the cast, which spends the turn's mana on nothing.
#[allow(clippy::too_many_lines)]
pub(super) fn reachable(duel: &Duel) -> std::collections::HashSet<ObjectId> {
    let Some(view) = duel.view.as_ref() else {
        return std::collections::HashSet::new();
    };
    // The caster's cards, pool and lands: this seat's, or those of the
    // player it controls (CR 724.5a). That player's spells are reached for
    // as this seat's own are: every card here is one the engine says it
    // casts once paid (`castable_once_paid`, asked of that player's legal
    // actions), so the planner withholds and never invents a play, also
    // under a control effect that restricts the plays (CR 724.7).
    let caster = baylee_client_core::decision::resource_player(view);
    let Some(legal) = duel
        .interaction
        .as_ref()
        .and_then(Interaction::legal_actions)
    else {
        return std::collections::HashSet::new();
    };
    let Some((pool, life)) = view.seat(caster).map(|s| (s.mana_pool, s.life)) else {
        return std::collections::HashSet::new();
    };
    let affordable =
        |id, card: Option<baylee_view::CardIdentity>, cost: baylee_core::mana::ManaCost| {
            // An `{X}` is the player's to announce, after the cast is begun
            // (CR 601.2b): the least it can be is 0, so a card is in reach when
            // the rest of its cost is. Refusing every X cost left Prismatic
            // Ending (`{X}{W}`) answering no click while the engine offered it
            // (#17); the X question is then capped by what the mana pays.
            // Priced as the engine charges it, increases and reductions both
            // (CR 601.2f): under Goblin Warchief a Goblin costs {1} less.
            // A mandatory additional cost with no other branch this seat can
            // pay is mana too (CR 118.8): Eaten Alive with no creature to
            // sacrifice, as `mana_run::spell_cost` prices it.
            let cost = card.map_or(cost, |card| {
                let floor = baylee_ai::spell_mandatory_mana_floor(view, id, card);
                if floor == baylee_core::mana::ManaCost::ZERO {
                    cost
                } else {
                    cost.combine(&floor)
                }
            });
            let cost = baylee_ai::spell_price(
                view,
                id,
                card,
                legal,
                baylee_engine::choice::CastModeKind::Normal,
                least_x(cost),
            );
            let cost = card.map_or(cost, |card| baylee_ai::less_delve(view, id, card, cost));
            // A card already in `legal.castable` is in this sweep only when
            // `phyrexian_life_only` kept it here so untapped lands can offer to
            // pay the Phyrexian mana instead of life. Settling those symbols with
            // life again would plan zero taps and mark a life-only card as needing
            // land taps even over off-colour lands.
            if legal.castable.contains(&id) {
                manasources::plan_for_spell(
                    &cost,
                    &pool,
                    view,
                    legal,
                    id,
                    baylee_engine::choice::CastModeKind::Normal,
                )
                .is_some()
            } else {
                manasources::plan_with_life_for_spell(
                    &cost,
                    &pool,
                    view,
                    legal,
                    id,
                    baylee_engine::choice::CastModeKind::Normal,
                    life,
                )
                .is_some()
            }
        };
    baylee_client_core::decision::hand(view)
        .iter()
        .filter(|card| !legal.lands.contains(&card.id))
        .filter(|card| !legal.castable.contains(&card.id) || phyrexian_life_only(card, &pool))
        // The engine's own word on everything but the mana, and so on its
        // targets (CR 601.2c): a card it would not cast once paid is never
        // tapped for. Terror beside a White Knight (protection, CR 702.16b) got
        // past `targeting`, which reads a filter and nothing else that stops a
        // target, and past the AI's check, which a payable mode skipped
        // (NEW-04).
        .filter(|card| legal.castable_once_paid(card.id))
        // No timing rule of this client's own is asked here. The engine's
        // `payable` has asked it with every rule but the mana, so a sorcery
        // on an opponent's turn is never in it, and a card it names is one
        // that may be cast now whoever gave it flash: its own keyword, an
        // optional cost, a filter (Sigarda's Aid: "Aura and Equipment
        // spells"), a static on another permanent (Teferi, Mage of Zhalfir:
        // creature cards in hand), Vedalken Orrery. The client's reading of
        // the view and of the printed card knew only the first of those, and
        // refused the rest (`reach_scenes_tests`).
        // And it has to print a cost at all (CR 202.1b). A blank cost is
        // payable by an empty pool, so a suspend-only card was "reachable"
        // with a plan of no taps at all: the click armed a run, the run
        // finished at once and asked the engine to cast a card it will never
        // offer. The engine has the same rule in `casting::has_a_printed_cost`
        // — this is the client not offering what that will refuse.
        .filter(|card| {
            manasources::hand_cost(card).is_some_and(|cost| cost.symbols().next().is_some())
                || !castmodes::reachable_modes(view, legal, card.id).is_empty()
        })
        .filter(|card| {
            // Only a mode with a price of its own is left (Cyclonic Rift with
            // nothing to bounce, #00): the printed cost reaches nothing the
            // engine will cast, so only the modes castmodes can pay count.
            if baylee_cards::by_index(card.card.index).is_some_and(|def| {
                def.faces[0].kicked_targets.is_some()
                    || def
                        .abilities_for_face(usize::from(card.card.face))
                        .iter()
                        .any(|a| {
                            a.modal_spell().is_some_and(|(modes, choose, _)| {
                                !choose.is_one()
                                    && modes.iter().any(|m| m.additional_cost.is_some())
                            })
                        })
            }) || crate::targeting::only_a_dearer_mode_is_left(view, card.card)
            {
                return !castmodes::reachable_modes(view, legal, card.id).is_empty();
            }
            // The engine names the ways a card with a price of its own may be
            // cast now. If it names some and the ordinary one is not among
            // them, the front is not castable now (an adventure's instant
            // half on an opponent's turn): its cost is no way in.
            let ways = crate::mana_run::named_ways(legal, card.id);
            let front_now = ways.is_empty()
                || ways
                    .iter()
                    .any(|(kind, _)| matches!(kind, baylee_engine::choice::CastModeKind::Normal));
            (front_now
                && manasources::hand_cost(card)
                    .is_some_and(|cost| affordable(card.id, Some(card.card), cost)))
                || !castmodes::reachable_modes(view, legal, card.id).is_empty()
        })
        // And there has to be something to point it at (CR 601.2c). Last in
        // the chain because it is the only filter here that walks the
        // battlefield, so it is asked only about a card the rest already
        // agreed on. `targeting` withholds the offer solely when it can
        // *prove* no legal target exists and offers whenever it cannot tell,
        // which is the opposite default from `castmodes::parts_payable` and
        // deliberately so — the reasoning is in that module's header.
        .filter(|card| !targeting::provably_targetless(view, card.card))
        .filter(|card| {
            !castmodes::reachable_modes(view, legal, card.id).is_empty()
                || baylee_ai::spell_can_be_cast_now(view, legal, card.id, card.card)
        })
        .map(|card| card.id)
        // The command zone is castable from too (CR 903.8), and leaving it
        // out is why a commander could not be played. A card the engine has
        // not offered yet — because the mana is not floating — is reached
        // for by tapping lands, and this set is the whole of what the client
        // will offer to do that for. It only ever read the hand, so the one
        // card a commander deck is built around answered no click at all:
        // not `castable`, not `reachable`, no ability to activate, so the
        // tap fell through to the last branch and opened the zone browser.
        //
        // The tax is part of the cost and has to be added here rather than
        // read off the card: CR 903.8 is `{2}` more generic for each previous
        // cast *of that commander*, which is why `CommanderView::casts` is
        // per commander and not per seat.
        .chain(
            view.seat(caster)
                .into_iter()
                .flat_map(|seat| seat.commanders.iter())
                .filter(|c| !legal.castable.contains(&c.object))
                .filter(|c| legal.castable_once_paid(c.object))
                // Still *in* the zone. A commander on the battlefield or in a
                // graveyard is named by the same `CommanderView` — the handle
                // follows the card through every move (CR 400.7) — and only
                // the one standing in the command zone is castable from it.
                .filter(|c| {
                    view.command
                        .get(caster.get() as usize)
                        .is_some_and(|zone| zone.iter().any(|o| o.id == c.object))
                })
                // Its timing is the engine's too: `payable` is asked with every
                // rule but the mana (CR 903.8), so a sorcery-speed commander
                // is never in it on an opponent's turn. But `payable` names a
                // card for any way it may be cast, and the front is priced
                // here: where the engine names ways and the ordinary one is
                // not among them (an adventurer commander on an opponent's
                // turn, castable only as its instant), the front is no way in,
                // as for a hand card. The other ways stay unlit from here.
                .filter(|c| {
                    let ways = crate::mana_run::named_ways(legal, c.object);
                    ways.is_empty()
                        || ways.iter().any(|(kind, _)| {
                            matches!(kind, baylee_engine::choice::CastModeKind::Normal)
                        })
                })
                .filter(|c| {
                    commander_cost(c).is_some_and(|cost| {
                        affordable(c.object, c.card, cost.with_more_generic(2 * c.casts))
                    })
                })
                .map(|c| c.object),
        )
        // And the seat's own graveyard, for a card it may cast from there
        // (flashback, CR 702.34a, #242; escape, disturb, a graveyard
        // permission). The engine offers such a card in `castable` only once
        // its cost is floating, exactly as it does a hand card, so until this
        // read the graveyard, Snapcaster Mage's Opt was a card nothing could
        // click on: it ended the turn in the graveyard beside the untapped
        // Island that paid for it.
        //
        // Priced at what the engine names for each way it may be cast from
        // there (`LegalActions::cast_ways`), and never at the card's own
        // cost: Think Twice is `{1}{U}` in hand and `{2}{U}` from the
        // graveyard, and Malevolent Hermit `{1}{U}` in hand and, disturbed
        // as Benevolent Geist, `{2}{U}` from it. The price and the taps are
        // [`crate::mana_for`]'s, so a card lit here is one a click taps for.
        .chain(
            view.graveyards
                .get(caster.get() as usize)
                .into_iter()
                .flatten()
                .filter(|o| !legal.castable.contains(&o.id) && legal.castable_once_paid(o.id))
                .filter(|o| pile_card_reachable(duel, view, legal, &pool, life, o, false))
                .map(|o| o.id),
        )
        // And any exile zone, for a card the engine offers to cast from exile
        // once its mana is made (`legal.payable`: an adventure's creature half,
        // CR 716.3d; a foretold card for its foretell cost, CR 702.143a; an
        // exile cast permission). Permission is a game-state fact
        // `PublicObject` does not carry, so `legal.payable` is the gate: the
        // engine has already checked the permission and target legality, and
        // it names the price (a foretold Doomskar is `{1}{W}{W}`, not its
        // printed `{3}{W}{W}`).
        .chain(
            view.exile
                .iter()
                .flatten()
                .filter(|o| !legal.castable.contains(&o.id) && legal.payable.contains(&o.id))
                .filter(|o| pile_card_reachable(duel, view, legal, &pool, life, o, true))
                .map(|o| o.id),
        )
        // And the cards from outside the game a permission offers (The
        // Holodeck), which the view shows while they may be played.
        .chain(
            view.looking_at
                .iter()
                .filter(|o| !legal.castable.contains(&o.id) && legal.payable.contains(&o.id))
                .filter(|o| pile_card_reachable(duel, view, legal, &pool, life, o, true))
                .map(|o| o.id),
        )
        // Gwenom's visible top is checked face by face in `cast_ways`: do
        // not apply the visible front's timing or targets to an Adventure or
        // a back face the engine actually offered. Zero remaining mana is a
        // valid plan; the life part is named by the route itself.
        .chain(
            view.library_tops
                .iter()
                .filter(|top| top.owner == caster)
                .filter(|top| !legal.castable.contains(&top.id) && legal.castable_once_paid(top.id))
                .filter(|top| pile_in_reach(duel, view, legal, top.id))
                .map(|top| top.id),
        )
        .collect()
}

/// Whether a card in a graveyard or exile can be cast right now once its mana
/// is made, checking each way the engine names in `LegalActions::cast_ways`
/// against that way's own face timing, targets and price (CR 601.3e; fault 71).
///
/// Falls back to the visible front face (`o.types`, `has_flash(card)`, `card`)
/// only when `LegalActions::cast_ways` names no way for `o.id`.
fn pile_card_reachable(
    duel: &Duel,
    view: &baylee_view::PlayerView,
    legal: &baylee_engine::choice::LegalActions,
    pool: &baylee_view::ManaPoolView,
    life: i32,
    o: &baylee_view::PublicObject,
    check_cast_now: bool,
) -> bool {
    let Some(card) = o.card else {
        return false;
    };
    let mut had_way = false;
    let any_way = legal
        .cast_ways
        .iter()
        .filter(|(id, _)| *id == o.id)
        .any(|(_, way)| {
            had_way = true;
            pile_way_reachable(view, legal, pool, life, o, card, way, check_cast_now)
        });
    if had_way {
        return any_way && pile_in_reach(duel, view, legal, o.id);
    }
    (baylee_client_core::timing::allows(view, o.types, has_flash(card))
        || flash_granted_in_a_pile(view, legal, o.id, card, check_cast_now))
        && pile_in_reach(duel, view, legal, o.id)
        && !targeting::provably_targetless_from(view, card, Some(o.id))
        && (!check_cast_now || baylee_ai::spell_can_be_cast_now(view, legal, o.id, card))
}

/// Whether one `LegalActions::cast_ways` entry on a graveyard or exiled card
/// passes its cast face's timing, target check and mana plan (CR 601.3e).
#[allow(clippy::too_many_arguments)]
fn pile_way_reachable(
    view: &baylee_view::PlayerView,
    legal: &baylee_engine::choice::LegalActions,
    pool: &baylee_view::ManaPoolView,
    life: i32,
    o: &baylee_view::PublicObject,
    card: baylee_view::CardIdentity,
    way: &baylee_engine::choice::CastModeDesc,
    check_cast_now: bool,
) -> bool {
    use baylee_engine::choice::CastModeKind;
    let face_card = if matches!(way.kind, CastModeKind::Disguise) {
        if !baylee_client_core::timing::allows(view, baylee_core::types::TypeSet::CREATURE, false) {
            return false;
        }
        card
    } else if matches!(way.kind, CastModeKind::Plot) {
        let me = baylee_client_core::decision::resource_player(view);
        if !view.is_active(me)
            || !matches!(
                view.phase,
                baylee_view::Phase::FirstMain | baylee_view::Phase::SecondMain
            )
            || !view.stack.is_empty()
            || !baylee_client_core::timing::allows(
                view,
                baylee_core::types::TypeSet::SORCERY,
                false,
            )
            || targeting::provably_targetless_from(view, card, Some(o.id))
            || (check_cast_now && !baylee_ai::spell_can_be_cast_now(view, legal, o.id, card))
        {
            return false;
        }
        card
    } else {
        let face = match way.kind {
            CastModeKind::Face(at)
            | CastModeKind::EscapeGranted { face: at, .. }
            | CastModeKind::LibraryTopLife { face: at, .. } => {
                let Ok(at) = u8::try_from(at) else {
                    return false;
                };
                at
            }
            _ => card.face,
        };
        let face_card = baylee_view::CardIdentity { face, ..card };
        let (types, flash) = if face == card.face {
            (o.types, has_flash(card))
        } else {
            let Some(def) = baylee_cards::by_index(card.index) else {
                return false;
            };
            let Some(face_def) = def.faces.get(usize::from(face)) else {
                return false;
            };
            (face_def.types, has_flash(face_card))
        };
        if !(baylee_client_core::timing::allows(view, types, flash)
            || flash_granted_in_a_pile(view, legal, o.id, face_card, check_cast_now))
            || targeting::provably_targetless_from(view, face_card, Some(o.id))
            || (check_cast_now && !baylee_ai::spell_can_be_cast_now(view, legal, o.id, face_card))
        {
            return false;
        }
        face_card
    };
    let cost = baylee_ai::less_delve(view, o.id, face_card, least_x(way.cost));
    if legal.castable.contains(&o.id) {
        manasources::plan_for_spell(&cost, pool, view, legal, o.id, way.kind).is_some()
    } else {
        manasources::plan_with_life_for_spell(&cost, pool, view, legal, o.id, way.kind, life)
            .is_some()
    }
}

/// Whether a card in a graveyard, exile or a visible library top has an
/// engine-named price the seat can pay: the price [`spell_cost`] reads and
/// the taps [`crate::mana_for`] plans, so lighting and clicking agree. An
/// empty mana plan is still a plan, not a missing mana cost.
fn pile_in_reach(
    duel: &Duel,
    view: &baylee_view::PlayerView,
    legal: &baylee_engine::choice::LegalActions,
    card: ObjectId,
) -> bool {
    spell_cost(view, legal, card).is_some() && crate::mana_for(duel, card).is_some()
}

/// Which cards a tap or two would make suspendable: the engine's own list of
/// them (`LegalActions::unpaid_suspend`, every rule of CR 116.2f asked but the
/// mana, the special action's sorcery timing included), whose cost the seat's
/// untapped sources pay ([`crate::suspend_mana_for`]). The engine names each
/// cost, so nothing here reads one off a card or guesses at the timing.
pub(super) fn suspend_reach(duel: &Duel) -> std::collections::HashSet<ObjectId> {
    let Some(legal) = duel
        .interaction
        .as_ref()
        .and_then(Interaction::legal_actions)
    else {
        return std::collections::HashSet::new();
    };
    legal
        .unpaid_suspend
        .iter()
        .map(|(card, _)| *card)
        .filter(|card| !legal.suspendable.contains(card))
        .filter(|card| crate::suspend_mana_for(duel, *card).is_some())
        .collect()
}

/// Foretell needs only priority on its owner's turn, not a main phase or an
/// empty stack (CR 702.143a). Its special action always costs {2}; the printed
/// foretell cost is for the later cast, not for this payment.
pub(super) fn foretell_reach(duel: &Duel) -> std::collections::HashSet<ObjectId> {
    let Some(legal) = duel
        .interaction
        .as_ref()
        .and_then(Interaction::legal_actions)
    else {
        return std::collections::HashSet::new();
    };
    legal
        .unpaid_foretell
        .iter()
        .copied()
        .filter(|&card| crate::foretell_mana_for(duel, card).is_some())
        .collect()
}

/// A commander's printed cost, before CR 903.8's tax.
///
/// The card is named on the [`baylee_view::CommanderView`] itself rather than
/// looked up through the object, because a commander is public in every zone
/// (CR 903.3) and the view says so there whatever zone it is sitting in.
/// The printed face a `CardIdentity` names, out of the compiled registry.
///
/// A card the registry does not have answers `None`, and both callers read
/// that as the cautious thing: no types and no flash, which
/// [`baylee_client_core::timing::allows`] treats as sorcery speed. That is
/// the same reading `manasources::hand_cost` already gives such a card by
/// offering no cost at all.
pub(super) fn printed_face(
    card: baylee_view::CardIdentity,
) -> Option<&'static baylee_cards_dsl::FaceDef> {
    let def = baylee_cards::by_index(card.index)?;
    def.faces.get(card.face as usize).or(def.faces.first())
}

/// Whether a printed static lets spells matching a filter be cast as though
/// they had flash (`Modifier::GrantFlash`, CR 601.3b) where it can reach
/// `card` cast from somewhere other than the hand: its own statics are read
/// where they work from `own` (a graveyard or exile for a card cast from
/// there), a permanent's on the battlefield as well (Sigarda's Aid's "Aura and
/// Equipment spells", Quick Sliver's "Sliver spells"). The view carries the
/// card types an effect gives flash to (`PlayerView::flash_types`) but not such
/// a filter, so where one is in reach the engine's `payable`, which asked the
/// timing with it, decides.
pub(super) fn grants_flash_from(
    view: &baylee_view::PlayerView,
    card: baylee_view::CardIdentity,
    own: &[baylee_cards_dsl::ZoneRef],
) -> bool {
    use baylee_cards_dsl::ZoneRef;
    let grants = |index, face: usize, zones: &[ZoneRef]| {
        baylee_cards::by_index(index).is_some_and(|def| {
            def.abilities_for_face(face).iter().any(|ability| {
                matches!(
                    ability,
                    baylee_cards_dsl::AbilityDef::Static(sa)
                        if matches!(sa.modifier, baylee_cards_dsl::Modifier::GrantFlash { .. })
                            && zones.contains(&sa.source_zone)
                )
            })
        })
    };
    grants(card.index, usize::from(card.face), own)
        || view
            .battlefield
            .iter()
            .filter_map(|obj| obj.rules)
            .any(|r| {
                grants(
                    r.card,
                    usize::from(r.face),
                    &[ZoneRef::Battlefield, ZoneRef::BattlefieldOrCommand],
                )
            })
}

/// Whether flash granted by a filter (`grants_flash_from`) lets a card in
/// a graveyard or, with `exiled`, in exile through where the client's own
/// timing rule would not: the engine's `payable` asked the timing with the
/// grant, as for a hand card (`reachable`).
fn flash_granted_in_a_pile(
    view: &baylee_view::PlayerView,
    legal: &baylee_engine::choice::LegalActions,
    id: ObjectId,
    card: baylee_view::CardIdentity,
    exiled: bool,
) -> bool {
    use baylee_cards_dsl::ZoneRef;
    let own: &[ZoneRef] = if exiled {
        &[ZoneRef::Exile, ZoneRef::NotBattlefield]
    } else {
        &[ZoneRef::Graveyard, ZoneRef::NotBattlefield]
    };
    legal.payable.contains(&id) && grants_flash_from(view, card, own)
}

/// Whether the card behind a view's handle prints flash (CR 702.8a).
///
/// `keywords_for_face` and not `face.keywords`, because a single-faced card
/// keeps its keywords on the `CardDef` and leaves the face's list empty.
pub(super) fn has_flash(card: baylee_view::CardIdentity) -> bool {
    baylee_cards::by_index(card.index).is_some_and(|def| {
        def.keywords_for_face(card.face as usize)
            .contains(baylee_cards_dsl::KeywordSet::FLASH)
    })
}

pub(super) fn commander_cost(
    c: &baylee_view::CommanderView,
) -> Option<baylee_core::mana::ManaCost> {
    let card = c.card?;
    let def = baylee_cards::by_index(card.index)?;
    let face = def.faces.get(card.face as usize).or(def.faces.first())?;
    Some(face.mana_cost)
}

/// `cost` with each `{X}` at its least, 0 (CR 107.3): what reaching for an X
/// spell has to be able to pay before the player names the X.
pub(super) fn least_x(cost: baylee_core::mana::ManaCost) -> baylee_core::mana::ManaCost {
    if cost.has_variable() {
        cost.with_x(0)
    } else {
        cost
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::test_support::{ViewBuilder, token};
    use baylee_core::ids::Defender;
    use baylee_engine::choice::BlockOption;

    fn obj(slot: u32) -> ObjectId {
        ObjectId::new(slot, 0)
    }

    /// My creatures 10 (may block only attacker 1), 11 (only attacker 2) and
    /// 12 (may block neither); the opponent's attackers 1 and 2. `asked` is
    /// the seat the block question is for.
    fn blocking_duel(asked: u8) -> Duel {
        let view = ViewBuilder::new(2)
            .with_battlefield(
                0,
                vec![
                    token(10, 0, "Wall", 0, 4),
                    token(11, 0, "Hawk", 1, 1),
                    token(12, 0, "Sleeper", 1, 1),
                ],
            )
            .with_battlefield(
                1,
                vec![
                    token(1, 1, "Earth Elemental", 4, 4),
                    token(2, 1, "Sky Drake", 2, 2),
                ],
            )
            .build();
        let pending = Pending::ChooseBlockers {
            demands: Vec::new(),
            player: PlayerId::new(asked),
            attacker: PlayerId::new(1),
            blockers: vec![
                BlockOption {
                    blocker: obj(10),
                    attackers: vec![obj(1)],
                },
                BlockOption {
                    blocker: obj(11),
                    attackers: vec![obj(2)],
                },
            ],
            capacity: Vec::new(),
            obeying: Vec::new(),
            bounds: Vec::new(),
        };
        Duel {
            interaction: Some(Interaction::new(pending, view.seat)),
            view: Some(view),
            ..Duel::default()
        }
    }

    /// Report 31: with a dozen creatures the one a click would take looked
    /// like the eleven it would refuse. While blockers are declared the
    /// creatures that may block the attacker in aim wear the offer light,
    /// and nothing else on the table does.
    #[test]
    fn blockers_that_may_block_the_aimed_attacker_are_lit_and_nothing_else() {
        let duel = blocking_duel(0);
        let lit = activatable(&duel);
        assert!(
            lit.contains(&obj(10)),
            "10 may block the attacker in aim and was not lit: {lit:?}"
        );
        assert!(
            !lit.contains(&obj(11)),
            "11 may only block the other attacker: {lit:?}"
        );
        assert!(!lit.contains(&obj(12)), "12 may block nothing: {lit:?}");
        assert!(
            !lit.contains(&obj(1)) && !lit.contains(&obj(2)),
            "the opponent's attackers are left to the focus ring: {lit:?}"
        );
    }

    /// The lit set follows the aim, which is why `track_proposals` rebuilds
    /// the board when it moves.
    #[test]
    fn the_lit_blockers_follow_the_attacker_in_aim() {
        let mut duel = blocking_duel(0);
        assert!(
            duel.interaction.as_mut().unwrap().toggle(obj(2))
                == baylee_client_core::interaction::SelectionOutcome::Added,
            "aiming at the second attacker"
        );
        let lit = activatable(&duel);
        assert!(lit.contains(&obj(11)), "11 may block 2 now: {lit:?}");
        assert!(!lit.contains(&obj(10)), "10 may not block 2: {lit:?}");
    }

    /// Another seat's block question offers none of this seat's creatures,
    /// so none of them is lit.
    #[test]
    fn another_seats_block_question_lights_none_of_my_creatures() {
        let duel = blocking_duel(1);
        let lit = activatable(&duel);
        assert!(
            lit.is_empty(),
            "it is not this seat's declaration, yet these were lit: {lit:?}"
        );
    }

    /// Declaring attackers lights this seat's candidates, not the opponent's
    /// creatures and not a creature that cannot attack.
    #[test]
    fn declaring_attackers_lights_my_candidates_only() {
        let view = ViewBuilder::new(2)
            .with_battlefield(
                0,
                vec![token(10, 0, "Soldier", 1, 1), token(11, 0, "Wall", 0, 4)],
            )
            .with_battlefield(1, vec![token(1, 1, "Earth Elemental", 4, 4)])
            .build();
        let pending = Pending::ChooseAttackers {
            alone: Vec::new(),
            minimum_required: None,
            player: view.seat,
            attackers: vec![obj(10)],
            defenders: vec![Defender::Player(PlayerId::new(1))],
            required: Vec::new(),
            limits: Vec::new(),
        };
        let duel = Duel {
            interaction: Some(Interaction::new(pending, view.seat)),
            view: Some(view),
            ..Duel::default()
        };
        let lit = activatable(&duel);
        assert!(lit.contains(&obj(10)), "the candidate was not lit: {lit:?}");
        assert!(
            !lit.contains(&obj(11)) && !lit.contains(&obj(1)),
            "a creature that cannot attack, or the opponent's, was lit: {lit:?}"
        );
    }

    #[test]
    fn giant_captain_can_click_a_partners_creature_in_both_declarations() {
        use baylee_engine::choice::PlayerAction;
        let [a, b, c, d] = [0, 1, 2, 3].map(PlayerId::new);
        let mut view = ViewBuilder::new(4)
            .with_battlefield(0, [token(1, 0, "Cat", 2, 2)])
            .with_battlefield(1, [token(2, 1, "Cat", 2, 2)])
            .with_battlefield(2, [token(3, 2, "Dog", 3, 3)])
            .build();
        view.active_partner = Some(b);
        let attack = Pending::ChooseAttackers {
            player: a,
            attackers: vec![obj(1), obj(2)],
            defenders: vec![Defender::Player(c), Defender::Player(d)],
            required: vec![],
            alone: vec![],
            minimum_required: None,
            limits: vec![],
        };
        let mut duel = Duel {
            interaction: Some(Interaction::new(attack, a)),
            view: Some(view),
            ..Duel::default()
        };
        let lit = activatable(&duel);
        assert!(lit.contains(&obj(1)) && lit.contains(&obj(2)));
        crate::input::pick_choice(&mut duel, 1);
        crate::input::activate_card(&mut duel, obj(2));
        let Some(PlayerAction::DeclareAttackers { attackers }) =
            duel.interaction.as_ref().unwrap().confirm()
        else {
            panic!("no declaration")
        };
        assert_eq!(attackers, [(obj(2), Defender::Player(d))]);
        let view = duel.view.as_mut().unwrap();
        view.active = c;
        view.active_partner = Some(d);
        let block = Pending::ChooseBlockers {
            player: a,
            attacker: c,
            blockers: vec![BlockOption {
                blocker: obj(2),
                attackers: vec![obj(3)],
            }],
            demands: vec![],
            capacity: vec![],
            obeying: vec![],
            bounds: vec![],
        };
        duel.interaction = Some(Interaction::new(block, a));
        assert_eq!(activatable(&duel), [obj(2)].into_iter().collect());
        crate::input::activate_card(&mut duel, obj(2));
        let Some(PlayerAction::DeclareBlockers { blockers }) =
            duel.interaction.as_ref().unwrap().confirm()
        else {
            panic!("no block")
        };
        assert_eq!(blockers, [(obj(2), obj(3))]);
    }

    #[test]
    fn adventure_exiled_card_and_phyrexian_metamorph_are_reachable_with_untapped_lands() {
        use baylee_core::generated::subtypes::land;
        use baylee_core::ids::PrintRef;
        use baylee_core::types::{SubtypeSet, TypeSet};
        use baylee_engine::choice::LegalActions;
        use baylee_view::{CardIdentity, HandObject, PublicObject};

        let rider_def = baylee_cards::decks::by_name("Murderous Rider")
            .and_then(baylee_cards::by_index)
            .expect("Murderous Rider in registry");
        let metamorph_def = baylee_cards::decks::by_name("Phyrexian Metamorph")
            .and_then(baylee_cards::by_index)
            .expect("Phyrexian Metamorph in registry");

        let swamp = |slot: u32| PublicObject {
            types: TypeSet::LAND,
            subtypes: SubtypeSet::from_slice(&[land::SWAMP]),
            power: None,
            toughness: None,
            ..token(slot, 0, "Swamp", 0, 0)
        };
        let mut rider_exiled = token(50, 0, "Murderous Rider", 2, 3);
        rider_exiled.card = Some(CardIdentity {
            index: rider_def.index,
            print: PrintRef::new(0),
            face: 0,
        });

        let metamorph_hand = HandObject {
            id: obj(60),
            card: CardIdentity {
                index: metamorph_def.index,
                print: PrintRef::new(0),
                face: 0,
            },
            name: "Phyrexian Metamorph".to_string(),
            mana_value: 4,
            colors: baylee_core::color::ColorSet::default(),
            types: metamorph_def.faces[0].types,
            commander: false,
        };

        let mut view = ViewBuilder::new(2)
            .with_battlefield(0, vec![swamp(1), swamp(2), swamp(3)])
            .with_exile(0, vec![rider_exiled])
            .build();
        view.hand.push(metamorph_hand);

        let legal = LegalActions {
            mana_abilities: vec![obj(1), obj(2), obj(3)],
            payable: vec![obj(50), obj(60)],
            ..LegalActions::default()
        };
        let pending = Pending::Priority {
            player: view.seat,
            legal: Box::new(legal),
        };
        let duel = Duel {
            interaction: Some(Interaction::new(pending, view.seat)),
            view: Some(view),
            ..Duel::default()
        };

        let reach = reachable(&duel);
        assert!(
            reach.contains(&obj(50)),
            "Murderous Rider in adventure exile should be reachable with 3 Swamps: {reach:?}"
        );
        assert!(
            reach.contains(&obj(60)),
            "Phyrexian Metamorph in hand should be reachable with 3 Swamps + 2 life: {reach:?}"
        );
        assert_eq!(
            crate::mana_for(&duel, obj(50)).map(|p| p.taps()),
            Some(3),
            "mana_for should plan 3 Swamps for Murderous Rider in exile"
        );
        assert_eq!(
            crate::mana_for(&duel, obj(60)).map(|p| p.taps()),
            Some(3),
            "mana_for should plan 3 Swamps for Phyrexian Metamorph in hand"
        );
    }

    #[test]
    fn ability_reach_and_options_cover_hand_cycling_face_down_turn_up_and_room_unlock() {
        use baylee_client_core::i18n::Lang;
        use baylee_core::generated::subtypes::land;
        use baylee_core::ids::PrintRef;
        use baylee_core::mana::ManaCost;
        use baylee_core::types::{SubtypeSet, TypeSet};
        use baylee_engine::choice::{LegalActions, TURN_FACE_UP, unlock_door};
        use baylee_view::{CardIdentity, HandObject, ObjectStatus, PublicObject};

        let card_id = |name: &str| CardIdentity {
            index: baylee_cards::decks::by_name(name).expect(name),
            print: PrintRef::new(0),
            face: 0,
        };
        let closet_id = CardIdentity {
            index: baylee_cards::by_oracle_id("52e77cc3-f8e9-4a20-811b-fe1e46a96ad7")
                .expect("Walk-In Closet // Forgotten Cellar")
                .index,
            print: PrintRef::new(0),
            face: 0,
        };
        let forest = |slot: u32| PublicObject {
            types: TypeSet::LAND,
            subtypes: SubtypeSet::from_slice(&[land::FOREST]),
            power: None,
            toughness: None,
            ..token(slot, 0, "Forest", 0, 0)
        };
        let cavern = PublicObject {
            status: ObjectStatus::FACE_DOWN,
            card: Some(card_id("Zoetic Cavern")),
            ..token(50, 0, "", 2, 2)
        };
        let room = PublicObject {
            types: TypeSet::ENCHANTMENT,
            unlocked_doors: Some([false, false]),
            card: Some(closet_id),
            rules: Some(closet_id.into()),
            ..token(51, 0, "Walk-In Closet", 0, 0)
        };
        let mut view = ViewBuilder::new(2)
            .with_battlefield(0, vec![forest(1), forest(2), forest(3), cavern, room])
            .build();
        view.hand.push(HandObject {
            id: obj(60),
            card: card_id("Ash Barrens"),
            name: "Ash Barrens".to_string(),
            mana_value: 0,
            colors: baylee_core::color::ColorSet::default(),
            types: TypeSet::LAND,
            commander: false,
        });

        let legal = LegalActions {
            mana_abilities: vec![obj(1), obj(2), obj(3)],
            unpaid_abilities: vec![
                (obj(50), TURN_FACE_UP, ManaCost::parse("{2}")),
                (obj(51), unlock_door(0), ManaCost::parse("{2}{G}")),
                (obj(51), unlock_door(1), ManaCost::parse("{3}{G}{G}")),
                (obj(60), 1, ManaCost::parse("{1}")),
            ],
            ..LegalActions::default()
        };
        let duel = Duel {
            interaction: Some(Interaction::new(
                Pending::Priority {
                    player: view.seat,
                    legal: Box::new(legal.clone()),
                },
                view.seat,
            )),
            view: Some(view.clone()),
            ..Duel::default()
        };
        let interaction = duel.interaction.as_ref().expect("interaction");

        let reach = ability_reach(&duel);
        assert!(reach.contains(&obj(50)) && reach.contains(&obj(51)) && reach.contains(&obj(60)));

        let cavern_opts =
            crate::abilities::options_for(Lang::En, &view, interaction, obj(50), None);
        assert_eq!(cavern_opts.len(), 1);
        assert_eq!(cavern_opts[0].cost.as_deref(), Some("{2}"));
        assert_eq!(
            crate::abilities::mana_for(&view, &legal, obj(50), TURN_FACE_UP).map(|p| p.taps()),
            Some(2)
        );

        let room_opts = crate::abilities::options_for(Lang::En, &view, interaction, obj(51), None);
        assert_eq!(room_opts.len(), 1);
        assert_eq!(room_opts[0].cost.as_deref(), Some("{2}{G}"));
        assert_eq!(
            crate::abilities::mana_for(&view, &legal, obj(51), unlock_door(0)).map(|p| p.taps()),
            Some(3)
        );
        assert!(crate::abilities::mana_for(&view, &legal, obj(51), unlock_door(1)).is_none());

        let barrens_opts =
            crate::abilities::options_for(Lang::En, &view, interaction, obj(60), None);
        assert_eq!(barrens_opts.len(), 1);
        assert_eq!(
            crate::abilities::mana_for(&view, &legal, obj(60), 1).map(|p| p.taps()),
            Some(1)
        );
        assert!(crate::abilities::printed_words(None, &view, obj(60), &barrens_opts[0]).is_some());
    }

    #[test]
    fn derelor_colored_tax_and_wild_growth_bonus_govern_client_reach_and_mana_for() {
        use baylee_core::generated::subtypes::land;
        use baylee_core::ids::{PrintRef, SubtypeId};
        use baylee_core::types::{SubtypeSet, TypeSet};
        use baylee_engine::choice::{CastModeKind, LegalActions};
        use baylee_view::{CardIdentity, HandObject, PublicObject};

        let card_id = |name: &str| CardIdentity {
            index: baylee_cards::decks::by_name(name).expect(name),
            print: PrintRef::new(0),
            face: 0,
        };
        let basic = |slot: u32, name: &str, sub: SubtypeId| PublicObject {
            types: TypeSet::LAND,
            subtypes: SubtypeSet::from_slice(&[sub]),
            power: None,
            toughness: None,
            ..token(slot, 0, name, 0, 0)
        };
        let derelor_id = card_id("Derelor");
        let derelor = PublicObject {
            card: Some(derelor_id),
            rules: Some(derelor_id.into()),
            ..token(10, 0, "Derelor", 4, 4)
        };
        let wg_id = card_id("Wild Growth");
        let wild_growth = PublicObject {
            types: TypeSet::ENCHANTMENT,
            attached_to: Some(obj(3)),
            card: Some(wg_id),
            rules: Some(wg_id.into()),
            ..token(11, 0, "Wild Growth", 0, 0)
        };
        let hand_card = |slot: u32, name: &str, types: TypeSet| {
            let cid = card_id(name);
            let def = baylee_cards::by_index(cid.index).expect(name);
            HandObject {
                id: obj(slot),
                card: cid,
                name: name.to_string(),
                mana_value: 1,
                colors: def.faces[0].mana_cost.colors(),
                types,
                commander: false,
            }
        };

        let mut view = ViewBuilder::new(2)
            .with_battlefield(
                0,
                vec![
                    basic(1, "Swamp", land::SWAMP),
                    basic(2, "Mountain", land::MOUNTAIN),
                    basic(3, "Forest", land::FOREST),
                    derelor,
                    wild_growth,
                ],
            )
            .build();
        view.hand = vec![
            hand_card(60, "Dark Ritual", TypeSet::INSTANT),
            hand_card(61, "Grizzly Bears", TypeSet::CREATURE),
        ];

        let mut legal = LegalActions {
            mana_abilities: vec![obj(1), obj(2), obj(3)],
            payable: vec![obj(60), obj(61)],
            spell_increases: vec![(obj(60), CastModeKind::Normal, 1)],
            ..LegalActions::default()
        };
        let make_duel = |v: &baylee_view::PlayerView, l: &LegalActions| Duel {
            interaction: Some(Interaction::new(
                Pending::Priority {
                    player: v.seat,
                    legal: Box::new(l.clone()),
                },
                v.seat,
            )),
            view: Some(v.clone()),
            ..Duel::default()
        };

        let duel = make_duel(&view, &legal);
        let reach = reachable(&duel);
        assert!(
            !reach.contains(&obj(60)),
            "Dark Ritual costs {{B}}{{B}} under Derelor"
        );
        assert!(
            reach.contains(&obj(61)),
            "Grizzly Bears is reachable from Wild Growth Forest"
        );
        assert_eq!(crate::mana_for(&duel, obj(61)).map(|p| p.taps()), Some(1));

        view.battlefield.push(basic(4, "Swamp", land::SWAMP));
        legal.mana_abilities.push(obj(4));
        let duel = make_duel(&view, &legal);
        assert!(reachable(&duel).contains(&obj(60)));
        assert_eq!(crate::mana_for(&duel, obj(60)).map(|p| p.taps()), Some(2));
    }
}
