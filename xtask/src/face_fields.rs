//! What the training catalog asks of a face's fields, asked here because no
//! card lane builds the crate that writes it (`baylee-train` with `play`).

#[path = "../../crates/baylee-train/face_fields.rs"]
mod rule;

use rule::{FACE_ALWAYS, FACE_LATER, rare_table, written};
use syn::{Field, Item, parse_quote};

/// The fields of `FaceDef` and of the `rare_face!` table, as the DSL has them.
fn declared() -> Vec<Field> {
    let dsl = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../crates/baylee-cards-dsl/src/"
    );
    let items = |file: &str| {
        let text = std::fs::read_to_string(format!("{dsl}{file}")).unwrap();
        syn::parse_file(&text).unwrap().items
    };
    let mut face = items("lib.rs").into_iter().filter_map(|item| match item {
        Item::Struct(s) if s.ident == "FaceDef" => Some(s.fields),
        _ => None,
    });
    let mut rare = items("rare.rs").into_iter().filter_map(|item| match item {
        Item::Macro(m) => Some(rare_table(&m)?.fields),
        _ => None,
    });
    let both = [face.next().unwrap(), rare.next().unwrap()];
    both.into_iter().flatten().collect()
}

fn names(fields: &[Field]) -> Vec<String> {
    let written = written(fields).unwrap_or_else(|e| panic!("{e}"));
    written.into_iter().map(|(name, _)| name).collect()
}

/// A field of `FaceDef` or `RareFace` the catalog cannot write, or one it
/// misses, fails here with what to do about it.
#[test]
fn the_card_catalog_can_write_every_field_of_a_face() {
    let declared = declared();
    let names = names(&declared);
    assert_eq!(names.len(), declared.len() - 3, "abilities, keywords, rare");
    let listed: Vec<&str> = FACE_ALWAYS.into_iter().chain(FACE_LATER).collect();
    assert_eq!(names[..listed.len()], listed);
}

/// A listed field stands where the list has it, wherever the DSL declares it.
/// Two new ones on a face stand behind those in the order they are declared,
/// which is why a field is appended to `FACE_LATER` once it has shipped.
#[test]
fn only_a_listed_field_keeps_its_place_when_the_dsl_moves_it() {
    let new: [Field; 2] = [
        parse_quote!(pub sooner: bool),
        parse_quote!(pub later: Option<ManaCost>),
    ];
    let listed = FACE_ALWAYS.len() + FACE_LATER.len();
    let is_listed = |f: &Field| {
        let name = f.ident.as_ref().unwrap().to_string();
        FACE_ALWAYS.contains(&name.as_str()) || FACE_LATER.contains(&name.as_str())
    };
    let mut fields: Vec<Field> = declared().into_iter().filter(is_listed).collect();
    fields.splice(5..5, new);
    let there = names(&fields);
    fields.reverse();
    let back = names(&fields);
    assert_eq!(there[..listed], back[..listed]);
    assert_eq!(there[listed..], ["sooner", "later"]);
    assert_eq!(back[listed..], ["later", "sooner"]);
}

/// A type without an obvious nothing is refused by name, not guessed at.
#[test]
fn a_new_field_without_a_nothing_is_refused_by_name() {
    let mut fields = declared();
    fields.push(parse_quote!(pub starting_loyalty: ManaCost));
    let refusal = written(&fields).unwrap_err();
    assert!(refusal.contains("`starting_loyalty`"), "{refusal}");
}
