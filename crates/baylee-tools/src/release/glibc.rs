//! The newest glibc a Linux program asks for, read from its ELF version
//! needs (`.gnu.version_r`); bounds-checked, never executes the file.
//!
//! A Linux package runs on every system whose glibc is at least the newest
//! symbol version its programs were linked against, and that is set by the
//! machine that built them, not by any flag: GitHub's `ubuntu-22.04` rows give
//! 2.35, a runner on Ubuntu 26.04 would give 2.43 and lock out every player on
//! an older system without a word. `release glibc-floor` holds a row to the
//! floor it promises (docs/releasing.md §"The Linux and Windows runners").
use anyhow::{Context, Result, bail, ensure};
use std::{fs, path::PathBuf};

/// `SHT_GNU_verneed`: the section listing the versions a file needs.
const SHT_GNU_VERNEED: u32 = 0x6fff_fffe;

struct Bytes<'a>(&'a [u8]);
impl<'a> Bytes<'a> {
    fn at(&self, offset: usize, size: usize) -> Result<&'a [u8]> {
        let end = offset.checked_add(size).context("ELF offset overflow")?;
        self.0.get(offset..end).context("truncated ELF file")
    }
    fn u16(&self, offset: usize) -> Result<u16> {
        Ok(u16::from_le_bytes(self.at(offset, 2)?.try_into()?))
    }
    fn u32(&self, offset: usize) -> Result<u32> {
        Ok(u32::from_le_bytes(self.at(offset, 4)?.try_into()?))
    }
    fn offset(&self, offset: usize) -> Result<usize> {
        Ok(usize::try_from(u64::from_le_bytes(
            self.at(offset, 8)?.try_into()?,
        ))?)
    }
    fn name(&self, offset: usize) -> Result<&'a str> {
        let rest = self.0.get(offset..).context("ELF name outside the file")?;
        let end = rest
            .iter()
            .position(|&b| b == 0)
            .context("unterminated ELF name")?;
        Ok(std::str::from_utf8(&rest[..end])?)
    }
}

/// A glibc symbol version (`GLIBC_2.2.5` is `[2, 2, 5]`), compared part by part.
pub(super) type Version = Vec<u32>;

/// Reads `2.35` or `GLIBC_2.35`.
pub(super) fn parse(text: &str) -> Result<Version> {
    text.trim_start_matches("GLIBC_")
        .split('.')
        .map(|part| {
            part.parse()
                .with_context(|| format!("not a glibc version: {text}"))
        })
        .collect()
}

/// Every version name an ELF64 little-endian file needs, from any library.
pub(super) fn needed(data: &[u8]) -> Result<Vec<String>> {
    let elf = Bytes(data);
    ensure!(elf.at(0, 4)? == b"\x7fELF", "not an ELF file");
    ensure!(
        elf.at(4, 2)? == [2, 1],
        "not a 64-bit little-endian ELF file"
    );
    let (table, size, count) = (
        elf.offset(0x28)?,
        usize::from(elf.u16(0x3a)?),
        usize::from(elf.u16(0x3c)?),
    );
    ensure!(size >= 0x40, "ELF section headers too small");
    let header = |index: usize| -> Result<usize> {
        index
            .checked_mul(size)
            .and_then(|at| at.checked_add(table))
            .context("ELF section header overflow")
    };
    let mut names = Vec::new();
    for index in 0..count {
        let at = header(index)?;
        if elf.u32(at + 4)? != SHT_GNU_VERNEED {
            continue;
        }
        let strings = elf.offset(header(usize::try_from(elf.u32(at + 0x28)?)?)? + 0x18)?;
        let mut need = elf.offset(at + 0x18)?;
        // `sh_info` is how many entries there are; each links to the next.
        for _ in 0..elf.u32(at + 0x2c)? {
            let mut aux = need
                .checked_add(usize::try_from(elf.u32(need + 8)?)?)
                .context("ELF version offset overflow")?;
            for _ in 0..elf.u16(need + 2)? {
                let name = strings
                    .checked_add(usize::try_from(elf.u32(aux + 8)?)?)
                    .context("ELF name offset overflow")?;
                names.push(elf.name(name)?.to_owned());
                aux = aux
                    .checked_add(usize::try_from(elf.u32(aux + 12)?)?)
                    .context("ELF version offset overflow")?;
            }
            need = need
                .checked_add(usize::try_from(elf.u32(need + 12)?)?)
                .context("ELF version offset overflow")?;
        }
    }
    Ok(names)
}

/// The newest `GLIBC_*` version among `names`, if any.
pub(super) fn newest(names: &[String]) -> Option<Version> {
    let mut newest = None;
    for name in names.iter().filter(|n| n.starts_with("GLIBC_")) {
        let Ok(version) = parse(name) else {
            // `GLIBC_PRIVATE` and the like name no release.
            continue;
        };
        if newest.as_ref().is_none_or(|n| version > *n) {
            newest = Some(version);
        }
    }
    newest
}

/// `release glibc-floor MAX FILE...`: each file's newest glibc, and an error
/// for any that needs a newer one than `max`.
pub(super) fn floor(max: &str, files: &[PathBuf]) -> Result<()> {
    let max = parse(max)?;
    let mut over = Vec::new();
    for file in files {
        let data = fs::read(file).with_context(|| format!("reading {}", file.display()))?;
        let newest = newest(&needed(&data).with_context(|| file.display().to_string())?);
        let shown = newest.as_ref().map_or_else(
            || "no glibc version".to_owned(),
            |v| format!("GLIBC_{}", join(v)),
        );
        println!("{}: {shown}", file.display());
        if newest.is_some_and(|v| v > max) {
            over.push(file.display().to_string());
        }
    }
    if !over.is_empty() {
        bail!(
            "{} need a glibc newer than {}: {}",
            over.len(),
            join(&max),
            over.join(", ")
        );
    }
    Ok(())
}

fn join(version: &[u32]) -> String {
    version
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(".")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal ELF64 file: a header, a string table, one version-needs
    /// section for `libc.so.6` with `names`, and the two section headers.
    fn elf(names: &[&str]) -> Vec<u8> {
        let mut strings = b"\0libc.so.6\0".to_vec();
        let mut offsets = Vec::new();
        for name in names {
            offsets.push(u32::try_from(strings.len()).unwrap());
            strings.extend_from_slice(name.as_bytes());
            strings.push(0);
        }
        let mut need = Vec::new();
        let count = u16::try_from(names.len()).unwrap();
        need.extend_from_slice(&1u16.to_le_bytes()); // vn_version
        need.extend_from_slice(&count.to_le_bytes()); // vn_cnt
        need.extend_from_slice(&1u32.to_le_bytes()); // vn_file: "libc.so.6"
        need.extend_from_slice(&16u32.to_le_bytes()); // vn_aux
        need.extend_from_slice(&0u32.to_le_bytes()); // vn_next
        for (i, offset) in offsets.iter().enumerate() {
            need.extend_from_slice(&0u32.to_le_bytes()); // vna_hash
            need.extend_from_slice(&0u16.to_le_bytes()); // vna_flags
            need.extend_from_slice(&2u16.to_le_bytes()); // vna_other
            need.extend_from_slice(&offset.to_le_bytes()); // vna_name
            let next: u32 = if i + 1 == offsets.len() { 0 } else { 16 };
            need.extend_from_slice(&next.to_le_bytes()); // vna_next
        }
        let strings_at = 0x40usize;
        let need_at = strings_at + strings.len();
        let table = need_at + need.len();
        let mut out = vec![0u8; 0x40];
        out[..4].copy_from_slice(b"\x7fELF");
        out[4] = 2;
        out[5] = 1;
        out[0x28..0x30].copy_from_slice(&(table as u64).to_le_bytes());
        out[0x3a..0x3c].copy_from_slice(&0x40u16.to_le_bytes());
        out[0x3c..0x3e].copy_from_slice(&2u16.to_le_bytes());
        out.extend_from_slice(&strings);
        out.extend_from_slice(&need);
        let section = |kind: u32, at: usize, size: usize, link: u32, info: u32| {
            let mut s = vec![0u8; 0x40];
            s[4..8].copy_from_slice(&kind.to_le_bytes());
            s[0x18..0x20].copy_from_slice(&(at as u64).to_le_bytes());
            s[0x20..0x28].copy_from_slice(&(size as u64).to_le_bytes());
            s[0x28..0x2c].copy_from_slice(&link.to_le_bytes());
            s[0x2c..0x30].copy_from_slice(&info.to_le_bytes());
            s
        };
        out.extend(section(3, strings_at, strings.len(), 0, 0));
        out.extend(section(SHT_GNU_VERNEED, need_at, need.len(), 0, 1));
        out
    }

    #[test]
    fn the_newest_glibc_a_program_needs_is_read_from_its_version_needs() {
        let names = needed(&elf(&[
            "GLIBC_2.2.5",
            "GLIBC_2.34",
            "GLIBC_PRIVATE",
            "GLIBC_2.17",
        ]))
        .unwrap();
        assert_eq!(names.len(), 4);
        assert_eq!(newest(&names), Some(vec![2, 34]));
        assert!(vec![2, 34] <= parse("2.35").unwrap());
        assert!(parse("GLIBC_2.43").unwrap() > parse("2.35").unwrap());
        assert!(
            parse("2.4").unwrap() < parse("2.35").unwrap(),
            "compared as numbers"
        );
    }

    #[test]
    fn a_program_over_the_floor_is_refused_and_one_at_it_passes() {
        let dir = tempfile::tempdir().unwrap();
        let (at, over) = (dir.path().join("at"), dir.path().join("over"));
        fs::write(&at, elf(&["GLIBC_2.35", "GLIBC_2.2.5"])).unwrap();
        fs::write(&over, elf(&["GLIBC_2.43"])).unwrap();
        floor("2.35", std::slice::from_ref(&at)).unwrap();
        let refused = floor("2.35", &[at, over]).unwrap_err().to_string();
        assert!(refused.contains("newer than 2.35"), "{refused}");
        assert!(
            refused.contains("over") && !refused.contains("/at,"),
            "{refused}"
        );
    }

    #[test]
    fn a_file_that_is_no_elf_or_is_cut_short_is_an_error() {
        assert!(needed(b"MZ not an elf").is_err());
        let mut cut = elf(&["GLIBC_2.35"]);
        cut.truncate(cut.len() / 2);
        assert!(needed(&cut).is_err());
    }
}
