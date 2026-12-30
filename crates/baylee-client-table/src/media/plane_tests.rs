//! An isolated copy of the publisher's directory. Nothing goes off this host.
use super::*;
use crate::vista::loops::plane::Movie;
use baylee_avif::Backend;
use std::{io::BufRead, net::TcpListener, time::Instant};

fn serve(slot: Rendition, file: Scene, bytes: &[u8], rate: u64, status: u16) -> Option<Vec<u8>> {
    let server = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let origin = format!("http://{}", server.local_addr().unwrap());
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let (mut client, _) = server.accept().unwrap();
            let mut reader = io::BufReader::new(&client).lines();
            let path = format!("{PLANE_PATH}/{}", slot.file_name(file));
            let request = reader.next().unwrap().unwrap();
            assert_eq!(request.split_whitespace().nth(1), Some(path.as_str()));
            while !reader.next().unwrap().unwrap().is_empty() {}
            write!(client, "HTTP/1.1 {status} Test\r\nConnection: close\r\nContent-Length: {}\r\nLocation: /wrong\r\n\r\n", bytes.len()).unwrap();
            let start = Instant::now();
            let mut n = 0;
            for block in bytes.chunks(8192) {
                n += block.len();
                if let Some(us) = (u64::try_from(n).unwrap() * 8).checked_div(rate) {
                    let due = Duration::from_micros(us);
                    std::thread::sleep(due.saturating_sub(start.elapsed()));
                }
                if client.write_all(block).is_err() { break; }
            }
        });
        read_plane(
            file,
            slot,
            usize::try_from(file.length).unwrap(),
            None,
            Some(&origin),
        )
    })
}

#[test]
fn only_a_complete_matching_body_reaches_a_decoder() {
    let slot = Rendition::SmallPoster;
    let file = Scene {
        digest: baylee_media::digest(b"abcd"),
        length: 4,
    };
    for (status, data) in [
        (200, &b"abc"[..]),
        (200, b"abcde"),
        (200, b"bad!"),
        (302, b"abcd"),
        (404, b"abcd"),
    ] {
        assert!(serve(slot, file, data, 0, status).is_none());
    }
    assert_eq!(serve(slot, file, b"abcd", 0, 200).unwrap(), b"abcd");
    let dir = std::env::temp_dir().join(uuid::Uuid::now_v7().to_string());
    let path = dir.join("held");
    for bytes in [&b"abcd"[..], b"abc", b"abcde", b"bad!"] {
        publish(&path, bytes).unwrap();
        assert_eq!(
            read_plane(file, slot, 4, Some(&path), None).is_some(),
            bytes == b"abcd"
        );
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
#[ignore = "set BAYLEE_PLANE_PACK to the reviewed public directory"]
fn packed_planes_on_loopback() {
    use Rendition::{Av1, Hevc, Poster, SmallAv1, SmallHevc, SmallPoster};
    let root = PathBuf::from(std::env::var_os("BAYLEE_PLANE_PACK").unwrap());
    let mut count = 0;
    for plane in &baseline().planes {
        for slot in Rendition::ALL {
            let file = plane.file(slot);
            let bytes = fs::read(root.join(slot.file_name(file))).unwrap();
            let load = |rate| serve(slot, file, &bytes, rate, 200).unwrap();
            let decode = |data| bevy::tasks::block_on(plane_still(data, slot)).unwrap();
            match slot {
                Poster | SmallPoster => {
                    let image = decode(load(0));
                    assert_eq!((image.width(), image.height()), slot.dimensions());
                    if plane.name == "Fields of Summer" {
                        let parse = |b: &[u8]| {
                            let (w, h) = slot.dimensions();
                            baylee_avif::poster_sample(b, &super::super::bounds(slot), w, h).is_ok()
                        };
                        let mut extra = bytes.clone();
                        let pos = extra.windows(4).position(|s| s == b"iinf").unwrap();
                        extra[pos + 9] = 2;
                        assert!(!parse(&extra));
                        assert!(serve(slot, file, &bytes[1..], 0, 200).is_none());
                        let mut wrong = bytes.clone();
                        wrong[0] ^= 1;
                        assert!(serve(slot, file, &wrong, 0, 200).is_none());
                        assert!(serve(slot, file, &[], 0, 404).is_none());
                        for rate in [1, 10, 50] {
                            let start = Instant::now();
                            let still = load(rate);
                            let read = start.elapsed();
                            let _image = decode(still);
                            eprintln!(
                                "{slot:?} {} bytes {rate} Mbit/s through digest {read:?} ready {:?}",
                                bytes.len(),
                                start.elapsed()
                            );
                        }
                    }
                }
                Av1 | SmallAv1 | Hevc | SmallHevc => {
                    let backend = if matches!(slot, Av1 | SmallAv1) {
                        Backend::HardwareAv1
                    } else {
                        Backend::HardwareHevc
                    };
                    assert!(Movie::read(load(0), backend, slot).is_some());
                    if plane.name == "Fields of Summer" {
                        assert!(serve(slot, file, &[], 0, 404).is_none());
                    }
                }
            }
            count += 1;
        }
    }
    eprintln!(
        "Verified {} files from {} planes",
        count,
        baseline().planes.len()
    );
}
