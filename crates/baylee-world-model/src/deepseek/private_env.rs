//! An explicitly selected, single-purpose credential file. Never source
//! shell syntax, search parent directories or modify the process environment.
use super::Key;
use std::path::Path;

#[cfg(unix)]
pub(super) fn load(path: &Path) -> Result<Key, &'static str> {
    use rustix::fs::{Mode, OFlags, open};
    use std::{fs::File, io::Read, os::unix::fs::MetadataExt};
    use zeroize::Zeroizing;
    const FAILED: &str =
        "Cannot read private Adventure env file (absolute path, owner only, mode 0600)";
    if !path.is_absolute() {
        return Err(FAILED);
    }
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let file = File::from(open(path, flags, Mode::empty()).map_err(|_| FAILED)?);
    let meta = file.metadata().map_err(|_| FAILED)?;
    if !meta.is_file()
        || meta.uid() != rustix::process::geteuid().as_raw()
        || meta.mode() & 0o077 != 0
        || meta.nlink() != 1
    {
        return Err(FAILED);
    }
    let mut bytes = Zeroizing::new(Vec::with_capacity(4097));
    file.take(4097)
        .read_to_end(&mut bytes)
        .map_err(|_| FAILED)?;
    parse(&bytes)
}

#[cfg(not(unix))]
pub(super) fn load(_: &Path) -> Result<Key, &'static str> {
    Err("Adventure env files require Unix owner permissions")
}

#[cfg(any(test, unix))]
fn parse(bytes: &[u8]) -> Result<Key, &'static str> {
    const BAD: &str =
        "Expected a single BAYLEE_ADVENTURE_DEEPSEEK_KEY in the private Adventure env file";
    if bytes.len() > 4096 {
        return Err(BAD);
    }
    let text = std::str::from_utf8(bytes).map_err(|_| BAD)?;
    let mut lines = text
        .trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.starts_with('#'));
    let (name, value) = lines
        .next()
        .and_then(|line| line.split_once('='))
        .ok_or(BAD)?;
    if name.trim() != crate::DEEPSEEK_KEY_ENV || lines.next().is_some() {
        return Err(BAD);
    }
    Key::new(value.trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_bounded_assignment_is_data_only() {
        let line = format!("{}={}", crate::DEEPSEEK_KEY_ENV, "x".repeat(32));
        assert!(parse(format!("# local\r\n\r\n{line}\r\n").as_bytes()).is_ok());
        for input in [
            String::new(),
            format!("export {line}"),
            format!("{line}\n{line}"),
            format!("{line}\nEXTRA=1"),
            format!("{line}$(echo)"),
            format!("{line}#secret"),
            format!("#{}\n{line}", " ".repeat(4096)),
        ] {
            assert!(parse(input.as_bytes()).is_err());
        }
        assert!(parse(&[0xff]).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn rejects_relative_paths_and_public_files_before_parsing() {
        assert!(load(Path::new("Adventure.env")).is_err());
        assert!(load(Path::new("/dev/null")).is_err());
        assert!(load(Path::new("/")).is_err());
    }
}
