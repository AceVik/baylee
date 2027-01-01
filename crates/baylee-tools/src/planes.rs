//! Turn the numbered encodes into a review table and a flat public directory.
//! Only a reviewed table, compiled into the publisher, can approve the bytes.
use anyhow::{Context, Result, ensure};
use baylee_avif::{Bounds, Frame, Hevc, Matrix, Player};
use baylee_media::{PLANE_ORIGIN, PLANE_PATH, Plane, Rendition, Scene, digest, hex};
use std::{
    collections::BTreeMap,
    fmt::Write,
    fs,
    io::Read,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(clap::Args)]
pub(super) struct Args {
    #[command(subcommand)]
    command: Operation,
}

#[derive(clap::Subcommand)]
enum Operation {
    /// Write planes.tsv, sizes.md and public/ in a new directory.
    Pack {
        worlds: PathBuf,
        encoded: PathBuf,
        output: PathBuf,
    },
    /// Compare a local directory with the checkout's approved plane files.
    Check { directory: PathBuf },
    /// Fetch and verify the approved files on the public play site.
    Online,
}

pub(super) fn run(root: &Path, args: Args) -> Result<()> {
    match args.command {
        Operation::Pack {
            worlds,
            encoded,
            output,
        } => pack(&worlds, &encoded, &output),
        Operation::Check { directory } => {
            let planes = approved(root)?;
            check(&planes, |name, length| local(&directory.join(name), length))
        }
        Operation::Online => {
            let planes = approved(root)?;
            check(&planes, online())
        }
    }
}

/// Reads one approved file from the public play site, following no redirect.
pub(super) fn online() -> impl Fn(&str, u32) -> Result<Vec<u8>> {
    let agent = ureq::Agent::config_builder()
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(30)))
        .build()
        .new_agent();
    move |name, length| {
        let mut response = agent
            .get(format!("{PLANE_ORIGIN}{PLANE_PATH}/{name}"))
            .call()?;
        ensure!(response.status() == 200, "expected HTTP 200");
        Ok(response
            .body_mut()
            .with_config()
            .limit(u64::from(length))
            .read_to_vec()?)
    }
}

fn approved(root: &Path) -> Result<Vec<Plane>> {
    let planes = Plane::parse(&fs::read_to_string(root.join("media/planes.tsv"))?)?;
    ensure!(
        planes == baylee_media::baseline().planes,
        "rebuild after changing the plane table"
    );
    pool(&planes)?;
    Ok(planes)
}

fn pool(planes: &[Plane]) -> Result<()> {
    let ledger = baylee_cards_index::ROWS
        .iter()
        .filter(|row| row.set == "ohop")
        .map(|row| (row.oracle_id, row.name))
        .collect::<BTreeMap<_, _>>();
    let supplied = planes
        .iter()
        .map(|p| (p.oracle.as_str(), p.name.as_str()))
        .collect::<BTreeMap<_, _>>();
    ensure!(
        supplied == ledger && supplied.len() == planes.len(),
        "expected each original plane exactly once"
    );
    Ok(())
}

pub(super) fn local(path: &Path, max: u32) -> Result<Vec<u8>> {
    let info = path
        .symlink_metadata()
        .with_context(|| path.display().to_string())?;
    ensure!(
        info.is_file() && (1..=u64::from(max)).contains(&info.len()),
        "invalid file {}",
        path.display()
    );
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(u64::from(max) + 1)
        .read_to_end(&mut bytes)?;
    ensure!(
        u64::try_from(bytes.len())? == info.len(),
        "file changed while reading"
    );
    Ok(bytes)
}

fn pack(worlds: &Path, encoded: &Path, output: &Path) -> Result<()> {
    let words = fs::read_to_string(worlds)?;
    let names = words
        .lines()
        .map(|row| row.split('\t').nth(1).context("missing world name"))
        .collect::<Result<Vec<_>>>()?;
    let public = output.join("public");
    fs::create_dir(output)?;
    fs::create_dir(&public)?;
    let mut rows = Vec::new();
    let mut sizes = String::from(
        "# Encoded bytes by world\n\n| World | Poster | AV1 | HEVC | Small poster | Small AV1 | Small HEVC |\n| --- | ---: | ---: | ---: | ---: | ---: | ---: |\n",
    );
    let mut totals = [0_u64; 6];
    for (i, name) in names.into_iter().enumerate() {
        let card = baylee_cards_index::row_by_name(name)
            .with_context(|| format!("unknown plane {name}"))?;
        let mut row = card.oracle_id.to_owned();
        let mut lengths = String::new();
        write!(sizes, "| {name} |")?;
        for ((slot, suffix), total) in Rendition::ALL
            .into_iter()
            .zip([
                "-still.avif",
                ".avif",
                ".mp4",
                "-mobile-still.avif",
                "-mobile.avif",
                "-mobile.mp4",
            ])
            .zip(&mut totals)
        {
            let bytes = local(&encoded.join(format!("{:02}{suffix}", i + 1)), slot.limit())?;
            let scene = Scene {
                length: u32::try_from(bytes.len())?,
                digest: digest(&bytes),
            };
            let target = public.join(slot.file_name(scene));
            ensure!(!target.exists(), "duplicate file for {name}");
            fs::write(target, bytes)?;
            write!(row, "\t{}", hex(&scene.digest))?;
            write!(lengths, "\t{}", scene.length)?;
            write!(sizes, " {} |", scene.length)?;
            *total += u64::from(scene.length);
        }
        sizes.push('\n');
        writeln!(row, "{lengths}\t{name}")?;
        rows.push(row);
    }
    sizes.push_str("| Total |");
    for total in totals {
        write!(sizes, " {total} |")?;
    }
    sizes.push('\n');
    rows.sort();
    let table = rows.concat();
    let planes = Plane::parse(&table)?;
    pool(&planes)?;
    check(&planes, |name, length| local(&public.join(name), length))?;
    fs::write(output.join("sizes.md"), sizes)?;
    fs::write(output.join("planes.tsv"), table)?;
    Ok(())
}

fn check(planes: &[Plane], mut read: impl FnMut(&str, u32) -> Result<Vec<u8>>) -> Result<()> {
    for plane in planes {
        let mut poster = None;
        for slot in Rendition::ALL {
            let file = plane.file(slot);
            let name = slot.file_name(file);
            let bytes = read(&name, file.length)
                .with_context(|| format!("{} {slot:?} {name}", plane.name))?;
            ensure!(file.matches(&bytes), "wrong length or digest for {name}");
            inspect(slot, bytes, &mut poster)
                .with_context(|| format!("{} {slot:?}", plane.name))?;
        }
    }
    println!(
        "Verified {} planes, {} files",
        planes.len(),
        planes.len() * 6
    );
    Ok(())
}

fn compare_poster(still: &Frame, first: &Frame) -> Result<()> {
    for frame in [still, first] {
        ensure!(
            frame.matrix == Matrix::Bt709 && !frame.full_range && frame.alpha.is_none(),
            "expected opaque, limited-range BT.709"
        );
    }
    for (a, b) in [
        (&still.y, &first.y),
        (&still.u, &first.u),
        (&still.v, &first.v),
    ] {
        let error: u64 = a
            .iter()
            .zip(b)
            .map(|(&x, &y)| u64::from(x.abs_diff(y)))
            .sum();
        ensure!(
            !a.is_empty() && a.len() == b.len() && error <= 5 * u64::try_from(a.len())?,
            "poster differs from the first frame"
        );
    }
    Ok(())
}

fn inspect(slot: Rendition, bytes: Vec<u8>, poster: &mut Option<Frame>) -> Result<()> {
    use Rendition::{Av1, Hevc as Hvc, Poster, SmallAv1, SmallHevc, SmallPoster};
    let (width, height) = slot.dimensions();
    let bounds = Bounds {
        max_bytes: usize::try_from(slot.limit())?,
        max_side: width,
        pixel_limit: width * height,
        max_samples: 144,
        max_duration_ms: 6_000,
        exact_side: None,
    };
    let track = match slot {
        Poster | SmallPoster => {
            *poster = Some(Player::poster(&bytes, &bounds, width, height)?);
            return Ok(());
        }
        Av1 | SmallAv1 => {
            let mut player = Player::open_owned(bytes, &bounds, 1)?;
            ensure!(player.sequence().alpha.is_none(), "unexpected transparency");
            let mut first = Frame::default();
            player.advance(&mut first)?;
            let still = poster.take().context("missing poster")?;
            ensure!(
                (first.width, first.height) == (width, height),
                "wrong first frame dimensions"
            );
            compare_poster(&still, &first)?;
            player.sequence().colour.clone()
        }
        Hvc | SmallHevc => Hevc::read(&bytes, &bounds)?.track,
    };
    ensure!(
        (track.width, track.height) == (width, height)
            && track.samples.len() == 144
            && track.total_ticks == 6 * track.timescale.get()
            && track
                .samples
                .iter()
                .all(|sample| sample.duration_ticks * 24 == track.timescale.get()),
        "expected a six-second, 24 fps loop"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_matching_luma_plane_alone_does_not_make_a_matching_poster() {
        let still = Frame {
            width: 2,
            height: 2,
            y: vec![80; 4],
            u: vec![100],
            v: vec![140],
            matrix: Matrix::Bt709,
            ..Frame::default()
        };
        let mut first = still.clone();
        compare_poster(&still, &first).unwrap();
        first.u[0] += 10;
        assert!(compare_poster(&still, &first).is_err());
        first = still.clone();
        first.matrix = Matrix::Bt601;
        assert!(compare_poster(&still, &first).is_err());
        first.matrix = Matrix::Bt709;
        first.full_range = true;
        assert!(compare_poster(&still, &first).is_err());
    }

    #[test]
    fn the_ledger_and_media_agree_on_ids_and_card_names() {
        let mut planes = baylee_media::baseline().planes.clone();
        pool(&planes).unwrap();
        planes[0].name.push('x');
        assert!(pool(&planes).is_err());
        planes.remove(0);
        assert!(pool(&planes).is_err());
    }

    #[test]
    fn a_bad_hash_is_stopped_before_the_parser() {
        let result = check(&baylee_media::baseline().planes, |_, _| Ok(vec![0]));
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("wrong length or digest")
        );
    }
}
