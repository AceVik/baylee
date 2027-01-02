//! Media Foundation, as far as cameras need it.
//!
//! Its libraries are found while the program runs: the editions of Windows
//! without media features do not have them, and there the game starts all the
//! same. Only those of the system's own folder are taken.

use std::{marker::PhantomData, rc::Rc, sync::OnceLock};

use windows::{
    Win32::{
        Media::MediaFoundation::{
            IMFActivate, IMFAttributes, IMFMediaSource, IMFMediaType, IMFMediaTypeHandler,
            IMFSourceReader, IMFSourceReaderCallback, MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE,
            MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID, MF_READWRITE_DISABLE_CONVERTERS,
            MF_SOURCE_READER_ASYNC_CALLBACK, MF_VERSION, MFMediaType_Video, MFSTARTUP_NOSOCKET,
        },
        System::{
            Com::{COINIT_MULTITHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize},
            LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW},
        },
    },
    core::{GUID, HRESULT, Interface, PWSTR, Result, s, w},
};

use crate::Refused;

// The signatures of the system's headers. `Option` of an interface is the
// pointer they write, which may be none.
type Startup = unsafe extern "system" fn(u32, u32) -> HRESULT;
type Shutdown = unsafe extern "system" fn() -> HRESULT;
type Now = unsafe extern "system" fn() -> i64;
type Attributes = unsafe extern "system" fn(*mut Option<IMFAttributes>, u32) -> HRESULT;
type Devices = unsafe extern "system" fn(
    *mut std::ffi::c_void,
    *mut *mut Option<IMFActivate>,
    *mut u32,
) -> HRESULT;
type Reader = unsafe extern "system" fn(
    *mut std::ffi::c_void,
    *mut std::ffi::c_void,
    *mut Option<IMFSourceReader>,
) -> HRESULT;

struct Calls {
    startup: Startup,
    shutdown: Shutdown,
    now: Now,
    attributes: Attributes,
    devices: Devices,
    reader: Reader,
}

/// The libraries stay until the program ends: one of their threads may still
/// be on its way back from the last camera when nobody here needs them.
fn calls() -> std::result::Result<&'static Calls, Refused> {
    static CALLS: OnceLock<Result<Calls>> = OnceLock::new();
    CALLS
        .get_or_init(Calls::find)
        .as_ref()
        .map_err(|error| Refused::failed("Media Foundation", error.code().0))
}

impl Calls {
    fn find() -> Result<Self> {
        macro_rules! library {
            ($name:literal) => {
                // SAFETY: a name that ends, looked for in one folder only the
                // system writes to.
                unsafe { LoadLibraryExW(w!($name), None, LOAD_LIBRARY_SEARCH_SYSTEM32) }?
            };
        }
        macro_rules! call {
            ($library:ident, $name:literal, $signature:ty) => {{
                // SAFETY: a library that stays, and a name that ends.
                let found = unsafe { GetProcAddress($library, s!($name)) }
                    .ok_or_else(windows::core::Error::from_thread)?;
                // SAFETY: the signature above is that of the system's header
                // for this name.
                unsafe {
                    std::mem::transmute::<unsafe extern "system" fn() -> isize, $signature>(found)
                }
            }};
        }
        let platform = library!("mfplat.dll");
        let devices = library!("mf.dll");
        let reader = library!("mfreadwrite.dll");
        Ok(Self {
            startup: call!(platform, "MFStartup", Startup),
            shutdown: call!(platform, "MFShutdown", Shutdown),
            now: call!(platform, "MFGetSystemTime", Now),
            attributes: call!(platform, "MFCreateAttributes", Attributes),
            devices: call!(devices, "MFEnumDeviceSources", Devices),
            reader: call!(reader, "MFCreateSourceReaderFromMediaSource", Reader),
        })
    }
}

/// COM on this thread.
struct Apartment(PhantomData<Rc<()>>);

impl Apartment {
    fn enter() -> Result<Self> {
        // SAFETY: only for threads of ours, which have none yet.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok()?;
        Ok(Self(PhantomData))
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: once for every time it was entered, on the same thread, as
        // this cannot leave it.
        unsafe { CoUninitialize() };
    }
}

/// Media Foundation, started on this thread. Goes after all that came of it.
pub(super) struct Media {
    calls: &'static Calls,
    _apartment: Apartment,
}

impl Drop for Media {
    fn drop(&mut self) {
        // SAFETY: once for every start, while COM is still there.
        let _ = unsafe { (self.calls.shutdown)() };
    }
}

impl Media {
    pub(super) fn start() -> std::result::Result<Self, Refused> {
        let failed = |code: HRESULT| Refused::failed("Media Foundation", code.0);
        let calls = calls()?;
        let apartment = Apartment::enter().map_err(|error| failed(error.code()))?;
        // SAFETY: two numbers.
        let code = unsafe { (calls.startup)(MF_VERSION, MFSTARTUP_NOSOCKET) };
        if code.is_err() {
            return Err(failed(code));
        }
        Ok(Self {
            calls,
            _apartment: apartment,
        })
    }

    /// The system's clock, which its cameras are timed by, in steps of a ten
    /// millionth of a second.
    pub(super) fn now(&self) -> i64 {
        // SAFETY: a question without words.
        unsafe { (self.calls.now)() }
    }

    fn attributes(&self) -> Result<IMFAttributes> {
        let mut made = None;
        // SAFETY: writes an object that is then ours to a place of ours.
        unsafe { (self.calls.attributes)(&raw mut made, 2) }.ok()?;
        made.ok_or_else(windows::core::Error::empty)
    }

    /// Every camera there is. Opens none.
    pub(super) fn devices(&self) -> Result<Vec<IMFActivate>> {
        let wanted = self.attributes()?;
        let (mut list, mut count) = (std::ptr::null_mut(), 0);
        // SAFETY: two names of the system's, and a place each for its list and
        // for how long that is.
        unsafe {
            wanted.SetGUID(
                &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE,
                &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
            )?;
            (self.calls.devices)(wanted.as_raw(), &raw mut list, &raw mut count).ok()?;
        }
        if list.is_null() {
            return Ok(vec![]);
        }
        // SAFETY: as many entries as it said, each taken out once, and then
        // the memory they were in, which is ours to free.
        unsafe {
            let devices = (0..count as usize).filter_map(|at| list.add(at).read());
            let devices = devices.collect();
            CoTaskMemFree(Some(list.cast_const().cast()));
            Ok(devices)
        }
    }

    /// Something that reads the camera's pictures and tells `taker`. It makes
    /// nothing else of them.
    pub(super) fn reader(
        &self,
        source: &IMFMediaSource,
        taker: &IMFSourceReaderCallback,
    ) -> Result<IMFSourceReader> {
        let how = self.attributes()?;
        let mut made = None;
        // SAFETY: live objects, which it holds on to itself, and a place of
        // ours for the one that is then ours.
        unsafe {
            how.SetUnknown(&MF_SOURCE_READER_ASYNC_CALLBACK, taker)?;
            how.SetUINT32(&MF_READWRITE_DISABLE_CONVERTERS, 1)?;
            (self.calls.reader)(source.as_raw(), how.as_raw(), &raw mut made).ok()?;
        }
        made.ok_or_else(windows::core::Error::empty)
    }
}

/// A camera that was opened, which is not yet switched on. Closed with this.
pub(super) struct Opened {
    device: IMFActivate,
    pub(super) source: IMFMediaSource,
}

impl Opened {
    pub(super) fn new(device: IMFActivate) -> Result<Self> {
        // SAFETY: a live object that makes cameras.
        let source = unsafe { device.ActivateObject::<IMFMediaSource>() }?;
        Ok(Self { device, source })
    }

    /// Whatever its first stream of pictures offers.
    pub(super) fn types(&self) -> Vec<IMFMediaType> {
        self.handler().map_or(vec![], |handler| {
            // SAFETY: questions to a live object, by numbers it has.
            unsafe {
                (0..handler.GetMediaTypeCount().unwrap_or(0))
                    .filter_map(|at| handler.GetMediaTypeByIndex(at).ok())
                    .collect()
            }
        })
    }

    fn handler(&self) -> Option<IMFMediaTypeHandler> {
        // SAFETY: questions to live objects, and places of ours for answers.
        unsafe {
            let about = self.source.CreatePresentationDescriptor().ok()?;
            (0..about.GetStreamDescriptorCount().ok()?).find_map(|at| {
                let (mut chosen, mut stream) = (false.into(), None);
                about
                    .GetStreamDescriptorByIndex(at, &raw mut chosen, &raw mut stream)
                    .ok()?;
                let handler = stream?.GetMediaTypeHandler().ok()?;
                (handler.GetMajorType().ok()? == MFMediaType_Video).then_some(handler)
            })
        }
    }

    /// The light goes off here, whoever else still holds the camera's objects.
    pub(super) fn close(&self) {
        // SAFETY: may be said at any time and more than once.
        unsafe {
            let _ = self.source.Shutdown();
            let _ = self.device.ShutdownObject();
        }
    }
}

impl Drop for Opened {
    fn drop(&mut self) {
        self.close();
    }
}

/// A word of a device about itself.
pub(super) fn text(device: &IMFActivate, which: &GUID) -> Option<String> {
    let (mut text, mut len) = (PWSTR::null(), 0);
    // SAFETY: it writes a text that ends, which is ours to free, to a place of
    // ours.
    unsafe {
        device
            .GetAllocatedString(which, &raw mut text, &raw mut len)
            .ok()?;
        let words = text.to_string().ok();
        CoTaskMemFree(Some(text.0.cast_const().cast()));
        words.filter(|words| !words.is_empty())
    }
}
