//! What Windows knows about a camera besides its pictures: where it looks,
//! whether it may be used, and when one comes or goes.

use std::{
    ffi::c_void,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use windows::{
    Win32::{
        Devices::{
            DeviceAndDriverInstallation::{
                CM_Get_DevNode_PropertyW, CM_Get_Device_Interface_PropertyW, CM_Get_Parent,
                CM_LOCATE_DEVNODE_NORMAL, CM_Locate_DevNodeW, CM_NOTIFY_ACTION,
                CM_NOTIFY_EVENT_DATA, CM_NOTIFY_FILTER, CM_NOTIFY_FILTER_0, CM_NOTIFY_FILTER_0_0,
                CM_NOTIFY_FILTER_TYPE_DEVICEINTERFACE, CM_Register_Notification,
                CM_Unregister_Notification, CR_SUCCESS, HCMNOTIFICATION,
            },
            Properties::{
                DEVPKEY_Device_InstanceId, DEVPKEY_Device_PhysicalDeviceLocation, DEVPROPTYPE,
            },
        },
        Foundation::ERROR_SUCCESS,
        Media::KernelStreaming::KSCATEGORY_VIDEO_CAMERA,
        System::Registry::{
            HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW,
        },
    },
    core::{HSTRING, PCWSTR, w},
};

use crate::{Facing, Permission};

/// Where the camera looks, which only the maker of a tablet or a laptop can
/// tell the system.
pub(super) fn facing(id: &str) -> Facing {
    let (mut name, mut kind) = ([0_u16; 256], DEVPROPTYPE::default());
    let mut len = size_of_val(&name) as u32;
    let mut node = 0;
    // SAFETY: names that end, and places of ours with their length.
    let found = unsafe {
        CM_Get_Device_Interface_PropertyW(
            &HSTRING::from(id),
            &DEVPKEY_Device_InstanceId,
            &raw mut kind,
            Some(name.as_mut_ptr().cast()),
            &raw mut len,
            0,
        ) == CR_SUCCESS
            // The system ends it, and the last place is none of its.
            && name[255] == 0
            && CM_Locate_DevNodeW(
                &raw mut node,
                PCWSTR(name.as_ptr()),
                CM_LOCATE_DEVNODE_NORMAL,
            ) == CR_SUCCESS
    };
    if !found {
        return Facing::Unknown;
    }
    match panel(node) {
        Facing::Unknown => {
            let mut parent = 0;
            // A camera with a microphone is a part of a device, and only the
            // whole was given a place.
            // SAFETY: a number, and a place of ours for another one.
            if unsafe { CM_Get_Parent(&raw mut parent, node, 0) } == CR_SUCCESS {
                panel(parent)
            } else {
                Facing::Unknown
            }
        }
        known => known,
    }
}

fn panel(node: u32) -> Facing {
    let (mut place, mut kind) = ([0_u8; 64], DEVPROPTYPE::default());
    let mut len = place.len() as u32;
    // SAFETY: a place of ours with its length.
    let found = unsafe {
        CM_Get_DevNode_PropertyW(
            node,
            &DEVPKEY_Device_PhysicalDeviceLocation,
            &raw mut kind,
            Some(place.as_mut_ptr()),
            &raw mut len,
            0,
        )
    };
    if found == CR_SUCCESS {
        side(&place[..place.len().min(len as usize)])
    } else {
        Facing::Unknown
    }
}

/// The side of the case in the firmware's description of where a device is
/// (ACPI 6.1.8, `_PLD`): bits 67 to 69.
fn side(place: &[u8]) -> Facing {
    match place.get(8).map(|byte| byte >> 3 & 7) {
        Some(4) => Facing::Front,
        Some(5) => Facing::Back,
        _ => Facing::Unknown,
    }
}

/// The three switches of the privacy settings: for the machine, for this
/// person, and for programs that are not from the shop. Nobody is ever asked.
pub(crate) fn permission() -> Permission {
    const STORE: &str =
        r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\webcam";
    let no = says_no(HKEY_LOCAL_MACHINE, STORE)
        || says_no(HKEY_CURRENT_USER, STORE)
        || says_no(HKEY_CURRENT_USER, &format!(r"{STORE}\NonPackaged"));
    if no {
        Permission::Denied
    } else {
        Permission::Given
    }
}

/// An older Windows has no such switch, and then nobody said no.
fn says_no(root: HKEY, key: &str) -> bool {
    let mut word = [0_u16; 16];
    let mut len = size_of_val(&word) as u32;
    // SAFETY: names that end, and a place of ours with its length.
    let found = unsafe {
        RegGetValueW(
            root,
            &HSTRING::from(key),
            w!("Value"),
            RRF_RT_REG_SZ,
            None,
            Some(word.as_mut_ptr().cast()),
            Some(&raw mut len),
        )
    };
    found == ERROR_SUCCESS && denies(&word)
}

fn denies(word: &[u16]) -> bool {
    let word = word.split(|&letter| letter == 0).next().unwrap_or_default();
    String::from_utf16_lossy(word).eq_ignore_ascii_case("deny")
}

pub(crate) struct Watch {
    changed: Arc<AtomicBool>,
    /// None if the system did not want to tell.
    told: Option<HCMNOTIFICATION>,
}

// SAFETY: the handle is only given back, which any thread may do that is not
// in the middle of being told something.
unsafe impl Send for Watch {}

/// Called by the system for every camera that comes or goes.
unsafe extern "system" fn tell(
    _: HCMNOTIFICATION,
    changed: *const c_void,
    _: CM_NOTIFY_ACTION,
    _: *const CM_NOTIFY_EVENT_DATA,
    _: u32,
) -> u32 {
    // SAFETY: what `Watch::new` gave, which lives until nobody calls this
    // any more.
    unsafe { &*changed.cast::<AtomicBool>() }.store(true, Ordering::Relaxed);
    ERROR_SUCCESS.0
}

impl Watch {
    pub(crate) fn new() -> Self {
        let changed = Arc::<AtomicBool>::default();
        let which = CM_NOTIFY_FILTER {
            cbSize: size_of::<CM_NOTIFY_FILTER>() as u32,
            FilterType: CM_NOTIFY_FILTER_TYPE_DEVICEINTERFACE,
            u: CM_NOTIFY_FILTER_0 {
                DeviceInterface: CM_NOTIFY_FILTER_0_0 {
                    ClassGuid: KSCATEGORY_VIDEO_CAMERA,
                },
            },
            ..Default::default()
        };
        let mut told = HCMNOTIFICATION::default();
        // SAFETY: a question of its own length, and a flag that `drop` keeps
        // until the system has stopped calling.
        let code = unsafe {
            CM_Register_Notification(
                &raw const which,
                Some(Arc::as_ptr(&changed).cast()),
                Some(tell),
                &raw mut told,
            )
        };
        Self {
            changed,
            told: (code == CR_SUCCESS).then_some(told),
        }
    }

    pub(crate) fn changed(&mut self) -> bool {
        self.changed.swap(false, Ordering::Relaxed)
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        if let Some(told) = self.told {
            // SAFETY: given back once. Waits for a call that is under way, so
            // the flag may go afterwards.
            unsafe { CM_Unregister_Notification(told) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_firmware_says_on_which_side_a_camera_is() {
        let place = |side: u8| {
            let mut place = [0xff; 20];
            place[8] = 0b1100_0111 | side << 3;
            place
        };
        assert_eq!(side(&place(4)), Facing::Front);
        assert_eq!(side(&place(5)), Facing::Back);
        for other in [0, 1, 2, 3, 6, 7] {
            assert_eq!(side(&place(other)), Facing::Unknown);
        }
        assert_eq!(side(&place(4)[..8]), Facing::Unknown);
        assert_eq!(facing("no such camera"), Facing::Unknown);
    }

    #[test]
    fn only_a_clear_no_is_one() {
        let word = |word: &str| {
            let mut all: Vec<u16> = word.encode_utf16().collect();
            all.resize(16, 0);
            denies(&all)
        };
        assert!(word("Deny") && word("deny"));
        assert!(!word("Allow") && !word("Prompt") && !word("") && !word("Denying"));
        assert!(!says_no(HKEY_CURRENT_USER, r"Software\No Such Key"));
    }

    #[test]
    fn a_camera_that_comes_is_told_once() {
        let mut watch = Watch::new();
        assert!(watch.told.is_some());
        watch.changed();
        let flag = Arc::as_ptr(&watch.changed).cast();
        // SAFETY: as the system calls it, with the flag of a live watch.
        unsafe {
            tell(
                HCMNOTIFICATION::default(),
                flag,
                CM_NOTIFY_ACTION(0),
                std::ptr::null(),
                0,
            );
        }
        assert!(watch.changed());
        assert!(!watch.changed());
    }
}
