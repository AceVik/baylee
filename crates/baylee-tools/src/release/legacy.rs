//! Older x86 clients verify the signed archive's top folder against their
//! stamped target. Give them the canonical v2 binaries under their old name.
use super::{artifacts, policy};
use anyhow::{Context, Result, ensure};
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use std::{
    fs::{self, File},
    io::{BufReader, BufWriter, Write},
    path::Path,
};

pub(super) fn write(
    packages: &Path,
    out: &Path,
    version: &str,
    run: &str,
    identity: &policy::Identity,
) -> Result<()> {
    ensure!(!out.exists(), "compatibility output already exists");
    let staging = tempfile::tempdir_in(out.parent().context("missing output parent")?)?;
    for (target, extension) in policy::shipped() {
        if !target.starts_with("x86_64-") {
            continue;
        }
        let directory = package_dir(packages, target);
        artifacts::verify(&directory, version, target, run, identity)?;
        let source = format!("baylee-client-{version}-{target}");
        let legacy = format!("{source}-v2");
        let name = format!("{legacy}.{extension}");
        let path = staging.path().join(&name);
        let input = BufReader::new(File::open(directory.join(format!("{source}.{extension}")))?);
        let output = BufWriter::new(File::create(&path)?);
        match extension {
            "zip" => zip(input, output, &source, &legacy)?,
            "tar.gz" => tar(input, output, &source, &legacy)?,
            other => anyhow::bail!("unknown archive format {other}"),
        }
        fs::write(
            staging.path().join(format!("{name}.sha256")),
            artifacts::checksum(&artifacts::digest(&path)?, &name),
        )?;
    }
    fs::rename(staging.path(), out)?;
    Ok(())
}

/// Where `download-artifact` left one target's package: each artifact in a
/// folder of its name when the pattern matches several, but the only one it
/// matches straight into `packages` (0.3.1-beta.o1 shipped one x86-64 row,
/// run 46955961619). `artifacts::verify` then still demands exactly that
/// package's files.
fn package_dir(packages: &Path, target: &str) -> std::path::PathBuf {
    let nested = packages.join(format!("client-{target}"));
    if nested.is_dir() {
        nested
    } else {
        packages.to_path_buf()
    }
}

/// Change only the first component. Preserve ZIP's trailing directory slash.
fn renamed(name: &str, source: &str, legacy: &str) -> Result<String> {
    let suffix = name.strip_prefix(source).context("wrong archive root")?;
    ensure!(
        (suffix.is_empty() || suffix.starts_with('/'))
            && !suffix.contains('\\')
            && suffix.split('/').all(|part| part != ".." && part != "."),
        "unexpected archive path {name}"
    );
    Ok(format!("{legacy}{suffix}"))
}

fn zip(input: BufReader<File>, output: BufWriter<File>, source: &str, legacy: &str) -> Result<()> {
    let mut archive = zip::ZipArchive::new(input)?;
    let mut writer = zip::ZipWriter::new(output);
    for index in 0..archive.len() {
        let entry = archive.by_index(index)?;
        let name = renamed(entry.name()?.as_ref(), source, legacy)?;
        // Copies compressed bytes and external attributes, including Mach-O
        // executable modes and the signed bundle's relative assets symlink.
        writer.raw_copy_file_rename(entry, name)?;
    }
    writer.finish()?.flush()?;
    Ok(())
}

fn tar(input: BufReader<File>, output: BufWriter<File>, source: &str, legacy: &str) -> Result<()> {
    let mut archive = tar::Archive::new(GzDecoder::new(input));
    let mut writer = tar::Builder::new(GzEncoder::new(output, Compression::default()));
    for entry in archive.entries()? {
        let mut entry = entry?;
        let name = renamed(
            entry.path()?.to_str().context("non-UTF-8 path")?,
            source,
            legacy,
        )?;
        let mut header = entry.header().clone();
        if header.entry_type().is_hard_link() {
            let target = entry.link_name()?.context("missing hard link target")?;
            let target = renamed(target.to_str().context("non-UTF-8 link")?, source, legacy)?;
            writer.append_link(&mut header, name, target)?;
        } else {
            writer.append_data(&mut header, name, &mut entry)?;
        }
    }
    writer.into_inner()?.finish()?.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Read};

    #[test]
    fn both_archive_formats_keep_payloads_modes_and_the_signed_bundle_link() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let source = "baylee-client-0.2.6-x86_64";
        let legacy = format!("{source}-v2");
        let input = dir.path().join("source");
        let output = dir.path().join("legacy");
        let content = b"canonical binary";

        let mut writer = zip::ZipWriter::new(File::create(&input)?);
        let options = zip::write::SimpleFileOptions::default();
        writer.add_directory(format!("{source}/"), options)?;
        writer.start_file(
            format!("{source}/baylee-runtime"),
            options.unix_permissions(0o755),
        )?;
        writer.write_all(content)?;
        writer.add_symlink(format!("{source}/assets"), "../Resources/assets", options)?;
        writer.finish()?;
        zip(
            BufReader::new(File::open(&input)?),
            BufWriter::new(File::create(&output)?),
            source,
            &legacy,
        )?;
        let mut archive = zip::ZipArchive::new(File::open(&output)?)?;
        assert_eq!(archive.len(), 3);
        assert!(archive.by_name(&format!("{legacy}/"))?.is_dir());
        let mut runtime = archive.by_name(&format!("{legacy}/baylee-runtime"))?;
        assert_eq!(runtime.unix_mode().unwrap() & 0o777, 0o755);
        let mut bytes = Vec::new();
        runtime.read_to_end(&mut bytes)?;
        assert_eq!(&bytes, content);
        drop(runtime);
        let mut link = archive.by_name(&format!("{legacy}/assets"))?;
        assert!(link.is_symlink());
        let mut target = String::new();
        link.read_to_string(&mut target)?;
        assert_eq!(target, "../Resources/assets");
        drop(link);
        drop(archive);

        let mut writer =
            tar::Builder::new(GzEncoder::new(File::create(&input)?, Compression::fast()));
        let mut header = tar::Header::new_gnu();
        header.set_mode(0o755);
        header.set_size(content.len() as u64);
        writer.append_data(
            &mut header,
            format!("{source}/baylee-runtime"),
            Cursor::new(content),
        )?;
        writer.into_inner()?.finish()?;
        tar(
            BufReader::new(File::open(&input)?),
            BufWriter::new(File::create(&output)?),
            source,
            &legacy,
        )?;
        let mut archive = tar::Archive::new(GzDecoder::new(File::open(&output)?));
        let mut entries = archive.entries()?;
        let mut file = entries.next().unwrap()?;
        assert_eq!(
            file.path()?.as_ref(),
            Path::new(&legacy).join("baylee-runtime")
        );
        assert_eq!(file.header().mode()?, 0o755);
        bytes.clear();
        file.read_to_end(&mut bytes)?;
        assert_eq!(&bytes, content);
        assert!(entries.next().is_none());
        Ok(())
    }

    #[test]
    fn a_package_is_found_in_its_own_folder_or_alone_in_the_download() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let target = "x86_64-pc-windows-msvc";
        assert_eq!(package_dir(dir.path(), target), dir.path());
        let nested = dir.path().join(format!("client-{target}"));
        fs::create_dir(&nested)?;
        assert_eq!(package_dir(dir.path(), target), nested);
        Ok(())
    }

    #[test]
    fn mismatched_version_or_target_cannot_be_relabelled() {
        for path in ["other/runtime", "source-v3/runtime", "source/../runtime"] {
            assert!(renamed(path, "source", "source-v2").is_err());
        }
    }
}
