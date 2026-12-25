use super::stack::{rules_face, stack_text};
use super::zones::{entitled_viewer, shown_elsewhere};
use super::{
    SeatContext, counter, graveyard_price, is_commander, loyalty_now, may_know_card, public_name,
};
use baylee_cards::dsl::AbilityDef;
use baylee_core::ids::{ObjectId, PlayerId, SeatSet};
use baylee_engine::choice::Pending;
use baylee_engine::object::{GameObject, ObjectKind, PrintedFace};
use baylee_engine::state::GameState;
use baylee_engine::zone::{Zone, ZoneLocation};
use baylee_view::{CardIdentity, CounterEntry, ObjectStatus, PublicObject, TargetRef};

mod abilities;

pub(super) type SourceReferences =
    std::collections::BTreeMap<baylee_core::ids::DamageSourceRef, Vec<ObjectId>>;

/// What every object of one view reads alike, found once for the view.
///
/// A view walks every public object of the table, and these answers are
/// about the board rather than the object. Borrowing the state is what makes
/// keeping them sound: nothing can write the board while a view is built.
pub(super) struct ViewBoard<'a> {
    pub(super) state: &'a GameState,
    /// The effects that grant an activated ability
    /// ([`baylee_engine::effects::grants`]) and how each reads, so that
    /// asking every permanent costs `effects + permanents × grants` and not
    /// `permanents × effects`.
    grants: Vec<(
        &'a baylee_engine::effects::ContinuousEffect,
        baylee_engine::text_changes::TextChangeMap,
    )>,
    /// What the board's lands make, solved for the first permanent that asks.
    lands: std::cell::OnceCell<baylee_engine::resolve::LandProduction<'a>>,
    /// The effects that keep permanents from untapping
    /// ([`baylee_engine::effects::untap_holds`]), usually none, so that a
    /// board without one asks no permanent about them.
    untap_holds: Vec<&'a baylee_engine::effects::ContinuousEffect>,
}

impl<'a> ViewBoard<'a> {
    pub(super) fn new(state: &'a GameState) -> Self {
        Self {
            state,
            grants: baylee_engine::effects::grants(state)
                .map(|effect| (effect, state.effect_text(effect)))
                .collect(),
            lands: std::cell::OnceCell::new(),
            untap_holds: baylee_engine::effects::untap_holds(state).collect(),
        }
    }

    /// `id`'s granted activated abilities, in slot order.
    fn granted(
        &self,
        id: ObjectId,
    ) -> impl Iterator<Item = baylee_engine::effects::GrantedAbility> {
        baylee_engine::effects::granted_from(self.state, self.grants.iter().copied(), id)
    }
}

pub(super) fn exact_object_view_with_access(
    state: &GameState,
    seat: PlayerId,
    source: baylee_core::ids::DamageSourceRef,
    controlled: SeatSet,
    references: &SourceReferences,
) -> Option<baylee_view::DamageSourceView> {
    let viewer = entitled_viewer(state.source_object(source)?, seat, controlled);
    exact_object_view(state, viewer, source, references)
}

fn exact_object_view(
    state: &GameState,
    seat: PlayerId,
    source: baylee_core::ids::DamageSourceRef,
    references: &SourceReferences,
) -> Option<baylee_view::DamageSourceView> {
    let obj = state.source_object(source)?;
    if obj.private_inventory() && obj.owner != seat {
        return None;
    }
    let known = may_know_card(obj, seat)
        && (!obj.zone.is_hidden_by_default() || (obj.zone == Zone::Hand && obj.owner == seat));
    let chars = obj.characteristics();
    Some(baylee_view::DamageSourceView {
        source,
        name: if known || !obj.zone.is_hidden_by_default() {
            public_name(state, obj, seat).into()
        } else {
            "Unknown source".into()
        },
        card: state
            .merged_top(obj)
            .card
            .filter(|_| known && state.merged_top(obj).token.is_none())
            .map(|c| CardIdentity {
                index: c.index,
                print: c.print,
                face: state.merged_top(obj).face_index,
            }),
        rules: obj.printed_face().filter(|_| known).map(rules_face),
        token: obj
            .active_token()
            .filter(|_| known)
            .map(baylee_cards::tokens::token_id),
        controller: obj.controller,
        zone: match obj.zone {
            Zone::Battlefield => baylee_view::LogZone::Battlefield,
            Zone::Stack => baylee_view::LogZone::Stack,
            Zone::Graveyard => baylee_view::LogZone::Graveyard,
            Zone::Exile => baylee_view::LogZone::Exile,
            Zone::Command => baylee_view::LogZone::Command,
            Zone::Hand => baylee_view::LogZone::Hand,
            Zone::Library | Zone::OutsideGame => baylee_view::LogZone::Library,
        },
        is_current: state
            .object(source.object)
            .is_some_and(|o| o.version == source.version),
        referenced_by: references.get(&source).cloned().unwrap_or_default(),
        colors: if known || !obj.zone.is_hidden_by_default() {
            chars.colors
        } else {
            baylee_core::color::ColorSet::EMPTY
        },
        types: if known || !obj.zone.is_hidden_by_default() {
            chars.types
        } else {
            baylee_core::types::TypeSet::EMPTY
        },
        power: (known || !obj.zone.is_hidden_by_default())
            .then_some(chars.power)
            .flatten(),
        toughness: (known || !obj.zone.is_hidden_by_default())
            .then_some(chars.toughness)
            .flatten(),
        keywords: if known || !obj.zone.is_hidden_by_default() {
            chars.keywords.bits()
        } else {
            0
        },
    })
}

pub(super) fn target_objects(
    state: &GameState,
    seat: PlayerId,
    pending: Option<&Pending>,
    ctx: &SeatContext,
    references: &mut Option<SourceReferences>,
) -> Vec<baylee_view::DamageSourceView> {
    let mut targets = std::collections::BTreeSet::new();
    for grant in state
        .granted_actions
        .iter()
        .filter(|g| g.player == seat || ctx.controlled_players.contains(g.player))
    {
        if let baylee_engine::choice::GrantedActionKind::PreventNextDamage {
            target: TargetRef::Object(reference),
            ..
        } = grant.offer.effect
        {
            targets.insert(reference);
        }
    }
    for &id in state.zones.list(ZoneLocation::Stack) {
        let Some(obj) = state.object(id) else {
            continue;
        };
        for (second, len) in [
            (false, obj.targets.len()),
            (true, obj.second_targets().len()),
        ] {
            for index in 0..len {
                if let Some(reference) = state.recorded_target_reference(
                    id,
                    second,
                    u32::try_from(index).expect("target slot"),
                ) {
                    targets.insert(reference);
                }
            }
        }
        for (group, inst) in obj.extra_target_instances().iter().enumerate() {
            let group = u32::try_from(group).expect("extra target group");
            for index in 0..inst.targets.len() {
                if let Some(reference) = state.recorded_extra_target_reference(
                    id,
                    group,
                    u32::try_from(index).expect("target slot"),
                ) {
                    targets.insert(reference);
                }
            }
        }
    }
    if let Some(Pending::ChooseTargets {
        player,
        reason:
            baylee_engine::choice::TargetPrompt::Retarget {
                current: TargetRef::Object(reference),
                ..
            },
        ..
    }) = pending
        && (*player == seat || ctx.awaiting == Some(seat))
    {
        targets.insert(*reference);
    }
    if let Some(Pending::ChooseNumber {
        reason: baylee_engine::choice::NumberPrompt::TextReplacement { target, .. },
        ..
    }) = pending
    {
        targets.insert(*target);
    }
    if targets.is_empty() {
        return Vec::new();
    }
    let refs = references.get_or_insert_with(|| state.stack_source_references());
    targets
        .into_iter()
        .filter_map(|source| {
            exact_object_view_with_access(state, seat, source, ctx.controlled_players, refs)
        })
        .collect()
}

fn object_targets(state: &GameState, obj: &GameObject) -> Vec<TargetRef> {
    if obj.zone != Zone::Stack {
        let mut out = Vec::new();
        if let Some(player) = obj.attached_player() {
            out.push(TargetRef::Player(player));
        }
        if obj.zone == Zone::Battlefield
            && let Some(partner) = state.paired_partner(obj.id)
            && let Some(partner_obj) = state.object(partner)
        {
            out.push(TargetRef::Object(baylee_core::ids::DamageSourceRef {
                object: partner,
                version: partner_obj.version,
            }));
        }
        return out;
    }
    let id = obj.id;
    let players = baylee_engine::eval::first_target_players(obj);
    // Nearly every object of a table points at nothing.
    if obj.targets.is_empty()
        && players.is_empty()
        && obj.second_targets().is_empty()
        && obj.second_target_players().is_empty()
        && obj.extra_target_instances().is_empty()
    {
        return Vec::new();
    }
    obj.targets
        .iter()
        .enumerate()
        .filter_map(|(index, _)| {
            state
                .recorded_target_reference(id, false, u32::try_from(index).expect("target slot"))
                .map(TargetRef::Object)
        })
        .chain(players.iter().map(TargetRef::Player))
        .chain(
            obj.second_targets()
                .iter()
                .enumerate()
                .filter_map(|(index, _)| {
                    state
                        .recorded_target_reference(
                            id,
                            true,
                            u32::try_from(index).expect("target slot"),
                        )
                        .map(TargetRef::Object)
                }),
        )
        .chain(obj.second_target_players().iter().map(TargetRef::Player))
        .chain(
            obj.extra_target_instances()
                .iter()
                .enumerate()
                .flat_map(|(group, inst)| {
                    let group = u32::try_from(group).expect("extra target group");
                    inst.targets
                        .iter()
                        .enumerate()
                        .filter_map(move |(index, _)| {
                            state
                                .recorded_extra_target_reference(
                                    id,
                                    group,
                                    u32::try_from(index).expect("target slot"),
                                )
                                .map(TargetRef::Object)
                        })
                        .chain(inst.players.iter().map(TargetRef::Player))
                }),
        )
        .collect()
}

fn word_changes(state: &GameState, id: ObjectId) -> Vec<baylee_view::WordChange> {
    if state.text_changes.is_empty() {
        return Vec::new();
    }
    let Some(object) = state.object(id) else {
        return Vec::new();
    };
    let source = baylee_core::ids::DamageSourceRef {
        object: id,
        version: object.version,
    };
    let map = state.text_changes.get(source);
    if map == baylee_engine::text_changes::TextChangeMap::IDENTITY {
        return Vec::new();
    }
    let colors = baylee_core::color::Color::ALL
        .iter()
        .enumerate()
        .filter_map(|(from, &color)| {
            let to = map.color_word(color) as u8;
            (usize::from(to) != from).then_some(baylee_view::WordChange {
                basic_land_type: false,
                from: u8::try_from(from).expect("five words"),
                to,
            })
        });
    let lands = baylee_engine::text_changes::BASIC_LAND_TYPES
        .iter()
        .enumerate()
        .filter_map(|(from, &land)| {
            let mapped = map.land_type(land);
            let to = baylee_engine::text_changes::BASIC_LAND_TYPES
                .iter()
                .position(|&word| word == mapped)?;
            (to != from).then_some(baylee_view::WordChange {
                basic_land_type: true,
                from: u8::try_from(from).expect("five words"),
                to: u8::try_from(to).expect("five words"),
            })
        });
    colors.chain(lands).collect()
}

/// How often a spell on the stack was kicked. Spells only: a permanent keeps
/// its count for its own abilities (CR 400.7d), and nobody is told it again.
fn announced_kicks(obj: &GameObject) -> u8 {
    if obj.kind == ObjectKind::Spell {
        obj.times_kicked
    } else {
        0
    }
}

/// Whether a spell on the stack had its buyback cost paid.
fn announced_buyback(obj: &GameObject) -> bool {
    obj.kind == ObjectKind::Spell && obj.riders.contains(&baylee_engine::object::Rider::Buyback)
}

/// Value of X announced for a spell or ability on the stack (CR 601.2b).
fn announced_x(obj: &GameObject, chars: &baylee_engine::object::Characteristics) -> Option<u32> {
    if obj.zone != Zone::Stack {
        return None;
    }
    (obj.x_value > 0 || (obj.kind == ObjectKind::Spell && chars.mana_cost.has_variable()))
        .then_some(obj.x_value)
}

fn chosen_name_of(obj: &GameObject, public_face: bool) -> Option<baylee_view::NamedFace> {
    obj.chosen_name
        .filter(|_| public_face)
        .map(|named| baylee_view::NamedFace {
            card: named.card(),
            face: named.face(),
        })
}

fn linked_exile_of(
    state: &GameState,
    obj: &GameObject,
    id: ObjectId,
    public_face: bool,
) -> Vec<ObjectId> {
    if public_face && obj.kind == ObjectKind::Permanent {
        baylee_engine::eval::public_linked_exile_cards(state, id)
    } else {
        Vec::new()
    }
}

/// Whether the card is shown as suspended (CR 702.62b).
///
/// `COMPAT(rules_revision 6)`: below it only a card its own suspend action had
/// exiled was, and not one that prints suspend and was exiled with time
/// counters by something else. The views of an old game stay what they were.
fn shown_as_suspended(state: &GameState, obj: &GameObject) -> bool {
    state.is_suspended(obj)
        && (state.rules_revision >= 6
            || obj.riders.contains(&baylee_engine::object::Rider::Suspend))
}

#[allow(clippy::too_many_lines)] // Single flat PublicObject projection literal.
pub(super) fn public_object(
    board: &ViewBoard<'_>,
    id: ObjectId,
    seat: PlayerId,
) -> Option<PublicObject> {
    let state = board.state;
    let obj = state.object(id)?;
    if obj.private_inventory() && obj.owner != seat {
        return None;
    }
    let chars = obj.characteristics();
    let known = may_know_card(obj, seat);
    let public_face = known
        && !obj
            .status
            .contains(baylee_engine::object::Status::FACE_DOWN);
    // Permanents, graveyard cards (e.g. granted Encore/Embalm) and cards that
    // lie face up in exile (one that gained an ability it is used from there).
    let grants = if obj.kind == ObjectKind::Permanent
        || obj.zone == Zone::Graveyard
        || (obj.zone == Zone::Exile && public_face)
    {
        grants(board, id, seat)
    } else {
        Vec::new()
    };
    Some(PublicObject {
        ability_sources: abilities::sources(state, obj, known),
        word_changes: word_changes(state, id),
        id,
        card: visible_printing(state.merged_top(obj), known),
        rules: obj.printed_face().filter(|_| known).map(rules_face),
        prepared_spell: prepared_spell_of(state, obj, id),
        name: public_name(state, obj, seat),
        controller: obj.controller,
        owner: obj.owner,
        // Deliberately *not* gated on `known`, unlike the card above: a
        // commander is designated openly (CR 903.3), and `commander_view`
        // hands its identity to the whole table for the same reason. Two
        // structs disagreeing about one fact would be worse than either
        // answer.
        //
        // Manifest is the case that will break this, and gating here would
        // not have fixed it: a commander manifested off a library is a card
        // nobody announced, and `CommanderView::object` names its handle, so
        // blanking one field still leaves it identifiable by cross-reference
        // against the face-down permanent. That needs the handle hidden too,
        // disguise is announced from hand, so this case does not apply.
        commander: is_commander(state, id),
        // The four statuses of CR 110.5: whether a phased-out permanent
        // phased out with what it is attached to is the engine's to know.
        // Beside them, whether every ability is gone (`status_of`).
        status: status_of(obj, chars),
        types: chars.types,
        supertypes: chars.supertypes,
        subtypes: chars.subtypes,
        chosen_subtype: obj.chosen_subtype.filter(|_| public_face),
        second_chosen_subtype: obj.second_chosen_subtype().filter(|_| public_face),
        chosen_card_type: obj.chosen_card_type().filter(|_| public_face),
        chosen_number: obj.chosen_number().filter(|_| public_face),
        chosen_opponent: obj.chosen_opponent().filter(|_| public_face),
        // A face-down permanent keeps what it chose while face up; shown, it
        // would help name the card. Hidden with the card.
        chosen_color: obj.chosen_color.filter(|_| known),
        chosen_x: announced_x(obj, chars),
        chosen_name: chosen_name_of(obj, public_face),
        linked_exile: linked_exile_of(state, obj, id, public_face),
        unlocked_doors: obj
            .doors
            .is_room()
            .then(|| [obj.doors.is_unlocked(0), obj.doors.is_unlocked(1)]),
        suspended: known && shown_as_suspended(state, obj),
        plotted: known
            && obj.zone == Zone::Exile
            && obj.riders.contains(&baylee_engine::object::Rider::Plotted),
        warped: known
            && obj.zone == Zone::Exile
            && obj
                .riders
                .iter()
                .any(|r| matches!(r, baylee_engine::object::Rider::WarpedInExile(_))),
        suspected: obj.zone == Zone::Battlefield
            && !obj
                .status
                .contains(baylee_engine::object::Status::PHASED_OUT)
            && obj
                .riders
                .contains(&baylee_engine::object::Rider::Suspected),
        marks: marks_of(state, obj),
        class_level: (obj.zone == Zone::Battlefield)
            .then(|| obj.class_level())
            .filter(|&level| {
                level > 1
                    || public_face
                        && chars
                            .subtypes
                            .contains(baylee_core::generated::subtypes::enchantment::CLASS)
            }),
        // The engine holds the definition; the client needs the number, and
        // this crate is the one that can see both.
        token: state
            .merged_top(obj)
            .active_token()
            .filter(|_| known)
            .map(baylee_cards::tokens::token_id),
        colors: chars.colors,
        // The projected keywords, and on the stack "can't be countered" as
        // well when only a rider says so: the Cavern of Souls mana the spell
        // was paid with. The bit comes from the predicate the counter itself
        // asks, and only on the stack, since the rider belongs to the spell
        // and not to the permanent it becomes (#243).
        keywords: chars.keywords.bits()
            | if obj.zone == Zone::Stack && !obj.can_be_countered() {
                baylee_cards::dsl::KeywordSet::UNCOUNTERABLE.bits()
            } else {
                0
            },
        power: chars.power,
        toughness: chars.toughness,
        // The base, straight off the object rather than out of the plan:
        // `layers::recompute` starts every projection from exactly this and
        // there is nowhere else the printed body survives. It is the copied
        // card's for a permanent that became a copy, which is what CR 706.2
        // makes true of the object and is the answer a player wants.
        base_power: obj.base.power,
        base_toughness: obj.base.toughness,
        loyalty: loyalty_now(obj, chars.loyalty),
        battle_protector: chars
            .types
            .contains(baylee_core::types::TypeSet::BATTLE)
            .then(|| baylee_engine::battle::protector(state, obj.id))
            .flatten(),
        mana_value: chars.mana_value(),
        damage: obj.damage,
        counters: counters_shown(obj),
        attached_to: obj.attached_to,
        // `TargetRef` has had a `Player` arm since the view was written and
        // never carried one, because the engine's target list was objects
        // only. A burn spell aimed at a face now says so on the stack.
        //
        // A second instance of the word "target" is drawn on the same list:
        // an arrow is an arrow, and a fight's two creatures are both what the
        // spell points at. Which instance each came from is the engine's
        // business at resolution and nobody's on the table, so the list
        // stays one field and the view keeps its version.
        targets: object_targets(state, obj),
        stack_item: super::stack::stack_item_with_grants(state, obj, seat),
        times_kicked: announced_kicks(obj),
        bought_back: announced_buyback(obj),
        // Permanents only, because the engine's answer is about a creature
        // *on the battlefield* and a creature card in hand would otherwise
        // come back asleep. The creature test itself is the engine's — one
        // reading of CR 302.6, shared with the attack legality the client
        // is offered, so the drawing and the offer cannot disagree.
        summoning_sick: obj.kind == ObjectKind::Permanent
            && baylee_engine::combat::summoning_sick(state, obj),
        // The untap step's own reading, asked for the controller whose
        // untap step is the next one this permanent can untap in.
        does_not_untap: obj.zone == Zone::Battlefield
            && !obj
                .status
                .contains(baylee_engine::object::Status::PHASED_OUT)
            && !board.untap_holds.is_empty()
            && baylee_engine::effects::keeps_tapped(
                state,
                board.untap_holds.iter().copied(),
                obj,
                obj.controller,
            ),
        // Permanents only, for the same reason as `summoning_sick`: nothing
        // else can be tapped for it. The engine's own offer reads the grant
        // through the same function, so what the planner is told a land makes
        // is what the engine will hand out when it is tapped.
        ability_mana_spending: baylee_engine::casting::ability_mana_spending(
            state,
            obj.controller,
            id,
        ),
        granted_mana: granted_mana(&grants),
        // Permanents only, for the reason the two fields above are: nothing
        // else can be tapped. Not gated on `known` either, and it does not
        // need to be: the abilities are read through the object's own
        // *projected* list, so a permanent that has lost its abilities — the
        // shape anything face-down will have to take — offers none to read.
        board_mana: (obj.kind == ObjectKind::Permanent)
            .then(|| board_mana(board, id))
            .flatten(),
        flashback: graveyard_price(state, id, obj, seat, chars.mana_cost),
        grants,
    })
}

/// The marks a permanent carries, all of them public (CR 701.15b, 701.37b,
/// 701.64b, 702.112b, 702.171b, 720.3b), read as the engine's own filters read
/// them: on the battlefield and not phased out. A card in exile has the one
/// that says it returns by itself.
///
/// `COMPAT(rules_revision 7)`: below it no view told goaded, nor that a card
/// returns from exile. The views of an old game stay what they were: the
/// trained AI's observation hashes are counted over the whole view
/// (`baylee_train::features4::board_observation_hash`,
/// `view_only_state_hash`), and a record converted again is held to the
/// hashes its labels were bound to.
fn marks_of(state: &GameState, obj: &GameObject) -> baylee_view::PermanentMarks {
    use baylee_engine::object::Rider;
    use baylee_view::PermanentMark as Mark;
    // COMPAT(rules_revision 7): see above.
    let told = state.rules_revision >= 7;
    if told && state.comes_back_from_exile(obj.id) {
        return baylee_view::PermanentMarks::NONE.with(Mark::Returning);
    }
    if obj.zone != Zone::Battlefield
        || obj
            .status
            .contains(baylee_engine::object::Status::PHASED_OUT)
    {
        return baylee_view::PermanentMarks::NONE;
    }
    obj.riders
        .iter()
        .filter_map(|rider| match rider {
            Rider::Monstrous => Some(Mark::Monstrous),
            Rider::Renowned => Some(Mark::Renowned),
            Rider::Saddled => Some(Mark::Saddled),
            Rider::Solved => Some(Mark::Solved),
            Rider::Harnessed => Some(Mark::Harnessed),
            _ => None,
        })
        // Not on the object: a player's goading (`GameState::goaded`) and a
        // permanent that says so (Bloodthirsty Blade) both make it goaded.
        .chain(
            (told && !baylee_engine::combat::goad::goaders_of(state, obj.id).is_empty())
                .then_some(Mark::Goaded),
        )
        .collect()
}

fn prepared_spell_of(
    state: &GameState,
    obj: &GameObject,
    id: ObjectId,
) -> Option<baylee_view::RulesFace> {
    let copy_id = obj
        .riders
        .contains(&baylee_engine::object::Rider::Prepared)
        .then(|| state.prepared_copy(id))
        .flatten()?;
    let copy = state.object(copy_id)?;
    copy.card.map(|card| baylee_view::RulesFace {
        card: card.index,
        face: copy.face_index,
    })
}

/// Who granted each of `id`'s granted activated abilities, in the slot order
/// the engine offers them (#212).
///
/// Each entry carries the registry identity used by the legal offer.
///
/// A grantor is named only where this seat may see it: in a zone the view
/// sends ([`shown_elsewhere`]) and face up ([`may_know_card`]). A nontoken
/// card keeps its handle across zones (#240), so the handle of a grantor
/// since returned to a hand or shuffled into a library would say which card
/// in that hidden zone it is. That entry is all `None`, the same as a grant
/// from an emblem or a rule, which has no grantor at all.
fn grants(board: &ViewBoard<'_>, id: ObjectId, seat: PlayerId) -> Vec<baylee_view::GrantSource> {
    let state = board.state;
    board
        .granted(id)
        .map(|granted| {
            let slot = baylee_engine::choice::granted_slot(granted.id).expect("granted identity");
            let mut out = baylee_view::GrantSource {
                slot,
                mana_ability: granted.mana_ability,
                mana: grant_mana(&granted),
                taps: granted
                    .cost
                    .parts
                    .contains(&baylee_cards_dsl::CostPart::TapSelf),
                ..baylee_view::GrantSource::default()
            };
            let Some(grantor) = granted
                .source
                .and_then(|source| state.object(source))
                .filter(|object| shown_elsewhere(object, seat) && may_know_card(object, seat))
            else {
                return out;
            };
            out.source = Some(grantor.id);
            let home = if let Some(provenance) = granted.provenance {
                out.ability = Some(provenance.index);
                provenance
                    .origin
                    .and_then(baylee_engine::object::AbilityOrigin::printed)
                    .map(|face| (face, provenance.index))
            } else {
                let grant = baylee_cards_dsl::Modifier::GrantActivated {
                    cost: granted.cost,
                    effects: granted.effects,
                    mana_ability: granted.mana_ability,
                };
                grant_home(grantor, &grant)
                    .or_else(|| {
                        grant_home(
                            grantor,
                            &baylee_cards_dsl::Modifier::GrantActivatedDefinition(
                                // Full static definitions retain their canonical reference in the effect.
                                state
                                    .effects
                                    .iter()
                                    .find_map(|effect| match effect.modifier {
                                        baylee_cards_dsl::Modifier::GrantActivatedDefinition(
                                            definition,
                                        ) if *definition == granted.definition => Some(definition),
                                        _ => None,
                                    })?,
                            ),
                        )
                    })
                    .or_else(|| {
                        grant_home(grantor, &baylee_cards_dsl::Modifier::GrantsEncoreManaCost)
                    })
                    .or_else(|| {
                        grant_home(grantor, &baylee_cards_dsl::Modifier::GrantsEmbalmManaCost)
                    })
            };
            out.rules = home.map(|(face, _)| rules_face(face));
            out.text = home.and_then(|(face, index)| stack_text(face, index));
            out
        })
        .collect()
}

/// Which printed face of `grantor` writes `grant`, and which of that face's
/// abilities it is.
///
/// First the abilities the grantor has (its own, or the copied card's),
/// then, only if none of those wrote it, every face of the card it
/// physically is. The second is for a copy clause: Machine God's Effigy
/// copying something has that thing's abilities, and the `…except it has
/// "{T}: Add {U}."` that granted this is printed on the Effigy. It is also
/// the face a transformed card showed when it wrote the grant.
///
/// Both are asked by value ([`baylee_cards::lines::grant_home`]), so a card
/// that wrote nothing equal to it answers `None` and no sentence is
/// guessed: an Opt in a graveyard named as the source of a grant answers
/// `None`, not its scry.
fn grant_home(
    grantor: &GameObject,
    grant: &baylee_cards_dsl::Modifier,
) -> Option<(PrintedFace, u32)> {
    let found = |face: PrintedFace, abilities| {
        let index = baylee_cards::lines::grant_home(abilities, grant)?;
        Some((face, u32::try_from(index).ok()?))
    };
    let list = grantor.printed_ability_list(&crate::session::RegistryLookup);
    let own = list
        .abilities
        .iter()
        .enumerate()
        .find_map(|(index, ability)| {
            if !baylee_cards::lines::grants_in(ability, &mut 0)
                .iter()
                .any(|(_, found)| *found == grant)
            {
                return None;
            }
            let origin = list.origin(index);
            Some((origin.origin?.printed()?, origin.index))
        });
    own.or_else(|| {
        let card = grantor.card?.index;
        let def = baylee_cards::by_index(card)?;
        (0..def.faces.len()).find_map(|face| {
            let printed = PrintedFace::new(card, u8::try_from(face).ok()?)?;
            found(printed, def.abilities_for_face(face))
        })
    })
}

/// The mana a granted ability lets `id` make, when it is one a client's
/// planner can use.
///
/// This crate is the one that can see both halves — the engine's effect table
/// and the DSL that says what an `AddMana` produces — which is the same reason
/// `token` is resolved here. It is not hidden information: the grant comes
/// from a permanent on the battlefield and the ability is already offered in
/// `LegalActions` to whoever may activate it.
/// The **first** grant that is a mana ability, which is the one a planner can
/// use: a permanent may be granted several (Urza's Saga is granted two), and
/// the plan taps it once either way.
///
/// Read off `grants`, whose entries answer [`grant_mana`] for each grant in
/// slot order: a permanent's grants are asked once a view.
fn granted_mana(grants: &[baylee_view::GrantSource]) -> Option<baylee_view::GrantedMana> {
    grants.iter().find_map(|grant| grant.mana.clone())
}

fn grant_mana(grant: &baylee_engine::effects::GrantedAbility) -> Option<baylee_view::GrantedMana> {
    if !grant.mana_ability || !baylee_cards_dsl::tap_only(&grant.cost) {
        return None;
    }
    let mana = baylee_cards_dsl::simple_mana(&grant.cost, grant.effects)?;
    Some(baylee_view::GrantedMana {
        slot: baylee_engine::choice::granted_slot(grant.id)?,
        colors: mana.colors,
        amount: mana.amount,
    })
}

/// Which colours a printed mana ability of `id` makes, when the printing does
/// not say.
///
/// The twin of [`granted_mana`] one row along, and the same division of
/// labour: that one covers an ability that is on no card, this one an ability
/// that is on the card and still cannot be read off it. Reflecting Pool,
/// Exotic Orchard and Fellwar Stone read the union of `produced_colors` over
/// the lands of one side of the table; Command Tower, Arcane Signet,
/// Commander's Sphere and Path of Ancestry read a seat's commander identity.
/// This crate is again the one that can see both halves — `mana_shape` says
/// which question the card is asking, `resolve::colors_of` is the engine's
/// own answer to it, and it is the very function that hands the mana out when
/// the permanent is tapped, so what the planner is told cannot drift from
/// what it gets.
///
/// Not hidden information: the permanent is on the battlefield, every land
/// the union reads is too, and a commander is designated openly (CR 903.3).
///
/// The **first** printed ability that needs a board and has an answer, which
/// is the bargain [`granted_mana`] makes for the same reason: a permanent is
/// tapped once, so one is all a plan can spend. No card in the pool prints
/// two, and a permanent that did would have its second refused rather than
/// guessed at — a refusal costs one tap by hand, a wrong answer strands a
/// mana run with the permanent already tapped.
///
/// An ability that currently makes **nothing** is skipped, and if it was the
/// only one the answer is `None`. A Reflecting Pool contributes no colour to
/// the union it reads (CR 106.7, through `Characteristics::produced_colors`),
/// so a lone Pool taps for no colour at all — and "no colours" and "no such
/// ability" are the same answer to every caller: there is no tap here to plan
/// with.
fn board_mana(board: &ViewBoard<'_>, id: ObjectId) -> Option<baylee_view::BoardMana> {
    let state = board.state;
    let obj = state.object(id)?;
    let colors_of = |source| {
        baylee_engine::resolve::colors_of_among(state, obj.controller, source, id, &board.lands)
    };
    // `abilities` and not `by_index`: it is the one accessor that answers for
    // an emblem, a token and a copy, and — the case that matters here — for a
    // permanent whose printed list a continuous effect has replaced.
    obj.abilities(&crate::session::RegistryLookup)
        .iter()
        .enumerate()
        .find_map(|(index, ability)| {
            // `ActivatedConditional` beside `Activated`, because a mana
            // ability with a condition on it is still a mana ability and
            // reading only the first variant is the mistake six readers
            // across this workspace made before it had a name.
            let (AbilityDef::Activated {
                cost,
                effects,
                mana_ability: true,
                ..
            }
            | AbilityDef::ActivatedConditional {
                cost,
                effects,
                mana_ability: true,
                ..
            }) = ability
            else {
                return None;
            };
            // "For each color among permanents you control" (Bloom Tender):
            // the colours are the board's, and all of them come.
            if let Some(filter) = baylee_cards_dsl::mana_of_each_color(cost, effects) {
                let colors =
                    baylee_engine::resolve::each_color_among(state, obj.controller, filter, id);
                return (!colors.is_empty()).then(|| baylee_view::BoardMana {
                    index: u32::try_from(index).unwrap_or(u32::MAX),
                    colors,
                    restricted_to: None,
                });
            }
            // An ability that is one "if" (Gemstone Caverns, River of Tears)
            // has no colour until the engine's own reader of the condition
            // has run, and that reader needs the game.
            if let Some(branched) = baylee_cards_dsl::mana_branched(cost, effects) {
                let holds = baylee_engine::eval::condition_holds(
                    state,
                    obj.controller,
                    id,
                    branched.condition,
                );
                let made = if holds {
                    branched.then
                } else {
                    branched.otherwise
                };
                let colors = colors_of(made);
                return (!colors.is_empty()).then(|| baylee_view::BoardMana {
                    index: u32::try_from(index).unwrap_or(u32::MAX),
                    colors,
                    restricted_to: None,
                });
            }
            let (source, _, _) = baylee_cards_dsl::mana_shape(cost, effects)?;
            // Everything the card can answer alone stays the card's: a Forest
            // and a Birds of Paradise have nothing to gain from a projection
            // and would cost the wire a colour list each.
            if !matches!(
                source,
                baylee_cards_dsl::ManaSource::IntrinsicBasicLandTypes
                    | baylee_cards_dsl::ManaSource::CommanderIdentity
                    | baylee_cards_dsl::ManaSource::ColorsAmong { .. }
                    | baylee_cards_dsl::ManaSource::CircledColors
                    | baylee_cards_dsl::ManaSource::ExiledWithSource
                    | baylee_cards_dsl::ManaSource::LandColor { .. }
                    | baylee_cards_dsl::ManaSource::NotedActivationMana
                    | baylee_cards_dsl::ManaSource::Chosen
                    | baylee_cards_dsl::ManaSource::ChosenOr(_)
            ) {
                return None;
            }
            // The chosen colour belongs here for the same reason the other
            // two do, and for one more: it is the only one a *client* could
            // not derive even with the whole board in front of it, because
            // the choice is on the object and is printed on no card.
            let (colors, restricted_to) =
                if source == baylee_cards_dsl::ManaSource::NotedActivationMana {
                    let (types, exile) = baylee_engine::resolve::noted_activation_mana(state, id)?;
                    (baylee_engine::resolve::noted_colors(types), exile)
                } else {
                    (colors_of(source), None)
                };
            (!colors.is_empty()).then(|| baylee_view::BoardMana {
                index: u32::try_from(index).unwrap_or(u32::MAX),
                colors,
                restricted_to,
            })
        })
}

/// A permanent's status as the view carries it: CR 110.5's four, and
/// beside them whether every ability is gone (report 21), which the printed
/// text a client shows cannot say. A face-down permanent's characteristics
/// are not the seat's to read, so never there.
///
/// An effect that sets a land's subtype takes its rules text with it (CR
/// 305.7: Blood Moon, Song of the Dryads), and only the basic land type's
/// mana ability is left, which the engine offers on its own
/// (`LegalActions::mana_abilities`). Kinnan, Bonder Prodigy made a Forest
/// still lent its extra mana to every plan that read the bit, and a cast
/// planned on it ran two mana short (report 01a23e82).
fn status_of(
    obj: &baylee_engine::object::GameObject,
    chars: &baylee_engine::object::Characteristics,
) -> ObjectStatus {
    let lost = (chars.abilities_lost.is_some() || chars.rules_text_lost)
        && !obj
            .status
            .contains(baylee_engine::object::Status::FACE_DOWN);
    ObjectStatus::from_bits(
        obj.status.public().bits()
            | if obj.is_card() && obj.token.is_some() {
                ObjectStatus::MELDED_CARD.bits()
            } else {
                0
            }
            | if obj.is_card() || obj.kind != baylee_engine::object::ObjectKind::Permanent {
                0
            } else {
                ObjectStatus::TOKEN.bits()
            }
            | if lost {
                ObjectStatus::NO_ABILITIES.bits()
            } else {
                0
            }
            | if obj.kind == baylee_engine::object::ObjectKind::Spell
                && obj
                    .riders
                    .contains(&baylee_engine::object::Rider::Flashback)
            {
                ObjectStatus::FLASHBACK.bits()
            } else {
                0
            },
    )
}

fn visible_printing(obj: &GameObject, known: bool) -> Option<CardIdentity> {
    obj.card
        .filter(|_| known && obj.token.is_none())
        .map(|card| CardIdentity {
            index: card.index,
            print: card.print,
            face: obj.face_index,
        })
}

/// The counters on `obj`, or those the ability it is goes on about.
pub(super) fn counters_shown(obj: &GameObject) -> Vec<CounterEntry> {
    let on_it = obj.counters.iter();
    let about = obj.riders.iter().filter_map(|rider| match *rider {
        baylee_engine::object::Rider::CounterJustPut(kind, count) => Some((kind, count)),
        _ => None,
    });
    on_it
        .chain(about.filter(|_| obj.zone == Zone::Stack))
        .map(|(kind, count)| CounterEntry {
            kind: counter(kind),
            count,
        })
        .collect()
}
