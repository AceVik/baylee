//! The invitation the runner writes on the controller's stdin.

use serde::Deserialize;
use std::io::BufRead;
use zeroize::Zeroizing;

/// The longest invitation, newline included: Central bounds what an
/// administrator asks of the model to 4,000 characters.
const MAX: u64 = 32 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    mcp_url: String,
    enrollment_url: String,
    enrollment_token: String,
    #[serde(default)]
    guidance: Option<String>,
}

/// A loopback MCP endpoint and the one-time code that enrolls at it.
pub(crate) struct Invitation {
    pub(crate) mcp_url: String,
    pub(crate) enrollment_url: String,
    pub(crate) port: u16,
    pub(crate) enrollment_token: Zeroizing<String>,
    /// What the account's administrator asks of the model, to stand after
    /// the instructions.
    pub(crate) guidance: Option<String>,
}

/// Reads one line of at most [`MAX`] bytes and checks it.
pub(crate) fn read(input: &mut impl BufRead) -> anyhow::Result<Invitation> {
    let mut line = Zeroizing::new(Vec::new());
    std::io::Read::take(&mut *input, MAX + 1).read_until(b'\n', &mut line)?;
    if line.last() == Some(&b'\n') {
        line.pop();
    }
    anyhow::ensure!(
        !line.is_empty() && line.len() < usize::try_from(MAX)?,
        "The invitation is missing or too long."
    );
    parse(&line)
}

fn parse(line: &[u8]) -> anyhow::Result<Invitation> {
    let raw: Raw = serde_json::from_slice(line)
        .map_err(|_| anyhow::anyhow!("The invitation is not the expected JSON."))?;
    let port = raw
        .mcp_url
        .strip_prefix("http://127.0.0.1:")
        .and_then(|rest| rest.strip_suffix("/mcp/seat"))
        .and_then(|port| port.parse::<u16>().ok())
        .filter(|port| *port != 0)
        .ok_or_else(|| anyhow::anyhow!("The invitation's MCP URL is not the loopback seat."))?;
    anyhow::ensure!(
        raw.mcp_url == format!("http://127.0.0.1:{port}/mcp/seat"),
        "The invitation's MCP URL is not canonical."
    );
    anyhow::ensure!(
        raw.enrollment_url == format!("{}/enroll", raw.mcp_url),
        "The invitation's enrollment URL does not belong to its MCP URL."
    );
    anyhow::ensure!(
        !raw.enrollment_token.is_empty(),
        "The invitation has no enrollment token."
    );
    Ok(Invitation {
        mcp_url: raw.mcp_url,
        enrollment_url: raw.enrollment_url,
        port,
        enrollment_token: Zeroizing::new(raw.enrollment_token),
        guidance: raw.guidance,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(mcp: &str, enroll: &str) -> String {
        format!(r#"{{"mcp_url":"{mcp}","enrollment_url":"{enroll}","enrollment_token":"tok"}}"#)
    }

    fn read_str(text: &str) -> anyhow::Result<Invitation> {
        read(&mut std::io::BufReader::new(text.as_bytes()))
    }

    #[test]
    fn a_loopback_invitation_is_accepted() {
        let good = line(
            "http://127.0.0.1:4123/mcp/seat",
            "http://127.0.0.1:4123/mcp/seat/enroll",
        );
        let invitation = read_str(&format!("{good}\n")).unwrap();
        assert_eq!(invitation.port, 4123);
        assert_eq!(invitation.enrollment_token.as_str(), "tok");
        assert!(read_str(&good).is_ok(), "no newline needed at EOF");
    }

    #[test]
    fn another_host_a_stray_enroll_url_or_an_odd_port_is_refused() {
        let enroll = "http://127.0.0.1:4123/mcp/seat/enroll";
        for bad in [
            line("http://evil.example:4123/mcp/seat", enroll),
            line("http://localhost:4123/mcp/seat", enroll),
            line("https://127.0.0.1:4123/mcp/seat", enroll),
            line(
                "http://127.0.0.1:4123/mcp/seat",
                "http://127.0.0.1:4123/other",
            ),
            line(
                "http://127.0.0.1:4123/mcp/seat",
                "http://evil.example/mcp/seat/enroll",
            ),
            line(
                "http://127.0.0.1:0/mcp/seat",
                "http://127.0.0.1:0/mcp/seat/enroll",
            ),
            line(
                "http://127.0.0.1:+4123/mcp/seat",
                "http://127.0.0.1:+4123/mcp/seat/enroll",
            ),
            line(
                "http://127.0.0.1:70000/mcp/seat",
                "http://127.0.0.1:70000/mcp/seat/enroll",
            ),
        ] {
            assert!(read_str(&bad).is_err(), "{bad}");
        }
    }

    /// The longest guidelines Central keeps fit, whatever they are written
    /// in.
    #[test]
    fn an_administrators_guidelines_come_with_it() {
        let text = "\n".repeat(1000) + &"🜁".repeat(3000);
        let line = serde_json::json!({
            "mcp_url": "http://127.0.0.1:1/mcp/seat",
            "enrollment_url": "http://127.0.0.1:1/mcp/seat/enroll",
            "enrollment_token": "t",
            "guidance": crate::llm::prompt::guided(&text),
        });
        let read = read_str(&line.to_string()).unwrap();
        assert!(read.guidance.unwrap().contains(&text));
    }

    #[test]
    fn an_oversize_line_or_an_unknown_field_is_refused() {
        let big = format!("{}\n", "a".repeat(33_000));
        assert!(read_str(&big).is_err());
        assert!(read_str("").is_err());
        let extra = r#"{"mcp_url":"http://127.0.0.1:1/mcp/seat","enrollment_url":"http://127.0.0.1:1/mcp/seat/enroll","enrollment_token":"t","more":1}"#;
        assert!(read_str(extra).is_err());
    }
}
