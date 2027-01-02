//! What kind of ability a row of the stack is, read off the registry entry
//! the view names for it.
//!
//! [`StackItem::Ability`] carries no kind, and the engine's filter asks for
//! one: "target activated ability" (Bind, Reroute) is not "target ability".
//! It does carry *which* ability it is, as a card and an index into the list
//! that card's face prints, or as a registry token and an index into that
//! token's. A registry entry is either activated or triggered (CR 602.1,
//! CR 603.1), so the entry says the kind wherever the index names the entry
//! itself.
//!
//! Three shapes name something else, and all three stay unread:
//!
//! - **An ability no list prints**: ward, prowess, a reflexive trigger, one a
//!   continuous effect granted. The handle is a reserved index
//!   (`AbilityRef::is_listed_ability`) or missing.
//! - **An ability a copy effect's exception granted** (Progenitor Mimic,
//!   CR 707.9a). The index is the *copying* clause's
//!   (`AbilityProvenance::copy_modifier`, which the view does not carry), so
//!   an entry whose effects hold such an exception is no evidence of its own
//!   kind either.
//! - **A Room's** (CR 709.5c), whose index counts from whichever doors were
//!   open.
//!
//! The source is a second question. "From an artifact source" (Rust) is asked
//! of the source as it is now or as it last was (CR 113.7a), and the view
//! names its handle without saying which incarnation put the ability there.
//! So only a filter every source passes is answered here.

use baylee_cards_dsl::{AbilityDef, CopyMod, Effect, Filter};
use baylee_view::{PublicObject, StackItem};

/// Whether `object` is an activated ability on the stack from a source `of`
/// matches: the view's reading of the engine's
/// `eval::stack_filters::activated_source_matches`.
pub(super) fn activated_from(object: &PublicObject, of: &Filter) -> Option<bool> {
    of_kind(object, of, true)
}

/// Whether `object` is a triggered ability on the stack from such a source.
pub(super) fn triggered_from(object: &PublicObject, of: &Filter) -> Option<bool> {
    of_kind(object, of, false)
}

fn of_kind(object: &PublicObject, of: &Filter, activated: bool) -> Option<bool> {
    let Some(item @ StackItem::Ability { .. }) = &object.stack_item else {
        // A spell or a permanent is no ability at all, whatever its source.
        return Some(false);
    };
    match (is_activated(item)? == activated, of) {
        (false, _) => Some(false),
        (true, Filter::Any) => Some(true),
        (true, _) => None,
    }
}

/// Whether the ability `item` names was activated (`Some(true)`) or triggered
/// (`Some(false)`); `None` where the view does not name its own entry.
fn is_activated(item: &StackItem) -> Option<bool> {
    let StackItem::Ability {
        ability,
        rules,
        token,
        ..
    } = item
    else {
        return None;
    };
    let definition = if let Some(named) = token {
        baylee_cards::tokens::by_token_id(named.token)?
            .abilities
            .get(usize::try_from(named.index).ok()?)?
    } else {
        // A grantor's face beside the holder's handle is how the view says
        // "granted", so the two have to name one card.
        let (named, face) = (ability.as_ref()?, rules.as_ref()?);
        if !named.is_listed_ability() || named.card != face.card {
            return None;
        }
        let card = baylee_cards::by_index(named.card)?;
        if card.has_shared_type_line() {
            return None;
        }
        card.abilities_for_face(usize::from(face.face))
            .get(usize::try_from(named.index).ok()?)?
    };
    let (activated, effects): (bool, Vec<&'static [Effect]>) = match definition {
        AbilityDef::Activated { effects, .. }
        | AbilityDef::ActivatedConditional { effects, .. }
        | AbilityDef::Loyalty { effects, .. } => (true, vec![*effects]),
        AbilityDef::ModalActivated { modes, .. } => {
            (true, modes.iter().map(|mode| mode.effects).collect())
        }
        AbilityDef::Triggered { effects, .. } => (false, vec![*effects]),
        AbilityDef::ModalTriggered { modes, .. } => {
            (false, modes.iter().map(|mode| mode.effects).collect())
        }
        _ => return None,
    };
    (!effects.into_iter().any(grants_an_ability_to_a_copy)).then_some(activated)
}

/// Whether a copy made anywhere in `effects` has an ability added to it
/// ("except it has …", CR 707.9a), which would then stand on the stack under
/// this entry's index.
fn grants_an_ability_to_a_copy(effects: &'static [Effect]) -> bool {
    let mut grants = false;
    Effect::walk(effects, &mut 0, &mut |effect| {
        grants |= copy_exceptions(effect)
            .iter()
            .any(|exception| matches!(exception, CopyMod::GrantAbility(_)));
    });
    grants
}

/// The "except" clauses of an effect that copies something (CR 707.9), empty
/// for every other. `tests::a_copys_exceptions_are_all_read` holds the list
/// against the pool.
fn copy_exceptions(effect: &Effect) -> &'static [CopyMod] {
    match effect {
        Effect::CreateTokenCopyOfTarget { mods, .. }
        | Effect::CreateTokenCopyOfSource { mods }
        | Effect::CreateTokenCopyOfEquipped { mods, .. }
        | Effect::CopyTargetSpell { mods }
        | Effect::BecomeCopyOfTarget { mods, .. }
        | Effect::CreateTokenCopiesOfGraveyard { mods, .. }
        | Effect::CreateTokenCopy { mods, .. }
        | Effect::CreateTokenCopyOfDeparted { mods, .. }
        | Effect::ChooseAndCreateTokenCopy { mods, .. }
        | Effect::BecomeCopy { mods, .. }
        | Effect::BecomeCopyUntilYourNextTurn { mods, .. }
        | Effect::BecomeCopyWhile { mods, .. }
        | Effect::CopySpellOrAbility { mods, .. } => mods,
        _ => &[],
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use baylee_client_core::test_support::printed;
    use baylee_core::ids::{AbilityRef, CardIndex, ObjectId};
    use baylee_view::{RulesFace, TokenAbility};

    fn card(name: &str) -> CardIndex {
        baylee_cards::decks::by_name(name).unwrap_or_else(|| panic!("`{name}` is in the pool"))
    }

    /// The row an ability stands on the stack as: ability `index` of `name`'s
    /// front face, as `gamehost::view::stack` names one a card prints.
    pub(crate) fn row(name: &str, index: u32) -> PublicObject {
        let card = card(name);
        let mut row = printed(90, 1, name, 0);
        row.stack_item = Some(StackItem::Ability {
            source: ObjectId::new(80, 0),
            ability: Some(AbilityRef::new(card, index)),
            text: None,
            rules: Some(RulesFace { card, face: 0 }),
            token: None,
        });
        row
    }

    /// The index of the first ability of `name` that `wanted` picks.
    pub(crate) fn index_of(name: &str, wanted: impl Fn(&AbilityDef) -> bool) -> u32 {
        let def = baylee_cards::by_index(card(name)).expect("a registry card");
        let at = def.abilities_for_face(0).iter().position(wanted);
        u32::try_from(at.unwrap_or_else(|| panic!("{name} prints no such ability"))).unwrap()
    }

    fn activated(def: &AbilityDef) -> bool {
        matches!(
            def,
            AbilityDef::Activated {
                mana_ability: false,
                ..
            }
        )
    }

    fn triggered(def: &AbilityDef) -> bool {
        matches!(def, AbilityDef::Triggered { .. })
    }

    /// "Target activated ability" takes Prodigal Sorcerer's ping and leaves
    /// Elvish Visionary's draw alone, and a spell is neither (CR 113.3).
    #[test]
    fn the_entry_an_ability_names_says_its_kind() {
        let ping = row(
            "Prodigal Sorcerer",
            index_of("Prodigal Sorcerer", activated),
        );
        assert_eq!(activated_from(&ping, &Filter::Any), Some(true));
        let draw = row("Elvish Visionary", index_of("Elvish Visionary", triggered));
        assert_eq!(activated_from(&draw, &Filter::Any), Some(false));
        assert_eq!(triggered_from(&ping, &Filter::Any), Some(false));
        assert_eq!(triggered_from(&draw, &Filter::Any), Some(true));
        assert_eq!(triggered_from(&draw, &Filter::ARTIFACT), None);
        let mut spell = printed(91, 1, "Shock", 0);
        spell.stack_item = Some(StackItem::Spell);
        assert_eq!(activated_from(&spell, &Filter::Any), Some(false));
        assert_eq!(triggered_from(&spell, &Filter::Any), Some(false));
    }

    /// The source's own characteristics stay the engine's (CR 113.7a), and
    /// only for an ability that is activated at all.
    #[test]
    fn a_source_is_asked_of_an_activated_ability_only_and_stays_unread() {
        let ping = row(
            "Prodigal Sorcerer",
            index_of("Prodigal Sorcerer", activated),
        );
        assert_eq!(activated_from(&ping, &Filter::ARTIFACT), None);
        let draw = row("Elvish Visionary", index_of("Elvish Visionary", triggered));
        assert_eq!(activated_from(&draw, &Filter::ARTIFACT), Some(false));
    }

    /// Every handle that is not the ability's own entry leaves the kind open.
    #[test]
    fn a_handle_that_names_no_entry_of_its_own_says_nothing() {
        let index = index_of("Elvish Visionary", triggered);
        let changed = |change: &dyn Fn(&mut StackItem)| {
            let mut row = row("Elvish Visionary", index);
            change(row.stack_item.as_mut().expect("an ability"));
            activated_from(&row, &Filter::Any)
        };
        assert_eq!(changed(&|_| {}), Some(false), "the row itself is read");
        assert_eq!(
            changed(&|item| {
                let StackItem::Ability { ability, .. } = item else {
                    unreachable!()
                };
                *ability = Some(AbilityRef::new(
                    card("Elvish Visionary"),
                    AbilityRef::SYNTHETIC,
                ));
            }),
            None,
            "a synthetic ability (ward, prowess, a reflexive trigger)"
        );
        assert_eq!(
            changed(&|item| {
                let StackItem::Ability { rules, .. } = item else {
                    unreachable!()
                };
                *rules = Some(RulesFace {
                    card: card("Prodigal Sorcerer"),
                    face: 0,
                });
            }),
            None,
            "granted: the face named is the grantor's"
        );
        assert_eq!(
            changed(&|item| {
                let StackItem::Ability { rules, .. } = item else {
                    unreachable!()
                };
                *rules = None;
            }),
            None,
            "an emblem's: no face prints it"
        );
    }

    /// Progenitor Mimic's copy has the upkeep trigger under the index of the
    /// clause that copied (CR 707.9a), so a copying clause is no evidence of
    /// the ability standing under it.
    #[test]
    fn a_clause_whose_copy_gains_an_ability_says_nothing() {
        let mut read = 0;
        for def in baylee_cards::all() {
            for (index, ability) in def.abilities_for_face(0).iter().enumerate() {
                let (AbilityDef::Triggered { effects, .. } | AbilityDef::Activated { effects, .. }) =
                    ability
                else {
                    continue;
                };
                if !grants_an_ability_to_a_copy(effects) {
                    continue;
                }
                read += 1;
                let mut row = printed(90, 1, def.faces[0].name, 0);
                row.stack_item = Some(StackItem::Ability {
                    source: ObjectId::new(80, 0),
                    ability: Some(AbilityRef::new(def.index, u32::try_from(index).unwrap())),
                    text: None,
                    rules: Some(RulesFace {
                        card: def.index,
                        face: 0,
                    }),
                    token: None,
                });
                assert_eq!(
                    activated_from(&row, &Filter::Any),
                    None,
                    "{}",
                    def.faces[0].name
                );
            }
        }
        assert!(read > 0, "no card in the pool copies this way any more");
    }

    /// A token's ability is read off the token's own registry list.
    #[test]
    fn a_tokens_ability_is_read_from_the_token() {
        let (token, index) = (0..u16::MAX)
            .map_while(|id| baylee_cards::tokens::by_token_id(id).map(|def| (id, def)))
            .find_map(|(id, def)| {
                let index = def.abilities.iter().position(activated)?;
                Some((id, u32::try_from(index).unwrap()))
            })
            .expect("a Food, a Clue or a Treasure");
        let mut row = printed(90, 1, "Food", 0);
        row.stack_item = Some(StackItem::Ability {
            source: ObjectId::new(80, 0),
            ability: None,
            text: None,
            rules: None,
            token: Some(TokenAbility { token, index }),
        });
        assert_eq!(activated_from(&row, &Filter::Any), Some(true));
    }

    /// A copying effect this reader does not know would let its granted
    /// ability pass for the clause that copied, so the pool is asked whether
    /// one exists: every exception it prints is reached by `copy_exceptions`.
    #[test]
    fn a_copys_exceptions_are_all_read() {
        let mut read = 0usize;
        for def in baylee_cards::all() {
            for face in 0..def.faces.len() {
                for ability in def.abilities_for_face(face) {
                    let (AbilityDef::Triggered { effects, .. }
                    | AbilityDef::Activated { effects, .. }
                    | AbilityDef::ActivatedConditional { effects, .. }
                    | AbilityDef::Loyalty { effects, .. }) = ability
                    else {
                        continue;
                    };
                    let printed = format!("{effects:?}").contains("GrantAbility(");
                    let found = grants_an_ability_to_a_copy(effects);
                    read += usize::from(found);
                    assert_eq!(found, printed, "{}", def.faces[0].name);
                }
            }
        }
        assert!(read > 0, "the sweep read no copy that gains an ability");
    }
}
