use baylee_engine::object::{AbilityList, AbilityLoc, GameObject, ObjectKind, PrintedFace};
use baylee_view::RulesFace;

/// What a stack object is, for objects that are on the stack.
///
/// An ability on the stack is its own object with no card of its own, so
/// without this a client can only draw an anonymous entry — it knows a
/// trigger is resolving, but not whose, and not which of that permanent's
/// abilities it is. The engine already tracks exactly that in
/// `AbilityLoc`; this is where it reaches the client.
///
/// A revealed miracle's trigger (rules revision 1, `Rider::MiracleTrigger`)
/// is a synthetic ability of the card in hand, and is named by that card's
/// `AbilityRef::MIRACLE` handle, which is what tells it apart from the
/// card's other synthetic triggers; whether the card prints miracle or was
/// granted it, the keyword line is not the trigger's sentence (CR 702.94a).
/// Suspend's abilities and rebound's (rules revision 10,
/// `Rider::KeywordTrigger`) are named the same way.
pub(crate) fn stack_item(obj: &GameObject) -> Option<baylee_view::StackItem> {
    use baylee_view::StackItem;
    match obj.kind {
        ObjectKind::Spell => Some(StackItem::Spell),
        ObjectKind::AbilityOnStack => obj.ability.map(|mut loc| {
            for rider in &obj.riders {
                match rider {
                    baylee_engine::object::Rider::MiracleTrigger => {
                        loc.index = baylee_core::ids::AbilityRef::MIRACLE;
                    }
                    baylee_engine::object::Rider::KeywordTrigger(index) => loc.index = *index,
                    _ => {}
                }
            }
            ability_item(
                &obj.printed_ability_list(&crate::session::RegistryLookup),
                loc,
            )
        }),
        _ => None,
    }
}

/// The ability at `loc` of `list`, on the stack or waiting to go there.
pub(crate) fn ability_item(list: &AbilityList, loc: AbilityLoc) -> baylee_view::StackItem {
    let provenance = list.origin(loc.index as usize);
    let printed = provenance
        .origin
        .and_then(baylee_engine::object::AbilityOrigin::printed);
    baylee_view::StackItem::Ability {
        token: provenance
            .origin
            .and_then(baylee_engine::object::AbilityOrigin::token)
            .map(|id| baylee_view::TokenAbility {
                token: id.get() - 1,
                index: provenance.index,
            }),
        source: loc.source,
        ability: provenance.ability_ref().or_else(|| {
            (!baylee_core::ids::AbilityRef::new(baylee_core::ids::CardIndex::new(0), loc.index)
                .is_listed_ability())
            .then(|| {
                loc.card
                    .map(|card| baylee_core::ids::AbilityRef::new(card, loc.index))
            })
            .flatten()
        }),
        text: printed.and_then(|printed| stack_text(printed, provenance.index)),
        rules: printed.map(rules_face),
    }
}

/// Granted stack abilities keep their donor identity after the grant disappears.
///
/// `seat` is the viewer the object is drawn for: a granted trigger names its
/// grantor's card only where that seat may know it ([`granted_trigger`]).
///
/// A ward trigger's own sentence ([`granted_trigger`], [`printed_ward`]) is
/// drawn from rules revision 1 on (`HouseRules::rules_revision`). Below it
/// the entry stays as every build before showed it: the trained AI hashes
/// each observation over the whole view, stack included
/// (`features4::board_observation_hash`), so a game of revision 0 (every
/// training and evaluation game, Tower, the Daily and Weekly packages, and
/// every record played before the revision) is seen byte for byte as when
/// it was recorded (owner, 08.12.2026: the training data comes first).
pub(crate) fn stack_item_with_grants(
    state: &baylee_engine::state::GameState,
    obj: &GameObject,
    seat: baylee_core::ids::PlayerId,
) -> Option<baylee_view::StackItem> {
    // COMPAT(rules_revision 1): below it, a ward trigger is sent as before
    // (no grantor, no sentence), so revision-0 views hash as recorded.
    if state.rules_revision >= 1
        && let Some(item) = granted_trigger(state, obj, seat).or_else(|| printed_ward(state, obj))
    {
        return Some(item);
    }
    if let Some(loc) = obj.ability
        && let Some(grant) = baylee_engine::effects::granted_definition(state, loc.index)
        && let Some(provenance) = grant.provenance
    {
        let printed = provenance
            .origin
            .and_then(baylee_engine::object::AbilityOrigin::printed);
        return Some(baylee_view::StackItem::Ability {
            source: loc.source,
            ability: provenance.ability_ref(),
            text: printed.and_then(|printed| stack_text(printed, provenance.index)),
            rules: printed.map(rules_face),
            token: provenance
                .origin
                .and_then(baylee_engine::object::AbilityOrigin::token)
                .map(|token| baylee_view::TokenAbility {
                    token: token.get() - 1,
                    index: provenance.index,
                }),
        });
    }
    stack_item(obj)
}

/// A triggered ability a continuous effect granted, on the stack: Sheltered
/// by Ghosts' "enchanted creature … has … ward {2}" (owner's QA 06.12.2026,
/// #17).
///
/// The engine puts it on the stack as a synthetic ability of the permanent
/// that has it (`AbilityLoc { card: that permanent's, index: SYNTHETIC }`)
/// and remembers who granted it (`Rider::GrantedSource`). Its sentence is
/// the grantor's and not the permanent's (CR 113.10; `docs/client.md`
/// §"Which ability is on the stack"), so `rules` names the grantor's printed
/// face. That is also what keeps a client from reading the permanent's own
/// Oracle as the trigger's text, which is what it did: Optimistic
/// Scavenger's Eerie stood under Sheltered by Ghosts' ward. `text` is the
/// grantor's sentence where it is known
/// ([`baylee_cards::lines::ward_grant_line`]: ward, the one granted trigger
/// read so far), else `None`, and the row draws no sentence.
///
/// `ability` stays the permanent's synthetic handle: it is what a standing
/// answer is filed under, and the grantor's card is not that.
///
/// The grantor is the incarnation that granted it (the rider remembers it,
/// so a grantor that has left since is still that one), named only where
/// `seat` may know that card ([`may_know_card`](super::may_know_card)). A
/// grantor face down, or seen in no zone this seat is shown, is named by
/// nothing, and the entry then names no ability at all rather than leave a
/// client to fall back to the permanent's own text.
fn granted_trigger(
    state: &baylee_engine::state::GameState,
    obj: &GameObject,
    seat: baylee_core::ids::PlayerId,
) -> Option<baylee_view::StackItem> {
    obj.ability
        .filter(|loc| loc.index == baylee_core::ids::AbilityRef::SYNTHETIC)?;
    let grantor = obj.riders.iter().find_map(|rider| match rider {
        baylee_engine::object::Rider::GrantedSource(grantor) => Some(*grantor),
        _ => None,
    })?;
    let mut item = stack_item(obj)?;
    let baylee_view::StackItem::Ability {
        ability,
        text,
        rules,
        ..
    } = &mut item
    else {
        return None;
    };
    let printed = state
        .source_object(grantor)
        .filter(|grantor| {
            super::zones::shown_elsewhere(grantor, seat) && super::may_know_card(grantor, seat)
        })
        .and_then(GameObject::printed_face);
    if let Some(printed) = printed {
        *rules = Some(rules_face(printed));
        *text = baylee_cards::lines::ward_grant_line(printed.card(), usize::from(printed.face()))
            .map(|line| baylee_view::StackText {
                face: printed.face(),
                line: line.line,
                of: line.of,
            });
    } else {
        *ability = None;
        *rules = None;
        *text = None;
    }
    Some(item)
}

/// The ward trigger of a permanent that prints ward (Roaming Throne's
/// "Ward {2}", CR 702.21a), on the stack: its own keyword line.
///
/// The engine puts it there as a synthetic ability like a granted one, and
/// unlike a printed trigger its handle names no entry of the card's list,
/// so nothing said which line was its own and a client drew the whole card.
/// It is told apart from the permanent's other synthetic triggers (prowess,
/// undying, a reflexive "when you do") by what it is about, which only ward
/// is: the one spell or ability that targeted the permanent, on the stack,
/// which the engine binds as the trigger's event object and as its one
/// target (`trigger.rs`, `implicit_target`). A permanent printing ward twice
/// names neither, a face-down one (disguise's ward, CR 702.168) has no
/// printed face to name, and a copy names none (its ward is printed on the
/// card it copied, which its handle does not name).
fn printed_ward(
    state: &baylee_engine::state::GameState,
    obj: &GameObject,
) -> Option<baylee_view::StackItem> {
    let loc = obj
        .ability
        .filter(|loc| loc.index == baylee_core::ids::AbilityRef::SYNTHETIC)?;
    let [about] = obj.targets.as_slice() else {
        return None;
    };
    if *about == loc.source
        || obj.event_object != Some(*about)
        || state
            .object(*about)
            .is_none_or(|spell| spell.zone != baylee_engine::zone::Zone::Stack)
        || obj
            .riders
            .iter()
            .any(|rider| matches!(rider, baylee_engine::object::Rider::GrantedSource(_)))
    {
        return None;
    }
    let version = obj.riders.iter().find_map(|rider| match rider {
        baylee_engine::object::Rider::AbilitySourceVersion(version) => Some(*version),
        _ => None,
    });
    let source = version
        .and_then(|version| {
            state.source_object(baylee_core::ids::DamageSourceRef {
                object: loc.source,
                version,
            })
        })
        .or_else(|| state.object(loc.source))?;
    // Face down, the permanent prints nothing a seat may read.
    source.printed_face()?;
    let list = source.printed_ability_list(&crate::session::RegistryLookup);
    let mut wards = list.abilities.iter().enumerate().filter(|(_, ability)| {
        matches!(
            ability,
            baylee_cards_dsl::AbilityDef::Ward { .. }
                | baylee_cards_dsl::AbilityDef::WardWaterbend { .. }
        )
    });
    let (index, _) = wards.next()?;
    if wards.next().is_some() {
        return None;
    }
    // Through the list's own provenance, and only where that is the
    // permanent's own card: a copy's ward is printed on the card it copied,
    // while the handle names the copy's, and a client reads `rules` naming
    // another card than the handle as a grant.
    let provenance = list.origin(index);
    let printed = provenance
        .origin
        .and_then(baylee_engine::object::AbilityOrigin::printed)
        .filter(|printed| loc.card == Some(printed.card()))?;
    let text = stack_text(printed, provenance.index)?;
    let mut item = stack_item(obj)?;
    if let baylee_view::StackItem::Ability {
        text: said, rules, ..
    } = &mut item
    {
        *said = Some(text);
        *rules = Some(rules_face(printed));
    }
    Some(item)
}

/// The view's spelling of the engine's [`PrintedFace`].
pub(crate) fn rules_face(face: PrintedFace) -> RulesFace {
    RulesFace {
        card: face.card(),
        face: face.face(),
    }
}

/// Where an ability's printed sentence is, for a client holding the card's
/// text in the player's own language.
///
/// Read against the card the ability is *printed on*, which the engine
/// carried beside the list the ability took with it (`GameObject::own_origin`)
/// — not the source's card, which for a copy is the wrong card, and not the
/// source's current face, which a transform may have turned since
/// (CR 113.7a). It used to be recovered from the list's address, and a copy
/// answered nothing because no face of the physical card matched; the
/// address was also never an identity, since two cards with byte-identical
/// lists share one.
///
/// Answers `None` for everything the generated table has no row for — a
/// reserved index (`AbilityRef::SPELL`, `SYNTHETIC`, …), a static ability,
/// a printed one no sentence fits — which is the whole point of it being
/// an `Option` on the wire. `docs/client.md` §"Which ability is on the
/// stack" is normative.
pub(crate) fn stack_text(printed: PrintedFace, index: u32) -> Option<baylee_view::StackText> {
    let line =
        baylee_cards::lines::ability_line(printed.card(), usize::from(printed.face()), index)?;
    Some(baylee_view::StackText {
        face: printed.face(),
        line: line.line,
        of: line.of,
    })
}
