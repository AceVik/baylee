//! The libraries that a graphics card's driver brings.
//!
//! Each is loaded by its full path from where only an administrator can write:
//! whoever can put a file beside the program does not get into it this way.
#![allow(unsafe_code)]

use std::{
    ffi::{CStr, c_void},
    ptr::NonNull,
};

/// Which one.
#[derive(Clone, Copy)]
pub enum Which {
    /// NVIDIA's card.
    Cuda,
    /// Its encoder.
    Encoder,
    /// Vulkan's loader.
    Vulkan,
}

/// A loaded library. It stays loaded until the process ends.
pub struct Library(Inner);

#[cfg(target_os = "linux")]
type Inner = baylee_avif::linux_library::Library;

#[cfg(target_os = "linux")]
impl Library {
    pub fn open(which: Which) -> Option<Self> {
        let name = match which {
            Which::Cuda => "cuda",
            Which::Encoder => "nvidia-encode",
            Which::Vulkan => "vulkan",
        };
        Inner::driver(name, 1).map(Self)
    }

    /// Where a function of its lies.
    pub fn symbol(&self, name: &CStr) -> Option<NonNull<c_void>> {
        self.0.symbol(name)
    }
}

#[cfg(target_os = "windows")]
type Inner = NonNull<c_void>;

#[cfg(target_os = "windows")]
impl Library {
    pub fn open(which: Which) -> Option<Self> {
        use windows_sys::{
            Win32::System::LibraryLoader::{LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW},
            core::w,
        };
        let name = match which {
            Which::Cuda => w!("nvcuda.dll"),
            Which::Encoder => w!("nvEncodeAPI64.dll"),
            Which::Vulkan => w!("vulkan-1.dll"),
        };
        // SAFETY: a name that ends with a zero, looked for in the system's own
        // folder alone.
        let handle =
            unsafe { LoadLibraryExW(name, std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) };
        NonNull::new(handle).map(Self)
    }

    /// Where a function of its lies.
    pub fn symbol(&self, name: &CStr) -> Option<NonNull<c_void>> {
        use windows_sys::Win32::System::LibraryLoader::GetProcAddress;
        // SAFETY: the handle is never closed, and the name ends with a zero.
        let found = unsafe { GetProcAddress(self.0.as_ptr(), name.as_ptr().cast()) }?;
        NonNull::new(found as *mut c_void)
    }
}
