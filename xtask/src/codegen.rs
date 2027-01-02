//! `codegen`: the card files, the registry, the index tree and the tables
//! the compiled pool reads.

use crate::files::format_rust_many;
use crate::{
    BTreeMap, BTreeSet, Path, PathBuf, acceptance, card_files, cardindex, catalog, fs, layout,
    ledger, refresh_payload_cache, relative, render_ability_lines, render_name_table,
    render_oracle, render_sides_table, render_token_ledger, scriptgen, scripts, scripts_root,
    scryfall, stubgen, token_ledger, tokengen, write_or_check, write_verbatim,
};
use anyhow::Context;

#[cfg(test)]
mod batch_tests;
mod settle;

pub(crate) use settle::Named;
use settle::{Outcome, Report, settle};

/// What this pool is and how a card in it is read: the names, the subtype
/// catalogs every printing is decoded against, and the reference scripts when
/// a checkout is at hand.
///
/// One value rather than three parameters because two stages now need all of
/// it — the cards and the token ledger written before them — and a pool read
/// twice is a pool that can be read two different ways.
pub(crate) struct Pool<'a> {
    pub(crate) names: &'a [String],
    pub(crate) cats: &'a catalog::SubtypeCatalogs,
    pub(crate) scripts: Option<&'a scriptgen::ScriptLookup>,
    pub(crate) tokens: Option<&'a tokengen::TokenLookup>,
}

#[derive(Clone, Copy)]
enum CardPass<'a> {
    Full,
    Registry,
    Batch(&'a [String]),
}

/// One card file as the pass will leave it.
struct CardFile {
    path: PathBuf,
    /// Its source before the pass, wherever it lay.
    existing: Option<String>,
    content: String,
}

/// What a card pass will write, worked out before the first file is touched.
struct CardPlan {
    ledger: ledger::IndexLedger,
    /// Files at a path that is no longer theirs: from, to, and the new path
    /// under `crates/cards/sets`.
    moves: Vec<(PathBuf, PathBuf, String)>,
    files: Vec<CardFile>,
    stubs: Vec<stubgen::StubInfo>,
    /// Card files no card of the pool claimed.
    strays: Vec<PathBuf>,
    report: Report,
}

/// Every card the registry should hold: the acceptance decks (the architecture
/// proof, which says exactly what it says) plus `data/card-pool.txt` (a card
/// implemented for its own sake). Writes the stubs, the module list, the
/// frozen index constants and the registry tables.
fn cards(
    root: &Path,
    check: bool,
    pass: CardPass<'_>,
    agent: &ureq::Agent,
    cache: &Path,
    pool: &Pool,
    changed: &mut Vec<PathBuf>,
) -> anyhow::Result<()> {
    let plan = plan_cards(root, check, pass, agent, cache, pool, &Named::default())?;
    write_cards(root, check, pass, pool, plan, changed)
}

/// Reads every card of the pass and decides what becomes of its file,
/// without writing one.
fn plan_cards(
    root: &Path,
    check: bool,
    pass: CardPass<'_>,
    agent: &ureq::Agent,
    cache: &Path,
    pool: &Pool,
    named: &Named,
) -> anyhow::Result<CardPlan> {
    // Indices come from the ledger, never from a card's position in this list:
    // the list is alphabetical, so one new card would otherwise renumber every
    // card after it (see baylee-cards-codegen/src/ledger.rs).
    // Read from the compiled table, which means this run sees the ledger as
    // of the last build. That is the right way round: `cargo run` rebuilds
    // before it runs, and a card assigned since would fail the `no row` check
    // below rather than be given an index here.
    let ledger = ledger::IndexLedger::from_rows(&baylee_cards_index::ROWS)?;
    // Where a card's file lies is computed per card (`layout::path_for`: the
    // group and set of its first printing), so a file can be somewhere else
    // than where it belongs — when a file was put down by hand, or on the
    // run that introduced the layout. Placement is therefore a
    // reconciliation, not a write: find every card file first, move the
    // misplaced ones, and only then decide what to write.
    let cards_dir = root.join(layout::SETS_DIR);
    let mut found = claimed_card_files(&cards_dir, pool.names)?;
    let scoped = matches!(pass, CardPass::Batch(_));
    let renderer = CardRenderer::new(root, pool, &ledger, agent, cache, check, scoped)?;

    fill_payloads(pass, pool.names, &found, agent, cache, check);
    let batch = if let CardPass::Batch(selection) = pass {
        Some(selection)
    } else {
        None
    };
    let selected = batch
        .map(|selection| batch_pool_rows(pool.names, selection, &ledger))
        .transpose()?;
    let registered = batch.map_or_else(BTreeMap::new, |_| registered_card_rows(&ledger));

    let mut moves = Vec::new();
    let mut stubs = Vec::with_capacity(pool.names.len());
    let mut machine_owned = Vec::with_capacity(pool.names.len());
    for name in pool.names {
        let slug = front_face_slug(name);
        let selected_row = selected
            .as_ref()
            .and_then(|rows| rows.get(name.as_str()))
            .copied();
        if selected.is_some() && selected_row.is_none() {
            let row = registered
                .get(&slug)
                .with_context(|| format!("{name} is outside this batch and is not registered"))?;
            let path = layout::path_for(&row.name, &row.set, &slug)?;
            let current = found.remove(&slug);
            anyhow::ensure!(
                current.as_deref() == Some(cards_dir.join(&path).as_path()),
                "{name} is outside this batch and is missing at its canonical path {path}"
            );
            stubs.push(stubgen::StubInfo {
                slug,
                oracle_id: row.oracle_id.clone(),
                index: row.index,
                path,
            });
            continue;
        }
        let (info, content, existing) =
            renderer.render(name, found.get(&slug).map(PathBuf::as_path), selected_row)?;
        let stub_path = cards_dir.join(&info.path);
        // A card that already exists somewhere else is *moved*, never
        // rewritten at the new path and left behind at the old one — an
        // orphan there would still compile, be declared by nothing, and be
        // read by nobody.
        if let Some(current) = found.remove(&info.slug)
            && current != stub_path
        {
            anyhow::ensure!(batch.is_none(), "{name}: a batch cannot move a card");
            moves.push((current, stub_path.clone(), info.path.clone()));
        }
        // Ownership decides, and the file says which it is. A stub and a card
        // a reader wrote in full are both **machine-owned**: codegen writes
        // them, a stub as soon as a reader reads it and a finished card as
        // `settle` decides. A card a person finished — or one `xtask adopt`
        // took off the machine —
        // carries neither marker and is never written here. Moving a file is
        // not writing it: where a card sits is codegen's to say either way.
        let hand_owned = existing
            .as_deref()
            .is_some_and(|existing| !stubgen::is_machine_owned(existing));
        if matches!(pass, CardPass::Registry) || (batch.is_none() && hand_owned) {
            if check {
                println!("skip (existing card): {}", info.slug);
            }
            stubs.push(info);
            continue;
        }
        machine_owned.push(((name, info.slug.clone(), stub_path, existing), content));
        stubs.push(info);
    }
    // Formatted together, in parallel, and written in the order they came:
    // one rustfmt per card was nearly the whole run (`format_rust_many`).
    let (cards, sources): (Vec<_>, Vec<_>) = machine_owned.into_iter().unzip();
    let formatted = format_rust_many(&root.join("target"), &sources)?;
    let mut report = Report::default();
    let files = cards
        .into_iter()
        .zip(formatted)
        .map(|((name, slug, path, existing), read)| {
            // A batch writes the cards it was given and refuses to rewrite
            // one (`verify_batch_sources`); only a full run meets old ones.
            let content = if batch.is_some() {
                read
            } else {
                let (outcome, content) = settle(&slug, existing.as_deref(), &read, named);
                if outcome != Outcome::Plain {
                    report.note(outcome, name);
                }
                if outcome == Outcome::Kept {
                    report.keep(slug, read);
                }
                content
            };
            CardFile {
                path,
                existing,
                content,
            }
        })
        .collect();
    Ok(CardPlan {
        ledger,
        moves,
        files,
        stubs,
        strays: found.into_values().collect(),
        report,
    })
}

/// Writes what [`plan_cards`] decided, and the tables that name the cards.
fn write_cards(
    root: &Path,
    check: bool,
    pass: CardPass<'_>,
    pool: &Pool,
    plan: CardPlan,
    changed: &mut Vec<PathBuf>,
) -> anyhow::Result<()> {
    let cards_dir = root.join(layout::SETS_DIR);
    let batch = match pass {
        CardPass::Batch(selection) => Some(selection),
        CardPass::Full | CardPass::Registry => None,
    };
    let ledger = &plan.ledger;
    for (current, destination, path) in plan.moves {
        relocate_card(current, &destination, &cards_dir, &path, check, changed)?;
    }
    if let Some(selection) = batch {
        refuse_orphans(plan.strays.iter(), &cards_dir)?;
        let mut stale_index = Vec::new();
        write_index_tree(root, true, ledger, &mut stale_index)?;
        anyhow::ensure!(stale_index.is_empty(), "the compiled card index is stale");
        verify_batch_sources(check, &plan.files)?;
        token_ledger(
            root,
            check,
            &Pool {
                names: selection,
                ..*pool
            },
            changed,
        )?;
    }
    for file in &plan.files {
        write_verbatim(check, &file.path, &file.content, changed)?;
    }

    // Reconcile against the slugs the reader produced, rather than the
    // earlier prediction. Batch already checked before applying any writes.
    if batch.is_none() {
        refuse_orphans(plan.strays.iter(), &cards_dir)?;
    }
    write_groups(root, check, batch.is_none(), &plan.stubs, changed)?;
    // The ledger is an input here, not an output: it is written by
    // `cargo xtask ledger` alone. Rendering it back would be a no-op on a
    // good tree and a silent repair on a hand-edited one.
    let slots = ledger.slots();
    write_or_check(
        check,
        &root.join("crates/cards/pool/src/generated.rs"),
        &stubgen::render_registry(&plan.stubs, slots),
        changed,
    )?;
    if batch.is_none() {
        write_index_tree(root, check, ledger, changed)?;
    }
    plan.report.print(root)?;
    Ok(())
}

/// Fills a cold cache in one download before the pass asks for anything card
/// by card.
///
/// `fetch_named` reads a cached file with no request at all, so this decides
/// whether the pass makes 1365 requests or none, and that many requests is
/// where the rate limiter's 60-second backoffs come from. It writes what it
/// can and returns; whatever the feed did not carry is fetched one at a time
/// afterwards, which is what makes the pair self-healing.
///
/// A batch fills only what it lacks: its selection cannot speak for the schema
/// of the whole cache, as [`refresh_payload_cache`] does for the pool.
fn fill_payloads(
    pass: CardPass<'_>,
    names: &[String],
    files: &BTreeMap<String, PathBuf>,
    agent: &ureq::Agent,
    cache: &Path,
    check: bool,
) {
    match pass {
        CardPass::Full | CardPass::Registry => refresh_payload_cache(names, agent, cache),
        CardPass::Batch(selection) if !check => {
            scryfall::fill_from_bulk(&unwritten(selection, files), agent, cache, false);
        }
        // A check reads the pinned printings and fetches nothing.
        CardPass::Batch(_) => {}
    }
}

/// The selected cards with no file yet: the ones a batch reads by name. A
/// card with a file is read from the printing its header pins.
fn unwritten(selection: &[String], files: &BTreeMap<String, PathBuf>) -> Vec<String> {
    selection
        .iter()
        .filter(|name| !files.contains_key(&front_face_slug(name)))
        .cloned()
        .collect()
}

fn registered_card_rows(ledger: &ledger::IndexLedger) -> BTreeMap<String, &ledger::LedgerEntry> {
    baylee_cards::registered()
        .filter_map(|def| ledger.entry_of(def.oracle_id))
        .map(|row| (front_face_slug(&row.name), row))
        .collect()
}

fn batch_pool_rows<'a>(
    names: &[String],
    selection: &[String],
    ledger: &'a ledger::IndexLedger,
) -> anyhow::Result<BTreeMap<&'a str, &'a ledger::LedgerEntry>> {
    let names: BTreeSet<_> = names.iter().map(String::as_str).collect();
    let mut matched = BTreeMap::new();
    for selected in selection {
        let row = ledger.entry_named(selected)?;
        let pool_name = if names.contains(row.name.as_str()) {
            row.name.as_str()
        } else {
            let (front, _) = row.name.split_once(" // ").with_context(|| {
                format!("{}: selected ledger card is absent from the pool", row.name)
            })?;
            anyhow::ensure!(
                names.contains(front),
                "{}: selected ledger card is absent from the pool",
                row.name
            );
            anyhow::ensure!(
                ledger.entry_named(front)?.oracle_id == row.oracle_id,
                "{}: pool name {front} belongs to a different ledger card",
                row.name
            );
            front
        };
        matched.insert(pool_name, row);
    }
    Ok(matched)
}

fn claimed_card_files(
    cards_dir: &Path,
    names: &[String],
) -> anyhow::Result<BTreeMap<String, PathBuf>> {
    let found = card_files(cards_dir)?;
    // Refuse an orphan before any relocation can leave a stale registry.
    let claimed: BTreeSet<_> = names.iter().map(|name| front_face_slug(name)).collect();
    refuse_orphans(
        found
            .iter()
            .filter(|(slug, _)| !claimed.contains(*slug))
            .map(|(_, path)| path),
        cards_dir,
    )?;
    Ok(found)
}

struct CardRenderer<'a> {
    pool: &'a Pool<'a>,
    ledger: &'a ledger::IndexLedger,
    agent: &'a ureq::Agent,
    cache: &'a Path,
    check: bool,
    scoped: bool,
    tested_slugs: BTreeSet<String>,
    named_in_tests: BTreeSet<String>,
    coverage_holds: crate::coverage_holds::CoverageHolds,
}

impl<'a> CardRenderer<'a> {
    fn new(
        root: &Path,
        pool: &'a Pool<'a>,
        ledger: &'a ledger::IndexLedger,
        agent: &'a ureq::Agent,
        cache: &'a Path,
        check: bool,
        scoped: bool,
    ) -> anyhow::Result<Self> {
        // Shared tests may name the Oracle ID without a card-specific filename.
        let tested_slugs = crate::layout::tested_slugs(&root.join(crate::layout::CARD_TESTS_DIR))?;
        let mut named_in_tests = oracle_ids_in(&root.join("crates/baylee-engine/src/engine"))?;
        named_in_tests.extend(oracle_ids_in(&root.join("crates/cards/testkit"))?);
        Ok(Self {
            pool,
            ledger,
            agent,
            cache,
            check,
            scoped,
            tested_slugs,
            named_in_tests,
            coverage_holds: crate::coverage_holds::load(root)?,
        })
    }

    fn render(
        &self,
        name: &str,
        current_path: Option<&Path>,
        selected: Option<&ledger::LedgerEntry>,
    ) -> anyhow::Result<(stubgen::StubInfo, String, Option<String>)> {
        let name = selected.map_or(name, |row| row.name.as_str());
        let existing = match current_path {
            Some(path) if self.scoped => Some(fs::read_to_string(path)?),
            Some(path) => fs::read_to_string(path).ok(),
            None => None,
        };
        let card = if self.scoped {
            batch_printing(
                name,
                existing.as_deref(),
                self.cache,
                self.agent,
                self.check,
            )?
        } else {
            scryfall::fetch_named(name, self.agent, self.cache)?
        };
        let oracle_id = card.oracle_id.as_deref().unwrap_or_default();
        let Some(row) = self.ledger.entry_of(oracle_id) else {
            anyhow::bail!(
                "{name} ({oracle_id}) has no row in the CardIndex ledger.\n\
                 Indices are assigned over the whole card corpus and not on \
                 sight: run `baylee-catalog corpus` and then `cargo xtask ledger`."
            );
        };
        if let Some(selected) = selected {
            anyhow::ensure!(
                row.oracle_id == selected.oracle_id && card.name == selected.name,
                "{name}: cached printing does not identify this ledger card"
            );
            anyhow::ensure!(
                card.type_line
                    .as_deref()
                    .is_some_and(|line| crate::batch::admitted_type(&row.set, line)),
                "{name}: missing or non-deck printed type line"
            );
            crate::printings::require_printed_oracle(&card)?;
        }
        let Pool {
            cats,
            scripts,
            tokens,
            ..
        } = *self.pool;
        let (info, content) = stubgen::render_full_run(
            existing.as_deref(),
            &card,
            row,
            self.ledger,
            cats,
            scripts,
            tokens,
            &|slug| {
                self.coverage_holds.accepts_tests(
                    oracle_id,
                    self.tested_slugs.contains(slug) || self.named_in_tests.contains(oracle_id),
                )
            },
        )?;
        if self.scoped {
            anyhow::ensure!(
                !content.contains("// FIXME(codegen): unknown type-line word"),
                "{name}: the compiled subtype catalog cannot read the complete type line"
            );
            anyhow::ensure!(
                content.contains(stubgen::OWNED_MARKER) && !content.contains(stubgen::STUB_MARKER),
                "{name} is not fully read: {}",
                scripts.and_then(|lookup| lookup.script(name)).map_or_else(
                    || "missing or unresolved reference script".to_owned(),
                    |script| crate::batch::named_refusal_cause(&script, cats, tokens)
                )
            );
        }
        Ok((info, content, existing))
    }
}

fn verify_batch_sources(check: bool, files: &[CardFile]) -> anyhow::Result<()> {
    for file in files {
        let CardFile {
            path,
            existing: original,
            content,
        } = file;
        syn::parse_file(content)
            .with_context(|| format!("{}: generated card is not valid Rust", path.display()))?;
        if let Some(original) = original {
            anyhow::ensure!(
                fs::read_to_string(path)? == *original,
                "{} changed after batch planning",
                path.display()
            );
            anyhow::ensure!(
                check || original == content,
                "{} would be rewritten by this batch; use a card-specific codegen command",
                path.display()
            );
        } else {
            anyhow::ensure!(
                !path.exists(),
                "{} appeared after batch planning",
                path.display()
            );
        }
    }
    Ok(())
}

/// Writes every group's `src/lib.rs` and `Cargo.toml` under
/// `crates/cards/sets` and the pool's manifest, which depends on each group,
/// and removes a group no card lies in any more.
///
/// The removal takes only what this function wrote. Any card file still in
/// such a group was refused as an orphan before this runs, and `remove_dir`
/// refuses a folder that is not empty, so a file somebody put there by hand
/// stops the run instead of going with the group.
fn write_groups(
    root: &Path,
    check: bool,
    prune: bool,
    stubs: &[stubgen::StubInfo],
    changed: &mut Vec<PathBuf>,
) -> anyhow::Result<()> {
    let sets = root.join(layout::SETS_DIR);
    let libs = stubgen::render_group_libs(stubs);
    for (group, lib) in &libs {
        let dir = sets.join(group);
        write_or_check(check, &dir.join("src/lib.rs"), lib, changed)?;
        write_verbatim(
            check,
            &dir.join("Cargo.toml"),
            &stubgen::render_group_manifest(group),
            changed,
        )?;
    }
    write_verbatim(
        check,
        &root.join("crates/cards/pool/Cargo.toml"),
        &stubgen::render_pool_manifest(libs.keys().map(String::as_str)),
        changed,
    )?;
    if !prune {
        return Ok(());
    }
    for entry in fs::read_dir(&sets)? {
        let dir = entry?.path();
        let Some(group) = dir.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !dir.is_dir() || libs.contains_key(group) {
            continue;
        }
        if check {
            changed.push(dir);
            continue;
        }
        for generated in ["Cargo.toml", "src/lib.rs"] {
            let path = dir.join(generated);
            if path.exists() {
                fs::remove_file(path)?;
            }
        }
        let left = || {
            format!(
                "{} holds files codegen did not write; no card lies in it any more",
                dir.display()
            )
        };
        if dir.join("src").is_dir() {
            fs::remove_dir(dir.join("src")).with_context(left)?;
        }
        fs::remove_dir(&dir).with_context(left)?;
        println!("removed group {group}");
    }
    Ok(())
}

/// Reconcile a card's previous path with the reader's current layout.
fn relocate_card(
    current: PathBuf,
    destination: &Path,
    cards_dir: &Path,
    relative_destination: &str,
    check: bool,
    changed: &mut Vec<PathBuf>,
) -> anyhow::Result<()> {
    if check {
        changed.push(current);
    } else {
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::rename(&current, destination)?;
        // A set folder the move emptied goes too (`con/` became `con_/`):
        // Git carries no empty folder, so it would stay on this machine only.
        if let Some(left) = current.parent()
            && fs::read_dir(left)?.next().is_none()
        {
            fs::remove_dir(left)?;
        }
        println!(
            "moved {} -> {}",
            current
                .strip_prefix(cards_dir)
                .unwrap_or(&current)
                .display(),
            relative_destination
        );
    }
    Ok(())
}

/// Writes `crates/baylee-core/src/generated/index/` — the ledger as Rust.
///
/// A *rendering*, exactly like `generated.rs`: `cargo xtask ledger` assigns
/// and this only draws what was assigned, which is what keeps one writer and
/// makes `codegen --check` the thing that holds the two in step.
///
/// A set file the ledger no longer names is removed rather than left behind.
/// An orphan there would compile, be declared by nothing in `mod.rs` and be
/// read by nobody — the same failure an orphaned card file is, and it earns
/// the same answer.
pub(crate) fn write_index_tree(
    root: &Path,
    check: bool,
    ledger: &ledger::IndexLedger,
    changed: &mut Vec<PathBuf>,
) -> anyhow::Result<()> {
    let dir = root.join("crates/baylee-core/src/generated/index");
    let files = cardindex::render(ledger)?;
    let mut expected: BTreeSet<&str> = BTreeSet::new();
    for file in &files {
        expected.insert(file.name.as_str());
        let path = dir.join(&file.name);
        // `mod.rs` is the one file here rustfmt has an opinion about: it
        // reorders `mod` and `pub use` lists by *version* sort, where `40k`
        // sorts after `5dn` because 40 is more than 5. Rendering them in any
        // other order and writing them verbatim makes `cargo fmt --all` and
        // `codegen --check` undo each other forever, which is how this was
        // found. The set files are constants and rustfmt has nothing to say
        // about them, so they skip the process spawn — 382 of those apiece,
        // on every run, to change nothing.
        if file.name == "mod.rs" {
            write_or_check(check, &path, &file.content, changed)?;
        } else {
            write_verbatim(check, &path, &file.content, changed)?;
        }
    }
    if dir.exists() {
        for entry in fs::read_dir(&dir)? {
            let path = entry?.path();
            if path.extension().is_some_and(|e| e == "rs")
                && !path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| expected.contains(n))
            {
                if check {
                    changed.push(path.clone());
                } else {
                    fs::remove_file(&path)?;
                    println!("removed {}", path.display());
                }
            }
        }
    }
    println!(
        "card index: {} constants across {} set modules",
        ledger.entries().len(),
        files.len() - 1
    );
    Ok(())
}

/// Refresh the append-only subtype table without touching any card files.
pub(crate) fn subtypes(root: &Path, check: bool, cache: &Path) -> anyhow::Result<()> {
    let cats =
        scryfall::fetch_subtype_catalogs(&ureq::Agent::new_with_defaults(), &root.join(cache))?;
    let mut changed = Vec::new();
    write_or_check(
        check,
        &root.join("crates/baylee-core/src/generated/subtypes.rs"),
        &catalog::render_subtypes_rs(&cats, &catalog::PriorSubtypes::from_compiled_table()),
        &mut changed,
    )?;
    anyhow::ensure!(
        changed.is_empty() || !check,
        "subtype table is stale; run `cargo xtask codegen --subtypes`"
    );
    println!("subtype codegen complete");
    Ok(())
}

/// `codegen --registry`: the card stage with the metadata the registry
/// needs, from cached printings and without the corpus, never rewriting a
/// card's body. The safe first phase for a newly added hand-owned card.
fn registry_cards(
    root: &Path,
    check: bool,
    agent: &ureq::Agent,
    cache: &Path,
    names: &[String],
    changed: &mut Vec<PathBuf>,
) -> anyhow::Result<()> {
    let cats = scryfall::fetch_subtype_catalogs(agent, cache)?;
    let pool = Pool {
        names,
        cats: &cats,
        scripts: None,
        tokens: None,
    };
    cards(
        root,
        check,
        CardPass::Registry,
        agent,
        cache,
        &pool,
        changed,
    )
}

/// Materialize or verify the fixed set of admissions with the current ledgers.
/// Existing printings and card bodies outside that set do not enter the reader.
pub(crate) fn batch_cards(
    root: &Path,
    check: bool,
    scripts_dir: &Path,
    cache: &Path,
    names: &[String],
    selection: &[String],
) -> anyhow::Result<()> {
    let agent = ureq::Agent::new_with_defaults();
    let cache = root.join(cache);
    let dir = scripts_root(root, scripts_dir);
    anyhow::ensure!(dir.is_dir(), "batch requires a local card-script corpus");
    let lookup = scriptgen::ScriptLookup::new(dir.clone(), scripts::build_index(&dir)?);
    let tokens = tokengen::TokenLookup::beside(&dir)?;
    let cats = crate::hold_back::compiled_catalogs();
    refuse_twin_names(names)?;
    if !check {
        check_paper_admissions(selection, &agent, &cache)?;
    }
    let pool = Pool {
        names,
        cats: &cats,
        scripts: Some(&lookup),
        tokens: tokens.as_ref(),
    };
    let mut changed = Vec::new();
    cards(
        root,
        check,
        CardPass::Batch(selection),
        &agent,
        &cache,
        &pool,
        &mut changed,
    )?;
    anyhow::ensure!(
        changed.is_empty(),
        "batch selection is out of date:\n{}",
        changed
            .iter()
            .map(|path| path.display().to_string())
            .collect::<Vec<_>>()
            .join("\n")
    );
    Ok(())
}

fn batch_printing(
    name: &str,
    existing: Option<&str>,
    cache: &Path,
    agent: &ureq::Agent,
    check: bool,
) -> anyhow::Result<scryfall::ScryfallCard> {
    if let Some(source) = existing {
        anyhow::ensure!(
            !source.contains(stubgen::STUB_MARKER),
            "{name}: existing stub; use codegen --complete-stub for an audited stub"
        );
        anyhow::ensure!(
            source.contains(stubgen::OWNED_MARKER),
            "{name}: existing card is hand-owned; batch verification requires a generated card"
        );
        let id = crate::printings::header_scryfall_id(source)
            .with_context(|| format!("{name}: no pinned printing in the card header"))?;
        let path = scryfall::printing_cache_path(cache, id);
        let payload = if path.is_file() {
            serde_json::from_str(&fs::read_to_string(path)?)?
        } else {
            crate::printings::payload_in(cache, name)
                .with_context(|| format!("{name}: missing cached pinned printing {id}"))?
        };
        let card: scryfall::ScryfallCard = serde_json::from_value(payload)?;
        anyhow::ensure!(card.id == id, "{name}: missing cached pinned printing {id}");
        return Ok(card);
    }
    anyhow::ensure!(!check, "{name}: the selected card file is missing");
    Ok(scryfall::fetch_named(name, agent, cache)?)
}

/// Check new identities before any generated file is changed. Existing
/// compiled cards, including unfinished stubs, keep their current identities.
fn check_paper_admissions(
    names: &[String],
    agent: &ureq::Agent,
    cache: &Path,
) -> anyhow::Result<()> {
    let existing: BTreeSet<&str> = baylee_cards::registered()
        .map(|def| def.oracle_id)
        .collect();
    let ledger = ledger::IndexLedger::from_rows(&baylee_cards_index::ROWS)?;
    let mut paper = None;
    for name in names {
        // The compiled name tables already know both spellings of a DFC.
        if baylee_cards::decks::by_name(name)
            .and_then(baylee_cards::by_index)
            .is_some()
        {
            continue;
        }
        let row = ledger.entry_named(name)?;
        if existing.contains(row.oracle_id.as_str()) {
            continue;
        }
        let ids = match &mut paper {
            Some(ids) => ids,
            slot @ None => slot.insert(scryfall::paper_oracle_ids(agent, cache)?),
        };
        anyhow::ensure!(
            ids.contains(&row.oracle_id),
            "{name} has no paper printing in Scryfall's cached printing index"
        );
    }
    Ok(())
}

/// What a full run reads beside the tree and the payload cache.
struct FullRun<'a> {
    scripts_dir: &'a Path,
    names: &'a [String],
    named: &'a Named,
}

fn write_full_card_sources(
    root: &Path,
    check: bool,
    run: &FullRun<'_>,
    cache: &Path,
    agent: &ureq::Agent,
    changed: &mut Vec<PathBuf>,
) -> anyhow::Result<()> {
    let FullRun {
        scripts_dir,
        names,
        named,
    } = *run;
    let cats = scryfall::fetch_subtype_catalogs(agent, cache)?;
    let scripts_dir = scripts_root(root, scripts_dir);
    let index = if scripts_dir.exists() {
        Some(scripts::build_index(&scripts_dir)?)
    } else {
        println!(
            "note: card-script reference not found at {}, skipping index",
            scripts_dir.display()
        );
        None
    };
    let lookup = index
        .as_ref()
        .map(|index| scriptgen::ScriptLookup::new(scripts_dir.clone(), index.clone()));
    let tokens = tokengen::TokenLookup::beside(&scripts_dir)?;
    let pool = Pool {
        names,
        cats: &cats,
        scripts: lookup.as_ref(),
        tokens: tokens.as_ref(),
    };
    named.refuse_strangers(names)?;
    // Every card is read before anything is written, so a run that would
    // take a playable card away leaves the tree as it found it.
    let plan = plan_cards(root, check, CardPass::Full, agent, cache, &pool, named)?;
    plan.report.refuse_losses(named)?;

    crate::tower_relics::prepare(root, check, changed)?;
    // Keep every compiled subtype assignment. New names take the next free
    // number, so existing SubtypeSets keep the same meaning on the wire.
    write_or_check(
        check,
        &root.join("crates/baylee-core/src/generated/subtypes.rs"),
        &catalog::render_subtypes_rs(&cats, &catalog::PriorSubtypes::from_compiled_table()),
        changed,
    )?;
    if let Some(index) = &index {
        write_script_index(root, index, check, changed)?;
    }
    // Read token scripts and write their ledger before cards may name them.
    token_ledger(root, check, &pool, changed)?;
    write_cards(root, check, CardPass::Full, &pool, plan, changed)
}

pub(crate) fn codegen(
    root: &Path,
    check: bool,
    tables_only: bool,
    registry_only: bool,
    scripts_dir: &Path,
    cache: &Path,
    named: &Named,
) -> anyhow::Result<()> {
    let cache = root.join(cache);
    let agent = ureq::Agent::new_with_defaults();
    let mut changed = Vec::new();

    // The pool, read once. It used to be read inside the card stage, which
    // was right while the card stage was the only thing that knew which cards
    // exist; the token ledger has to know too, and it is written first.
    let decks_text = fs::read_to_string(root.join("data/acceptance-decks.txt"))?;
    let rows = acceptance::parse_decks(&decks_text)?;
    let pool_text = fs::read_to_string(root.join("data/card-pool.txt")).unwrap_or_default();
    let names = acceptance::all_names(&rows, &pool_text);
    // Before stage 1, not beside the card stage: the token ledger is written
    // first, so a refusal down there would already have written a table.
    refuse_twin_names(&names)?;
    if !tables_only {
        check_paper_admissions(&names, &agent, &cache)?;
    }
    let from_decks = acceptance::unique_names(&rows).len();
    println!(
        "card pool: {} cards ({from_decks} from the acceptance decks, {} from the pool file)",
        names.len(),
        names.len() - from_decks
    );

    // Everything from here to stage 5 reads the card-script reference, and
    // on a machine with none checked out the run refuses to make stubs of
    // the cards it read. `--tables` is the way past it: the two tables
    // below are built from the compiled pool alone.
    if registry_only {
        registry_cards(root, check, &agent, &cache, &names, &mut changed)?;
    } else if tables_only {
        crate::tower_relics::prepare(root, check, &mut changed)?;
        // 3, the hand-written half. A token written into `tokens.rs` for a
        // card finished by hand needs its id before a card may name it, and
        // that half reads nothing from the corpus: the ledger keeps every
        // row it already has (generated ones included, bodies and all) and
        // appends what `tokens.rs` declares that it lacks. With nothing new
        // the file comes out byte for byte as it went in.
        write_or_check(
            check,
            &root.join("crates/cards/src/generated_tokens.rs"),
            &render_token_ledger(root, &[])?,
            &mut changed,
        )?;
    } else {
        write_full_card_sources(
            root,
            check,
            &FullRun {
                scripts_dir,
                names: &names,
                named,
            },
            &cache,
            &agent,
            &mut changed,
        )?;
    }

    // 5. Which printed sentence each ability came from → generated_lines.rs.
    //    Written here rather than beside the registry because it is built
    //    from a *different* pair of sources: the registry comes from the
    //    ledger and the files on disk, this comes from the **compiled**
    //    pool read against the cached printings. One renderer over two
    //    sources makes a `--check` failure unreadable.
    write_or_check(
        check,
        &root.join("crates/cards/src/generated_lines.rs"),
        &render_ability_lines(root)?,
        &mut changed,
    )?;

    // 6. Which card a printed English name is → generated_names.rs.
    //    Beside stage 5 and not beside the registry, for its reason: this
    //    is built from the **compiled** pool, so it is two-phase in the
    //    same way and `--check` is what makes the second run a build
    //    failure rather than a name that silently resolves to nothing.
    write_or_check(
        check,
        &root.join("crates/cards/src/generated_names.rs"),
        &render_name_table()?,
        &mut changed,
    )?;

    // 7. Which cards have a back, and which are double-faced → generated_sides.rs.
    //    Beside stages 5 and 6 because it is the same pair of sources as
    //    stage 5 — the compiled pool read against the cached printings — and
    //    two-phase for the same reason. It is here rather than on `CardDef`
    //    because both answers are facts about the *printing*, which is what
    //    `def.faces.len() > 1` was standing in for and getting wrong in both
    //    directions (#115).
    write_or_check(
        check,
        &root.join("crates/cards/src/generated_sides.rs"),
        &render_sides_table(root)?,
        &mut changed,
    )?;

    // 8. Each card's English Oracle text, per face → generated_oracle.rs.
    //    The text stage 5 counted its sentences in, from the same payloads,
    //    so a client can draw the sentence an index names when the player's
    //    language has none that pairs with it. Two-phase like stage 5.
    write_or_check(
        check,
        &root.join("crates/cards/src/generated_oracle.rs"),
        &render_oracle(root)?,
        &mut changed,
    )?;

    // Offered precons depend on coverage, playable ones on test presence too.
    // Regenerating card tables must keep that derived registry in step too.
    crate::precons::status(root, check)?;

    if check {
        if changed.is_empty() {
            println!("codegen check: up to date");
            return Ok(());
        }
        for p in &changed {
            eprintln!("stale: {}", p.display());
        }
        anyhow::bail!(
            "{} generated file(s) are stale; run `cargo xtask codegen`",
            changed.len()
        );
    }
    println!("codegen complete");
    Ok(())
}

/// Writes `data/script-index.json`, for `codegen` and `xtask script-index` alike.
fn write_script_index(
    root: &Path,
    index: &BTreeMap<String, String>,
    check: bool,
    changed: &mut Vec<PathBuf>,
) -> anyhow::Result<()> {
    write_or_check(
        check,
        &root.join("data/script-index.json"),
        &serde_json::to_string_pretty(index)?,
        changed,
    )?;
    println!("script index: {} scripts", index.len());
    Ok(())
}

/// Refreshes `data/script-index.json` without running full `codegen`.
pub(crate) fn refresh_script_index(
    root: &Path,
    scripts_dir: &Path,
    check: bool,
) -> anyhow::Result<()> {
    let resolved = scripts_root(root, scripts_dir);
    anyhow::ensure!(
        resolved.is_dir(),
        "card-script reference not found at {}; pass `--scripts <cardsfolder>`",
        resolved.display()
    );
    let mut changed = Vec::new();
    write_script_index(root, &scripts::build_index(&resolved)?, check, &mut changed)?;
    if check {
        anyhow::ensure!(
            changed.is_empty(),
            "data/script-index.json is stale; run `cargo run -p xtask -- script-index --scripts {}`",
            scripts_dir.display()
        );
        println!("script-index check: up to date");
    }
    Ok(())
}

/// A card's file stem.
///
/// Multi-face cards are filed under their front face, the way `codegen` slugs
/// them: "Zof Consumption // Zof Bloodbog" is one file called
/// `zof_consumption`. Slugging the whole printed name instead produces a path
/// that does not exist, so the card is read as implemented and skipped.
/// Refuses every card file under `crates/cards/sets` that no card in the pool claims.
///
/// Such a file compiles, `cargo test` is green and nothing reads it, which is
/// exactly how an empty `lightning_bolt.rs` sat in the tree unnoticed. It is
/// asked twice: once before the first rename, on the slugs the pool's names
/// predict, so that a re-filing is atomic rather than half-applied over a
/// stray somebody could have deleted in a second; and once after the last
/// one, on the slugs the reader actually produced.
pub(crate) fn refuse_orphans<'a>(
    strays: impl Iterator<Item = &'a PathBuf>,
    cards_dir: &Path,
) -> anyhow::Result<()> {
    let strays: Vec<String> = strays.map(|p| relative(p, cards_dir)).collect();
    if strays.is_empty() {
        return Ok(());
    }
    anyhow::bail!(
        "{} card file(s) under cards/ that no card claims: {}",
        strays.len(),
        strays.join(", ")
    )
}

/// Refuses two pool lines that are the same card written two ways.
///
/// A card can be named by its front face (`Hengegate Pathway`) or the way
/// Scryfall and the ledger name it (`Hengegate Pathway // Mistgate Pathway`).
/// Both slug to one file, so both produce `pub mod hengegate_pathway;` and the
/// crate does not compile — and because `xtask` links `baylee-cards`, `codegen`
/// cannot then be run to repair what it just wrote. The two lines have to come
/// out of the group's `lib.rs` by hand first. So it is asked before stage 1 — ahead
/// of even the token ledger, which is written before the cards — for the same
/// reason the orphan check is asked before the first rename.
///
/// It is not hypothetical arithmetic: 300 ledger cards drawn at random into
/// the pool collided once, and `data/card-pool.txt` is meant to grow towards
/// the ledger's 33 694, where the same card being written both ways stops
/// being an accident.
pub(crate) fn refuse_twin_names(names: &[String]) -> anyhow::Result<()> {
    let mut by_slug: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for name in names {
        by_slug
            .entry(front_face_slug(name))
            .or_default()
            .push(name.as_str());
    }
    let twins: Vec<String> = by_slug
        .into_iter()
        .filter(|(_, ns)| ns.len() > 1)
        .map(|(slug, ns)| format!("{slug} ({})", ns.join(" | ")))
        .collect();
    if twins.is_empty() {
        return Ok(());
    }
    anyhow::bail!(
        "{} card(s) named more than once across the acceptance decks and \
         data/card-pool.txt: {}",
        twins.len(),
        twins.join(", ")
    )
}

pub(crate) fn front_face_slug(name: &str) -> String {
    baylee_cards_codegen::stubgen::slug(name.split(" // ").next().unwrap_or(name))
}

/// Every oracle id an engine source file under `dir` names, as a quoted
/// 36-character id (`card_index("…")` and the tables some tests keep).
fn oracle_ids_in(dir: &Path) -> anyhow::Result<BTreeSet<String>> {
    let mut ids = BTreeSet::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir)? {
            let path = entry?.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = fs::read_to_string(&path)?;
                ids.extend(quoted_ids(&text));
            }
        }
    }
    Ok(ids)
}

/// The quoted 36-character ids (`"8-4-4-4-12"` lowercase hex) in `text`.
fn quoted_ids(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split('"').skip(1).step_by(2).filter_map(|s| {
        let groups: Vec<&str> = s.split('-').collect();
        let shaped = groups.iter().map(|g| g.len()).eq([8, 4, 4, 4, 12])
            && groups.iter().all(|g| {
                g.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            });
        shaped.then(|| s.to_string())
    })
}

#[cfg(test)]
mod tested_tests {
    use super::quoted_ids;

    #[test]
    fn quoted_ids_finds_only_id_shaped_strings() {
        let text = r#"card_index("c97361b5-af16-4a7b-af85-a429dbaf4ad2") "x" "C97361B5-af16-4a7b-af85-a429dbaf4ad2" "c97361b5-af16-4a7b-af85-a429dbaf4ad""#;
        let ids: Vec<String> = quoted_ids(text).collect();
        assert_eq!(ids, ["c97361b5-af16-4a7b-af85-a429dbaf4ad2"]);
    }
}

#[cfg(test)]
mod unwritten_tests {
    use super::unwritten;
    use std::{collections::BTreeMap, path::PathBuf};

    /// A batch fetches by name only what has no card file yet, and a
    /// two-faced card's file is named after its front face.
    #[test]
    fn a_card_with_a_file_is_not_fetched_by_name() {
        let selection = ["Fire // Ice", "Sol Ring", "Wear // Tear"].map(str::to_owned);
        let files = BTreeMap::from(
            ["fire", "sol_ring"].map(|slug| (slug.to_owned(), PathBuf::from("card.rs"))),
        );
        assert_eq!(unwritten(&selection, &files), ["Wear // Tear"]);
    }
}

#[cfg(test)]
mod relocate_tests {
    use super::relocate_card;
    use std::fs;

    /// A card moved out of the last file of its set folder takes the
    /// folder with it; one moved out of a folder that still holds a card
    /// leaves the folder alone.
    #[test]
    fn a_move_that_empties_a_set_folder_removes_it() {
        let dir = tempfile::tempdir().unwrap();
        let cards = dir.path();
        let old = cards.join("2009/src/con");
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join("a.rs"), "a").unwrap();
        fs::write(old.join("b.rs"), "b").unwrap();
        let mut changed = Vec::new();
        for card in ["a", "b"] {
            let relative = format!("2009/src/con_/{card}.rs");
            relocate_card(
                old.join(format!("{card}.rs")),
                &cards.join(&relative),
                cards,
                &relative,
                false,
                &mut changed,
            )
            .unwrap();
            assert_eq!(old.exists(), card == "a", "after {card}");
        }
        assert_eq!(
            fs::read_to_string(cards.join("2009/src/con_/b.rs")).unwrap(),
            "b"
        );
    }
}

#[cfg(test)]
mod script_index_tests {
    use super::refresh_script_index;
    use std::fs;

    #[test]
    fn refresh_script_index_writes_and_checks_staleness() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let scripts = root.join("cardsfolder");
        fs::create_dir_all(scripts.join("a")).unwrap();
        fs::write(scripts.join("a/alpha.txt"), "Name:Alpha Card\n").unwrap();

        refresh_script_index(root, &scripts, false).unwrap();
        let snapshot: std::collections::BTreeMap<String, String> =
            serde_json::from_str(&fs::read_to_string(root.join("data/script-index.json")).unwrap())
                .unwrap();
        assert_eq!(
            snapshot.get("Alpha Card").map(String::as_str),
            Some("a/alpha.txt")
        );
        refresh_script_index(root, &scripts, true).unwrap();

        fs::write(scripts.join("a/beta.txt"), "Name:Beta Card\n").unwrap();
        assert!(refresh_script_index(root, &scripts, true).is_err());
    }
}
