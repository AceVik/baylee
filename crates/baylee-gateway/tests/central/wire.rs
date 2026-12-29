//! Every connection to Central passes through here, so that a test can cut one
//! running process off from it and join it again. Linux: whose connection one
//! is, is read from `/proc`. Central takes only requests that name its own
//! address, so the wire writes that into each request's `Host` line.
use std::{
    collections::HashSet,
    net::SocketAddr,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    net::{TcpListener, TcpStream},
    sync::watch,
};

#[derive(Clone)]
pub(crate) struct Wire {
    pub(crate) address: SocketAddr,
    cut: watch::Sender<HashSet<u32>>,
    severed: Arc<AtomicUsize>,
}

impl Wire {
    pub(crate) async fn open(to: SocketAddr) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let wire = Self {
            address: listener.local_addr().unwrap(),
            cut: watch::Sender::new(HashSet::new()),
            severed: Arc::default(),
        };
        let shared = wire.clone();
        tokio::spawn(async move {
            while let Ok((inbound, peer)) = listener.accept().await {
                tokio::spawn(shared.clone().carry(inbound, peer.port(), to));
            }
        });
        wire
    }

    /// Carries one connection until it ends or its process is cut off. A cut
    /// one is silent, not closed: nothing arrives in either direction until the
    /// process is joined again, and only then does the connection end.
    async fn carry(self, mut inbound: TcpStream, port: u16, to: SocketAddr) {
        let mut cut = self.cut.subscribe();
        let mine = |pids: &HashSet<u32>| pids.iter().copied().find(|pid| owns(*pid, port));
        let pid = if let Some(pid) = mine(&cut.borrow_and_update()) {
            pid
        } else {
            let Ok(mut outbound) = TcpStream::connect(to).await else {
                return;
            };
            let carried = through(&mut inbound, &mut outbound, self.address, to);
            tokio::pin!(carried);
            let pid = loop {
                tokio::select! {
                    _ = &mut carried => return,
                    changed = cut.changed() => {
                        if changed.is_err() {
                            return;
                        }
                        if let Some(pid) = mine(&cut.borrow_and_update()) {
                            break pid;
                        }
                    }
                }
            };
            self.severed.fetch_add(1, Ordering::SeqCst);
            let _ = cut.wait_for(|pids| !pids.contains(&pid)).await;
            return;
        };
        self.severed.fetch_add(1, Ordering::SeqCst);
        let _ = cut.wait_for(|pids| !pids.contains(&pid)).await;
    }

    pub(crate) fn cut(&self, pid: u32) {
        self.cut.send_modify(|pids| {
            pids.insert(pid);
        });
    }

    pub(crate) fn join(&self, pid: u32) {
        self.cut.send_modify(|pids| {
            pids.remove(&pid);
        });
    }

    /// How many connections were cut or kept from being made.
    pub(crate) fn severed(&self) -> usize {
        self.severed.load(Ordering::SeqCst)
    }
}

/// Both directions, the requests' `Host` lines renamed from `front` to `back`.
async fn through(
    inbound: &mut TcpStream,
    outbound: &mut TcpStream,
    front: SocketAddr,
    back: SocketAddr,
) -> std::io::Result<()> {
    let named = format!("host: {front}").into_bytes();
    let real = format!("host: {back}").into_bytes();
    // Both are ephemeral loopback ports, five digits each.
    assert_eq!(named.len(), real.len());
    let (mut asked, mut answers) = inbound.split();
    let (mut replies, mut into) = outbound.split();
    let there = async {
        let mut buffer = vec![0; 1 << 16];
        loop {
            let read = asked.read(&mut buffer).await?;
            if read == 0 {
                return into.shutdown().await;
            }
            for start in 0..read.saturating_sub(named.len() - 1) {
                let line = &mut buffer[start..start + named.len()];
                if line.eq_ignore_ascii_case(&named) {
                    line.copy_from_slice(&real);
                }
            }
            into.write_all(&buffer[..read]).await?;
        }
    };
    let home = async {
        tokio::io::copy(&mut replies, &mut answers).await?;
        answers.shutdown().await
    };
    tokio::try_join!(there, home).map(|_| ())
}

/// Whether `pid` holds the socket whose own port is `port`.
fn owns(pid: u32, port: u16) -> bool {
    let Ok(files) = std::fs::read_dir(format!("/proc/{pid}/fd")) else {
        return false;
    };
    let sockets: HashSet<String> = files
        .filter_map(|file| std::fs::read_link(file.ok()?.path()).ok())
        .filter_map(|link| {
            let link = link.to_str()?;
            Some(link.strip_prefix("socket:[")?.strip_suffix(']')?.to_owned())
        })
        .collect();
    let suffix = format!(":{port:04X}");
    std::fs::read_to_string("/proc/net/tcp")
        .unwrap_or_default()
        .lines()
        .skip(1)
        .any(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            fields.len() > 9 && fields[1].ends_with(&suffix) && sockets.contains(fields[9])
        })
}
