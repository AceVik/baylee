//! The drawn pictures of the documentation: one source per layout with
//! `@name@` for each colour, and a dark and a light SVG stamped from it
//! (`docs/dev/style.md` §"Diagrams").

use anyhow::{Context, Result, bail, ensure};
use std::{collections::BTreeMap, fs, path::Path};

/// Where the sources, the palettes and the pictures lie.
const FOLDER: &str = "docs/images/diagrams";
/// What a source's name ends with.
const SOURCE: &str = ".svg.in";

#[derive(clap::Args)]
pub struct Args {
    /// Write nothing; fail when a picture is not what its source gives.
    #[arg(long)]
    check: bool,
}

/// The colours of each variant, by name.
type Palettes = BTreeMap<String, BTreeMap<String, String>>;

/// Stamps every picture, or with `--check` only compares.
///
/// # Errors
/// A source or the palettes do not read, or `--check` found a difference.
pub fn run(root: &Path, args: &Args) -> Result<()> {
    let folder = root.join(FOLDER);
    let pictures = stamped(&folder)?;
    let mut stale = left_over(&folder, &pictures)?;
    for (name, picture) in &pictures {
        let path = folder.join(name);
        if fs::read_to_string(&path).is_ok_and(|now| now == *picture) {
            continue;
        }
        if args.check {
            stale.push(name.clone());
        } else {
            super::write_file(&path, picture.as_bytes())?;
            println!("{FOLDER}/{name}");
        }
    }
    ensure!(
        stale.is_empty(),
        "not what their sources give: {}; run `cargo tools art diagrams`, and delete a picture without a source",
        stale.join(", ")
    );
    Ok(())
}

/// Every picture the sources give, by file name.
fn stamped(folder: &Path) -> Result<BTreeMap<String, String>> {
    let palettes: Palettes = toml::from_str(
        &fs::read_to_string(folder.join("palette.toml")).context("the palettes")?,
    )?;
    let mut pictures = BTreeMap::new();
    for name in names(folder)? {
        let Some(stem) = name.strip_suffix(SOURCE) else {
            continue;
        };
        let source = fs::read_to_string(folder.join(&name)).with_context(|| name.clone())?;
        for (variant, colours) in &palettes {
            let picture = paint(&source, colours).with_context(|| format!("{name}, {variant}"))?;
            pictures.insert(format!("{stem}.{variant}.svg"), picture);
        }
    }
    Ok(pictures)
}

/// Pictures in the folder that no source gives any more.
fn left_over(folder: &Path, pictures: &BTreeMap<String, String>) -> Result<Vec<String>> {
    let is_picture = |name: &String| Path::new(name).extension().is_some_and(|e| e == "svg");
    Ok(names(folder)?
        .into_iter()
        .filter(|name| is_picture(name) && !pictures.contains_key(name))
        .collect())
}

fn names(folder: &Path) -> Result<Vec<String>> {
    fs::read_dir(folder)
        .with_context(|| folder.display().to_string())?
        .map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()))
        .collect()
}

/// Puts the colours into a source. Between two `@` stands a colour's name and
/// nothing else, so a misspelt one is an error and never a black shape.
fn paint(source: &str, colours: &BTreeMap<String, String>) -> Result<String> {
    let mut parts = source.split('@');
    let mut picture = parts.next().unwrap_or_default().to_owned();
    while let Some(name) = parts.next() {
        let Some(after) = parts.next() else {
            bail!("an @ that closes nothing");
        };
        let Some(colour) = colours.get(name) else {
            bail!("no colour is called {name:?}");
        };
        picture.push_str(colour);
        picture.push_str(after);
    }
    Ok(picture)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn colours() -> BTreeMap<String, String> {
        [("ink", "#111111"), ("bg", "#eeeeee")]
            .map(|(name, colour)| (name.to_owned(), colour.to_owned()))
            .into()
    }

    #[test]
    fn every_name_becomes_its_colour() {
        let picture = paint(r#"<a fill="@ink@"/><b fill="@bg@"/>"#, &colours());
        assert_eq!(
            picture.expect("both names are known"),
            r##"<a fill="#111111"/><b fill="#eeeeee"/>"##
        );
    }

    #[test]
    fn a_misspelt_colour_and_a_lone_mark_are_errors() {
        assert!(paint(r#"<a fill="@inc@"/>"#, &colours()).is_err());
        assert!(paint(r#"<a fill="@ink"/>"#, &colours()).is_err());
    }

    /// A picture changed by hand, a source changed without stamping, and a
    /// picture whose source is gone all fail here.
    #[test]
    fn the_committed_pictures_are_what_their_sources_give() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        run(&root, &Args { check: true }).expect("every picture is current");
        let pictures = stamped(&root.join(FOLDER)).expect("the sources read");
        assert!(pictures.len() >= 4, "found only {pictures:?}");
    }
}
