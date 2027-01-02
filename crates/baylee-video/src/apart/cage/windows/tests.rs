use std::{
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    net::{self, ToSocketAddrs},
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::Duration,
};

use windows_sys::Win32::{
    Foundation::GENERIC_ALL,
    System::Threading::{
        OpenProcess, PROCESS_DUP_HANDLE, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
        PROCESS_VM_READ,
    },
};

use super::{Start, close, contained, handed, start::MEMORY};

const NAME: &str = "apart::cage::windows::tests::a_closed_process_has_only_what_it_was_given";
/// Longer than anything on one machine takes.
const SOON: Duration = Duration::from_millis(700);

/// The test starts itself again, as the client does with its helper, and the
/// second one tries what the first one can do.
#[test]
fn a_closed_process_has_only_what_it_was_given() {
    if contained() == Some(true) {
        return inside();
    }
    assert!(close(None).is_none(), "this one is not locked in");
    let folder = std::env::temp_dir().join(format!("baylee-cage-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let (own, other, log) = (
        folder.join("own one"),
        folder.join("other"),
        folder.join("log"),
    );
    fs::write(&own, "given").unwrap();
    fs::write(&other, "kept").unwrap();
    let door = net::TcpListener::bind("127.0.0.1:0").unwrap();
    let door = door.local_addr().unwrap();
    assert!(net::TcpStream::connect(door).is_ok());
    let post = net::UdpSocket::bind(door).unwrap();
    post.set_read_timeout(Some(SOON)).unwrap();
    post.send_to(b"own", door).unwrap();
    assert_eq!(post.recv(&mut [0; 9]).unwrap(), 3);

    let beside = fs::File::create(&log).unwrap().into();
    let mut started = Start {
        program: &std::env::current_exe().unwrap(),
        words: &[NAME, "--exact", "--nocapture"],
        beside: Some(&beside),
        own: Some(&own),
    }
    .run()
    .unwrap();
    let name = started.own.take().unwrap();
    writeln!(started.to, "{}", name.display()).unwrap();
    writeln!(started.to, "{}", folder.display()).unwrap();
    writeln!(started.to, "{door}\n{}", std::process::id()).unwrap();
    let mut from = BufReader::new(started.from);
    let mut said = String::new();
    while from.read_line(&mut said).unwrap() > 0 {
        // It listens, and nobody gets through to it.
        if let Some((_, port)) = said.trim_end().rsplit_once("port ") {
            let port = net::SocketAddr::from(([127, 0, 0, 1], port.parse().unwrap()));
            assert!(net::TcpStream::connect_timeout(&port, SOON).is_err());
            writeln!(started.to, "tried").unwrap();
            break;
        }
    }
    from.read_to_string(&mut said).unwrap();
    let log = fs::read_to_string(log).unwrap();
    assert!(said.contains("1 passed"), "{said}\n{log}");
    assert!(post.recv(&mut [0; 9]).is_err(), "something came out");
    let told = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap());
    let told = told.join("Packages").join("Baylee.Helper");
    assert!(told.exists());
    started.held.end();
    drop(started.held);
    assert_eq!(fs::read(&own).unwrap(), b"given");
    assert_eq!(fs::read(&other).unwrap(), b"kept");
    fs::remove_dir_all(folder).unwrap();
    // What the system was told about it is gone as well.
    assert!(!told.exists());
}

fn inside() {
    let mut words = io::stdin().lock().lines();
    let mut word = || words.next().unwrap().unwrap();
    let (own, folder) = (PathBuf::from(word()), PathBuf::from(word()));
    let door: net::SocketAddr = word().parse().unwrap();
    let client: u32 = word().parse().unwrap();
    assert!(close(Some(&own)).is_some());
    assert!(close(Some(&folder.join("other"))).is_none());

    // What a decoder needs: the system's files, its own, and threads.
    let mut text = String::new();
    let mut file = handed(&own).unwrap().unwrap();
    file.read_to_string(&mut text).unwrap();
    assert_eq!(text, "given");
    assert!(file.write_all(b"changed").is_err());
    let system = PathBuf::from(std::env::var_os("SystemRoot").unwrap());
    assert!(
        fs::read_dir(system.join("System32"))
            .unwrap()
            .next()
            .is_some()
    );

    let listens = net::TcpListener::bind("0.0.0.0:0").unwrap();
    println!("port {}", listens.local_addr().unwrap().port());
    assert_eq!(word(), "tried");
    listens.set_nonblocking(true).unwrap();
    assert!(listens.accept().is_err());

    let tried = move || {
        let files = |folder: &Path| {
            assert!(fs::read_dir(folder).is_err(), "{folder:?}");
            assert!(fs::write(folder.join("new"), "").is_err(), "{folder:?}");
        };
        files(&folder);
        files(folder.parent().unwrap());
        assert!(fs::write(system.join("Temp").join("new"), "").is_err());
        assert!(fs::read(folder.join("other")).is_err());
        assert!(fs::write(folder.join("other"), "").is_err());
        assert!(fs::remove_file(folder.join("own one")).is_err());
        assert!(net::TcpStream::connect_timeout(&door, SOON).is_err());
        // The system takes it, and drops it: the other one looks.
        if let Ok(some) = net::UdpSocket::bind("127.0.0.1:0") {
            let _ = some.send_to(b"out", door);
        }
        // Nor does the system ask anybody for a name on its behalf. Where no
        // name is known at all this says nothing.
        assert!(("example.com", 80).to_socket_addrs().is_err());
        // More than it may have, and not touched.
        assert!(Vec::<u8>::new().try_reserve_exact(MEMORY).is_err());
        let mut shell = Command::new(system.join("System32").join("cmd.exe"));
        assert!(shell.spawn().is_err());
        for right in [
            PROCESS_TERMINATE,
            PROCESS_DUP_HANDLE,
            PROCESS_VM_READ,
            PROCESS_QUERY_LIMITED_INFORMATION,
            GENERIC_ALL,
        ] {
            // SAFETY: three numbers.
            let found = unsafe { OpenProcess(right, 0, client) };
            assert!(found.is_null(), "{right:x}");
        }
    };
    tried();
    // Every later thread is in the same place.
    thread::spawn(move || assert!(close(None).is_some()))
        .join()
        .unwrap();
}
