//! The party on a network, reached from addresses that are not this computer's
//! loopback.
//!
//! These tests give the computer they run on network cards. So nobody runs them by
//! accident: `cargo dev lan-network` gives each a network namespace of its own, and
//! without one they stop before they touch anything.

use crate::common::{Guest, Host, begin, next_tell, soon};
use baylee_party_guest::{look, prove};
use baylee_party_trust::tls;
use baylee_party_wire::host::{Begin, Heard, Order, Reach};
use baylee_party_wire::limits::{KNOWN_PER_ADDRESS, STRANGERS, STRANGERS_PER_ADDRESS};
use baylee_party_wire::opening::{Opening, Place, Reply};
use baylee_party_wire::room::Refusal;
use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::process::Command;
use std::sync::Arc;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{TcpSocket, TcpStream};
use tokio_rustls::TlsConnector;
use tokio_rustls::client::TlsStream;
use tokio_rustls::rustls::ClientConfig;

const HOME: Ipv4Addr = Ipv4Addr::new(192, 168, 50, 1);
const COMPANY: Ipv4Addr = Ipv4Addr::new(10, 66, 0, 1);
const TUNNEL: Ipv4Addr = Ipv4Addr::new(10, 77, 0, 1);

fn ip(words: &str) {
    let done = Command::new("ip").args(words.split(' ')).status().unwrap();
    assert!(done.success(), "ip {words}");
}

/// A network card with this computer's address first, and others that speak from
/// here in the test.
fn card(name: &str, first: Ipv4Addr, others: std::ops::RangeInclusive<u8>) {
    ip(&format!("link add {name} type dummy"));
    ip(&format!("link set {name} up"));
    ip(&format!("addr add {first}/24 dev {name}"));
    let [a, b, c, _] = first.octets();
    for last in others {
        ip(&format!("addr add {a}.{b}.{c}.{last}/24 dev {name}"));
    }
}

/// The home network, and the way out of it: the network people mean.
fn home() {
    // A new namespace has the loopback and nothing else. Anywhere else this is
    // somebody's computer.
    let cards = std::fs::read_to_string("/proc/net/dev").unwrap();
    let cards = cards.lines().filter_map(|line| line.split_once(':'));
    let cards: Vec<_> = cards.map(|(name, _)| name.trim()).collect();
    assert_eq!(cards, ["lo"], "only through `cargo dev lan-network`");
    // The system's own list of cards, for this network and not the machine's.
    let mount = ["-t", "sysfs", "none", "/sys"];
    assert!(
        Command::new("mount")
            .args(mount)
            .status()
            .unwrap()
            .success()
    );
    ip("link set lo up");
    card("lan0", HOME, 5..=20);
    ip("route add default via 192.168.50.254 dev lan0");
}

async fn for_the_network() -> Host {
    Host::with(Begin {
        reach: Reach::Network,
        ..begin()
    })
    .await
}

/// Waits until the party is heard at this address of the computer.
async fn opened(host: &mut Host, address: Ipv4Addr) {
    host.wait_for(|door| {
        door.networks
            .iter()
            .any(|one| one.open && one.address == address)
    })
    .await;
    assert_eq!(host.door.heard, Heard::Network);
    assert_eq!(heard(host), Some(address));
}

fn heard(host: &Host) -> Option<Ipv4Addr> {
    let mut open = host.door.networks.iter().filter(|one| one.open);
    let first = open.next().map(|one| one.address);
    assert!(open.next().is_none());
    first
}

fn beside(network: Ipv4Addr, last: u8) -> Ipv4Addr {
    let [a, b, c, _] = network.octets();
    Ipv4Addr::new(a, b, c, last)
}

async fn from(address: Ipv4Addr, to: SocketAddr) -> io::Result<TcpStream> {
    let socket = TcpSocket::new_v4()?;
    socket.bind((address, 0).into())?;
    socket.connect(to).await
}

async fn tls_from(
    address: Ipv4Addr,
    to: SocketAddr,
    config: Arc<ClientConfig>,
) -> io::Result<TlsStream<TcpStream>> {
    let stream = from(address, to).await?;
    TlsConnector::from(config)
        .connect(tls::server_name(), stream)
        .await
}

/// Comes into the room with a pass, from this address.
async fn come(
    address: Ipv4Addr,
    to: SocketAddr,
    inside: &baylee_party_guest::Inside,
) -> io::Result<TlsStream<TcpStream>> {
    let mut stream = tls_from(address, to, tls::to_the_party(inside.host)).await?;
    let opening = Opening {
        pass: inside.pass.clone(),
        place: Place::Room,
    };
    stream.write_all(&opening.write()).await?;
    assert_eq!(stream.read_u8().await?, Reply::Come.write());
    Ok(stream)
}

/// A crowd of strangers keeps nobody out who is at the party.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a network of its own: cargo dev lan-network"]
async fn a_crowd() {
    home();
    let mut host = for_the_network().await;
    // The only network there is needs no choice.
    opened(&mut host, HOME).await;
    let there = SocketAddr::from((HOME, host.address.port()));
    let ours = baylee_party::versions();
    let mira = prove(there, host.code(), "Mira", &ours).await.unwrap();
    let hers = beside(HOME, 20);
    drop(come(hers, there, &mira).await.unwrap());

    let mut crowd = Vec::new();
    for last in 5..5 + u8::try_from(STRANGERS / STRANGERS_PER_ADDRESS).unwrap() {
        for _ in 0..STRANGERS_PER_ADDRESS {
            crowd.push(from(beside(HOME, last), there).await.unwrap());
        }
    }
    // Every stranger's place is taken, and the host reads why nobody comes.
    let newcomer = beside(HOME, 15);
    assert!(tls_from(newcomer, there, tls::to_the_door()).await.is_err());
    host.wait_for(|door| door.crowded).await;
    // Whoever is at the party comes in, to the room and to every table at once.
    let mut again = Vec::new();
    for _ in 0..KNOWN_PER_ADDRESS {
        again.push(come(hers, there, &mira).await.unwrap());
    }
    assert!(look(host.address).await.is_ok());
    assert_eq!(host.came.last().unwrap(), &(mira.person, hers.into()));

    // They are hung up on in time, and then others come in.
    soon("a place", async {
        while tls_from(newcomer, there, tls::to_the_door()).await.is_err() {
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        }
    })
    .await;
    drop(crowd);
}

/// A party is heard on the network its host sees, and on no other.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a network of its own: cargo dev lan-network"]
async fn one_network() {
    home();
    card("corp0", COMPANY, 9..=9);
    card("wg0", TUNNEL, 9..=9);
    let mut host = for_the_network().await;
    let port = host.address.port();
    let at = |network: Ipv4Addr| SocketAddr::from((network, port));
    // Two could be the one at home. Until the host says which, it is heard on none.
    host.wait_for(|door| door.heard == Heard::Choose).await;
    for (network, last) in [(HOME, 5), (COMPANY, 9), (TUNNEL, 9)] {
        let refused = from(beside(network, last), at(network)).await.unwrap_err();
        assert_eq!(refused.kind(), io::ErrorKind::ConnectionRefused);
    }
    assert!(look(host.address).await.is_ok());
    let picked = host.order(Order::Network { address: HOME }).await;
    picked.unwrap();
    opened(&mut host, HOME).await;
    let tunnels = host.door.networks.iter().filter(|one| one.tunnel);
    assert!(
        tunnels
            .map(|one| one.address)
            .all(|one| one.octets()[1] == 77)
    );

    // Nothing listens on the other networks' addresses, nor on all of them.
    for other in [COMPANY, TUNNEL] {
        let refused = from(beside(other, 9), at(other)).await.unwrap_err();
        assert_eq!(refused.kind(), io::ErrorKind::ConnectionRefused);
        drop(std::net::TcpListener::bind(at(other)).unwrap());
    }
    assert!(std::net::TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).is_err());
    // Somebody there who gets this far is closed unread.
    for other in [COMPANY, TUNNEL] {
        let stranger = tls_from(beside(other, 9), at(HOME), tls::to_the_door()).await;
        assert!(stranger.is_err());
    }
    assert!(
        tls_from(beside(HOME, 5), at(HOME), tls::to_the_door())
            .await
            .is_ok()
    );

    // The host picks another. Whoever came over the old one is hung up on.
    let ours = baylee_party::versions();
    let mira = prove(at(HOME), host.code(), "Mira", &ours).await.unwrap();
    let mut there = Guest::enter(at(HOME), mira.clone()).await;
    let nowhere = Ipv4Addr::new(9, 9, 9, 9);
    let refused = host.order(Order::Network { address: nowhere }).await;
    assert_eq!(refused.unwrap_err(), Refusal::NotNow);
    let moved = host.order(Order::Network { address: COMPANY }).await;
    moved.unwrap();
    opened(&mut host, COMPANY).await;
    // She may read of something else before it ends.
    soon("the end of the old connection", async {
        while next_tell(&mut there.room).await.is_some() {}
    })
    .await;
    assert!(from(beside(HOME, 5), at(HOME)).await.is_err());
    assert!(come(beside(COMPANY, 9), at(COMPANY), &mira).await.is_ok());
    assert!(look(host.address).await.is_ok());

    // Its cable is pulled: the party waits, and does not move by itself.
    ip("link del corp0");
    host.wait_for(|door| door.heard == Heard::Waiting).await;
    assert!(from(beside(HOME, 5), at(HOME)).await.is_err());
    assert!(look(host.address).await.is_ok());
}
