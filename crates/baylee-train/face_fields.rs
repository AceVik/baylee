//! Which fields of a face the card catalog writes, when, and in what order.
//!
//! `build.rs` makes the visitor of `FaceDef` by this. It does so only with the
//! feature `play`, which no card lane builds, so xtask compiles this file too
//! and asks it about the DSL in its tests (`xtask/src/face_fields.rs`): a field
//! the catalog cannot write is told where the field is added.
use syn::{Field, ItemMacro, ItemStruct, Type};

/// The face fields every frozen catalog writes on every face, in the order it
/// writes them. Nothing joins this list and nothing in it moves: a child more,
/// or one in another place, is another tree for every face in the pool, and an
/// export would drift on all of it (`docs/trained-ai.md`, "Card catalog
/// compatibility").
pub const FACE_ALWAYS: [&str; 41] = [
    "prototype",
    "disguise",
    "replicate",
    "x_mana_color",
    "x_mana_colors",
    "extra_target_cost",
    "name",
    "mana_cost",
    "types",
    "supertypes",
    "subtypes",
    "power",
    "toughness",
    "loyalty",
    "defense",
    "alternative_costs",
    "additional_costs",
    "kicked_targets",
    "mandatory_additional_costs",
    "enter_modifiers",
    "color_indicator",
    "castable_from_hand",
    "foretell",
    "miracle",
    "flashback",
    "flashback_parts",
    "beam_me_up",
    "delve",
    "convoke",
    "improvise",
    "waterbend",
    "cost_reduction",
    "disturb",
    "adventure",
    "dash",
    "escape",
    "freerunning",
    "behold_or_pay",
    "morph",
    "mutate",
    "entwine",
];

/// The face fields that came after, written only where a card prints them, in
/// the order the catalogs have them.
///
/// **Append a field here once it has shipped**, that is once a catalog with it
/// has been exported. Until then it needs no line: what neither list names is
/// written after these, `FaceDef`'s before `RareFace`'s and each in the order
/// it is declared. That order is the DSL's and moves with it. A field declared
/// above a shipped one, or moved from one struct to the other, would change the
/// tree of every face that prints both. Only the names in these two lists stand
/// where they stand whatever the DSL does.
pub const FACE_LATER: [&str; 24] = [
    "multikicker",
    "buyback",
    "blitz",
    "megamorph",
    "morph_parts",
    "bestow",
    "jump_start",
    "aftermath",
    "madness",
    "bargain",
    "emerge",
    "squad",
    "offspring",
    "plot",
    "casualty",
    "impending",
    "gift",
    "warp",
    "mayhem",
    "optional_cost",
    "optional_cost_grants_flash",
    "flip",
    "omen",
    "meld_partner",
];

/// Read elsewhere: names are kept, abilities and keywords are taken from the
/// card's face accessors at the root, and `rare` is where the others stand.
const NOT_WRITTEN: [&str; 3] = ["abilities", "keywords", "rare"];

/// The fields a face writes, in order, each with the test whether it is
/// printed, or without one if it is always written. `declared` are `FaceDef`'s
/// fields and then `RareFace`'s.
///
/// # Errors
///
/// Says which field the catalog cannot write, or no longer finds.
pub fn written<'a>(
    declared: impl IntoIterator<Item = &'a Field>,
) -> Result<Vec<(String, Option<String>)>, String> {
    let declared: Vec<(String, &Type)> = declared
        .into_iter()
        .filter_map(|f| Some((f.ident.as_ref()?.to_string(), &f.ty)))
        .filter(|(name, _)| !NOT_WRITTEN.contains(&name.as_str()))
        .collect();
    let known = |name: &str| FACE_ALWAYS.contains(&name) || FACE_LATER.contains(&name);
    let new = declared.iter().map(|(name, _)| name.as_str());
    let later = FACE_LATER
        .into_iter()
        .chain(new.filter(|name| !known(name)));
    let ty = |name: &str| {
        let field = declared.iter().find(|(field, _)| field == name);
        field.map(|(_, ty)| *ty).ok_or_else(|| {
            format!("the frozen catalogs have FaceDef.{name}, and the DSL has it no longer")
        })
    };
    let always = FACE_ALWAYS.map(|name| ty(name).map(|_| (name.to_owned(), None)));
    let later = later.map(|name| Ok((name.to_owned(), Some(printed(ty(name)?, name)?))));
    always.into_iter().chain(later).collect()
}

/// Whether a face prints `field`, by its type.
fn printed(ty: &Type, field: &str) -> Result<String, String> {
    match ty {
        Type::Path(p) if p.path.is_ident("bool") => Ok(format!("self.{field}")),
        Type::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == "Option") => {
            Ok(format!("self.{field}.is_some()"))
        }
        Type::Reference(r) if matches!(*r.elem, Type::Slice(_)) => {
            Ok(format!("!self.{field}.is_empty()"))
        }
        _ => Err(format!(
            "nothing says when a face prints `{field}`, and the card catalog writes a new field \
             only then: make it a `bool`, an `Option` or a `&'static` slice, or say it in \
             `printed` in crates/baylee-train/face_fields.rs"
        )),
    }
}

/// The struct the DSL's `rare_face!` table declares, if `item` is the table.
///
/// # Panics
///
/// If the table is no longer one struct.
pub fn rare_table(item: &ItemMacro) -> Option<ItemStruct> {
    item.mac.path.is_ident("rare_face").then(|| {
        item.mac
            .parse_body()
            .expect("the rare_face! table is one struct")
    })
}
