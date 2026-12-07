//! Launch only the configured executable. Its stdin is the private control pipe.
use serde::Serialize;
use std::{path::Path, process::Stdio, time::Duration};
use tokio::{
    io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _, BufReader},
    process::{Child, ChildStderr, ChildStdin, Command},
};

#[derive(Serialize)]
pub(super) struct Bootstrap<'a> {
    pub(super) upstream: String,
    pub(super) bind: &'static str,
    pub(super) game_id: &'a str,
    pub(super) seat: usize,
    pub(super) chair_token: &'a str,
    pub(super) enrollment_sha256: &'a str,
    pub(super) expires_unix: u64,
    pub(super) forward_reports: bool,
}

pub(super) struct ChildWorker {
    child: Child,
    // The seat worker stops when the Gateway loses or closes this pipe.
    supervisor: ChildStdin,
    _output: BufReader<ChildStderr>,
    pub(super) port: u16,
}

impl ChildWorker {
    pub(super) async fn wait(mut self, lease: &super::proxy::Lease) -> bool {
        tokio::select! {
            status = self.child.wait() => status.is_ok_and(|status| status.success()),
            () = lease.revoked() => {
                drop(self.supervisor);
                if let Ok(status) = tokio::time::timeout(Duration::from_secs(8), self.child.wait()).await {
                    status.is_ok_and(|status| status.success())
                } else {
                    let _ = self.child.kill().await;
                    false
                }
            }
        }
    }
}

pub(super) async fn start(executable: &Path, bootstrap: Bootstrap<'_>) -> Result<ChildWorker, ()> {
    let mut command = Command::new(executable);
    command
        .arg("--supervised")
        .env_clear()
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .stdout(Stdio::null())
        .kill_on_drop(true);
    #[cfg(windows)]
    if let Some(root) = std::env::var_os("SystemRoot") {
        command.env("SystemRoot", root);
    }
    let mut child = command.spawn().map_err(|_| ())?;
    let mut input = child.stdin.take().ok_or(())?;
    let mut output = BufReader::new(child.stderr.take().ok_or(())?);
    let mut document = zeroize::Zeroizing::new(serde_json::to_vec(&bootstrap).map_err(|_| ())?);
    document.push(b'\n');
    input.write_all(&document).await.map_err(|_| ())?;
    let mut ready = String::new();
    (&mut output)
        .take(128)
        .read_line(&mut ready)
        .await
        .map_err(|_| ())?;
    let port = ready
        .trim_end()
        .strip_prefix("BAYLEE_HOSTED_MCP_READY=")
        .and_then(|port| port.parse().ok())
        .filter(|port| *port != 0)
        .ok_or(())?;
    Ok(ChildWorker {
        child,
        supervisor: input,
        _output: output,
        port,
    })
}
