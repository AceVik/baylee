//! Generate exhaustive, typed visitors for the public card DSL. This reads
//! Rust declarations, never the external card-script corpus or Debug strings.
use sha2::{Digest, Sha256};
use std::{env, fmt::Write as _, fs, path::Path};
use syn::token::Brace;
use syn::{Field, Fields, FieldsNamed, Item, Visibility};

/// A face's fields in the order its tree writes them, which is part of every
/// exported catalog. It is the order they stood in when `FaceDef` held all of
/// them; since then what few cards print has moved to `FaceRare`
/// (`baylee_cards_dsl::rare`), and a face reads it as its own. A field added
/// from now on goes at the end.
const FACE_FIELDS: [&str; 68] = [
    "prototype",
    "disguise",
    "replicate",
    "multikicker",
    "buyback",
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
    "abilities",
    "keywords",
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
    "blitz",
    "escape",
    "freerunning",
    "behold_or_pay",
    "morph",
    "megamorph",
    "morph_parts",
    "bestow",
    "jump_start",
    "aftermath",
    "mutate",
    "entwine",
    "modes_instead",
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

/// `FaceDef` as its tree sees it: its own fields and those of `FaceRare`, in
/// the order of [`FACE_FIELDS`].
///
/// # Panics
/// When a field is in the one and not in the other.
fn whole_face(own: &Fields, rare: &Fields) -> Fields {
    let mut all: Vec<Field> = own
        .iter()
        .filter(|field| field.ident.as_ref().is_some_and(|name| name != "rare"))
        .chain(rare)
        .cloned()
        .collect();
    let at = |field: &Field| {
        let name = field.ident.as_ref().expect("a named field").to_string();
        FACE_FIELDS
            .iter()
            .position(|known| *known == name)
            .unwrap_or_else(|| panic!("add the face field `{name}` at the end of FACE_FIELDS"))
    };
    all.sort_by_key(at);
    assert_eq!(
        all.len(),
        FACE_FIELDS.len(),
        "a field of FACE_FIELDS is gone"
    );
    Fields::Named(FieldsNamed {
        brace_token: Brace::default(),
        named: all.into_iter().collect(),
    })
}

#[allow(clippy::too_many_lines)]
fn fields_code(fields: &Fields, label: &str, target: &str, is_enum: bool) -> (String, String) {
    let mut pattern = Vec::new();
    let mut code = String::from("let mut children = vec![\n");
    let mut present_only = String::new();
    for (i, f) in fields.iter().enumerate() {
        let field = f
            .ident
            .as_ref()
            .map_or_else(|| i.to_string(), ToString::to_string);
        let binding = format!("f{i}");
        pattern.push(if f.ident.is_some() {
            format!("{field}: {binding}")
        } else {
            binding.clone()
        });
        // Names participate in rules and are retained. Effective abilities/keywords
        // are supplied by CardDef's face accessors at the root instead.
        if (label == "FaceDef" && ["abilities", "keywords"].contains(&field.as_str()))
            || (label == "TokenDef" && ["scryfall_id"].contains(&field.as_str()))
        {
            continue;
        }
        let access = if is_enum {
            binding
        } else {
            format!("&self.{field}")
        };
        // A face field added after a catalog was frozen says nothing where a
        // card prints nothing: written as `None` it would change every face
        // in the pool, and an export would drift on all of it for two cards'
        // worth of keyword (`docs/trained-ai.md`, "Card catalog compatibility"). Every face field added from
        // now on belongs in this list; `a_plain_face_keeps_its_41_children`
        // fails until it is.
        if label == "FaceDef"
            && [
                "buyback",
                "multikicker",
                "madness",
                "blitz",
                "megamorph",
                "bestow",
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
                "meld_partner",
                "modes_instead",
            ]
            .contains(&field.as_str())
        {
            writeln!(
                present_only,
                "if self.{field}.is_some() {{ children.push(b.field(\"{label}.{field}\", {access})); }}"
            )
            .unwrap();
            continue;
        }
        if label == "FaceDef"
            && [
                "jump_start",
                "aftermath",
                "bargain",
                "optional_cost_grants_flash",
                "flip",
                "omen",
            ]
            .contains(&field.as_str())
        {
            writeln!(
                present_only,
                "if self.{field} {{ children.push(b.field(\"{label}.{field}\", {access})); }}"
            )
            .unwrap();
            continue;
        }
        if label == "FaceDef" && ["morph_parts"].contains(&field.as_str()) {
            writeln!(
                present_only,
                "if !self.{field}.is_empty() {{ children.push(b.field(\"{label}.{field}\", {access})); }}"
            )
            .unwrap();
            continue;
        }
        if label == "TokenDef" && ["back_face"].contains(&field.as_str()) {
            writeln!(
                present_only,
                "if self.{field}.is_some() {{ children.push(b.field(\"{label}.{field}\", {access})); }}"
            )
            .unwrap();
            continue;
        }
        // `words`, written always, moved every card that makes a token (4,317
        // cards of the 5 December export) for the few tokens with rules text
        // in quotation marks. Every `TokenDef` field added from now on belongs
        // here; `a_plain_token_keeps_its_11_children` fails until it is.
        if label == "TokenDef" && ["mana_cost", "words"].contains(&field.as_str()) {
            writeln!(
                present_only,
                "if !self.{field}.is_empty() {{ children.push(b.field(\"{label}.{field}\", {access})); }}"
            )
            .unwrap();
            continue;
        }
        // The same for a target requirement: `count_is_times_kicked`, written
        // always, moved every targeted ability and every card holding one
        // (23,636 of the 96,964 roots of the d67bfbbf export first differ
        // there) for the few cards that scale their targets with kicking.
        // Every `TargetReq` field added from now on belongs here;
        // `a_plain_target_requirement_keeps_its_6_children` fails until it is.
        if label == "TargetReq" && ["count_is_times_kicked"].contains(&field.as_str()) {
            writeln!(
                present_only,
                "if self.{field} {{ children.push(b.field(\"{label}.{field}\", {access})); }}"
            )
            .unwrap();
            continue;
        }
        // And for the mode of a spell: `escalate`, written always, would move
        // every modal card for the few that ask for more with each mode.
        if label == "SpellMode" && field == "escalate" {
            writeln!(
                present_only,
                "if self.{field} {{ children.push(b.field(\"{label}.{field}\", {access})); }}"
            )
            .unwrap();
            continue;
        }
        // Nor may the pawprints of the few modes that have some.
        if label == "SpellMode" && field == "pawprints" {
            writeln!(
                present_only,
                "if self.{field} != 0 {{ children.push(b.field(\"{label}.{field}\", {access})); }}"
            )
            .unwrap();
            continue;
        }
        // A modal trigger was always "choose one —" until `choose` said how
        // many: written only where it says something else.
        if label == "AbilityDef::ModalTriggered" && field == "choose" {
            writeln!(
                present_only,
                "if **{access} != baylee_cards_dsl::TriggerModes::ONE {{ children.push(b.field(\"{label}.{field}\", {access})); }}"
            )
            .unwrap();
            continue;
        }
        if field == "third_targets" {
            let cond = if is_enum {
                format!("{access}.is_some()")
            } else {
                format!("self.{field}.is_some()")
            };
            writeln!(
                present_only,
                "if {cond} {{ children.push(b.field(\"{label}.{field}\", {access})); }}"
            )
            .unwrap();
            continue;
        }
        writeln!(code, "b.field(\"{label}.{field}\", {access}),").unwrap();
    }
    code.push_str("];\n");
    code.push_str(&present_only);
    if present_only.is_empty() {
        code = code.replacen("let mut children", "let children", 1);
    }
    write!(code, "b.node(\"{label}\", &[], children)").unwrap();
    let pat = match fields {
        Fields::Named(_) => format!("{target} {{ {} }}", pattern.join(", ")),
        Fields::Unnamed(_) => format!("{target}({})", pattern.join(", ")),
        Fields::Unit => target.to_string(),
    };
    (pat, code)
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var_os("CARGO_FEATURE_PLAY").is_none() {
        return;
    }
    let root = Path::new("../baylee-cards-dsl/src");
    let files = [
        ("lib.rs", ""),
        ("rare.rs", ""),
        ("ability.rs", "ability::"),
        ("cost.rs", "cost::"),
        ("deck_rule.rs", "deck_rule::"),
        ("filter.rs", "filter::"),
        ("static_ability.rs", "static_ability::"),
        ("static_rule.rs", "static_rule::"),
        ("special.rs", "special::"),
        ("text.rs", "text::"),
        ("effect/mod.rs", "effect::"),
        ("effect/amount.rs", "effect::"),
        ("effect/counters.rs", "effect::"),
        ("effect/division.rs", "effect::"),
        ("effect/entry.rs", "effect::"),
        ("effect/hidden.rs", "effect::"),
        ("effect/mana.rs", "effect::"),
        ("effect/play.rs", "effect::"),
        ("effect/search.rs", "effect::"),
        ("effect/state.rs", "effect::"),
        ("effect/targets.rs", "effect::"),
        ("effect/target_total.rs", "effect::"),
    ];
    let rare = fs::read_to_string(root.join("rare.rs")).expect("read card DSL");
    let rare = syn::parse_file(&rare)
        .expect("parse card DSL")
        .items
        .into_iter()
        .find_map(|item| match item {
            Item::Struct(s) if s.ident == "FaceRare" => Some(s.fields),
            _ => None,
        })
        .expect("FaceRare stands in rare.rs");
    let mut out = String::new();
    let mut hash = Sha256::new();
    for (file, module) in files {
        let path = root.join(file);
        println!("cargo:rerun-if-changed={}", path.display());
        let source = fs::read_to_string(&path).expect("read card DSL");
        hash.update(file.as_bytes());
        hash.update(source.as_bytes());
        for item in syn::parse_file(&source).expect("parse card DSL").items {
            let (name, body) = match item {
                Item::Enum(e) if matches!(e.vis, Visibility::Public(_)) => {
                    let name = e.ident.to_string();
                    if name == "Coverage" {
                        continue;
                    }
                    let mut arms = String::new();
                    for v in &e.variants {
                        let label = format!("{name}::{}", v.ident);
                        let (pat, code) =
                            fields_code(&v.fields, &label, &format!("Self::{}", v.ident), true);
                        writeln!(arms, "{pat} => {{ {code} }},").unwrap();
                    }
                    (name, format!("match self {{ {arms} }}"))
                }
                Item::Struct(s) if matches!(s.vis, Visibility::Public(_)) => {
                    let name = s.ident.to_string();
                    if ["CardDef", "FaceRare", "KeywordSet", "DamageRider"].contains(&name.as_str())
                    {
                        continue;
                    }
                    let fields = if name == "FaceDef" {
                        whole_face(&s.fields, &rare)
                    } else {
                        s.fields
                    };
                    (name.clone(), fields_code(&fields, &name, "", false).1)
                }
                _ => continue,
            };
            write!(out, "impl TreeEncode for baylee_cards_dsl::{module}{name} {{\n#[allow(clippy::too_many_lines, reason = \"Exhaustive generated typed DSL visitor\")]\nfn tree(&self, b: &mut Forest) -> u32 {{ b.enter(); let result = {{ {body} }}; b.leave(); result }}\n}}\n").unwrap();
        }
    }
    let mut digest = String::new();
    for byte in hash.finalize() {
        write!(digest, "{byte:02x}").unwrap();
    }
    writeln!(out, "pub const DSL_SOURCE_SHA256: &str = \"{digest}\";").unwrap();
    fs::write(
        Path::new(&env::var("OUT_DIR").unwrap()).join("card_tree.rs"),
        out,
    )
    .unwrap();
}
