//! A separate connection for private files, scoped to the signed-in Central endpoint.
use crate::{Account, http, wire};
use central_api::chat_media as api;
use std::{
    io::{self, Read},
    time::Duration,
};
use zeroize::Zeroizing;

/// What the worker can tell the chat without forwarding response text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fault {
    /// Stop this transfer.
    Cancelled,
    /// Wait before another attempt.
    Busy,
    /// File unavailable for the session.
    Gone,
    /// Check sign-in once.
    Forbidden,
    /// The service did not accept the request.
    Rejected,
    /// No reliable answer. A PUT may have completed.
    Lost,
    /// The file is not the one its message describes.
    Broken,
}

/// Created on the account worker and used only on the file workers.
pub struct Link {
    bearer: Zeroizing<String>,
    agent: ureq::Agent,
    origin: String,
}

impl Account {
    /// A separate, fixed-destination file connection without the account master key.
    pub fn file_link(&self) -> Option<Link> {
        Some(Link {
            agent: http::agent_for_files(
                self.http.endpoint().is_deployed(),
                Duration::from_secs(120),
            ),
            origin: self.endpoint_origin().into(),
            bearer: self.bearer_header()?,
        })
    }
}

/// Checked between reads, including during a retry delay.
pub trait Control {
    /// Whether this window still owns the request.
    fn cancelled(&self) -> bool;
    /// Bytes passed to the HTTP transport in this attempt.
    fn progress(&self, sent: u32, total: u32);
}

struct Upload<'a> {
    prefix: &'a [u8],
    bytes: &'a [u8],
    total: u32,
    control: &'a dyn Control,
}

impl Read for Upload<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.control.cancelled() {
            return Err(io::ErrorKind::ConnectionAborted.into());
        }
        let count = if self.prefix.is_empty() {
            self.bytes.read(buf)?
        } else {
            self.prefix.read(buf)?
        };
        let left = u32::try_from(self.prefix.len() + self.bytes.len()).unwrap_or(self.total);
        self.control.progress(self.total - left, self.total);
        Ok(count)
    }
}

type Response = ureq::http::Response<ureq::Body>;

fn status(code: u16, expected: u16) -> Result<(), Fault> {
    match code {
        n if n == expected => Ok(()),
        403 => Err(Fault::Forbidden),
        404 => Err(Fault::Gone),
        429 | 503 => Err(Fault::Busy),
        500..=599 | 200..=299 => Err(Fault::Lost),
        _ => Err(Fault::Rejected),
    }
}

fn retry<T>(
    control: &dyn Control,
    mut attempt: impl FnMut() -> Result<T, Fault>,
) -> Result<T, Fault> {
    for delay in [0, 5, 15, 40] {
        for _ in 0..delay {
            if control.cancelled() {
                return Err(Fault::Cancelled);
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        if control.cancelled() {
            return Err(Fault::Cancelled);
        }
        match attempt() {
            Err(Fault::Busy) => (),
            result => return result,
        }
    }
    Err(Fault::Busy)
}

/// How long a file of this many bytes may take on a line of `rate` KiB a
/// second, beside the minute that every exchange has.
fn patience(bytes: u32, rate: u32) -> Duration {
    Duration::from_secs(u64::from(60 + bytes / (rate << 10)).min(600))
}

impl Link {
    fn request(
        &self,
        path: &str,
        content: &str,
    ) -> ureq::RequestBuilder<ureq::typestate::WithBody> {
        let url = format!("{}{path}", self.origin);
        let request = if path == api::UPLOAD {
            self.agent.put(url)
        } else {
            self.agent.post(url)
        };
        request
            .header("Content-Type", content)
            .header("Authorization", self.bearer.as_str())
            .header(central_api::PROTOCOL_HEADER, central_api::PROTOCOL_VERSION)
    }

    fn json(
        &self,
        control: &dyn Control,
        request: &wire::Request,
    ) -> Result<wire::Response, Fault> {
        let bytes = Zeroizing::new(central_api::encode(request).map_err(|_| Fault::Rejected)?);
        retry(control, || {
            let response = self
                .request("/v1/native", "application/json")
                .send(bytes.as_slice())
                .map_err(|_| Fault::Lost)?;
            status(response.status().as_u16(), 200)?;
            http::decode_response(response).map_err(|_| Fault::Lost)
        })
    }

    /// Check whether a refusal also ended the sign-in.
    pub fn active(&self, control: &dyn Control) -> bool {
        matches!(
            self.json(control, &wire::Request::SessionStatus),
            Ok(wire::Response::SessionStatus { .. })
        )
    }

    /// List, withdraw or report a file.
    /// # Errors
    /// Returns only a classified refusal, cancellation or transport failure.
    pub fn ask(&self, control: &dyn Control, request: api::Request) -> Result<api::Answer, Fault> {
        match self.json(control, &wire::Request::ChatMedia { request })? {
            wire::Response::ChatMedia { answer } => Ok(answer),
            _ => Err(Fault::Rejected),
        }
    }

    fn put(
        &self,
        control: &dyn Control,
        content: &str,
        prefix: &[u8],
        bytes: &[u8],
        expected: u16,
    ) -> Result<Response, Fault> {
        let total = u32::try_from(prefix.len() + bytes.len()).map_err(|_| Fault::Rejected)?;
        retry(control, || {
            let mut reader = Upload {
                prefix,
                bytes,
                total,
                control,
            };
            let response = self
                .request(api::UPLOAD, content)
                .header("Content-Length", total.to_string())
                .config()
                // Central's own bound is the same.
                .timeout_global(Some(patience(total, 128)))
                .build()
                .send(ureq::SendBody::from_reader(&mut reader))
                .map_err(|_| Fault::Lost)?;
            status(response.status().as_u16(), expected)?;
            Ok(response)
        })
    }

    /// Send a sealed file once. A lost answer needs reconciliation.
    /// # Errors
    /// Refuses inconsistent lengths or a missing receipt.
    pub fn upload(
        &self,
        control: &dyn Control,
        file: &api::Upload,
        bytes: &[u8],
    ) -> Result<api::Stored, Fault> {
        // What one installation allows is for it to say, this for the format.
        let widest = api::Limits {
            video_bytes: api::MAX_FILE,
            ..api::Limits::default()
        };
        if !widest.allows(file) || u32::try_from(bytes.len()) != Ok(file.bytes) {
            return Err(Fault::Rejected);
        }
        let response = self.put(control, api::BINARY, &file.prefix(), bytes, 200)?;
        http::decode_response(response).map_err(|_| Fault::Lost)
    }

    /// Supply the separately consented part of an accepted report.
    /// # Errors
    /// A failure here does not withdraw the report.
    pub fn evidence(
        &self,
        control: &dyn Control,
        report: &[u8; 16],
        bytes: &[u8],
    ) -> Result<(), Fault> {
        if bytes.len() > 4 << 20 {
            return Err(Fault::Rejected);
        }
        self.put(control, api::EVIDENCE, report, bytes, 204)
            .map(drop)
    }

    /// Download exactly the length authenticated by the private message.
    /// # Errors
    /// Never returns a partial or oversized result.
    pub fn download(
        &self,
        control: &dyn Control,
        file: &api::Download,
        expected: u32,
        mut came: impl FnMut(&[u8]),
    ) -> Result<Vec<u8>, Fault> {
        if !(api::MIN_FILE..=api::MAX_FILE).contains(&expected) {
            return Err(Fault::Rejected);
        }
        let body = file.body();
        let mut response = retry(control, || {
            let response = self
                .request(api::DOWNLOAD, api::BINARY)
                .config()
                .timeout_global(Some(patience(expected, 32)))
                .timeout_recv_body(Some(patience(expected, 32)))
                .build()
                .send(body.as_slice())
                .map_err(|_| Fault::Lost)?;
            status(response.status().as_u16(), 200)?;
            Ok(response)
        })?;
        let headers = response.headers();
        if headers.get("Content-Type").is_none_or(|v| v != api::BINARY)
            || headers
                .get("Content-Length")
                .and_then(|v| v.to_str().ok()?.parse().ok())
                != Some(expected)
            || headers.contains_key("Content-Encoding")
            || headers.contains_key("Transfer-Encoding")
        {
            return Err(Fault::Broken);
        }
        let mut bytes = vec![0; usize::try_from(expected).map_err(|_| Fault::Rejected)?];
        let mut reader = response.body_mut().as_reader();
        let mut come = 0;
        for block in bytes.chunks_mut(65536) {
            if control.cancelled() {
                return Err(Fault::Cancelled);
            }
            reader.read_exact(block).map_err(|_| Fault::Lost)?;
            came(block);
            come += u32::try_from(block.len()).unwrap_or_default();
            control.progress(come, expected);
        }
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct TestControl {
        stop: std::cell::Cell<bool>,
        sent: std::cell::Cell<u32>,
    }
    impl Control for TestControl {
        fn cancelled(&self) -> bool {
            self.stop.get()
        }
        fn progress(&self, sent: u32, total: u32) {
            assert!(sent >= self.sent.get() && sent <= total);
            self.sent.set(sent);
        }
    }

    #[test]
    fn no_repetition_after_an_ambiguous_write_or_cancellation() {
        let control = TestControl::default();
        let mut calls = 0;
        let lost = retry::<()>(&control, || {
            calls += 1;
            Err(Fault::Lost)
        });
        assert_eq!(lost, Err(Fault::Lost));
        assert_eq!(calls, 1);
        let busy = retry::<()>(&control, || {
            calls += 1;
            control.stop.set(true);
            Err(Fault::Busy)
        });
        assert_eq!(busy, Err(Fault::Cancelled));
        assert_eq!(calls, 2);
    }

    #[test]
    fn progress_counts_the_prefix_and_stops_before_the_next_read() {
        let control = TestControl::default();
        let mut input = Upload {
            prefix: &[1; 69],
            bytes: &[2; 1024],
            total: 1093,
            control: &control,
        };
        let mut buf = [0; 99];
        assert_eq!(input.read(&mut buf).unwrap(), 69);
        assert_eq!(input.read(&mut buf).unwrap(), 99);
        assert_eq!(control.sent.get(), 168);
        control.stop.set(true);
        assert!(input.read(&mut buf).is_err());
        assert_eq!(control.sent.get(), 168);
    }
    #[test]
    fn only_busy_statuses_allow_delayed_repeats() {
        for code in [429, 503] {
            assert_eq!(status(code, 200), Err(Fault::Busy));
        }
        assert_eq!(status(404, 200), Err(Fault::Gone));
        assert_eq!(status(403, 200), Err(Fault::Forbidden));
        assert_eq!(status(500, 200), Err(Fault::Lost));
        assert_eq!(status(204, 204), Ok(()));
    }
}
