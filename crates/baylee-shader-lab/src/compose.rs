//! A shader as the renderer gets it: every import resolved by Bevy's own
//! `ShaderCache`, out of the `.wesl` files of a checkout. Bevy's modules are
//! stood in for (`stubs/`): the same fields under the same names, nothing of
//! the lighting nobody here uses.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, anyhow};
use bevy_asset::AssetId;
use bevy_shader::{Shader, ShaderCache, ShaderCacheSource, ShaderDefVal};

/// Where a shader is filed that its Rust embeds from another folder.
const ELSEWHERE: [(&str, &str); 1] = [(
    "art/baylee/ranks/finish.wgsl",
    "baylee_client_table/rank_art/finish.wesl",
)];

/// The crates whose sources hold our shaders. Named one by one, and not found
/// by a walk over `crates`, so that a change to one of them reaches this
/// crate's tests and a change to the engine does not (`cargo dev gate`).
const HOLD_SHADERS: [&str; 4] = [
    "crates/baylee-client/src",
    "crates/baylee-client-table/src",
    "crates/baylee-client-world/src",
    "crates/baylee-dice/src",
];

/// Something a material sets when it has a pipeline built.
#[derive(Clone, Copy, Debug)]
pub enum Set {
    /// `constants::NAME` in the shader.
    Number(&'static str, u32),
    /// `@if(NAME)` in the shader.
    Flag(&'static str),
}

/// All that a pipeline's material sets.
pub type Constants = [Set];

/// The shaders built as several pipelines, with what each is called in the
/// budget. One that is not here has a single pipeline and no constants.
const PIPELINES: [(&str, &str, &Constants); 9] = [
    (FELT, "", &[Set::Number("TABLE_THEME", 0)]),
    (FELT, "+advent", &[Set::Number("TABLE_THEME", 1)]),
    (FELT, "+ranked", &[Set::Number("TABLE_THEME", 2)]),
    (FELT, "+adventure", &[Set::Number("TABLE_THEME", 3)]),
    (FELT, "+plane", &[Set::Number("TABLE_THEME", 4)]),
    (SKY, "", &[]),
    (SKY, "+themed", &[Set::Flag("THEMED")]),
    (SKY, "+simple", &[Set::Flag("SIMPLE")]),
    (
        SKY,
        "+themed+simple",
        &[Set::Flag("THEMED"), Set::Flag("SIMPLE")],
    ),
];
const FELT: &str = "baylee_client_table/shaders/felt.wesl";
const SKY: &str = "baylee_client_table/shaders/sky.wesl";

/// The pipelines of the shader filed under `entry`: what tells each apart,
/// and its constants.
pub fn pipelines(entry: &str) -> Vec<(&'static str, &'static Constants)> {
    let own: Vec<_> = PIPELINES
        .iter()
        .filter(|(name, ..)| *name == entry)
        .map(|(_, mark, constants)| (*mark, *constants))
        .collect();
    if own.is_empty() { vec![("", &[])] } else { own }
}

/// Every shader of one checkout, by the path Bevy files it under
/// (`baylee_client_table/shaders/felt.wesl`).
pub struct Library {
    files: BTreeMap<String, String>,
    composed: RefCell<ShaderCache<String, ()>>,
}

/// The number a shader is filed under for Bevy.
fn id(number: usize) -> AssetId<Shader> {
    AssetId::Uuid {
        uuid: bevy_asset::uuid::Uuid::from_u128(number as u128 + 1),
    }
}

fn wesl_below(dir: &Path, found: &mut Vec<PathBuf>) -> Result<()> {
    let entries = std::fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))?;
    for entry in entries {
        let path = entry?.path();
        if path.is_dir() {
            wesl_below(&path, found)?;
        } else if path.extension().is_some_and(|kind| kind == "wesl") {
            found.push(path);
        }
    }
    Ok(())
}

impl Library {
    /// Reads the shaders of the checkout at `root`.
    ///
    /// # Errors
    /// If the checkout cannot be read.
    pub fn read(root: &Path) -> Result<Self> {
        let mut files = BTreeMap::new();
        let mut add = |name: String, path: &Path| -> Result<()> {
            let source = std::fs::read_to_string(path)
                .with_context(|| format!("reading {}", path.display()))?;
            files.insert(name, source);
            Ok(())
        };
        let slashes = |path: &Path| path.to_string_lossy().replace('\\', "/");
        for src in HOLD_SHADERS {
            let name = src
                .trim_start_matches("crates/")
                .trim_end_matches("/src")
                .replace('-', "_");
            let (src, mut found) = (root.join(src), Vec::new());
            wesl_below(&src, &mut found)?;
            for path in found {
                let below = slashes(path.strip_prefix(&src)?);
                add(format!("{name}/{below}"), &path)?;
            }
        }
        for (path, name) in ELSEWHERE {
            add(name.to_owned(), &root.join(path))?;
        }
        let stubs = Path::new(env!("CARGO_MANIFEST_DIR")).join("stubs");
        let mut found = Vec::new();
        wesl_below(&stubs, &mut found)?;
        for path in found {
            add(slashes(path.strip_prefix(&stubs)?), &path)?;
        }
        let mut cache = ShaderCache::<String, ()>::new((), |(), source, _| {
            let ShaderCacheSource::Wgsl(wgsl) = source else {
                unreachable!("a WESL shader composes to WGSL")
            };
            Ok(wgsl)
        });
        for (number, (name, source)) in files.iter().enumerate() {
            let shader = Shader::from_wesl(source.clone(), format!("embedded://{name}"));
            cache.set_shader(id(number), shader);
        }
        Ok(Self {
            files,
            composed: RefCell::new(cache),
        })
    }

    /// The shaders of ours a pipeline can end in, stand-ins left out.
    pub fn entries(&self) -> impl Iterator<Item = &str> {
        self.files
            .iter()
            .filter(|(name, source)| name.starts_with("baylee_") && source.contains("\n@fragment"))
            .map(|(name, _)| name.as_str())
    }

    /// The WGSL the renderer gets for the shader filed under `entry`, built
    /// with these constants.
    ///
    /// # Errors
    /// If there is no such shader or an import of it cannot be resolved.
    pub fn compose(&self, entry: &str, constants: &Constants) -> Result<String> {
        let number = self
            .files
            .keys()
            .position(|name| name == entry)
            .ok_or_else(|| anyhow!("no shader {entry}"))?;
        // The group a material's own bindings stand in, on the table and in
        // the interface alike as far as anything here can tell.
        let mut defs = vec![ShaderDefVal::UInt("MATERIAL_BIND_GROUP".into(), 3)];
        defs.extend(constants.iter().map(|set| match *set {
            Set::Number(name, value) => ShaderDefVal::UInt(name.into(), value),
            Set::Flag(name) => name.into(),
        }));
        let wgsl = self
            .composed
            .borrow_mut()
            .get(0, id(number), &defs)
            .map_err(|error| anyhow!("{entry}: {error}"))?;
        Ok(wgsl.as_ref().clone())
    }

    /// [`Self::compose`], parsed and validated without any capability a
    /// browser might lack.
    ///
    /// # Errors
    /// As [`Self::compose`], and if naga refuses the shader.
    pub fn module(&self, entry: &str, constants: &Constants) -> Result<(String, naga::Module)> {
        let wgsl = self.compose(entry, constants)?;
        let module = naga::front::wgsl::parse_str(&wgsl)
            .map_err(|error| anyhow!("{entry}: {}", error.emit_to_string(&wgsl)))?;
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .map_err(|error| anyhow!("{entry}: {}", error.emit_to_string(&wgsl)))?;
        Ok((wgsl, module))
    }
}
