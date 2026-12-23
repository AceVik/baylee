//! Generate exhaustive, typed visitors for the public card DSL. This reads
//! Rust declarations, never the external card-script corpus or Debug strings.
use sha2::{Digest, Sha256};
use std::{env, fmt::Write as _, fs, path::Path};
use syn::{Fields, Item, Visibility};

mod face_fields;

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
        if label == "TokenDef" && ["scryfall_id"].contains(&field.as_str()) {
            continue;
        }
        let access = if is_enum {
            binding
        } else {
            format!("&self.{field}")
        };
        if label == "TokenDef" && ["back_face"].contains(&field.as_str()) {
            writeln!(
                present_only,
                "if self.{field}.is_some() {{ children.push(b.field(\"{label}.{field}\", {access})); }}"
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

/// The visitor of a face: `FaceDef`'s own fields and those it reads through
/// `RareFace`, as the one flat list the catalogs know (`face_fields.rs`).
fn face_code(face: &Fields, rare: &Fields) -> String {
    let written = face_fields::written(face.iter().chain(rare)).unwrap_or_else(|e| panic!("{e}"));
    let (mut always, mut later) = (String::new(), String::new());
    for (name, printed) in written {
        let child = format!("b.field(\"FaceDef.{name}\", &self.{name})");
        match printed {
            None => writeln!(always, "{child},"),
            Some(printed) => writeln!(later, "if {printed} {{ children.push({child}); }}"),
        }
        .unwrap();
    }
    let mut code = format!("let mut children = vec![\n{always}];\n{later}");
    code.push_str("b.node(\"FaceDef\", &[], children)");
    code
}

/// Writes one type's `TreeEncode`.
fn visitor(out: &mut String, path: &str, body: &str) {
    write!(out, "impl TreeEncode for baylee_cards_dsl::{path} {{\n#[allow(clippy::too_many_lines, reason = \"Exhaustive generated typed DSL visitor\")]\nfn tree(&self, b: &mut Forest) -> u32 {{ b.enter(); let result = {{ {body} }}; b.leave(); result }}\n}}\n").unwrap();
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=face_fields.rs");
    if env::var_os("CARGO_FEATURE_PLAY").is_none() {
        return;
    }
    let root = Path::new("../baylee-cards-dsl/src");
    let files = [
        ("lib.rs", ""),
        ("rare.rs", ""),
        ("ability.rs", "ability::"),
        ("cost.rs", "cost::"),
        ("filter.rs", "filter::"),
        ("static_ability.rs", "static_ability::"),
        ("special.rs", "special::"),
        ("text.rs", "text::"),
        ("effect/mod.rs", "effect::"),
        ("effect/amount.rs", "effect::"),
        ("effect/counters.rs", "effect::"),
        ("effect/division.rs", "effect::"),
        ("effect/entry.rs", "effect::"),
        ("effect/mana.rs", "effect::"),
        ("effect/play.rs", "effect::"),
        ("effect/search.rs", "effect::"),
        ("effect/state.rs", "effect::"),
        ("effect/targets.rs", "effect::"),
    ];
    let mut out = String::new();
    let mut hash = Sha256::new();
    let (mut face, mut rare) = (None, None);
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
                    if ["CardDef", "KeywordSet", "DamageRider"].contains(&name.as_str()) {
                        continue;
                    }
                    if name == "FaceDef" {
                        face = Some(s.fields);
                        continue;
                    }
                    (name.clone(), fields_code(&s.fields, &name, "", false).1)
                }
                Item::Macro(m) => {
                    if let Some(table) = face_fields::rare_table(&m) {
                        rare = Some(table.fields);
                    }
                    continue;
                }
                _ => continue,
            };
            visitor(&mut out, &format!("{module}{name}"), &body);
        }
    }
    let face = face.expect("the DSL has a FaceDef");
    let rare = rare.expect("the DSL has a rare_face! table");
    visitor(&mut out, "FaceDef", &face_code(&face, &rare));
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
