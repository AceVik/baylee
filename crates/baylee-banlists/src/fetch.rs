//! One page, fetched as a stranger's: `https` to the address compiled in and
//! nowhere else, no redirect, no proxy, a time limit and a size limit.

use std::io::Read as _;
use std::time::Duration;

/// What a page is asked with. It names no project: a list's page is read by
/// anybody, and who reads it is nothing its owner needs to know.
const USER_AGENT: &str = "card-list-check/1.0";
/// The largest page read.
const MAX_BYTES: u64 = 1024 * 1024;
/// How long the whole exchange may take.
const PATIENCE: Duration = Duration::from_secs(20);

/// The page at `url`. It blocks for as long as the exchange takes.
///
/// # Errors
/// Why there is none, without a word of what the other side sent.
pub fn page(url: &'static str) -> Result<String, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(true)
        .proxy(None)
        .max_redirects(0)
        .max_redirects_will_error(false)
        .timeout_global(Some(PATIENCE))
        .build()
        .into();
    let mut response = agent
        .get(url)
        .header("User-Agent", USER_AGENT)
        .header("Accept", "text/html")
        .call()
        .map_err(|error| match error {
            ureq::Error::StatusCode(status) => format!("{url} answered {status}"),
            ureq::Error::Timeout(_) => format!("{url} did not answer in time"),
            _ => format!("{url} could not be reached"),
        })?;
    let status = response.status().as_u16();
    if status != 200 {
        return Err(format!("{url} answered {status}"));
    }
    let mut bytes = Vec::new();
    response
        .body_mut()
        .as_reader()
        .take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| format!("{url} broke off"))?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(format!("{url} is larger than {MAX_BYTES} bytes"));
    }
    String::from_utf8(bytes).map_err(|_| format!("{url} is not UTF-8"))
}

#[cfg(test)]
mod tests {
    /// Refused before anything is sent: no test touches the network.
    #[test]
    fn only_https_is_asked() {
        let said = super::page("http://127.0.0.1:9/").unwrap_err();
        assert!(said.contains("could not be reached"), "{said}");
    }
}
