//! `legacy-copy`: a card's definition from before a fix, kept for the rules
//! revisions below it (`docs/cards/cards.md` §"A fix that changes how a
//! card plays").
//!
//! A full codegen run can change dozens of cards at once. Each needs the
//! file it replaced, verbatim below a module comment, in
//! `crates/cards/src/legacy/r<held>_<slug>.rs`, and a row in `legacy::ROWS`
//! naming the revision its fix was written for. This writes both from a git
//! revision (`--from`, the commit before the fix), so the copy is the file a
//! record played and never a reader's idea of it.

use crate::{Path, PathBuf, fs};
use anyhow::Context;
use std::fmt::Write as _;

/// Where the copies live, relative to the repository root.
const LEGACY_DIR: &str = "crates/cards/src/legacy";

/// What `legacy-copy` is asked for.
pub(crate) struct Request<'a> {
    /// The git revision whose file is the old definition.
    pub(crate) from: &'a str,
    /// The last rules revision that plays the old definition.
    pub(crate) held: u16,
    /// The first rules revision that plays the card's current file.
    pub(crate) fixed_in: u16,
    /// One line on what the old definition does, for the module comment.
    pub(crate) why: &'a str,
    /// The card files, relative to the repository root.
    pub(crate) files: &'a [PathBuf],
}

/// Writes one copy per selected card and its row, after checking all of them.
pub(crate) fn run(root: &Path, request: &Request<'_>) -> anyhow::Result<()> {
    anyhow::ensure!(
        request.held < request.fixed_in && request.fixed_in <= baylee_core::preset::RULES_REVISION,
        "the old definition must hold below the revision its fix is written for, \
         and that revision must be one this build plays"
    );
    anyhow::ensure!(
        !request.why.trim().is_empty() && !request.why.contains(['\n', '\r']),
        "--why is one line saying what the old definition does"
    );
    anyhow::ensure!(!request.files.is_empty(), "name at least one card file");
    let dir = root.join(LEGACY_DIR);
    let mod_path = dir.join("mod.rs");
    let mut module =
        fs::read_to_string(&mod_path).with_context(|| format!("reading {}", mod_path.display()))?;
    let mut planned = Vec::new();
    for file in request.files {
        let rel = file.strip_prefix(root).unwrap_or(file);
        let old = git_show(root, request.from, rel)?;
        let copy = Copy::of(&old, rel, request)?;
        let path = dir.join(format!("{}.rs", copy.module));
        anyhow::ensure!(
            !path.exists(),
            "{} already exists: one copy per card and revision",
            path.display()
        );
        module = with_row(&module, &copy.module, &copy.index, request.fixed_in)?;
        planned.push((path, copy.source));
    }
    for (path, source) in planned {
        fs::write(&path, source).with_context(|| format!("writing {}", path.display()))?;
        println!("wrote {}", path.display());
    }
    fs::write(&mod_path, module).with_context(|| format!("writing {}", mod_path.display()))?;
    println!(
        "legacy-copy: {} card(s) below revision {}; run `cargo fmt` and the legacy test",
        request.files.len(),
        request.fixed_in
    );
    Ok(())
}

/// The file at `rel` as revision `from` holds it.
fn git_show(root: &Path, from: &str, rel: &Path) -> anyhow::Result<String> {
    let spec = format!("{from}:{}", rel.display());
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .arg("show")
        .arg(&spec)
        .output()
        .with_context(|| format!("running git show {spec}"))?;
    anyhow::ensure!(
        out.status.success(),
        "git show {spec}: {}",
        String::from_utf8_lossy(&out.stderr).trim()
    );
    Ok(String::from_utf8(out.stdout)?)
}

/// One planned copy: its module name, the card's index constant and the file.
struct Copy {
    module: String,
    index: String,
    source: String,
}

impl Copy {
    fn of(old: &str, rel: &Path, request: &Request<'_>) -> anyhow::Result<Self> {
        let slug = rel
            .file_stem()
            .and_then(|s| s.to_str())
            .context("a card file has a name")?;
        let name = old
            .lines()
            .next()
            .and_then(|l| l.strip_prefix("//! "))
            .and_then(|l| l.split(" \u{2014} ").next())
            .with_context(|| format!("{}: no `//!` header naming the card", rel.display()))?;
        let index = old
            .split_once("index = index::")
            .and_then(|(_, rest)| rest.split([',', ')', '\n']).next())
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .with_context(|| format!("{}: no `index = index::…`", rel.display()))?
            .to_string();
        // Everything below the header comments, line for line: the
        // definition a record played.
        let body_at = old
            .lines()
            .position(|l| !l.starts_with("//") && !l.trim().is_empty())
            .with_context(|| format!("{}: nothing below its comments", rel.display()))?;
        let body: Vec<&str> = old.lines().skip(body_at).collect();
        let mut source = String::new();
        let comment = format!(
            "{name} as rules revision {} holds it: {} Fixed in revision {} \
             (`COMPAT(rules_revision {})`). A verbatim copy of the definition \
             from before the fix, so a record from before it replays with the \
             hashes it holds. Never edit.",
            request.held,
            request.why.trim(),
            request.fixed_in,
            request.fixed_in
        );
        for line in wrap(&comment, 76) {
            source.push_str("//! ");
            source.push_str(&line);
            source.push('\n');
        }
        source.push('\n');
        source.push_str(&body.join("\n"));
        source.push('\n');
        Ok(Self {
            module: format!("r{}_{slug}", request.held),
            index,
            source,
        })
    }
}

/// `text` in lines of at most `width` characters, broken between words. The
/// marker `COMPAT(rules_revision N)` is one word: a search for it reads lines.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut words = text.split_whitespace();
    while let Some(word) = words.next() {
        let word = if word.ends_with("COMPAT(rules_revision") {
            format!("{word} {}", words.next().unwrap_or_default())
        } else {
            word.to_string()
        };
        if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(&word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// `module` (the text of `legacy/mod.rs`) with `mod <name>;` and a row for
/// `index` added, both lists kept in the order they are written in: module
/// names sorted, rows by card constant (lowercased, as the file names sort),
/// then by revision.
fn with_row(module: &str, name: &str, index: &str, fixed_in: u16) -> anyhow::Result<String> {
    const OPEN: &str = "static ROWS: &[Row] = &[\n";
    let mods_start = module
        .find("\nmod r")
        .map(|at| at + 1)
        .context("legacy/mod.rs lists no copy module")?;
    let mods_end = mods_start
        + module[mods_start..]
            .find("\n\n")
            .context("the module list ends in a blank line")?
        + 1;
    let mut mods: Vec<String> = module[mods_start..mods_end]
        .lines()
        .map(str::to_string)
        .collect();
    let line = format!("mod {name};");
    anyhow::ensure!(!mods.contains(&line), "`{line}` is already declared");
    mods.push(line);
    mods.sort();

    let rows_start = module.find(OPEN).context("no `static ROWS`")? + OPEN.len();
    let rows_end = rows_start
        + module[rows_start..]
            .find("\n];")
            .context("`ROWS` ends in `];`")?
        + 1;
    let mut rows = parse_rows(&module[rows_start..rows_end])?;
    rows.push((index.to_string(), fixed_in, format!("{name}::CARD")));
    rows.sort_by_key(|(card, fixed, _)| (card.to_lowercase(), *fixed));
    let mut rendered = String::new();
    for (card, fixed, old) in &rows {
        writeln!(
            rendered,
            "    Row {{\n        card: baylee_core::generated::index::{card},\n        \
             fixed_in: {fixed},\n        old: &{old},\n    }},"
        )?;
    }

    let mut out = String::with_capacity(module.len() + 200);
    out.push_str(&module[..mods_start]);
    out.push_str(&mods.join("\n"));
    out.push('\n');
    out.push_str(&module[mods_end..rows_start]);
    out.push_str(&rendered);
    out.push_str(&module[rows_end..]);
    Ok(out)
}

/// The rows of `ROWS` as `(card constant, fixed_in, old definition path)`.
fn parse_rows(block: &str) -> anyhow::Result<Vec<(String, u16, String)>> {
    let mut rows = Vec::new();
    let mut card = None;
    let mut fixed = None;
    for line in block.lines().map(str::trim) {
        if let Some(c) = line.strip_prefix("card: baylee_core::generated::index::") {
            anyhow::ensure!(card.is_none(), "a row of `ROWS` names two cards");
            card = Some(c.trim_end_matches(',').to_string());
        } else if let Some(f) = line.strip_prefix("fixed_in: ") {
            anyhow::ensure!(fixed.is_none(), "a row of `ROWS` names two revisions");
            fixed = Some(f.trim_end_matches(',').parse::<u16>()?);
        } else if let Some(o) = line.strip_prefix("old: &") {
            let (Some(c), Some(f)) = (card.take(), fixed.take()) else {
                anyhow::bail!("a row of `ROWS` is not card, fixed_in, old");
            };
            rows.push((c, f, o.trim_end_matches(',').to_string()));
        } else if !matches!(line, "Row {" | "},") {
            anyhow::bail!("`ROWS` holds a line this tool does not write: {line}");
        }
    }
    anyhow::ensure!(
        card.is_none() && fixed.is_none(),
        "the last row of `ROWS` has no `old:`"
    );
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODULE: &str = "//! doc\n\nuse x;\n\nmod r0_balduvian_dead;\nmod r0_d_7_battle_cruiser;\n\
        mod r2_arcane_denial;\n\n/// rows\nstatic ROWS: &[Row] = &[\n    Row {\n        \
        card: baylee_core::generated::index::ARCANE_DENIAL,\n        fixed_in: 3,\n        \
        old: &r2_arcane_denial::CARD,\n    },\n    Row {\n        \
        card: baylee_core::generated::index::BALDUVIAN_DEAD,\n        fixed_in: 1,\n        \
        old: &r0_balduvian_dead::CARD,\n    },\n    Row {\n        \
        card: baylee_core::generated::index::D_7_BATTLE_CRUISER,\n        fixed_in: 1,\n        \
        old: &r0_d_7_battle_cruiser::CARD,\n    },\n];\n\npub fn before() {}\n";

    #[test]
    fn the_module_list_and_the_rows_stay_in_their_written_order() {
        let out = with_row(MODULE, "r2_dodecapod", "DODECAPOD", 3).unwrap();
        assert!(out.contains(
            "mod r0_d_7_battle_cruiser;\nmod r2_arcane_denial;\nmod r2_dodecapod;\n\n/// rows"
        ));
        let d7 = out.find("index::D_7_BATTLE_CRUISER").unwrap();
        let dodecapod = out.find("index::DODECAPOD").unwrap();
        assert!(
            d7 < dodecapod,
            "d_7 sorts before dodecapod, as the files do"
        );
        assert!(out.contains("old: &r2_dodecapod::CARD,\n    },\n];\n\npub fn before() {}\n"));
        assert!(with_row(&out, "r2_dodecapod", "DODECAPOD", 3).is_err());
    }

    #[test]
    fn rendering_the_rows_back_changes_nothing_else() {
        let out = with_row(MODULE, "r1_x", "ZZZ", 1).unwrap();
        let without = out.replace("mod r1_x;\n", "").replace(
            "    Row {\n        card: baylee_core::generated::index::ZZZ,\n        \
                 fixed_in: 1,\n        old: &r1_x::CARD,\n    },\n",
            "",
        );
        assert_eq!(without, MODULE);
    }

    #[test]
    fn a_row_this_tool_cannot_read_back_stops_it() {
        let missing_old = MODULE.replace("        old: &r0_balduvian_dead::CARD,\n", "");
        assert!(with_row(&missing_old, "r2_x", "X", 3).is_err());
        let two_cards = MODULE.replacen(
            "        fixed_in: 1,\n",
            "        card: baylee_core::generated::index::Y,\n        fixed_in: 1,\n",
            1,
        );
        assert!(with_row(&two_cards, "r2_x", "X", 3).is_err());
        let last_without_old = MODULE.replace("        old: &r0_d_7_battle_cruiser::CARD,\n", "");
        assert!(with_row(&last_without_old, "r2_x", "X", 3).is_err());
        let two_revisions = MODULE.replacen(
            "        fixed_in: 1,\n",
            "        fixed_in: 1,\n        fixed_in: 2,\n",
            1,
        );
        assert!(with_row(&two_revisions, "r2_x", "X", 3).is_err());
    }

    #[test]
    fn a_copy_keeps_the_definition_below_a_new_module_comment() {
        let old = "//! Lion Sash \u{2014} {1}{W} \u{2014} Artifact Creature\n//! Oracle: x\n\
                   // IMPLEMENTED \u{2014} generated\n\nuse baylee_cards_dsl::prelude::*;\n\n\
                   card!(\n    index = index::LION_SASH,\n);\n";
        let request = Request {
            from: "HEAD",
            held: 2,
            fixed_in: 3,
            why: "the counter went on the exiled card.",
            files: &[],
        };
        let copy = Copy::of(old, Path::new("x/lion_sash.rs"), &request).unwrap();
        assert_eq!(copy.module, "r2_lion_sash");
        assert_eq!(copy.index, "LION_SASH");
        assert!(
            copy.source
                .starts_with("//! Lion Sash as rules revision 2 holds it:")
        );
        assert!(copy.source.ends_with(
            "\n\nuse baylee_cards_dsl::prelude::*;\n\ncard!(\n    index = index::LION_SASH,\n);\n"
        ));
        assert!(copy.source.lines().all(|l| l.chars().count() <= 80));
    }

    #[test]
    fn the_marker_of_a_revision_stays_on_one_line() {
        let text = "Fixed in revision 6 (`COMPAT(rules_revision 6)`). A copy.";
        for width in 24..60 {
            let lines = wrap(text, width);
            assert_eq!(lines.join(" "), text);
            assert!(
                lines.iter().any(|l| l.contains("COMPAT(rules_revision 6)")),
                "{lines:?}"
            );
        }
    }
}
