//! Landlock says which files there are, and a filter of system calls leaves
//! out what no decoder needs. Both hold for every thread started later.
// Each call is one the kernel documents, with memory that outlives it.
#![allow(unsafe_code)]

use std::{
    ffi::c_void,
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::{ffi::OsStrExt, fs::OpenOptionsExt},
    },
    path::Path,
};

use libc::{c_long, c_ulong, sock_filter, sock_fprog};

/// Files and folders that decoders and drivers read.
const READ: [&str; 21] = [
    "/usr",
    "/lib",
    "/lib64",
    "/opt",
    "/nix/store",
    "/gnu/store",
    "/app",
    "/run/opengl-driver",
    "/run/current-system",
    "/etc/alternatives",
    "/etc/drirc",
    "/etc/glvnd",
    "/etc/ld.so.cache",
    "/etc/localtime",
    "/sys",
    "/proc/cpuinfo",
    "/proc/devices",
    "/proc/driver",
    "/proc/filesystems",
    "/proc/meminfo",
    "/proc/sys/vm",
];

/// What they also write to, and ask things of: the graphics card.
const DEVICES: [&str; 2] = ["/dev/dri", "/dev/null"];

// include/uapi/linux/landlock.h
const WRITE_FILE: u64 = 1 << 1;
const READ_FILE: u64 = 1 << 2;
const READ_DIR: u64 = 1 << 3;
/// Everything the first version knew: run, write, read, list, remove, make.
const FIRST: u64 = (1 << 13) - 1;
const REFER: u64 = 1 << 13;
const TRUNCATE: u64 = 1 << 14;
const ASK_DEVICE: u64 = 1 << 15;
const TCP: u64 = 0b11;
/// Neither sockets without a file nor signals of processes outside.
const SCOPES: u64 = 0b11;

#[repr(C)]
struct Ruleset {
    files: u64,
    net: u64,
    scoped: u64,
}

#[repr(C, packed)]
struct PathRule {
    allowed: u64,
    parent: i32,
}

/// The kernel's answer, if it is not a failure.
fn asked(answer: c_long) -> Option<c_long> {
    (answer >= 0).then_some(answer)
}

pub(super) fn close(own: Option<&Path>) -> Option<()> {
    // SAFETY: neither call has a pointer. The first is needed by both of the
    // others, and the second keeps a crash from being written down.
    unsafe {
        asked(libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0).into())?;
        let none = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        asked(libc::setrlimit(libc::RLIMIT_CORE, &raw const none).into())?;
    }
    files(own)?;
    calls()
}

fn files(own: Option<&Path>) -> Option<()> {
    // SAFETY: without a ruleset, and with this flag, it answers its version.
    let version = asked(unsafe {
        libc::syscall(
            libc::SYS_landlock_create_ruleset,
            std::ptr::null::<c_void>(),
            0usize,
            1u32,
        )
    })?;
    let since = |first: c_long, rights: u64| if version >= first { rights } else { 0 };
    let ask = since(5, ASK_DEVICE);
    let all = Ruleset {
        files: FIRST | since(2, REFER) | since(3, TRUNCATE) | ask,
        net: since(4, TCP),
        scoped: since(6, SCOPES),
    };
    // A kernel that knows fewer fields takes them while they are zero.
    // SAFETY: the pointer and the length are those of a whole `Ruleset`.
    let rules = asked(unsafe {
        libc::syscall(
            libc::SYS_landlock_create_ruleset,
            &raw const all,
            size_of::<Ruleset>(),
            0u32,
        )
    })?;
    // SAFETY: the kernel has just made it, and nobody else has it.
    let rules = unsafe { OwnedFd::from_raw_fd(rules.try_into().ok()?) };

    let read = READ_FILE | READ_DIR;
    for path in READ {
        allow(&rules, Path::new(path), read);
    }
    // By its number: inside, the link would lead to somebody else's.
    let itself = format!("/proc/{}", std::process::id());
    allow(&rules, Path::new(&itself), read);
    // NVIDIA's driver names its threads there, and ends where it cannot.
    let names = read | WRITE_FILE | since(3, TRUNCATE);
    allow(&rules, Path::new(&format!("{itself}/task")), names);
    for path in DEVICES {
        allow(&rules, Path::new(path), read | WRITE_FILE | ask);
    }
    for entry in std::fs::read_dir("/dev").ok()?.flatten() {
        if entry.file_name().as_bytes().starts_with(b"nvidia") {
            allow(&rules, &entry.path(), read | WRITE_FILE | ask);
        }
    }
    if let Some(own) = own {
        allow(&rules, own, READ_FILE);
    }
    // SAFETY: the number is that of the ruleset above, which is still open.
    asked(unsafe { libc::syscall(libc::SYS_landlock_restrict_self, rules.as_raw_fd(), 0u32) })?;
    Some(())
}

/// What is not there needs no rule.
fn allow(rules: &OwnedFd, path: &Path, allowed: u64) {
    let place = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_PATH | libc::O_CLOEXEC)
        .open(path);
    let Ok(place) = place else { return };
    let folder = place.metadata().is_ok_and(|about| about.is_dir());
    let rule = PathRule {
        // A file has no list.
        allowed: if folder { allowed } else { allowed & !READ_DIR },
        parent: place.as_raw_fd(),
    };
    // A refused rule leaves the place shut.
    // SAFETY: both numbers are of open files, and the rule is of the kind
    // that is named.
    unsafe {
        libc::syscall(
            libc::SYS_landlock_add_rule,
            rules.as_raw_fd(),
            1u32,
            &raw const rule,
            0u32,
        );
    }
}

/// What no decoder needs, beside what Landlock holds back or as well.
const REFUSED: &[c_long] = &[
    // Programs, and other processes.
    libc::SYS_execve,
    libc::SYS_execveat,
    libc::SYS_ptrace,
    libc::SYS_process_vm_readv,
    libc::SYS_process_vm_writev,
    libc::SYS_process_madvise,
    libc::SYS_pidfd_open,
    libc::SYS_pidfd_getfd,
    libc::SYS_pidfd_send_signal,
    libc::SYS_kill,
    libc::SYS_tkill,
    libc::SYS_rt_sigqueueinfo,
    libc::SYS_rt_tgsigqueueinfo,
    libc::SYS_kcmp,
    // How others run, and where their memory lies.
    libc::SYS_setpriority,
    libc::SYS_ioprio_set,
    libc::SYS_sched_setscheduler,
    libc::SYS_sched_setparam,
    libc::SYS_sched_setattr,
    libc::SYS_sched_setaffinity,
    libc::SYS_migrate_pages,
    libc::SYS_move_pages,
    libc::SYS_process_mrelease,
    // What others share by a number that everybody knows.
    libc::SYS_shmget,
    libc::SYS_shmat,
    libc::SYS_shmctl,
    libc::SYS_semget,
    libc::SYS_semop,
    libc::SYS_semtimedop,
    libc::SYS_semctl,
    libc::SYS_msgget,
    libc::SYS_msgsnd,
    libc::SYS_msgrcv,
    libc::SYS_msgctl,
    libc::SYS_mq_open,
    libc::SYS_mq_unlink,
    // Connections. NVIDIA's driver ends where it cannot listen at its own
    // socket, where nobody is ever let in.
    libc::SYS_connect,
    libc::SYS_accept,
    libc::SYS_accept4,
    // What is large in a kernel and was broken into before.
    libc::SYS_io_uring_setup,
    libc::SYS_io_uring_enter,
    libc::SYS_io_uring_register,
    libc::SYS_bpf,
    libc::SYS_perf_event_open,
    libc::SYS_userfaultfd,
    libc::SYS_keyctl,
    libc::SYS_add_key,
    libc::SYS_request_key,
    // Other views of the system.
    libc::SYS_mount,
    libc::SYS_umount2,
    libc::SYS_move_mount,
    libc::SYS_open_tree,
    libc::SYS_fsopen,
    libc::SYS_fsconfig,
    libc::SYS_fsmount,
    libc::SYS_mount_setattr,
    libc::SYS_pivot_root,
    libc::SYS_chroot,
    libc::SYS_unshare,
    libc::SYS_setns,
    libc::SYS_open_by_handle_at,
    // What files are, which Landlock leaves open.
    libc::SYS_truncate,
    libc::SYS_fchmod,
    libc::SYS_fchmodat,
    libc::SYS_fchown,
    libc::SYS_fchownat,
    libc::SYS_utimensat,
    libc::SYS_setxattr,
    libc::SYS_lsetxattr,
    libc::SYS_fsetxattr,
    libc::SYS_removexattr,
    libc::SYS_lremovexattr,
    libc::SYS_fremovexattr,
    libc::SYS_mknodat,
    // `fchmodat2`, `setxattrat` and `removexattrat`.
    452,
    463,
    466,
    // The same by the names that only older machines have.
    #[cfg(target_arch = "x86_64")]
    libc::SYS_fork,
    #[cfg(target_arch = "x86_64")]
    libc::SYS_vfork,
    #[cfg(target_arch = "x86_64")]
    libc::SYS_chmod,
    #[cfg(target_arch = "x86_64")]
    libc::SYS_chown,
    #[cfg(target_arch = "x86_64")]
    libc::SYS_lchown,
    #[cfg(target_arch = "x86_64")]
    libc::SYS_utime,
    #[cfg(target_arch = "x86_64")]
    libc::SYS_utimes,
    #[cfg(target_arch = "x86_64")]
    libc::SYS_futimesat,
    #[cfg(target_arch = "x86_64")]
    libc::SYS_mknod,
    #[cfg(target_arch = "x86_64")]
    libc::SYS_modify_ldt,
];

#[cfg(target_arch = "x86_64")]
const MACHINE: u32 = 0xc000_003e;
#[cfg(target_arch = "aarch64")]
const MACHINE: u32 = 0xc000_00b7;

// Places in the kernel's `seccomp_data`.
const NUMBER: u32 = 0;
const ARCHITECTURE: u32 = 4;
const fn argument(at: u32) -> u32 {
    16 + 8 * at
}

const LOAD: u16 = (libc::BPF_LD | libc::BPF_W | libc::BPF_ABS) as u16;
const EQUAL: u16 = (libc::BPF_JMP | libc::BPF_JEQ | libc::BPF_K) as u16;
const LEAST: u16 = (libc::BPF_JMP | libc::BPF_JGE | libc::BPF_K) as u16;
const HAS: u16 = (libc::BPF_JMP | libc::BPF_JSET | libc::BPF_K) as u16;
const AND: u16 = (libc::BPF_ALU | libc::BPF_AND | libc::BPF_K) as u16;
const ANSWER: u16 = (libc::BPF_RET | libc::BPF_K) as u16;

const fn step(code: u16, k: u32, jt: u8, jf: u8) -> sock_filter {
    sock_filter { code, jt, jf, k }
}

const fn refuse(reason: i32) -> sock_filter {
    step(ANSWER, libc::SECCOMP_RET_ERRNO | reason as u32, 0, 0)
}

const ALLOW: sock_filter = step(ANSWER, libc::SECCOMP_RET_ALLOW, 0, 0);

fn filter() -> Vec<sock_filter> {
    let no = refuse(libc::EPERM);
    let mut steps = vec![
        step(LOAD, ARCHITECTURE, 0, 0),
        step(EQUAL, MACHINE, 1, 0),
        step(ANSWER, libc::SECCOMP_RET_KILL_PROCESS, 0, 0),
        step(LOAD, NUMBER, 0, 0),
        // The other numbering of an x86-64, which this list does not read.
        step(LEAST, 0x4000_0000, 0, 1),
        no,
    ];
    for number in REFUSED {
        steps.extend([step(EQUAL, *number as u32, 0, 1), no]);
    }
    steps.extend([
        // Its flags are in memory, which a filter cannot read. Everybody asks
        // with `clone` once this one is not there.
        step(EQUAL, libc::SYS_clone3 as u32, 0, 1),
        refuse(libc::ENOSYS),
        // The same for how a file is opened.
        step(EQUAL, libc::SYS_openat2 as u32, 0, 1),
        refuse(libc::ENOSYS),
        // Threads, and no processes.
        step(EQUAL, libc::SYS_clone as u32, 0, 4),
        step(LOAD, argument(0), 0, 0),
        step(HAS, libc::CLONE_THREAD as u32, 0, 1),
        ALLOW,
        no,
        // Signals within this process.
        step(EQUAL, libc::SYS_tgkill as u32, 0, 4),
        step(LOAD, argument(0), 0, 0),
        step(EQUAL, std::process::id(), 0, 1),
        ALLOW,
        no,
        // Limits, which another process would end by, only of this one.
        step(EQUAL, libc::SYS_prlimit64 as u32, 0, 5),
        step(LOAD, argument(0), 0, 0),
        step(EQUAL, 0, 1, 0),
        step(EQUAL, std::process::id(), 0, 1),
        ALLOW,
        no,
        // Nobody else is sent signals when a pipe has something to say.
        step(EQUAL, libc::SYS_fcntl as u32, 0, 6),
        step(LOAD, argument(1), 0, 0),
        step(EQUAL, libc::F_SETOWN as u32, 2, 0),
        step(EQUAL, SET_OWNER_EX, 1, 0),
        step(EQUAL, SET_SIGNAL, 0, 1),
        no,
        ALLOW,
        step(EQUAL, libc::SYS_ioctl as u32, 0, 5),
        step(LOAD, argument(1), 0, 0),
        step(EQUAL, FILE_OWNER, 1, 0),
        step(EQUAL, SOCKET_OWNER, 0, 1),
        no,
        ALLOW,
        // That socket, or a pair of them: one of its kind is good for nothing
        // without `connect` and `accept`, and takes no address.
        step(EQUAL, libc::SYS_socketpair as u32, 1, 0),
        step(EQUAL, libc::SYS_socket as u32, 0, 7),
        step(LOAD, argument(0), 0, 0),
        step(EQUAL, libc::AF_UNIX as u32, 0, 4),
        step(LOAD, argument(1), 0, 0),
        step(AND, 0xf, 0, 0),
        step(EQUAL, libc::SOCK_SEQPACKET as u32, 0, 1),
        ALLOW,
        no,
    ]);
    #[cfg(target_arch = "x86_64")]
    steps.extend(opened(libc::SYS_open, 1));
    steps.extend(opened(libc::SYS_openat, 2));
    steps.push(ALLOW);
    steps
}

/// Landlock asks whether a file is opened for reading or for writing. The third
/// way, for neither, is not asked about, and nor is emptying one that is opened
/// for reading, by kernels before 6.2.
fn opened(call: c_long, flags: u32) -> [sock_filter; 8] {
    let ways = libc::O_ACCMODE as u32;
    let empty = libc::O_TRUNC as u32;
    [
        step(EQUAL, call as u32, 0, 7),
        step(LOAD, argument(flags), 0, 0),
        step(AND, ways | empty, 0, 0),
        step(EQUAL, empty, 3, 0),
        step(AND, ways, 0, 0),
        step(EQUAL, ways, 1, 0),
        ALLOW,
        refuse(libc::EPERM),
    ]
}

// include/uapi/asm-generic/fcntl.h and sockios.h
const SET_SIGNAL: u32 = 10;
const SET_OWNER_EX: u32 = 15;
const FILE_OWNER: u32 = 0x8901;
const SOCKET_OWNER: u32 = 0x8902;

fn calls() -> Option<()> {
    let mut steps = filter();
    let program = sock_fprog {
        len: steps.len().try_into().ok()?,
        filter: steps.as_mut_ptr(),
    };
    // SAFETY: the program is as long as it says, and the kernel has read all
    // of it when this returns.
    asked(unsafe {
        libc::syscall(
            libc::SYS_seccomp,
            c_ulong::from(libc::SECCOMP_SET_MODE_FILTER),
            0 as c_ulong,
            &raw const program,
        )
    })?;
    Some(())
}

#[cfg(test)]
pub(super) mod tests {
    use std::{ffi::CString, io::Error, os::unix::ffi::OsStrExt, path::Path};

    /// What only the filter holds back, and what it has to let through.
    pub fn what_the_rules_for_files_leave_open(files: [&Path; 2], outside: u32) {
        let outside = outside.cast_signed();
        for file in files {
            let file = CString::new(file.as_os_str().as_bytes()).unwrap();
            for way in [
                libc::O_ACCMODE,
                libc::O_ACCMODE | libc::O_TRUNC,
                libc::O_RDONLY | libc::O_TRUNC,
                libc::O_WRONLY | libc::O_TRUNC,
            ] {
                // SAFETY: a path that ends with a zero.
                assert!(unsafe { libc::open(file.as_ptr(), way) } < 0, "{way:o}");
                // SAFETY: the same.
                let found = unsafe { libc::openat(libc::AT_FDCWD, file.as_ptr(), way) };
                assert!(found < 0, "{way:o}");
            }
        }
        let none = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        let refused = |answer: i32| {
            assert_eq!(answer, -1);
            assert_eq!(Error::last_os_error().raw_os_error(), Some(libc::EPERM));
        };
        let mut pair = [0; 2];
        // SAFETY: every pointer is to something above that is large enough, or
        // null where the call takes that, and the descriptors are the
        // process's own.
        unsafe {
            let nowhere = std::ptr::null_mut();
            refused(libc::prlimit(
                outside,
                libc::RLIMIT_FSIZE,
                &raw const none,
                nowhere,
            ));
            assert_eq!(
                libc::prlimit(0, libc::RLIMIT_CORE, &raw const none, nowhere),
                0
            );
            refused(libc::setpriority(
                libc::PRIO_PROCESS,
                outside.cast_unsigned(),
                19,
            ));
            assert!(libc::fcntl(0, libc::F_GETFL) >= 0);
            refused(libc::fcntl(0, libc::F_SETOWN, outside));
            refused(libc::fcntl(
                0,
                super::SET_SIGNAL.cast_signed(),
                libc::SIGKILL,
            ));
            refused(libc::ioctl(0, super::FILE_OWNER.into(), &raw const outside));
            refused(libc::shmget(
                libc::IPC_PRIVATE,
                4096,
                libc::IPC_CREAT | 0o600,
            ));
            let pair = pair.as_mut_ptr();
            refused(libc::socketpair(libc::AF_UNIX, libc::SOCK_DGRAM, 0, pair));
            assert_eq!(
                libc::socketpair(libc::AF_UNIX, libc::SOCK_SEQPACKET, 0, pair),
                0
            );
        }
    }
}
