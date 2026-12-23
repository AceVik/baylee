//! The host's hold on the party's program: orders go in, news come out.

use super::versions;
use crate::page::NotOpen;
use baylee_party_guest::Inside;
use baylee_party_trust::HostId;
use baylee_party_wire::host::{self, Begin, Failure, FromParty, News, Order, Ordered, Reach};
use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _};
use tokio::process::{Child, Command};
use tokio::sync::mpsc;
use tokio::time::timeout;

/// How long the program may take to open a party, and to end one.
const PATIENCE: Duration = Duration::from_secs(20);
const GOODBYE: Duration = Duration::from_secs(3);

/// How much news may wait. A record's pieces wait in the program then.
const NEWS: usize = 64;
/// How many orders may wait. Nobody gives that many while the program reads one.
const ORDERS: usize = 64;

pub(super) struct Helm {
    /// To a task that writes them. Waiting here for the program to read a large deck
    /// would leave its news unread, and it might be waiting for just that.
    orders: mpsc::Sender<Vec<u8>>,
    news: mpsc::Receiver<FromParty>,
    /// The program, ended with this at the latest.
    child: Option<Child>,
    last: u32,
}

/// The party's program, shipped beside the client.
pub(super) fn program() -> io::Result<PathBuf> {
    let name = format!("baylee-party{}", std::env::consts::EXE_SUFFIX);
    Ok(std::env::current_exe()?.with_file_name(name))
}

/// A driven client keeps its party on this computer.
pub(super) const REACH: Reach = if cfg!(feature = "dev-control") {
    Reach::Computer
} else {
    Reach::Network
};

pub(super) fn begin(party: &str, host: &str) -> Begin {
    Begin {
        versions: versions(),
        name: party.to_owned(),
        host: host.to_owned(),
        reach: REACH,
        port: baylee_party_wire::limits::PORT,
    }
}

impl Helm {
    /// Starts the program and opens the party. Where it is, and the host's own pass.
    pub async fn start(begin: &Begin) -> Result<(Self, SocketAddr, Inside), NotOpen> {
        let mut command = Command::new(program().map_err(|_| NotOpen::Program)?);
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        #[cfg(windows)]
        {
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = command.spawn().map_err(|_| NotOpen::Program)?;
        let (Some(orders), Some(news)) = (child.stdin.take(), child.stdout.take()) else {
            return Err(NotOpen::Program);
        };
        Self::over(begin, orders, news, Some(child)).await
    }

    /// Opens the party over these pipes.
    pub async fn over(
        begin: &Begin,
        mut orders: impl AsyncWrite + Send + Unpin + 'static,
        mut pipe: impl AsyncRead + Send + Unpin + 'static,
        child: Option<Child>,
    ) -> Result<(Self, SocketAddr, Inside), NotOpen> {
        let begun = async {
            let words = host::write(begin).map_err(|_| NotOpen::Program)?;
            write(&mut orders, &words)
                .await
                .map_err(|_| NotOpen::Program)?;
            read(&mut pipe).await.ok_or(NotOpen::Program)
        };
        let begun = timeout(PATIENCE, begun).await;
        let FromParty::News(News::Begun {
            party,
            port,
            key,
            person,
            pass,
        }) = begun.unwrap_or(Err(NotOpen::Program)).and_then(failed)?
        else {
            return Err(NotOpen::Program);
        };
        let (told, news) = mpsc::channel(NEWS);
        tokio::spawn(async move {
            while let Some(one) = read(&mut pipe).await {
                if told.send(one).await.is_err() {
                    return;
                }
            }
        });
        let (ordered, mut waiting) = mpsc::channel::<Vec<u8>>(ORDERS);
        tokio::spawn(async move {
            while let Some(words) = waiting.recv().await {
                if write(&mut orders, &words).await.is_err() {
                    return;
                }
            }
        });
        let inside = Inside {
            party,
            host: HostId::from_bytes(key),
            person,
            pass,
        };
        let helm = Self {
            orders: ordered,
            news,
            child,
            last: 0,
        };
        Ok((helm, (Ipv4Addr::LOCALHOST, port).into(), inside))
    }

    /// The next news. `None`: the program is gone.
    pub async fn hear(&mut self) -> Option<FromParty> {
        self.news.recv().await
    }

    /// Gives an order. Its number, or `None` when the program is gone.
    pub async fn order(&mut self, order: Order) -> Option<u32> {
        self.last += 1;
        let words = host::write(&Ordered {
            id: self.last,
            order,
        });
        self.orders.send(words.ok()?).await.ok()?;
        Some(self.last)
    }

    /// Ends the party for everybody, and the program.
    pub async fn end(mut self) {
        let last = async {
            self.order(Order::End).await;
            // The guests read that it ended before the program goes.
            while self.hear().await.is_some() {}
            if let Some(child) = &mut self.child {
                let _ = child.wait().await;
            }
        };
        let _ = timeout(GOODBYE, last).await;
    }
}

fn failed(news: FromParty) -> Result<FromParty, NotOpen> {
    let FromParty::News(News::Failed(why)) = news else {
        return Ok(news);
    };
    Err(match why {
        Failure::Name => NotOpen::Name,
        Failure::Port => NotOpen::Port,
        Failure::NoNetwork => NotOpen::NoNetwork,
        Failure::System => NotOpen::System,
        Failure::Versions | Failure::Internal => NotOpen::Program,
    })
}

async fn write(pipe: &mut (impl AsyncWrite + Unpin), message: &[u8]) -> io::Result<()> {
    let length = u32::try_from(message.len()).map_err(io::Error::other)?;
    pipe.write_u32(length).await?;
    pipe.write_all(message).await?;
    pipe.flush().await
}

async fn read(pipe: &mut (impl AsyncRead + Unpin)) -> Option<FromParty> {
    let length = pipe.read_u32().await.ok()? as usize;
    if length > host::MESSAGE_BYTES {
        return None;
    }
    let mut message = vec![0; length];
    pipe.read_exact(&mut message).await.ok()?;
    FromParty::read(&message).ok()
}
