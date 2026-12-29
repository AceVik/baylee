//! Maintainer tool for G3 inference packages. Only an explicit `download`
//! accesses the network. The operator supplies both the URL and an independent
//! trusted manifest pin. Nothing here loads a graph or runs a downloaded file.
#![deny(unsafe_code)]

use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::path::Path;
use std::time::Duration;

use anyhow::{Context as _, Result, bail, ensure};
use baylee_ai_pack::{MAX_PACK_BYTES, PackSummary, pack, unpack, verify};
use ureq::http::{HeaderMap, Uri};

const USAGE: &str = "g3_pack pack SOURCE FILE
g3_pack verify FILE HASH
g3_pack install FILE HASH DEST
g3_pack download HTTPS_URL HASH DEST

Supply the lowercase SHA-256 of the manifest from an independent trusted source.
Choose a new DEST under a trusted local directory. Only download uses HTTPS.";

fn pin(hash: &OsStr) -> Result<&str> {
    hash.to_str()
        .filter(|s| s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
        .context("expected a trusted lowercase manifest SHA-256")
}

fn local(path: &Path) -> Result<File> {
    ensure!(
        fs::symlink_metadata(path)?.is_file(),
        "expected a regular package file"
    );
    let file = File::open(path)?;
    let meta = file.metadata()?;
    ensure!(
        meta.is_file() && meta.len() <= MAX_PACK_BYTES,
        "invalid package file or size"
    );
    Ok(file)
}

// This validates the operator's literal host, not the result of a DNS
// lookup. Neither the address nor the TLS server supplies the manifest pin.
fn valid_host(host: &str) -> bool {
    if let Some(ip) = host.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        return ip.parse::<Ipv6Addr>().is_ok_and(|ip| {
            let [first, second, ..] = ip.segments();
            (0x2000..=0x3fff).contains(&first)
                && first != 0x2002
                && !(first == 0x2001 && (second <= 0x1ff || second == 0xdb8))
        });
    }
    if let Ok(ip) = host.parse::<Ipv4Addr>() {
        let [a, b, c, _] = ip.octets();
        return a > 0
            && a < 224
            && !ip.is_private()
            && !ip.is_link_local()
            && !ip.is_loopback()
            && !ip.is_documentation()
            && !matches!(
                (a, b, c),
                (100, 64..=127, _) | (192, 0, 0) | (198, 18..=19, _)
            );
    }
    let Some((_, suffix)) = host.rsplit_once('.') else {
        return false;
    };
    // A letter in the final label also excludes abbreviated and octal IPs.
    host.len() <= 253
        && suffix
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphabetic)
        && !["localhost", "local", "lan", "internal"]
            .iter()
            .any(|s| suffix.eq_ignore_ascii_case(s))
        && host.split('.').all(|label| {
            (1..=63).contains(&label.len())
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}

fn download_url(value: &OsStr) -> Result<&str> {
    let url = value.to_str().context("expected an HTTPS URL")?;
    // Check the original spelling too. URI parsing can discard fragments.
    ensure!(
        url.len() <= 4096 && !url.contains(['?', '#', '\\']),
        "invalid package URL"
    );
    let uri: Uri = url
        .parse()
        .map_err(|_| anyhow::anyhow!("invalid package URL"))?;
    let authority = uri.authority().context("missing package host")?.as_str();
    let host = authority.strip_suffix(":443").unwrap_or(authority);
    ensure!(
        uri.scheme_str() == Some("https")
            && valid_host(host)
            && !authority.contains('@')
            && uri.query().is_none(),
        "expected a public HTTPS host on port 443 without credentials"
    );
    Ok(url)
}

fn response_length(status: u16, headers: &HeaderMap) -> Result<Option<u64>> {
    ensure!(status == 200, "package server returned HTTP {status}");
    ensure!(
        !headers.contains_key("content-encoding") && !headers.contains_key("content-range"),
        "expected a complete unencoded package"
    );
    let mut lengths = headers.get_all("content-length").iter();
    let Some(value) = lengths.next() else {
        return Ok(None);
    };
    ensure!(
        lengths.next().is_none() && !headers.contains_key("transfer-encoding"),
        "ambiguous package size"
    );
    ensure!(
        value.as_bytes().iter().all(u8::is_ascii_digit),
        "invalid package size"
    );
    let length = value.to_str()?.parse::<u64>()?;
    ensure!(
        (1..=MAX_PACK_BYTES).contains(&length),
        "invalid package size"
    );
    Ok(Some(length))
}

// Probe one byte beyond the limit without ever writing it to disk. A
// streaming response without Content-Length has the same hard byte limit.
fn transfer(mut body: impl Read, file: &mut impl Write, expected: Option<u64>) -> Result<()> {
    let limit = expected.unwrap_or(MAX_PACK_BYTES);
    ensure!(
        (1..=MAX_PACK_BYTES).contains(&limit),
        "invalid package size"
    );
    let n = io::copy(&mut body.by_ref().take(limit), file)?;
    ensure!(
        n > 0 && expected.is_none_or(|length| n == length),
        "empty or truncated package"
    );
    ensure!(body.read(&mut [0])? == 0, "package exceeds size limit");
    Ok(())
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .https_only(true)
        .proxy(None)
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .timeout_per_read(Some(Duration::from_secs(45)))
        .timeout_global(Some(Duration::from_secs(3600)))
        .build()
        .new_agent()
}

fn download(url: &OsStr, hash: &OsStr, dest: &Path) -> Result<PackSummary> {
    let hash = pin(hash)?;
    let url = download_url(url)?;
    ensure!(dest.file_name().is_some(), "missing installation name");
    match fs::symlink_metadata(dest) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.into()),
        Ok(_) => bail!("installation destination already exists"),
    }
    let parent = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    // The unnamed file is private and disappears when its handle closes,
    // including on failure. Verification reads the same open handle.
    let mut file = tempfile::tempfile_in(parent)?;
    let mut response = agent()
        .get(url)
        .header("Accept-Encoding", "identity")
        .call()
        .map_err(|_| anyhow::anyhow!("G3 HTTPS request failed"))?;
    let length = response_length(response.status().as_u16(), response.headers())?;
    transfer(response.body_mut().as_reader(), &mut file, length)?;
    unpack(file, hash, dest)
}

fn run(args: &[OsString]) -> Result<PackSummary> {
    match args {
        [cmd, dir, file] if cmd == "pack" => pack(Path::new(dir), Path::new(file)),
        [cmd, file, hash] if cmd == "verify" => verify(local(Path::new(file))?, pin(hash)?),
        [cmd, file, hash, dest] if cmd == "install" => {
            unpack(local(Path::new(file))?, pin(hash)?, Path::new(dest))
        }
        [cmd, url, hash, dest] if cmd == "download" => download(url, hash, Path::new(dest)),
        _ => bail!("{USAGE}"),
    }
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if matches!(args.as_slice(), [flag] if flag == "--help" || flag == "-h") {
        println!("{USAGE}");
        return Ok(());
    }
    let summary = run(&args)?;
    let mut output = io::stdout().lock();
    serde_json::to_writer(&mut output, &summary)?;
    writeln!(output)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_explicit_https_downloads_with_independent_pins() {
        assert!(run(&[]).is_err());
        assert!(
            run(&[
                "download".into(),
                "https://example.org/a".into(),
                "dir".into()
            ])
            .is_err()
        );
        let hash = "ab".repeat(32);
        assert_eq!(pin(OsStr::new(&hash)).unwrap(), hash);
        for invalid in ["", "sha256", &hash[1..], &"A".repeat(64), &"g".repeat(64)] {
            assert!(pin(OsStr::new(invalid)).is_err());
        }
        let agent = agent();
        assert!(agent.config().https_only());
        assert_eq!(agent.config().max_redirects(), 0);
    }

    #[test]
    fn reject_ambiguous_authorities_and_local_literals_before_connecting() {
        for url in [
            "https://example.org/g3",
            "https://models.example.org:443/v1/model.pack",
        ] {
            assert_eq!(download_url(OsStr::new(url)).unwrap(), url);
        }
        for url in [
            "http://example.org/g3",
            "https:///g3",
            "https://example.org:8443/g3",
            "https://example.org:/g3",
            "https://user@example.org/g3",
            "https://@example.org/g3",
            "https://example.org/g3?arg",
            "https://example.org/g3#hash",
            "https://localhost/g3",
            "https://a.LOCALHOST/g3",
            "https://pc.local/g3",
            "https://127.1/g3",
            "https://127.0.0.1/g3",
            "https://192.168.1.1/g3",
            "https://10.0.0.1/g3",
            "https://169.254.1.1/g3",
            "https://[::1]/g3",
            "https://[fc00::1]/g3",
            "https://[::ffff:127.0.0.1]/g3",
        ] {
            assert!(download_url(OsStr::new(url)).is_err(), "{url}");
        }
    }

    #[test]
    fn no_redirect_partial_encoded_or_oversized_response() {
        let mut headers = HeaderMap::new();
        assert_eq!(response_length(200, &headers).unwrap(), None);
        for status in [204, 206, 301, 307, 404, 500] {
            assert!(response_length(status, &headers).is_err());
        }
        for value in ["0", "-1", "+1", "nan", &(MAX_PACK_BYTES + 1).to_string()] {
            headers.insert("content-length", value.parse().unwrap());
            assert!(response_length(200, &headers).is_err());
        }
        headers.insert("content-length", "16".parse().unwrap());
        assert_eq!(response_length(200, &headers).unwrap(), Some(16));
        for key in [
            "content-length",
            "transfer-encoding",
            "content-encoding",
            "content-range",
        ] {
            let mut bad = headers.clone();
            bad.append(key, "16".parse().unwrap());
            assert!(response_length(200, &bad).is_err());
        }
    }

    #[test]
    fn transfer_is_bounded_even_if_the_server_lies() {
        let mut output = Vec::new();
        assert!(transfer(&b"abcde"[..], &mut output, Some(4)).is_err());
        assert_eq!(output, b"abcd");
        assert!(transfer(&b"abc"[..], &mut io::sink(), Some(4)).is_err());
        assert!(transfer(io::empty(), &mut io::sink(), None).is_err());
        transfer(&b"abcd"[..], &mut io::sink(), Some(4)).unwrap();
        transfer(&b"abcd"[..], &mut io::sink(), None).unwrap();
    }
}
