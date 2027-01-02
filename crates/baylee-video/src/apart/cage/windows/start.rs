//! Starting a process that can do next to nothing.

use std::{
    ffi::c_void,
    fs::File,
    io,
    mem::{size_of, size_of_val},
    os::windows::{
        ffi::OsStrExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    sync::{Mutex, MutexGuard, PoisonError},
};

use windows_sys::{
    Win32::{
        Foundation::{DUPLICATE_SAME_ACCESS, DuplicateHandle, ERROR_ALREADY_EXISTS, HANDLE},
        Security::{
            FreeSid,
            Isolation::{
                CreateAppContainerProfile, DeleteAppContainerProfile,
                DeriveAppContainerSidFromAppContainerName,
            },
            PSID, SECURITY_CAPABILITIES,
        },
        System::{
            JobObjects::{
                CreateJobObjectW, JOB_OBJECT_LIMIT, JOB_OBJECT_LIMIT_ACTIVE_PROCESS,
                JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
                JOB_OBJECT_LIMIT_PROCESS_MEMORY, JOB_OBJECT_UILIMIT, JOB_OBJECT_UILIMIT_DESKTOP,
                JOB_OBJECT_UILIMIT_DISPLAYSETTINGS, JOB_OBJECT_UILIMIT_EXITWINDOWS,
                JOB_OBJECT_UILIMIT_GLOBALATOMS, JOB_OBJECT_UILIMIT_HANDLES,
                JOB_OBJECT_UILIMIT_READCLIPBOARD, JOB_OBJECT_UILIMIT_SYSTEMPARAMETERS,
                JOB_OBJECT_UILIMIT_WRITECLIPBOARD, JOBOBJECT_BASIC_UI_RESTRICTIONS,
                JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOBOBJECTINFOCLASS,
                JobObjectBasicUIRestrictions, JobObjectExtendedLimitInformation,
                SetInformationJobObject, TerminateJobObject,
            },
            Pipes::CreatePipe,
            Threading::{
                CREATE_UNICODE_ENVIRONMENT, CreateProcessW, DETACHED_PROCESS,
                DeleteProcThreadAttributeList, EXTENDED_STARTUPINFO_PRESENT, GetCurrentProcess,
                INFINITE, InitializeProcThreadAttributeList, LPPROC_THREAD_ATTRIBUTE_LIST,
                PROC_THREAD_ATTRIBUTE_CHILD_PROCESS_POLICY, PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
                PROC_THREAD_ATTRIBUTE_JOB_LIST, PROC_THREAD_ATTRIBUTE_MITIGATION_POLICY,
                PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, PROCESS_INFORMATION,
                STARTF_USESTDHANDLES, STARTUPINFOEXW, UpdateProcThreadAttribute,
                WaitForSingleObject,
            },
            WindowsProgramming::PROCESS_CREATION_CHILD_PROCESS_RESTRICTED,
        },
    },
    core::{HRESULT, PCWSTR, w},
};

use super::{HANDED, desk};

/// It is alone, ends with whoever started it, asks nobody when it fails, and
/// has an end to its memory ([`MEMORY`]).
pub(super) const LIMITS: JOB_OBJECT_LIMIT = JOB_OBJECT_LIMIT_ACTIVE_PROCESS
    | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
    | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION
    | JOB_OBJECT_LIMIT_PROCESS_MEMORY;
/// So many bytes at most. Other systems end whoever takes all there is, and
/// this one lets everybody else go without. Three times what a picture of
/// 3840×2160 and a driver take.
pub(super) const MEMORY: usize = 6 << 30;
/// Everything that can be forbidden about the screen and what is on it.
pub(super) const SURFACE: JOB_OBJECT_UILIMIT = JOB_OBJECT_UILIMIT_DESKTOP
    | JOB_OBJECT_UILIMIT_DISPLAYSETTINGS
    | JOB_OBJECT_UILIMIT_EXITWINDOWS
    | JOB_OBJECT_UILIMIT_GLOBALATOMS
    | JOB_OBJECT_UILIMIT_HANDLES
    | JOB_OBJECT_UILIMIT_READCLIPBOARD
    | JOB_OBJECT_UILIMIT_SYSTEMPARAMETERS
    | JOB_OBJECT_UILIMIT_WRITECLIPBOARD;

/// What the system sees to while it runs, by `winbase.h`. Code that is made
/// while it runs stays allowed: the drivers compile what the card works off.
const RULES: u64 = {
    // Nothing that is data is run, and handlers of errors are checked.
    let data = 0b101;
    // A damaged heap ends it. What is loaded lies somewhere else each time.
    let memory = 1 << 12 | 1 << 16 | 1 << 20;
    // No old ways for other programs to get code in here, and no fonts beside
    // those of the system.
    let guests = 1 << 32 | 1 << 48;
    // Libraries come from this machine, from nobody with less rights than the
    // player, and the system's own come first.
    let libraries = 1 << 52 | 1 << 56 | 1 << 60;
    data | memory | guests | libraries
};

/// How much fits into a pipe before the writer waits.
const PIPE: u32 = 1 << 20;

/// What is started.
pub(in crate::apart) struct Start<'a> {
    pub program: &'a Path,
    /// Words without spaces and quotes.
    pub words: &'a [&'a str],
    /// What it gets as its standard error.
    pub beside: Option<&'a OwnedHandle>,
    /// The one file it may read.
    pub own: Option<&'a Path>,
}

/// What it has to do with whoever started it.
pub(in crate::apart) struct Inside {
    /// Its standard input.
    pub to: File,
    /// Its standard output.
    pub from: File,
    /// The name it knows its file by.
    pub own: Option<PathBuf>,
    /// It ends with this.
    pub held: Held,
}

/// The process itself.
pub(in crate::apart) struct Held {
    process: OwnedHandle,
    job: OwnedHandle,
    _identity: Identity,
}

impl Held {
    /// Ends it at once, and returns when it is gone.
    pub(in crate::apart) fn end(&self) {
        // SAFETY: two live handles of ours.
        unsafe {
            TerminateJobObject(self.job.as_raw_handle(), 1);
            WaitForSingleObject(self.process.as_raw_handle(), INFINITE);
        }
    }
}

const fn of_system(code: u32) -> HRESULT {
    (code | 0x8007_0000).cast_signed()
}

fn done(answer: i32) -> io::Result<()> {
    if answer == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// A name that ends with a zero.
fn wide(name: &Path) -> Vec<u16> {
    name.as_os_str().encode_wide().chain([0]).collect()
}

/// Who such a process is for the system, which only starts one for somebody it
/// knows. So it is told as long as there is one: an entry below
/// `HKCU\Software\Classes\Local Settings\…\AppContainer`, and a folder in
/// `%LOCALAPPDATA%\Packages`, both with this name.
const NAME: PCWSTR = w!("Baylee.Helper");

/// Held while one is started.
static STARTING: Mutex<()> = Mutex::new(());

/// How many of this client's are there.
static THERE: Mutex<usize> = Mutex::new(0);

fn there() -> MutexGuard<'static, usize> {
    THERE.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Identity(PSID);

// SAFETY: a few numbers in memory of the system's, which are only read.
unsafe impl Send for Identity {}

impl Identity {
    fn new() -> io::Result<Self> {
        let (mut there, mut made) = (there(), null_mut());
        // SAFETY: names that end, no permissions, and a place of ours for what
        // is then ours.
        let mut code = unsafe {
            CreateAppContainerProfile(NAME, w!("Baylee"), w!("Baylee"), null(), 0, &raw mut made)
        };
        // By another one, or by a client that broke off.
        if code == of_system(ERROR_ALREADY_EXISTS) {
            // SAFETY: the same.
            code = unsafe { DeriveAppContainerSidFromAppContainerName(NAME, &raw mut made) };
        }
        if code < 0 || made.is_null() {
            return Err(io::Error::from_raw_os_error(code));
        }
        *there += 1;
        Ok(Self(made))
    }
}

impl Drop for Identity {
    fn drop(&mut self) {
        // SAFETY: the system made it for us, and it is not used again.
        unsafe { FreeSid(self.0) };
        let mut there = there();
        *there -= 1;
        if *there == 0 {
            // Whatever another client still has in there runs on.
            // SAFETY: a name that ends.
            unsafe { DeleteAppContainerProfile(NAME) };
        }
    }
}

/// What a process is started with beyond its name and its words.
struct Extras {
    /// Aligned for the pointers that the system puts there.
    list: Vec<usize>,
}

impl Extras {
    fn new(count: u32) -> io::Result<Self> {
        let mut size = 0;
        // SAFETY: only asks how much room it takes, which it says by failing.
        unsafe { InitializeProcThreadAttributeList(null_mut(), count, 0, &raw mut size) };
        let mut list = vec![0usize; size.div_ceil(size_of::<usize>())];
        // SAFETY: as much room as it has just asked for.
        done(unsafe {
            InitializeProcThreadAttributeList(list.as_mut_ptr().cast(), count, 0, &raw mut size)
        })?;
        Ok(Self { list })
    }

    fn list(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        self.list.as_mut_ptr().cast()
    }

    /// The list only remembers where `value` lies.
    ///
    /// # Safety
    /// `value` has the type that `what` is described with, and stays where it
    /// is until the process is started.
    unsafe fn add<T: ?Sized>(&mut self, what: u32, value: &T) -> io::Result<()> {
        // SAFETY: a list that was set up, and the caller's word for the value.
        done(unsafe {
            UpdateProcThreadAttribute(
                self.list(),
                0,
                what as usize,
                std::ptr::from_ref(value).cast::<c_void>(),
                size_of_val(value),
                null_mut(),
                null(),
            )
        })
    }
}

impl Drop for Extras {
    fn drop(&mut self) {
        // SAFETY: a list that was set up once.
        unsafe { DeleteProcThreadAttributeList(self.list()) };
    }
}

/// The same once more, for a process that is started now.
fn given(handle: &impl AsRawHandle) -> io::Result<OwnedHandle> {
    let mut made: HANDLE = null_mut();
    // SAFETY: a live handle of this process, and a place of ours for one that
    // is then ours.
    unsafe {
        let own = GetCurrentProcess();
        done(DuplicateHandle(
            own,
            handle.as_raw_handle(),
            own,
            &raw mut made,
            0,
            1,
            DUPLICATE_SAME_ACCESS,
        ))?;
        Ok(OwnedHandle::from_raw_handle(made))
    }
}

/// Its two ends: to read from, and to write to.
fn pipe() -> io::Result<(File, File)> {
    let (mut from, mut to): (HANDLE, HANDLE) = (null_mut(), null_mut());
    // SAFETY: places of ours for two handles that are then ours.
    unsafe {
        done(CreatePipe(&raw mut from, &raw mut to, null(), PIPE))?;
        Ok((File::from_raw_handle(from), File::from_raw_handle(to)))
    }
}

fn job() -> io::Result<OwnedHandle> {
    // SAFETY: a job without a name, which is then ours.
    let job = unsafe { CreateJobObjectW(null(), null()) };
    if job.is_null() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: as just said.
    let job = unsafe { OwnedHandle::from_raw_handle(job) };
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = LIMITS;
    limits.BasicLimitInformation.ActiveProcessLimit = 1;
    limits.ProcessMemoryLimit = MEMORY;
    tell(&job, JobObjectExtendedLimitInformation, &limits)?;
    let surface = JOBOBJECT_BASIC_UI_RESTRICTIONS {
        UIRestrictionsClass: SURFACE,
    };
    tell(&job, JobObjectBasicUIRestrictions, &surface)?;
    Ok(job)
}

fn tell<T>(job: &OwnedHandle, what: JOBOBJECTINFOCLASS, value: &T) -> io::Result<()> {
    // SAFETY: a live job, and the structure that `what` is described with, see
    // the two calls above.
    done(unsafe {
        SetInformationJobObject(
            job.as_raw_handle(),
            what,
            std::ptr::from_ref(value).cast(),
            size_of::<T>() as u32,
        )
    })
}

/// Of what the client knows about its surroundings only where the system is.
/// The system puts the folder of the container in the place of `LOCALAPPDATA`,
/// and starts nothing where there is none to replace.
fn surroundings() -> Vec<u16> {
    let mut all = Vec::new();
    for name in ["LOCALAPPDATA", "SystemDrive", "SystemRoot", "windir"] {
        if let Some(value) = std::env::var_os(name) {
            all.extend(name.encode_utf16().chain([u16::from(b'=')]));
            all.extend(value.encode_wide().chain([0]));
        }
    }
    all.extend([0, 0]);
    all
}

impl Start<'_> {
    pub(in crate::apart) fn run(&self) -> io::Result<Inside> {
        // Another client that ends just now takes the name away that both use.
        self.once().or_else(|_| self.once())
    }

    fn once(&self) -> io::Result<Inside> {
        let job = job()?;
        let file = self.own.map(File::open).transpose()?;
        let nowhere: OwnedHandle = File::options().write(true).open("NUL")?.into();
        let beside = self.beside.unwrap_or(&nowhere);
        let (input, to) = pipe()?;
        let (from, output) = pipe()?;

        let mut line = vec![u16::from(b'"')];
        line.extend(self.program.as_os_str().encode_wide());
        line.push(u16::from(b'"'));
        for word in self.words {
            line.push(u16::from(b' '));
            line.extend(word.encode_utf16());
        }
        line.push(0);
        let program = wide(self.program);
        let folder = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
        let folder = wide(&Path::new(&folder).join("System32"));
        let surroundings = surroundings();
        let desk = desk::name()?;

        // One after the other: what this one is to inherit, another one that is
        // started at the same moment would get as well.
        let _turn = STARTING.lock().unwrap_or_else(PoisonError::into_inner);
        let identity = Identity::new()?;
        let ends = [given(&input)?, given(&output)?, given(beside)?];
        let file = file.as_ref().map(given).transpose()?;
        let mut handles: Vec<HANDLE> = ends.iter().map(AsRawHandle::as_raw_handle).collect();
        handles.extend(file.iter().map(AsRawHandle::as_raw_handle));
        // Without a single permission.
        let container = SECURITY_CAPABILITIES {
            AppContainerSid: identity.0,
            ..SECURITY_CAPABILITIES::default()
        };
        let jobs = [job.as_raw_handle()];
        let mut extras = Extras::new(5)?;
        // SAFETY: each with the type `UpdateProcThreadAttribute` names for it,
        // and all of them live until the end of this function.
        unsafe {
            extras.add(PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, &container)?;
            extras.add(PROC_THREAD_ATTRIBUTE_HANDLE_LIST, handles.as_slice())?;
            extras.add(PROC_THREAD_ATTRIBUTE_JOB_LIST, &jobs)?;
            extras.add(PROC_THREAD_ATTRIBUTE_MITIGATION_POLICY, &RULES)?;
            extras.add(
                PROC_THREAD_ATTRIBUTE_CHILD_PROCESS_POLICY,
                &PROCESS_CREATION_CHILD_PROCESS_RESTRICTED,
            )?;
        }
        let mut how = STARTUPINFOEXW::default();
        how.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
        how.StartupInfo.lpDesktop = desk.as_ptr().cast_mut();
        how.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        how.StartupInfo.hStdInput = handles[0];
        how.StartupInfo.hStdOutput = handles[1];
        how.StartupInfo.hStdError = handles[2];
        how.lpAttributeList = extras.list();
        let mut started = PROCESS_INFORMATION::default();
        // SAFETY: names, words and surroundings that end with zeros, the words
        // in memory that may be written to, the desktop only read, a structure whose size says that
        // the list follows it, and a place of ours for two handles that are
        // then ours.
        unsafe {
            done(CreateProcessW(
                program.as_ptr(),
                line.as_mut_ptr(),
                null(),
                null(),
                1,
                EXTENDED_STARTUPINFO_PRESENT | CREATE_UNICODE_ENVIRONMENT | DETACHED_PROCESS,
                surroundings.as_ptr().cast(),
                folder.as_ptr(),
                &raw const how.StartupInfo,
                &raw mut started,
            ))?;
            drop(OwnedHandle::from_raw_handle(started.hThread));
        }
        // SAFETY: as just said.
        let process = unsafe { OwnedHandle::from_raw_handle(started.hProcess) };
        Ok(Inside {
            to,
            from,
            own: file.map(|file| format!("{HANDED}{}", file.as_raw_handle().addr()).into()),
            held: Held {
                process,
                job,
                _identity: identity,
            },
        })
    }
}
