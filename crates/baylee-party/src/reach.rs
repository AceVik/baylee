//! Which networks this computer is on, and who reaches the party over one.
//!
//! Beside the own computer a party is on one network at a time, the one its host
//! sees and can change. It listens on this computer's address there and on no
//! other, and only to that network's own computers: a company's tunnel or a
//! second network on the same machine is not the party's, unless the host says
//! so. Guests type an IPv4 address, so there is no IPv6.

use baylee_party_wire::host::{Failure, HEARD_ON_NETWORKS, Heard, NetworkView, Reach};
use baylee_party_wire::limits::PEOPLE;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use sysinfo::MacAddr;
use tokio::net::{TcpListener, TcpStream};

/// Whether a party may be opened for `reach` here.
pub(crate) fn allowed(reach: Reach) -> Result<(), Failure> {
    allowed_where(HEARD_ON_NETWORKS, reach)
}

fn allowed_where(networks: bool, reach: Reach) -> Result<(), Failure> {
    match reach {
        Reach::Network if !networks => Err(Failure::System),
        Reach::Network | Reach::Computer => Ok(()),
    }
}

/// How many connections may wait to be accepted. More are the network's flood.
const WAITING: i32 = PEOPLE as i32 * 2;

/// Interfaces between a computer and its own virtual machines and containers.
/// Nobody else is there, so their addresses would only confuse.
const INSIDE: [&str; 7] = [
    "docker",
    "br-",
    "veth",
    "virbr",
    // Hyper-V: its own networks. One with a name somebody gave it may carry the
    // computer's real network.
    "vEthernet (Default Switch)",
    "vEthernet (WSL",
    "vEthernet (nat)",
];

/// The same by the number of the card: `VirtualBox` and `VMware`, on the computer that
/// runs the machines.
const INSIDE_CARDS: [&[u8]; 2] = [&[0x0a, 0x00, 0x27], &[0x00, 0x50, 0x56, 0xc0]];

/// How tunnels are called that look like a network card otherwise.
const TUNNELS: [&str; 9] = [
    "tun",
    "tap",
    "vpn",
    "wg",
    "ppp",
    "wireguard",
    "tailscale",
    "zerotier",
    "openvpn",
];

/// What a network looks like.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Looks {
    /// Like one people share a room with.
    Ordinary,
    /// Like a tunnel, by a sign that some networks at home have as well.
    Doubtful,
    /// Like a tunnel.
    Tunnel,
}

/// The numbers VPN programs give the cards they pretend to have: `TAP-Windows`, Cisco
/// `AnyConnect`, `GlobalProtect`, Pulse Secure.
const TUNNEL_CARDS: [&[u8]; 4] = [
    &[0x00, 0xff],
    &[0x00, 0x05, 0x9a],
    &[0x02, 0x50, 0x41],
    &[0x02, 0x05, 0x85],
];

/// What a network card carries in one piece. A tunnel wraps each piece in another
/// one, so its own are smaller.
const WHOLE_PIECE: u64 = 1500;

/// What the system says about an interface.
#[derive(Clone, Copy, Debug)]
struct Card {
    number: MacAddr,
    /// The most bytes in one piece; 0 when the system does not say.
    piece: u64,
}

impl Card {
    fn is_one_of(self, starts: &[&[u8]]) -> bool {
        starts.iter().any(|start| self.number.0.starts_with(start))
    }

    fn of_a_tunnel(self) -> bool {
        self.number == MacAddr::UNSPECIFIED || self.is_one_of(&TUNNEL_CARDS)
    }

    fn in_small_pieces(self) -> bool {
        (1..WHOLE_PIECE).contains(&self.piece)
    }
}

/// One network this computer is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Network {
    /// What the system calls the interface.
    pub name: String,
    pub address: Ipv4Addr,
    pub prefix: u8,
    pub looks: Looks,
}

/// The networks this computer is on now, the likely one first and those of a
/// bare cable between two computers after the others; tunnels last. Asks the
/// system: not on a thread that serves anybody.
pub(crate) fn networks() -> Vec<Network> {
    let Ok(networks) = sysinfo::Networks::new_with_refreshed_list() else {
        return Vec::new();
    };
    let all = networks
        .iter()
        .flat_map(|(name, network)| {
            let name = name.to_string_lossy();
            let card = Card {
                number: network.mac_address(),
                piece: network.mtu(),
            };
            network
                .ip_networks()
                .iter()
                .filter_map(|one| Network::found(&name, card, one.addr, one.prefix))
                .collect::<Vec<_>>()
        })
        .collect();
    sorted(all, preferred())
}

/// The address this computer would speak from to the rest of the world: the
/// network people mean. Nothing is sent for this.
fn preferred() -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    // An address for examples (RFC 5737). Connecting only picks a route.
    socket.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(address) => Some(address),
        IpAddr::V6(_) => None,
    }
}

fn sorted(mut all: Vec<Network>, preferred: Option<Ipv4Addr>) -> Vec<Network> {
    all.sort_by_key(|one| {
        (
            one.looks,
            one.address.is_link_local(),
            Some(one.address) != preferred,
            one.address,
        )
    });
    all.dedup_by_key(|one| one.address);
    all
}

impl Network {
    /// `None` for what nobody else is on, and for IPv6.
    fn found(name: &str, card: Card, address: IpAddr, prefix: u8) -> Option<Self> {
        let IpAddr::V4(address) = address else {
            return None;
        };
        let nobody = address.is_loopback()
            || address.is_unspecified()
            || !NEIGHBOURS.contains(&prefix)
            || card.is_one_of(&INSIDE_CARDS)
            || INSIDE.iter().any(|start| name.starts_with(start));
        let called = name.to_lowercase();
        (!nobody).then(|| Self {
            name: name.to_owned(),
            address,
            prefix,
            looks: if card.of_a_tunnel() || TUNNELS.iter().any(|tunnel| called.contains(tunnel)) {
                Looks::Tunnel
            } else if prefix <= WIDE || card.in_small_pieces() {
                Looks::Doubtful
            } else {
                Looks::Ordinary
            },
        })
    }

    /// Whether `peer` is on it. So a computer with a public address does not
    /// have its party on the internet, whatever stands between them or does not.
    pub fn holds(&self, peer: IpAddr) -> bool {
        match peer.to_canonical() {
            IpAddr::V4(peer) if NEIGHBOURS.contains(&self.prefix) => {
                (self.address.to_bits() ^ peer.to_bits()) >> (32 - u32::from(self.prefix)) == 0
            }
            _ => false,
        }
    }

    pub fn view(&self, open: Option<Ipv4Addr>) -> NetworkView {
        NetworkView {
            name: self.name.clone(),
            address: self.address,
            tunnel: self.looks != Looks::Ordinary,
            open: open == Some(self.address),
        }
    }
}

/// The networks with room for somebody else, up to the widest private one
/// (`10.0.0.0/8`).
const NEIGHBOURS: std::ops::RangeInclusive<u8> = 8..=30;

/// One this wide is more often a tunnel than a home, so its host picks it.
const WIDE: u8 = 15;

/// Which network the party is on.
#[derive(Debug, Default)]
pub(crate) struct Choice {
    /// The interface, once there was one, and this computer's address there. It is
    /// kept while it is gone: a party does not move to another network because a
    /// cable was pulled.
    on: Option<(String, Ipv4Addr)>,
    /// Several could be the one. Only the host says which, even when one of them is
    /// left alone later: that one may be the company's.
    asks: bool,
}

impl Choice {
    /// The host's own choice. `false`: there is no such network.
    pub fn pick(&mut self, address: Ipv4Addr, all: &[Network]) -> bool {
        let picked = all.iter().find(|one| one.address == address);
        if let Some(picked) = picked {
            self.on = Some((picked.name.clone(), address));
        }
        picked.is_some()
    }

    /// The network as things stand. Only the one ordinary network there is comes by
    /// itself. A tunnel can look like a card, and the way out may lead through it or
    /// not, so no rule tells it from the network at home.
    pub fn of<'a>(&mut self, all: &'a [Network]) -> Option<&'a Network> {
        let Some((name, address)) = &self.on else {
            if self.asks {
                return None;
            }
            let mut possible = all.iter().filter(|one| one.looks != Looks::Tunnel);
            let likely = possible.next()?;
            // A bare cable, or a card nobody answers on, is no rival to a network.
            let bare = |one: &Network| one.address.is_link_local();
            let doubtful = likely.looks == Looks::Doubtful;
            if doubtful
                || possible
                    .any(|one| bare(one) == bare(likely) && !likely.holds(one.address.into()))
            {
                self.asks = true;
                return None;
            }
            self.on = Some((likely.name.clone(), likely.address));
            return Some(likely);
        };
        let there = || all.iter().filter(|one| one.name == *name);
        // The router may give it another address.
        there()
            .find(|one| one.address == *address)
            .or_else(|| there().next())
    }

    /// What the host reads while the party is on `heard`.
    pub fn standing(&self, heard: Option<&Network>, all: &[Network]) -> Heard {
        match (heard, &self.on) {
            (Some(_), _) => Heard::Network,
            (None, Some(_)) => Heard::Waiting,
            (None, None) if all.is_empty() => Heard::Nowhere,
            (None, None) => Heard::Choose,
        }
    }
}

/// A listening socket for this computer or for one network.
pub(crate) struct Door {
    socket: TcpListener,
    network: Option<Network>,
}

impl Door {
    /// The own computer's.
    pub fn of_this_computer(port: u16) -> io::Result<Self> {
        Ok(Self {
            socket: listener((Ipv4Addr::LOCALHOST, port).into())?,
            network: None,
        })
    }

    /// A network's, on this computer's address there.
    pub fn of(network: Network, port: u16) -> io::Result<Self> {
        Ok(Self {
            socket: listener((network.address, port).into())?,
            network: Some(network),
        })
    }

    pub fn port(&self) -> io::Result<u16> {
        Ok(self.socket.local_addr()?.port())
    }

    /// Whoever comes next and may. `None`: they may not, or the system could not.
    pub async fn accept(&self) -> io::Result<Option<(TcpStream, IpAddr)>> {
        let (stream, from) = std::future::poll_fn(|context| {
            crate::engine::without_a_child(|| {
                self.socket.poll_accept(context).map(|accepted| {
                    let (stream, from) = accepted?;
                    keep_to_ourselves(&stream)?;
                    Ok::<_, io::Error>((stream, from))
                })
            })
        })
        .await?;
        let from = from.ip().to_canonical();
        // The address they spoke to is this socket's, so it is this network
        // they came over, or one that forwards to it: then they are none of its
        // own.
        let near = match &self.network {
            None => from.is_loopback(),
            Some(network) => network.holds(from),
        };
        Ok(near.then_some((stream, from)))
    }
}

/// Whether taking a connection failed because of whoever made it: some systems say
/// so when it was reset before it was taken. Anybody can do that as often as they
/// like, so nobody waits because of it.
pub(crate) fn left(error: &io::Error) -> bool {
    use io::ErrorKind::{
        ConnectionAborted, ConnectionRefused, ConnectionReset, HostUnreachable, Interrupted,
        NetworkUnreachable, NotConnected, TimedOut,
    };
    matches!(
        error.kind(),
        ConnectionAborted
            | ConnectionRefused
            | ConnectionReset
            | HostUnreachable
            | Interrupted
            | NetworkUnreachable
            | NotConnected
            | TimedOut
    )
}

fn listener(address: SocketAddr) -> io::Result<TcpListener> {
    use socket2::{Domain, Protocol, Socket, Type};
    let socket = Socket::new(
        Domain::for_address(address),
        Type::STREAM,
        Some(Protocol::TCP),
    )?;
    keep_the_address(&socket)?;
    socket.set_nonblocking(true)?;
    socket.bind(&address.into())?;
    socket.listen(WAITING)?;
    TcpListener::from_std(socket.into())
}

/// On Windows any program could take an address that is in use, unless its owner says
/// that it is theirs alone.
#[cfg(windows)]
fn keep_the_address(socket: &socket2::Socket) -> io::Result<()> {
    socket.set_exclusive_address(true)
}

/// Everywhere else nobody can while we listen, and a party opened again finds its port,
/// although old connections linger.
#[cfg(not(windows))]
fn keep_the_address(socket: &socket2::Socket) -> io::Result<()> {
    socket.set_reuse_address(true)
}

/// Windows hands an accepted socket on to every process started later. An engine
/// must not hold a guest's connection: it has no business with the network, and
/// the connection would outlive its end here.
#[cfg(windows)]
fn keep_to_ourselves(stream: &TcpStream) -> io::Result<()> {
    socket2::SockRef::from(stream).set_no_inherit(true)
}

/// Everywhere else a child process gets no socket it was not given.
#[cfg(not(windows))]
#[allow(clippy::unnecessary_wraps)] // the same shape as on Windows
fn keep_to_ourselves(_: &TcpStream) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARD: Card = Card {
        number: MacAddr([2, 0, 0, 0, 0, 7]),
        piece: 1500,
    };

    fn network(name: &str, address: &str, prefix: u8) -> Network {
        Network::found(name, CARD, address.parse().unwrap(), prefix).unwrap()
    }

    #[test]
    fn only_a_networks_own_computers_get_in() {
        let home = network("eth0", "192.168.0.20", 24);
        // A university's network: public addresses, and still one's own.
        let public = network("eth0", "141.30.7.9", 22);
        for (network, near) in [
            (&home, "192.168.0.99"),
            (&home, "192.168.0.20"),
            (&home, "::ffff:192.168.0.7"),
            (&public, "141.30.4.1"),
        ] {
            assert!(network.holds(near.parse().unwrap()), "{near}");
        }
        for (network, far) in [
            // Private like its own, and still another network.
            (&home, "192.168.1.99"),
            (&home, "10.8.0.6"),
            (&home, "172.16.0.1"),
            (&home, "169.254.3.4"),
            (&home, "127.0.0.1"),
            (&home, "8.8.8.8"),
            (&home, "fe80::1"),
            (&public, "141.30.8.1"),
        ] {
            assert!(!network.holds(far.parse().unwrap()), "{far}");
        }
        // Some homes are this wide. The host has to say so.
        let wide = network("eth0", "10.0.0.1", 8);
        assert!(wide.looks == Looks::Doubtful && wide.holds("10.200.0.1".parse().unwrap()));
        assert!(!wide.holds("11.0.0.1".parse().unwrap()));
        // Nobody could come over these, so nobody is offered them.
        for (address, prefix) in [
            ("5.6.7.8", 0),
            ("10.0.0.1", 7),
            ("10.9.0.2", 31),
            ("100.101.102.103", 32),
        ] {
            let address = address.parse().unwrap();
            assert_eq!(Network::found("eth0", CARD, address, prefix), None);
        }
    }

    /// By hand, on a system the tests are not run on: `cargo test -p baylee-party
    /// what_this_computer_is_on -- --ignored --nocapture`.
    #[test]
    #[ignore = "says what this computer is on, for somebody who knows"]
    fn what_this_computer_is_on() {
        let networks = networks();
        println!("{networks:#?}");
        assert!(!networks.is_empty());
    }

    #[test]
    fn a_tunnel_is_known_by_its_missing_card_or_its_name() {
        let numbered = |start: &[u8]| {
            let mut number = CARD.number;
            number.0[..start.len()].copy_from_slice(start);
            Card { number, ..CARD }
        };
        let none = Card {
            number: MacAddr::UNSPECIFIED,
            ..CARD
        };
        let address: IpAddr = "10.8.0.2".parse().unwrap();
        for (name, card) in [
            ("utun4", none),
            ("Company", none),
            ("wg0", CARD),
            ("OpenVPN TAP-Windows6", CARD),
            ("Tailscale", CARD),
            ("Ethernet 4", numbered(&[0x00, 0xff])),
            ("Ethernet 4", numbered(&[0x00, 0x05, 0x9a])),
        ] {
            let found = Network::found(name, card, address, 24).unwrap();
            assert_eq!(found.looks, Looks::Tunnel, "{name}");
        }
        for name in ["eth0", "Wi-Fi", "Ethernet 3", "en0", "wlp3s0"] {
            assert_eq!(
                network(name, "10.8.0.2", 24).looks,
                Looks::Ordinary,
                "{name}"
            );
        }
        // Small pieces are a sign, and what the system does not say is none.
        for (piece, looks) in [
            (1420, Looks::Doubtful),
            (0, Looks::Ordinary),
            (9000, Looks::Ordinary),
        ] {
            let card = Card { piece, ..CARD };
            let found = Network::found("eth0", card, address, 24).unwrap();
            assert_eq!(found.looks, looks, "{piece}");
        }
        assert_eq!(Network::found("docker0", CARD, address, 24), None);
        for (name, offered) in [
            ("vEthernet (WSL (Hyper-V firewall))", false),
            ("vEthernet (Switch)", true),
        ] {
            assert_eq!(
                Network::found(name, CARD, address, 24).is_some(),
                offered,
                "{name}"
            );
        }
        let machines = numbered(&[0x0a, 0x00, 0x27]);
        assert_eq!(Network::found("Ethernet 2", machines, address, 24), None);
        assert_eq!(
            Network::found("eth0", CARD, "fe80::1".parse().unwrap(), 64),
            None
        );
    }

    #[test]
    fn the_likely_network_comes_first_and_a_tunnel_last_even_if_everything_goes_there() {
        let all = [
            network("wg0", "10.8.0.2", 24),
            network("eth1", "169.254.7.7", 16),
            network("wlan0", "192.168.7.3", 24),
            network("eth0", "192.168.0.20", 24),
        ];
        let names = |preferred: &str| {
            let sorted = sorted(all.to_vec(), Some(preferred.parse().unwrap()));
            sorted.into_iter().map(|one| one.name).collect::<Vec<_>>()
        };
        assert_eq!(names("192.168.7.3"), ["wlan0", "eth0", "eth1", "wg0"]);
        assert_eq!(names("10.8.0.2"), ["eth0", "wlan0", "eth1", "wg0"]);
    }

    #[test]
    fn whoever_resets_a_connection_makes_nobody_wait() {
        for theirs in [
            io::ErrorKind::ConnectionAborted,
            io::ErrorKind::ConnectionReset,
        ] {
            assert!(left(&theirs.into()));
        }
        // No more file handles: asking again at once would only spin.
        #[cfg(unix)]
        assert!(!left(&io::Error::from_raw_os_error(24)));
        assert!(!left(&io::ErrorKind::OutOfMemory.into()));
    }

    #[test]
    fn a_party_stays_on_its_network_and_takes_a_tunnel_only_by_hand() {
        let home = network("eth0", "192.168.0.20", 24);
        let wifi = network("wlan0", "192.168.0.31", 24);
        let tunnel = network("wg0", "10.8.0.2", 24);
        let cable = network("eth1", "169.254.7.7", 16);
        let mut choice = Choice::default();
        assert_eq!(choice.standing(None, &[]), Heard::Nowhere);
        let only_a_tunnel = std::slice::from_ref(&tunnel);
        assert_eq!(choice.of(only_a_tunnel), None);
        assert_eq!(choice.standing(None, only_a_tunnel), Heard::Choose);
        // Two cards on the network at home are one network.
        let all = [home.clone(), wifi.clone(), cable, tunnel.clone()];
        assert_eq!(choice.of(&all), Some(&home));
        assert_eq!(choice.standing(Some(&home), &all), Heard::Network);
        // The cable is out: it waits for it, with another address or not.
        let rest = [wifi.clone(), tunnel.clone()];
        assert_eq!(choice.of(&rest), None);
        assert_eq!(choice.standing(None, &rest), Heard::Waiting);
        let moved = network("eth0", "192.168.0.77", 24);
        assert_eq!(choice.of(&[wifi, moved.clone()]), Some(&moved));
        assert!(choice.pick(tunnel.address, &all));
        assert_eq!(choice.of(&all), Some(&tunnel));
        assert!(!choice.pick(Ipv4Addr::new(1, 2, 3, 4), &all));
        assert_eq!(choice.of(&all), Some(&tunnel));
    }

    #[test]
    fn of_two_ordinary_networks_only_the_host_says_which() {
        let home = network("eth0", "192.168.0.20", 24);
        let company = network("Ethernet 4", "10.20.30.40", 24);
        let all = [home.clone(), company.clone()];
        for preferred in [&home, &company] {
            let mut choice = Choice::default();
            let sorted = sorted(all.to_vec(), Some(preferred.address));
            assert_eq!(choice.of(&sorted), None);
            assert_eq!(choice.standing(None, &sorted), Heard::Choose);
            // The Wi-Fi drops out: what is left is not taken for it.
            let left = std::slice::from_ref(&company);
            assert_eq!(choice.of(left), None);
            assert_eq!(choice.standing(None, left), Heard::Choose);
            assert!(choice.pick(home.address, &all));
            assert_eq!(choice.of(&sorted), Some(&home));
        }
    }

    #[test]
    fn a_doubtful_network_is_asked_about_and_makes_its_neighbour_doubtful() {
        let company = network("Ethernet 4", "10.20.30.40", 24);
        let small = Card {
            piece: 1492,
            ..CARD
        };
        let home = Network::found("eth0", small, "192.168.0.20".parse().unwrap(), 24).unwrap();
        let wide = network("eth0", "10.0.0.20", 8);
        for all in [
            vec![home.clone()],
            vec![company.clone(), home],
            vec![company, wide],
        ] {
            let mut choice = Choice::default();
            let all = sorted(all, None);
            assert_eq!(choice.of(&all), None);
            assert_eq!(choice.standing(None, &all), Heard::Choose);
        }
    }

    /// Neither of the party's two sockets: both come out of `listener`.
    #[tokio::test]
    async fn no_other_program_takes_the_port_over() {
        use socket2::{Domain, Protocol, Socket, Type};
        let door = Door::of_this_computer(0).unwrap();
        let there = SocketAddr::from((Ipv4Addr::LOCALHOST, door.port().unwrap()));
        let other = Socket::new(Domain::IPV4, Type::STREAM, Some(Protocol::TCP)).unwrap();
        // What such a program would ask for.
        other.set_reuse_address(true).unwrap();
        assert!(other.bind(&there.into()).is_err());
        #[cfg(windows)]
        assert!(
            socket2::SockRef::from(&door.socket)
                .exclusive_address()
                .unwrap()
        );
    }

    #[tokio::test]
    async fn a_party_opened_again_finds_its_port() {
        let door = Door::of_this_computer(0).unwrap();
        let there = (Ipv4Addr::LOCALHOST, door.port().unwrap());
        let (guest, accepted) = tokio::join!(TcpStream::connect(there), door.accept());
        let (mut guest, (accepted, _)) = (guest.unwrap(), accepted.unwrap().unwrap());
        // The party hangs up first, so its end is the one that lingers.
        drop((accepted, door));
        let mut rest = Vec::new();
        let end = tokio::io::AsyncReadExt::read_to_end(&mut guest, &mut rest);
        end.await.unwrap();
        drop(guest);
        Door::of_this_computer(there.1).unwrap();
    }

    /// Windows gives a child what it inherits, an accepted connection too. Then the
    /// guest would wait for as long as the child lives.
    #[tokio::test]
    async fn a_child_holds_no_connection_open() {
        let door = Door::of_this_computer(0).unwrap();
        let there = (Ipv4Addr::LOCALHOST, door.port().unwrap());
        let (guest, accepted) = tokio::join!(TcpStream::connect(there), door.accept());
        let (mut guest, (accepted, _)) = (guest.unwrap(), accepted.unwrap().unwrap());
        let (program, words) = if cfg!(windows) {
            ("ping", &["-n", "60", "127.0.0.1"][..])
        } else {
            ("sleep", &["60"][..])
        };
        let mut child = std::process::Command::new(program)
            .args(words)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        drop((accepted, door));
        let mut rest = Vec::new();
        let end = tokio::io::AsyncReadExt::read_to_end(&mut guest, &mut rest);
        let end = tokio::time::timeout(std::time::Duration::from_secs(10), end).await;
        let refused = TcpStream::connect(there).await.is_err();
        let alive = child.try_wait().unwrap().is_none();
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(alive, "the child was there all along");
        assert!(end.is_ok(), "the connection stayed open");
        assert!(refused, "the port stayed open");
    }

    #[test]
    fn a_system_that_was_not_tried_keeps_the_party_to_its_computer() {
        assert_eq!(allowed_where(false, Reach::Network), Err(Failure::System));
        assert_eq!(allowed_where(false, Reach::Computer), Ok(()));
        assert_eq!(allowed_where(true, Reach::Network), Ok(()));
        // Every system is tried, Windows too.
        assert_eq!(allowed(Reach::Network), Ok(()));
    }
}
