//! The card catalog an exported model was trained on, bound to the one this
//! build compiles (`docs/trained-ai.md` §"Card catalog compatibility").
use crate::cardstructure::{Forest, compat, digest, refs::RuleRef};
use anyhow::Context as _;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// How the catalog a model was exported with must relate to the catalog
/// this build compiles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CatalogPolicy4 {
    /// The same catalog, digest for digest.
    #[default]
    Exact,
    /// This build may add cards and tokens. Every rule the model knows must
    /// be unchanged; references to added rules are left out, as a card's
    /// are when the encoder cannot see it.
    Superset,
    /// Indices stable, structures may drift: as [`Self::Superset`], and a
    /// card or token whose rules changed since the export is withdrawn. The
    /// export's rule table holds only the trees it was trained on, so a
    /// drifted card has no row for its current rules; all its references are
    /// left out as an added card's are, instead of reading the old tree. Its
    /// DSL summary is computed from its current rules at run time, as every
    /// card's is.
    Drift,
}

/// How a model's card catalog is read: the binding [`CatalogPolicy4`], and
/// what a measurement leaves out of the model's view of cards on purpose.
/// Live play and every collection read with the defaults.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CatalogRead4 {
    /// How the model's catalog must relate to this build's.
    pub policy: CatalogPolicy4,
    /// Leave out every identity reference (`i/<card>/<face>`, roles 2 and
    /// 4): the one root that names a card by its index instead of
    /// describing it (`eval4 --leave-out-identity`).
    pub leave_out_identity: bool,
    /// Accept an export whose rule table was ablated on purpose
    /// (`export_onnx4.py --blind-card-names`, `rule_table_ablation` in its
    /// metadata). Refused otherwise: such a table is not the model's.
    pub ablated_table: bool,
}

impl From<CatalogPolicy4> for CatalogRead4 {
    fn from(policy: CatalogPolicy4) -> Self {
        Self {
            policy,
            ..Self::default()
        }
    }
}

/// What a model's catalog was bound to, for run metadata.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct CatalogBinding4 {
    /// The policy it was bound under.
    pub policy: CatalogPolicy4,
    /// Digest of the model's own `card_structure.json`.
    pub model_structure_sha256: String,
    /// Digest of this build's compiled catalog.
    pub catalog_sha256: String,
    /// Whether the two are the same catalog.
    pub identical: bool,
    /// Rule roots only this build has.
    pub new_roots: usize,
    /// Rule operators only this build uses.
    pub new_tags: usize,
    /// Cards this build has and the export did not: indices appended since.
    pub appended_cards: usize,
    /// Registry tokens appended since the export.
    pub appended_tokens: usize,
    /// Rule roots the export knows whose tree changed or is gone.
    pub changed_roots: usize,
    /// Cards and tokens whose references are left out because their rules
    /// changed since the export ([`CatalogPolicy4::Drift`]).
    pub withdrawn: Vec<DriftedRule4>,
    /// Every identity reference is left out ([`CatalogRead4::leave_out_identity`]).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub identity_left_out: bool,
    /// The export's own `rule_table_ablation`: its rule table was encoded
    /// from an ablated catalog ([`CatalogRead4::ablated_table`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_table_ablation: Option<serde_json::Value>,
}

/// A card or token whose rules drifted since a model's export.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct DriftedRule4 {
    /// `card/N` (its `CardIndex`) or `token/N` (its registry slot).
    pub owner: String,
    /// Its name in this build.
    pub name: Option<String>,
}

impl DriftedRule4 {
    fn of(owner: String) -> Self {
        Self {
            name: compat::owner_name(&owner),
            owner,
        }
    }
}

/// A rule reference whose key neither the model nor the rules left out on
/// purpose hold: the encoder named a rule the model cannot represent. A typed
/// error so a caller can tell it from a broken run and recover (play the house
/// answer, count it) instead of ending the run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnrepresentedRule(pub String);

impl std::fmt::Display for UnrepresentedRule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "unrepresented rule: {}", self.0)
    }
}

impl std::error::Error for UnrepresentedRule {}

/// The model's rule roots as this build reads them.
#[derive(Debug)]
pub(super) struct RuleRoots {
    /// Every key the model reads, with its node in the model's own DAG.
    roots: BTreeMap<String, u32>,
    /// Keys whose references are left out: rules the model never saw, or
    /// rules withdrawn because they changed.
    unknown: BTreeSet<String>,
    pub(super) binding: CatalogBinding4,
}

impl RuleRoots {
    /// Leaves out every identity reference as an unknown rule's: a card's
    /// other references read as they did, and the run's count of left-out
    /// references grows by the identities it met.
    fn leave_out_identity(&mut self) {
        let identity: Vec<String> = self
            .roots
            .keys()
            .filter(|key| key.starts_with("i/"))
            .cloned()
            .collect();
        for key in identity {
            self.roots.remove(&key);
            self.unknown.insert(key);
        }
        self.binding.identity_left_out = true;
    }
}

/// Applies a measurement's ablations to bound roots. `table_ablation` is
/// the export's own `rule_table_ablation`, if its table was ablated.
///
/// # Errors
/// When the export's table was ablated and `read` does not accept that.
fn read_as(
    mut roots: RuleRoots,
    read: CatalogRead4,
    table_ablation: Option<serde_json::Value>,
) -> anyhow::Result<RuleRoots> {
    anyhow::ensure!(
        table_ablation.is_none() || read.ablated_table,
        "this export's rule table was ablated for a measurement (rule_table_ablation \
         {table_ablation:?}); only an evaluation may load it"
    );
    roots.binding.rule_table_ablation = table_ablation;
    if read.leave_out_identity {
        roots.leave_out_identity();
    }
    Ok(roots)
}

/// Reads a model's catalog, checks it against its metadata digest, binds
/// it to this build's catalog under `read.policy`, and applies `read`'s
/// ablations.
///
/// # Errors
/// When the manifest is not the model's, the catalogs do not relate as
/// the policy requires, or the export's table was ablated and `read` does
/// not accept that.
pub(super) fn load(
    path: &Path,
    expected: &str,
    read: CatalogRead4,
    table_ablation: Option<serde_json::Value>,
) -> anyhow::Result<RuleRoots> {
    let reading = || format!("reading the card structure {}", path.display());
    let bytes = std::fs::read(path).with_context(reading)?;
    let forest: Forest = serde_json::from_slice(&bytes).with_context(reading)?;
    anyhow::ensure!(
        forest.version == 1 && digest(&forest)? == expected,
        "card structure manifest mismatch"
    );
    // Rule edits must not silently reuse embeddings learned for previous rules.
    let current = crate::cardstructure::catalog(
        &baylee_cards::all()
            .map(|c| c.index.get())
            .collect::<Vec<_>>(),
    )?;
    read_as(
        bind(forest, &current, expected, read.policy)?,
        read,
        table_ablation,
    )
}

/// [`load`] past reading: `model` is the exported catalog, `current` this
/// build's.
pub(super) fn bind(
    model: Forest,
    current: &Forest,
    expected: &str,
    policy: CatalogPolicy4,
) -> anyhow::Result<RuleRoots> {
    let catalog_sha256 = digest(current)?;
    let mut binding = CatalogBinding4 {
        policy,
        model_structure_sha256: expected.to_owned(),
        identical: catalog_sha256 == expected,
        catalog_sha256,
        new_roots: 0,
        new_tags: 0,
        appended_cards: 0,
        appended_tokens: 0,
        changed_roots: 0,
        withdrawn: Vec::new(),
        identity_left_out: false,
        rule_table_ablation: None,
    };
    if binding.identical {
        return Ok(RuleRoots {
            roots: model.roots,
            unknown: BTreeSet::new(),
            binding,
        });
    }
    anyhow::ensure!(
        policy != CatalogPolicy4::Exact,
        "compiled card rules differ from exported model; export card_structure4, refresh_structure4.py, then export_onnx4.py \
         (or accept a superset catalog explicitly: docs/trained-ai.md §\"Card catalog compatibility\")"
    );
    anyhow::ensure!(
        compat::same_contract(&model, current),
        "the card structure contract differs; the catalogs cannot be compared"
    );
    let report = compat::superset(&model, current);
    binding.new_roots = report.new_roots.len();
    binding.new_tags = report.new_tags.len();
    binding.changed_roots = report.changed.len() + report.missing.len();
    let appended = compat::appended(&report, &model);
    binding.appended_cards = appended.iter().filter(|o| o.starts_with("card/")).count();
    binding.appended_tokens = appended.iter().filter(|o| o.starts_with("token/")).count();
    if policy == CatalogPolicy4::Superset {
        anyhow::ensure!(
            report.holds(),
            "{} rules the model knows changed and {} are gone (first: {:?}); \
             bind with drift (eval4 --catalog-drift) or re-export the model",
            report.changed.len(),
            report.missing.len(),
            report.changed.iter().chain(&report.missing).next()
        );
    }
    let owners = compat::withdrawn(&report, &model);
    let withdrawn: BTreeSet<&str> = owners.iter().map(String::as_str).collect();
    let mut roots = model.roots;
    let mut unknown: BTreeSet<String> = report.new_roots.into_iter().collect();
    roots.retain(|key, _| {
        let keep = !withdrawn.contains(compat::owner(key).as_str());
        if !keep {
            unknown.insert(key.clone());
        }
        keep
    });
    binding.withdrawn = owners.into_iter().map(DriftedRule4::of).collect();
    Ok(RuleRoots {
        roots,
        unknown,
        binding,
    })
}

/// Packs rule references into `[count, width, (node, role)]`, leaving out
/// references to rules the model does not know. Returns the width, the
/// values and how many references were left out.
///
/// # Errors
/// When a row would be truncated, a reference names a key neither catalog
/// has, or a role is invalid.
pub(super) fn pack(
    rows: &[Vec<RuleRef>],
    count: usize,
    roots: &RuleRoots,
) -> anyhow::Result<(usize, Vec<i64>, u64)> {
    anyhow::ensure!(
        rows.len() <= count,
        "rule reference rows would be truncated"
    );
    let mut left_out = 0_u64;
    let mut known: Vec<Vec<(u32, u8)>> = Vec::with_capacity(rows.len());
    for refs in rows {
        let mut row = Vec::with_capacity(refs.len());
        for r in refs {
            anyhow::ensure!((1..=7).contains(&r.role), "invalid rule relation");
            match roots.roots.get(&r.key) {
                Some(&node) => row.push((node, r.role)),
                None if roots.unknown.contains(&r.key) || crate::planar::plane_rule(&r.key) => {
                    left_out += 1;
                }
                None => return Err(UnrepresentedRule(r.key.clone()).into()),
            }
        }
        known.push(row);
    }
    let width = known.iter().map(Vec::len).max().unwrap_or(0).max(1);
    let mut values = vec![0; count * width * 2];
    for (i, refs) in known.iter().enumerate() {
        for (j, &(node, role)) in refs.iter().enumerate() {
            values[(i * width + j) * 2] = i64::from(node);
            values[(i * width + j) * 2 + 1] = i64::from(role);
        }
    }
    Ok((width, values, left_out))
}

#[cfg(test)]
mod tests;
