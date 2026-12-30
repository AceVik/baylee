//! `shader-lab time` and `draw`: what needs a graphics card.

// Pixels and samples, counted.
#![allow(clippy::cast_precision_loss)]

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context as _, Result};
use baylee_shader_lab::bench::{Card, Reading, Stand, View};
use baylee_shader_lab::compare::{apart, page, sheet};
use baylee_shader_lab::compose::Library;
use baylee_shader_lab::dice::{gallery, lying};
use baylee_shader_lab::poster::{self, Pair};
use baylee_shader_lab::scenes::{self, Scene, Values};
use image::RgbaImage;

use super::Asked;

impl Asked {
    /// A name holds a part; `=name` is the whole of it.
    fn wanted(&self) -> Vec<Scene> {
        let is_meant = |scene: &Scene, part: &String| match part.strip_prefix('=') {
            Some(name) => name == scene.name,
            None => scene.name.contains(part.as_str()),
        };
        let mut all = scenes::all();
        all.retain(|scene| {
            self.scenes.is_empty() || self.scenes.iter().any(|part| is_meant(scene, part))
        });
        for scene in &mut all {
            for (name, numbers) in &self.with {
                scene.values.retain(|(own, _)| own != name);
                scene.values.push((name, Values::F(numbers.clone())));
            }
        }
        all
    }

    fn view(&self) -> View {
        View {
            screen: self.screen,
            time: self.time,
        }
    }
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values.get(values.len() / 2).copied().unwrap_or_default()
}

/// What the card says of itself while it works.
fn clock() -> String {
    Command::new("nvidia-smi")
        .args([
            "--query-gpu=clocks.gr,pstate",
            "--format=csv,noheader,nounits",
        ])
        .output()
        .ok()
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .map_or_default(|text| text.trim().to_owned())
}

pub fn time(asked: &Asked) -> Result<()> {
    let card = Card::open(&asked.card)?;
    println!("{}", card.name);
    println!(
        "{:<20} {:<10} {:>9} {:>9} {:>8} {:>8} {:>8} {:>8}  clock",
        "scene", "tree", "ms", "ns/pixel", "spread", "load ms", "against", "frame ms"
    );
    let libraries = asked.libraries()?;
    for scene in asked.wanted() {
        if let Err(error) = time_one(asked, &card, &libraries, &scene) {
            println!("{:<20} {error:#}", scene.name);
        }
    }
    Ok(())
}

fn time_one(
    asked: &Asked,
    card: &Card,
    libraries: &[(String, PathBuf, Library)],
    scene: &Scene,
) -> Result<()> {
    let mut stands: Vec<Stand> = Vec::new();
    for (name, root, library) in libraries {
        let (wgsl, module) = library.module(scene.shader, &scene.constants)?;
        let stand = card
            .stand(root, scene, &wgsl, &module, asked.view(), false)
            .with_context(|| format!("{} in {name}", scene.name))?;
        stands.push(stand);
    }
    let all: Vec<&Stand> = stands.iter().collect();
    let readings = card.time(&all, asked.view().size(scene), asked.rounds, 6.0)?;
    let clock = clock();
    let middle = |of: &[Reading], what: fn(&Reading) -> f64| median(of.iter().map(what).collect());
    let first = middle(&readings[0], |r| r.scene);
    for ((name, ..), (stand, readings)) in libraries.iter().zip(stands.iter().zip(&readings)) {
        let ms = middle(readings, |r| r.scene);
        let mut sorted: Vec<f64> = readings.iter().map(|r| r.scene).collect();
        sorted.sort_by(f64::total_cmp);
        let quarter = sorted.len() / 4;
        let spread = (sorted[sorted.len() - 1 - quarter] - sorted[quarter]) / ms;
        println!(
            "{:<20} {:<10} {:>9.4} {:>9.3} {:>7.1}% {:>8.3} {:>+7.1}% {:>8.4}  {clock}",
            scene.name,
            name,
            ms,
            ms * 1e6 / stand.pixels,
            spread * 100.0,
            middle(readings, |r| r.load),
            (ms / first - 1.0) * 100.0,
            ms * scene.at_once,
        );
    }
    Ok(())
}

/// Drawn pictures side by side for people, with the client's own letters.
pub fn lay_out(asked: &Asked) -> Result<()> {
    let out = asked.out.as_ref().context("--out FILE")?;
    let pairs: Vec<Pair> = asked
        .pairs
        .iter()
        .map(|[words, old, new]| Pair {
            words: words.clone(),
            old: old.into(),
            new: new.into(),
        })
        .collect();
    let font = Path::new("crates/baylee-client/assets/fonts/AlegreyaSans-Medium.ttf");
    let sheet = poster::sheet(font, &asked.title, &pairs)?;
    image::DynamicImage::from(sheet).to_rgb8().save(out)?;
    println!("wrote {}", out.display());
    Ok(())
}

pub fn draw(asked: &Asked) -> Result<()> {
    let out = asked.out.as_ref().context("--out FOLDER")?;
    std::fs::create_dir_all(out)?;
    let card = Card::open(&asked.card)?;
    println!("{}", card.name);
    println!(
        "{:<20} {:<10} {:>8} {:>8} {:>8} {:>5} {:>7}",
        "scene", "tree", "rmse", ">2", ">8", "most", "empty"
    );
    let libraries = asked.libraries()?;
    let mut drawn = Vec::new();
    for scene in asked.wanted() {
        match draw_one(asked, &card, &libraries, &scene, out) {
            Ok(picture) => drawn.push(picture),
            Err(error) => println!("{:<20} {error:#}", scene.name),
        }
    }
    page(&drawn).save(out.join("all.png"))?;
    Ok(())
}

/// The gallery of dice on the duel's felt, at a desktop's size and at a
/// phone's, one picture each for every tree.
pub fn dice(asked: &Asked) -> Result<()> {
    let out = asked.out.as_ref().context("--out FOLDER")?;
    std::fs::create_dir_all(out)?;
    let card = Card::open(&asked.card)?;
    println!("{}", card.name);
    let view = View {
        screen: [3840, 2160],
        time: asked.time,
    };
    for (name, root, library) in asked.libraries()? {
        for (scale, radius) in [("large", 70.0), ("phone", 19.0)] {
            let (dice, size) = gallery(radius);
            let felt = scenes::all()
                .into_iter()
                .find(|scene| scene.name.starts_with("felt"))
                .map(|felt| Scene {
                    size,
                    fills: false,
                    ..felt
                });
            let scenes: Vec<Scene> = felt
                .into_iter()
                .chain(dice.iter().flat_map(|die| lying(die, size)))
                .collect();
            let mut composed = HashMap::new();
            let mut stands = Vec::new();
            for scene in &scenes {
                if !composed.contains_key(scene.shader) {
                    composed.insert(
                        scene.shader,
                        library.module(scene.shader, &scene.constants)?,
                    );
                }
                let (wgsl, module) = &composed[scene.shader];
                stands.push(card.stand(&root, scene, wgsl, module, view, false)?);
            }
            let picture = card.layers(
                &stands.iter().collect::<Vec<_>>(),
                size,
                [0.012, 0.016, 0.022, 1.0],
            )?;
            picture.save(out.join(format!("dice-{scale}-{name}.png")))?;
            println!("dice-{scale}-{name}.png {}x{}", size[0], size[1]);
        }
    }
    Ok(())
}

fn draw_one(
    asked: &Asked,
    card: &Card,
    libraries: &[(String, PathBuf, Library)],
    scene: &Scene,
    out: &Path,
) -> Result<RgbaImage> {
    let size = asked.view().size(scene);
    let mut last = None;
    let mut first = match &asked.against {
        Some(folder) => {
            let path = folder.join(format!("{}-now.png", scene.name));
            let before = image::open(&path).with_context(|| format!("{}", path.display()))?;
            Some(before.to_rgba8())
        }
        None => None,
    };
    {
        for (name, root, library) in libraries {
            let (wgsl, module) = library.module(scene.shader, &scene.constants)?;
            let stand = |see_through| {
                card.stand(root, scene, &wgsl, &module, asked.view(), see_through)
                    .with_context(|| format!("{} in {name}", scene.name))
            };
            let picture = card.picture(&stand(false)?, size, [0.05, 0.07, 0.09, 1.0])?;
            let bare = card.picture(&stand(true)?, size, [0.0; 4])?;
            let empty = bare.pixels().filter(|p| p.0 == [0; 4]).count() as f64
                / f64::from(size[0] * size[1]);
            picture.save(out.join(format!("{}-{name}.png", scene.name)))?;
            let off = match &first {
                None => String::new(),
                Some(before) => {
                    let off = apart(before, &picture);
                    sheet(before, &picture)
                        .save(out.join(format!("{}-{name}-pair.png", scene.name)))?;
                    format!(
                        "{:>8.3} {:>7.2}% {:>7.2}% {:>5}",
                        off.rmse,
                        off.over_two * 100.0,
                        off.over_eight * 100.0,
                        off.most
                    )
                }
            };
            println!(
                "{:<20} {:<10} {off:>32} {:>6.1}%",
                scene.name,
                name,
                empty * 100.0
            );
            last = Some(picture.clone());
            first.get_or_insert(picture);
        }
    }
    last.context("no tree")
}
