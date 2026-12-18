//! Late binding of the system codecs. All static Windows imports in the
//! adapter belong to the base OS. Only DLLs under System32 are eligible.
//! Keep COM, the two modules and the MF startup count alive until after
//! the last reader, sample and DXGI manager have been dropped.
#![allow(unsafe_code)]

use std::marker::PhantomData;
use std::rc::Rc;
use windows::{
    Win32::{
        Foundation::{FreeLibrary, HMODULE},
        Media::MediaFoundation::{
            IMFAttributes, IMFByteStream, IMFDXGIDeviceManager, IMFMediaType, IMFSourceReader,
            MF_VERSION, MFSTARTUP_NOSOCKET,
        },
        System::{
            Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize, IStream},
            LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW},
        },
    },
    core::{HRESULT, PCWSTR, s, w},
};

use super::reader::checked;
use crate::Error;

struct Apartment(PhantomData<Rc<()>>);

impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: constructed once per successful CoInitializeEx (also
        // S_FALSE), and !Send + !Sync keeps the matching release local.
        unsafe { CoUninitialize() };
    }
}

struct Module(HMODULE);

impl Module {
    fn load(name: PCWSTR) -> Result<Self, Error> {
        // SAFETY: both callers pass a NUL-terminated static UTF-16 literal.
        let module = unsafe { LoadLibraryExW(name, None, LOAD_LIBRARY_SEARCH_SYSTEM32) };
        checked(module).map(Self)
    }
}

impl Drop for Module {
    fn drop(&mut self) {
        // SAFETY: this module owns exactly one successful LoadLibraryExW.
        let _ = unsafe { FreeLibrary(self.0) };
    }
}

// These are the Win32 SDK function signatures. Option<Interface> has the
// nullable COM pointer ABI used by windows-rs for these same out parameters.
type Startup = unsafe extern "system" fn(u32, u32) -> HRESULT;
type Shutdown = unsafe extern "system" fn() -> HRESULT;
type CreateAttributes = unsafe extern "system" fn(*mut Option<IMFAttributes>, u32) -> HRESULT;
type CreateManager =
    unsafe extern "system" fn(*mut u32, *mut Option<IMFDXGIDeviceManager>) -> HRESULT;
type CreateStream =
    unsafe extern "system" fn(*mut std::ffi::c_void, *mut Option<IMFByteStream>) -> HRESULT;
type CreateType = unsafe extern "system" fn(*mut Option<IMFMediaType>) -> HRESULT;
type CreateReader = unsafe extern "system" fn(
    *mut std::ffi::c_void,
    *mut std::ffi::c_void,
    *mut Option<IMFSourceReader>,
) -> HRESULT;

pub(super) struct Runtime {
    shutdown: Shutdown,
    attributes: CreateAttributes,
    manager: CreateManager,
    stream: CreateStream,
    media_type: CreateType,
    reader: CreateReader,
    _readwrite: Module,
    _platform: Module,
    _apartment: Apartment,
}

impl Runtime {
    pub(super) fn start() -> Result<Self, Error> {
        // SAFETY: running on the decoder's own worker, not on an MF callback.
        checked(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok())?;
        let apartment = Apartment(PhantomData);
        let platform = Module::load(w!("mfplat.dll"))?;
        let readwrite = Module::load(w!("mfreadwrite.dll"))?;
        macro_rules! function {
            ($dll:ident, $symbol:literal, $signature:ty) => {{
                // SAFETY: these names are static NUL-terminated ASCII. Both
                // module handles stay owned as long as any symbol is used.
                let address = unsafe { GetProcAddress($dll.0, s!($symbol)) }
                    .ok_or(Error::Decode("missing Media Foundation export"))?;
                // SAFETY: each entry below explicitly pairs one system export
                // with its exact SDK signature and system calling convention.
                unsafe {
                    std::mem::transmute::<unsafe extern "system" fn() -> isize, $signature>(address)
                }
            }};
        }

        // Resolve every symbol before startup. A missing component leaves
        // neither an unmatched startup nor a partially initialized session.
        let startup = function!(platform, "MFStartup", Startup);
        let shutdown = function!(platform, "MFShutdown", Shutdown);
        let attributes = function!(platform, "MFCreateAttributes", CreateAttributes);
        let manager = function!(platform, "MFCreateDXGIDeviceManager", CreateManager);
        let stream = function!(platform, "MFCreateMFByteStreamOnStream", CreateStream);
        let media_type = function!(platform, "MFCreateMediaType", CreateType);
        let reader = function!(
            readwrite,
            "MFCreateSourceReaderFromByteStream",
            CreateReader
        );
        // SAFETY: the module is alive, COM is initialized and the stream is local.
        checked(unsafe { startup(MF_VERSION, MFSTARTUP_NOSOCKET) }.ok())?;
        Ok(Self {
            shutdown,
            attributes,
            manager,
            stream,
            media_type,
            reader,
            _readwrite: readwrite,
            _platform: platform,
            _apartment: apartment,
        })
    }

    pub(super) fn attributes(&self) -> Result<IMFAttributes, Error> {
        let mut out = None;
        // SAFETY: a live factory receives an empty, writable COM out pointer.
        checked(unsafe { (self.attributes)(&raw mut out, 3) }.ok())?;
        out.ok_or(Error::Decode("missing MF attributes"))
    }

    pub(super) fn manager(&self) -> Result<(IMFDXGIDeviceManager, u32), Error> {
        let mut token = 0;
        let mut out = None;
        // SAFETY: both out pointers are valid and disjoint for this call.
        checked(unsafe { (self.manager)(&raw mut token, &raw mut out) }.ok())?;
        Ok((out.ok_or(Error::Decode("missing DXGI manager"))?, token))
    }

    pub(super) fn stream(&self, source: &IStream) -> Result<IMFByteStream, Error> {
        use windows::core::Interface;
        let mut out = None;
        // SAFETY: source stays live throughout, MF retains its own reference.
        checked(unsafe { (self.stream)(source.as_raw(), &raw mut out) }.ok())?;
        out.ok_or(Error::Decode("missing movie byte stream"))
    }

    pub(super) fn media_type(&self) -> Result<IMFMediaType, Error> {
        let mut out = None;
        // SAFETY: a live factory receives an empty, writable COM out pointer.
        checked(unsafe { (self.media_type)(&raw mut out) }.ok())?;
        out.ok_or(Error::Decode("missing MF video type"))
    }

    pub(super) fn reader(
        &self,
        source: &IMFByteStream,
        attrs: &IMFAttributes,
    ) -> Result<IMFSourceReader, Error> {
        use windows::core::Interface;
        let mut out = None;
        // SAFETY: the input COM references outlive the call. The reader
        // receives its own reference to the in-memory byte stream.
        checked(unsafe { (self.reader)(source.as_raw(), attrs.as_raw(), &raw mut out) }.ok())?;
        out.ok_or(Error::Decode("missing MF source reader"))
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        // SAFETY: the reader is dropped before this field, and this one
        // successful startup still has both DLL references and COM alive.
        let _ = unsafe { (self.shutdown)() };
    }
}
