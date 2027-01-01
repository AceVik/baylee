//! Compare the chat stickers' files with the table that approves them.
//! Only that table, compiled into the publisher, can approve the bytes.
use crate::planes::{local, online};
use anyhow::{Context, Result, anyhow, ensure};
use baylee_media::{Sticker, baseline, digest, hex};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(clap::Args)]
pub(super) struct Args {
    #[command(subcommand)]
    command: Operation,
}

#[derive(clap::Subcommand)]
enum Operation {
    /// Compare a directory of `<sha256>.avif` with the approved stickers.
    Check { directory: PathBuf },
    /// Fetch and verify the approved stickers on the public play site.
    Online,
}

pub(super) fn run(root: &Path, args: Args) -> Result<()> {
    let rows = Sticker::parse(&fs::read_to_string(root.join("media/stickers.tsv"))?)?;
    ensure!(
        rows == baseline().stickers,
        "rebuild after changing the sticker table"
    );
    match args.command {
        Operation::Check { directory } => {
            check(&rows, |name, length| local(&directory.join(name), length))
        }
        Operation::Online => check(&rows, online()),
    }
}

/// The served bytes are the reviewed ones, in the form both decoders take.
fn check(rows: &[Sticker], read: impl Fn(&str, u32) -> Result<Vec<u8>>) -> Result<()> {
    for row in rows {
        let name = format!("{}.avif", hex(&row.file.digest));
        let what = || format!("sticker {} ({}), {name}", row.id, row.word);
        let bytes = read(&name, row.file.length).with_context(what)?;
        ensure!(
            bytes.len() == usize::try_from(row.file.length)? && digest(&bytes) == row.file.digest,
            "{} holds other bytes",
            what()
        );
        baylee_avif::sticker::check(&bytes, row.frames)
            .map_err(|e| anyhow!("{e:?}"))
            .with_context(what)?;
    }
    println!("{} stickers hold the approved bytes", rows.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_of_other_bytes_is_named_by_its_sticker() {
        let rows = &baseline().stickers;
        assert!(!rows.is_empty());
        let said = check(rows, |_, n| Ok(vec![7; usize::try_from(n)?]))
            .unwrap_err()
            .to_string();
        assert!(
            said.contains(&rows[0].word) && said.contains("other bytes"),
            "{said}"
        );
    }
}
