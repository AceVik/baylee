//! Stable printed metadata only. No partner or interaction enters this key.
use crate::matches::plan_probe::alignment::relations::{printed_cost, printed_creature};
use baylee_cards::{decks::whole_name, print_rules::validate_choices};
use baylee_core::{card_metadata::DeckChoices, ids::CardIndex, types::TypeSet};
use baylee_train::card_revision::card;

pub(super) fn key(id: CardIndex) -> Option<(u32, u8, &'static str)> {
    let (types, _) = printed_creature(id)?;
    if types.contains(TypeSet::LAND) {
        return None;
    }
    let (_, mana) = printed_cost(id)?;
    validate_choices(id, DeckChoices::default()).ok()?;
    let def = card(id)?;
    // A printed second face may be absent from the compiled definition.
    let name = whole_name(id).unwrap_or_else(|| def.name());
    if name.is_empty() || name.contains(" // ") {
        return None;
    }
    Some((mana, def.color_identity.bits(), name))
}

#[test]
fn stable_key_uses_identity_including_abilities_and_accepts_zero_mana() {
    use baylee_core::color::{Color, ColorSet};
    use baylee_core::generated::index::{NOBLE_HIERARCH, NORWOOD_RANGER, ORNITHOPTER};

    let green = ColorSet::of(Color::Green).bits();
    let bant = ColorSet::from_slice(&[Color::Green, Color::White, Color::Blue]).bits();
    assert_eq!(key(NORWOOD_RANGER), Some((1, green, "Norwood Ranger")));
    assert_eq!(key(NOBLE_HIERARCH), Some((1, bant, "Noble Hierarch")));
    assert_eq!(key(ORNITHOPTER), Some((0, 0, "Ornithopter")));
}

#[test]
fn stable_key_excludes_lands_noncreatures_multiple_faces_and_unfixed_costs() {
    use baylee_core::generated::index::{
        CRADLE_CLEARCUTTER, CRYPTIC_SPIRES, DARKSTEEL_INGOT, DELVER_OF_SECRETS, DRYAD_ARBOR,
        ENDLESS_ONE, GRIM_HARUSPEX, SHADY_INFORMANT,
    };

    for id in [
        DRYAD_ARBOR,
        CRYPTIC_SPIRES,
        DARKSTEEL_INGOT,
        DELVER_OF_SECRETS,
        ENDLESS_ONE,
        GRIM_HARUSPEX,
        CRADLE_CLEARCUTTER,
        SHADY_INFORMANT,
    ] {
        assert_eq!(key(id), None, "{id:?}");
    }
}
