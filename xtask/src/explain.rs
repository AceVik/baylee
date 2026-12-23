//! `explain` and `pool-dump`.

use crate::{
    BTreeMap, Path, fs, named_refusal_cause, scriptgen, scripts_root, scryfall, stubgen, tokengen,
};

pub(crate) fn pool_dump(out: &Path) -> anyhow::Result<()> {
    use std::fmt::Write as _;
    let mut text = String::new();
    for def in baylee_cards::all() {
        let _ = writeln!(text, "{def:#?}");
    }
    fs::write(out, &text)?;
    println!(
        "pool dump: {} cards -> {}",
        baylee_cards::count(),
        out.display()
    );
    Ok(())
}

pub(crate) fn explain(
    root: &Path,
    name: &str,
    scripts_dir: &Path,
    cache: &Path,
    blockers: bool,
) -> anyhow::Result<()> {
    let cache = root.join(cache);
    let agent = ureq::Agent::new_with_defaults();
    let card = scryfall::fetch_named(name, &agent, &cache)?;
    println!(
        "== Scryfall ==\n{} — {} — {}\n{}\n",
        card.name,
        card.mana_cost.as_deref().unwrap_or(""),
        card.type_line.as_deref().unwrap_or(""),
        card.oracle_text.as_deref().unwrap_or("")
    );
    let index_path = root.join("data/script-index.json");
    if index_path.exists() {
        let index: BTreeMap<String, String> =
            serde_json::from_str(&fs::read_to_string(&index_path)?)?;
        let dir = scripts_root(root, scripts_dir);
        let lookup = scriptgen::ScriptLookup::new(dir.clone(), index);
        if let Some(rel) = crate::batch::script_for(lookup.index(), name) {
            let script = dir.join(rel);
            println!("== card-script reference ({}) ==", script.display());
            let text = fs::read_to_string(&script).unwrap_or_default();
            println!("{text}");
            // What the transcoder makes of it, which is the question a
            // person opening this tool on a stub is actually asking. It was
            // answerable only by a corpus-wide `transcode-report` run,
            // whose ranking is about the corpus and not about this card.
            let cats = scryfall::fetch_subtype_catalogs(&agent, &cache)?;
            let scripted = lookup.parse(&text);
            let parsed = stubgen::as_printed(&card, &scripted);
            println!("== transcoder ==");
            let tokens = tokengen::TokenLookup::beside(&dir)?;
            if let Some(body) = scriptgen::transcode(&parsed, &cats, tokens.as_ref()) {
                // What it reads the card as, not only that it does: a card
                // read in full can still be read wrong, and a held-back card
                // is held for exactly that.
                println!("read in full");
                if !body.statics.is_empty() {
                    println!("{}", body.statics.trim_end());
                }
                for keyword in &body.keywords {
                    println!("keyword: {keyword}");
                }
                for ability in &body.abilities {
                    println!("ability: {ability}");
                }
            } else {
                println!(
                    "refused: {}",
                    named_refusal_cause(&parsed, &cats, tokens.as_ref())
                );
                if blockers {
                    let diagnosis = scriptgen::diagnose(&parsed, &cats, tokens.as_ref());
                    print!("{}", crate::blockers::Tree(&diagnosis));
                }
            }
        } else {
            println!("card-script reference: no script found for {name:?}");
        }
    } else {
        println!("note: data/script-index.json missing; run `cargo xtask codegen`");
    }
    Ok(())
}
