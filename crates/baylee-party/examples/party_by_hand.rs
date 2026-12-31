//! A party between two computers by hand, for `docs/play/lan-party.md` §"To
//! try on Windows": `party_by_hand host [address] | join <address>`.
//!
//! `host` starts the real program beside this one's folder and shows what a host's
//! client would, until Ctrl+C. With several networks it says so, and `address` picks
//! one. `join` asks for the code, comes in and leaves.

use baylee_party_guest::{enter, look, prove, typed};
use baylee_party_trust::JoinCode;
use baylee_party_wire::host::{self, Begin, Door, FromParty, Heard, News, Order, Ordered, Reach};
use baylee_party_wire::limits::PORT;
use baylee_party_wire::opening::Place;
use baylee_party_wire::room::Tell;
use futures_util::StreamExt as _;
use std::error::Error;
use std::io::{Read, Write};
use std::net::Ipv4Addr;
use std::process::{Command, Stdio};

fn main() -> Result<(), Box<dyn Error>> {
    let words: Vec<_> = std::env::args().skip(1).collect();
    let words: Vec<_> = words.iter().map(String::as_str).collect();
    match words[..] {
        ["host"] => open(None),
        ["host", address] => open(Some(address.parse()?)),
        ["join", address] => tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()?
            .block_on(join(address)),
        _ => Err("party_by_hand host [address] | join <address>".into()),
    }
}

fn open(wanted: Option<Ipv4Addr>) -> Result<(), Box<dyn Error>> {
    let here = std::env::current_exe()?;
    let folder = here.parent().and_then(|examples| examples.parent());
    let program = folder
        .ok_or("no folder")?
        .join(format!("baylee-party{}", std::env::consts::EXE_SUFFIX));
    let mut party = Command::new(program)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut orders = party.stdin.take().ok_or("no pipe")?;
    let mut news = party.stdout.take().ok_or("no pipe")?;
    let begin = Begin {
        versions: baylee_party::versions(),
        name: "Trial".into(),
        host: "Host".into(),
        reach: Reach::Network,
        port: PORT,
    };
    send(&mut orders, &host::write(&begin)?)?;
    let mut picked = false;
    loop {
        match FromParty::read(&receive(&mut news)?)? {
            FromParty::News(News::Failed(why)) => {
                println!("no party: {why:?}");
                return Ok(());
            }
            FromParty::News(News::Door(door)) => {
                show(&door);
                if let (Heard::Choose, Some(address), false) = (door.heard, wanted, picked) {
                    picked = true;
                    let order = Order::Network { address };
                    send(&mut orders, &host::write(&Ordered { id: 1, order })?)?;
                }
            }
            FromParty::News(News::Came { address, .. }) => println!("somebody came from {address}"),
            FromParty::News(News::Refused { why, .. }) => println!("refused: {why:?}"),
            FromParty::News(_) | FromParty::Record { .. } => {}
        }
    }
}

fn show(door: &Door) {
    println!("heard: {:?}", door.heard);
    for one in &door.networks {
        let open = if one.open {
            "  <- guests type this"
        } else {
            ""
        };
        let vpn = if one.tunnel { "  looks like a VPN" } else { "" };
        println!("  {} on {}{vpn}{open}", one.address, one.name);
    }
    if let Some(code) = &door.code {
        println!("  code {}", code.0);
    }
}

async fn join(address: &str) -> Result<(), Box<dyn Error>> {
    let address = typed(address).ok_or("not an address")?;
    let hello = look(address).await?;
    println!("a party answers, {:?}", hello.standing);
    println!("the code:");
    let mut code = String::new();
    std::io::stdin().read_line(&mut code)?;
    let code = JoinCode::typed(code.trim()).ok_or("not a code")?;
    let inside = prove(address, code, "Guest", &baylee_party::versions()).await?;
    let mut room = enter(address, &inside, Place::Room).await?;
    let first = room.next().await.ok_or("closed")??;
    let Tell::Party(party) = Tell::read(first.to_text()?)? else {
        return Err("no party in the first message".into());
    };
    println!("in: {} people are here", party.people.len());
    Ok(())
}

fn send(pipe: &mut impl Write, message: &[u8]) -> Result<(), Box<dyn Error>> {
    pipe.write_all(&u32::try_from(message.len())?.to_be_bytes())?;
    pipe.write_all(message)?;
    Ok(pipe.flush()?)
}

fn receive(pipe: &mut impl Read) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut length = [0; 4];
    pipe.read_exact(&mut length)?;
    let mut message = vec![0; u32::from_be_bytes(length) as usize];
    pipe.read_exact(&mut message)?;
    Ok(message)
}
