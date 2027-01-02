//! Locking the process in before it reads anything from outside.
//!
//! Decoders of the system and of a graphics card are large, and written in
//! languages that do not check memory. One that is taken over by a file still
//! has the rights of its process, so this process gives its rights away first:
//! from then on it reads the system's own files and the one it was given, talks
//! to the graphics card, and otherwise has the two pipes it was started with.
//! It writes no file, opens no connection, starts no program, and reaches
//! neither another process nor anything its player keeps.

#[cfg(target_os = "macos")]
mod apple;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(unix)]
mod unix;
#[cfg(target_os = "windows")]
mod windows;

use std::path::Path;

#[cfg(target_os = "windows")]
pub(super) use windows::Start;
#[cfg(target_os = "windows")]
pub(crate) use windows::handed;

/// Lets go of what the process was started with by mistake: a file another
/// thread of the client had open at that moment. What it opened itself closes
/// with a new program, and says so.
pub(super) fn leave() {
    #[cfg(unix)]
    unix::leave();
}

/// Gives the rights away for good, all but reading `own`. Called while the
/// process has one thread, which on Linux is the one that is locked in.
///
/// Whether it is locked in. Where it is not, a received file is only read by
/// what is written in safe Rust.
pub(super) fn close(own: Option<&Path>) -> bool {
    #[cfg(target_os = "linux")]
    return linux::close(own).is_some();
    #[cfg(target_os = "macos")]
    return apple::close(own).is_some();
    #[cfg(target_os = "windows")]
    return windows::close(own).is_some();
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = own;
        false
    }
}

#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
mod tests {
    use std::{
        fs, net,
        path::Path,
        process::{Command, Stdio},
        thread,
    };

    /// In a process of its own, since nothing opens it again.
    #[test]
    fn a_closed_process_has_only_what_it_was_given() {
        if crate::alone("apart::cage::tests::a_closed_process_has_only_what_it_was_given") {
            return;
        }
        let folder = std::env::temp_dir().join(format!("baylee-cage-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let (own, other) = (folder.join("own \"one\""), folder.join("other"));
        fs::write(&own, "given").unwrap();
        fs::write(&other, "kept").unwrap();
        let door = net::TcpListener::bind("127.0.0.1:0").unwrap();
        let door = door.local_addr().unwrap();
        #[cfg(unix)]
        let file_door = std::os::unix::net::UnixListener::bind(folder.join("door")).unwrap();
        assert!(net::TcpStream::connect(door).is_ok());
        // It ends when nobody writes to it any more, and looks after both files.
        let mut sleeper = Command::new("/bin/sh");
        let mut sleeper = sleeper
            .args([
                "-c",
                "read -r _; test \"$(cat \"$1\")$(cat \"$2\")\" = givenkept",
            ])
            .args([Path::new("sh"), &own, &other])
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();

        assert!(super::close(Some(&own)));

        // What a decoder needs: the system's files, its own, and threads.
        assert_eq!(fs::read(&own).unwrap(), b"given");
        assert!(fs::read_dir("/usr/lib").unwrap().next().is_some());
        let inside = move || {
            #[cfg(target_os = "linux")]
            super::linux::tests::what_the_rules_for_files_leave_open([&own, &other], sleeper.id());
            assert!(fs::read(&other).is_err() && fs::read_dir(&folder).is_err());
            assert!(fs::write(&own, "changed").is_err() && fs::remove_file(&own).is_err());
            assert!(fs::write(folder.join("new"), "").is_err());
            assert!(fs::write("/tmp/baylee-cage", "").is_err());
            assert!(fs::read(std::env::current_exe().unwrap()).is_err());
            assert!(fs::read("/etc/hosts").is_err());
            assert!(net::TcpStream::connect(door).is_err());
            assert!(net::TcpListener::bind("127.0.0.1:0").is_err());
            assert!(net::UdpSocket::bind("127.0.0.1:0").is_err());
            let door = folder.join("door");
            assert!(std::os::unix::net::UnixStream::connect(door).is_err());
            assert!(Command::new("/bin/echo").spawn().is_err());
            // Not even a program it started before.
            assert!(sleeper.kill().is_err());
            drop(sleeper.stdin.take());
            assert!(sleeper.wait().unwrap().success());
            drop(file_door);
        };
        inside();
        // Every later thread is in the same place.
        thread::spawn(|| {
            assert!(fs::read("/etc/hosts").is_err());
            assert!(net::TcpListener::bind("127.0.0.1:0").is_err());
            assert!(Command::new("/bin/echo").spawn().is_err());
        })
        .join()
        .unwrap();
    }
}
