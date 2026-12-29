//! A hint only determines what to probe first. The caller must rerun the probe.

use super::{Device, ROOT, namespace};
use std::ffi::{CStr, c_char, c_int, c_void};
use std::fs::File;
use std::io::{ErrorKind, Read as _, Seek as _, Write as _};
use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _};
use std::path::Path;

/// Read a previous Core ML device and probe choice for a verified G3 pair.
/// Missing, unsafe, invalid or busy entries are cache misses.
#[must_use]
pub fn read_coreml_hint(key: &str) -> Option<(Device, usize)> {
    access(Path::new(&std::env::var_os(ROOT)?), key, None)
}

/// Remember a Core ML device and its one-byte probe choice if caching is enabled.
/// This best-effort write never authorizes inference or replaces a damaged hint.
pub fn write_coreml_hint(key: &str, device: Device, choice: usize) {
    if let Some(root) = std::env::var_os(ROOT) {
        let _ = access(Path::new(&root), key, Some((device, choice)));
    }
}

fn model() -> Option<String> {
    // SAFETY: This declaration matches Darwin's <sys/sysctl.h>.
    unsafe extern "C" {
        fn sysctlbyname(
            name: *const c_char,
            out: *mut c_void,
            len: *mut usize,
            new: *mut c_void,
            new_len: usize,
        ) -> c_int;
    }
    let mut buffer = [0_u8; 64];
    let mut len = buffer.len();
    // SAFETY: The name is NUL-terminated. Both output pointers stay valid
    // for the call and len is the byte capacity of the writable buffer.
    // A null new value and zero length request a read only.
    let status = unsafe {
        sysctlbyname(
            c"hw.model".as_ptr(),
            buffer.as_mut_ptr().cast(),
            &raw mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    if status != 0 {
        return None;
    }
    let name = CStr::from_bytes_with_nul(buffer.get(..len)?)
        .ok()?
        .to_str()
        .ok()?;
    (!name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b','))
        .then(|| name.to_owned())
}

fn access(root: &Path, key: &str, update: Option<(Device, usize)>) -> Option<(Device, usize)> {
    let uid = rustix::process::geteuid().as_raw();
    let scope = namespace(root, key, uid).ok()?;
    let path = root.join(format!(
        "coreml-hint-v1-{scope}-{}-{}",
        model()?,
        key.to_ascii_lowercase()
    ));
    let mut options = File::options();
    options.read(true).custom_flags(
        (rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK)
            .bits()
            .cast_signed(),
    );
    let mut created = false;
    let mut file = if let Some((device, choice)) = update {
        if device == Device::Cpu || choice > usize::from(u8::MAX) {
            return None;
        }
        match options.write(true).create_new(true).mode(0o600).open(&path) {
            Ok(file) => {
                created = true;
                file
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                options.create_new(false).open(&path).ok()?
            }
            Err(_) => return None,
        }
    } else {
        options.open(&path).ok()?
    };
    file.try_lock().ok()?;
    let meta = file.metadata().ok()?;
    if !meta.is_file() || meta.uid() != uid || meta.nlink() != 1 || meta.mode() & 0o7777 != 0o600 {
        return None;
    }
    // Check an existing record under the lock before allowing any write.
    // The complement detects a partial update of the two-byte payload.
    if !created {
        if meta.len() != 6 {
            return None;
        }
        let mut bytes = [0; 6];
        file.read_exact(&mut bytes).ok()?;
        let [b'B', b'1', unit, choice, check_unit, check_choice] = bytes else {
            return None;
        };
        if check_unit != !unit || check_choice != !choice {
            return None;
        }
        let device = match unit {
            b'N' => Device::Npu,
            b'G' => Device::Gpu,
            b'A' => Device::Accelerator,
            _ => return None,
        };
        if update.is_none() {
            return Some((device, usize::from(choice)));
        }
        file.rewind().ok()?;
    }
    let (device, choice) = update?;
    let unit = match device {
        Device::Npu => b'N',
        Device::Gpu => b'G',
        Device::Accelerator => b'A',
        Device::Cpu => return None,
    };
    let choice = u8::try_from(choice).ok()?;
    file.write_all(&[b'B', b'1', unit, choice, !unit, !choice])
        .ok()?;
    update
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::{PermissionsExt as _, symlink};

    #[test]
    fn hint_is_private_bound_to_the_key_and_advisory() -> anyhow::Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        fs::set_permissions(&root, fs::Permissions::from_mode(0o700))?;
        let key = "a".repeat(64);
        let hint = |value| access(&root, &key, value);
        assert!(hint(None).is_none());
        assert!(hint(Some((Device::Cpu, 0))).is_none());
        assert!(hint(Some((Device::Gpu, 256))).is_none());
        assert!(access(&root, &"/".repeat(64), Some((Device::Gpu, 0))).is_none());
        assert!(root.read_dir()?.next().is_none());
        for device in [Device::Npu, Device::Gpu, Device::Accelerator] {
            let value = Some((device, 4));
            assert_eq!(hint(value), value);
            assert_eq!(hint(None), value);
        }
        assert!(access(&root, &"b".repeat(64), None).is_none());
        let path = root.read_dir()?.next().unwrap()?.path();
        let file = File::open(&path)?;
        file.try_lock()?;
        assert!(hint(None).is_none());
        assert!(hint(Some((Device::Npu, 2))).is_none());
        drop(file);
        assert_eq!(hint(None), Some((Device::Accelerator, 4)));
        let target = root.join("other");
        fs::rename(&path, &target)?;
        symlink(&target, &path)?;
        assert!(hint(None).is_none());
        assert!(hint(Some((Device::Npu, 2))).is_none());
        fs::remove_file(&path)?;
        fs::hard_link(&target, &path)?;
        assert!(hint(None).is_none());
        assert!(hint(Some((Device::Npu, 2))).is_none());
        fs::remove_file(&target)?;
        for bad in [b"".as_slice(), b"B1G000", b"unrelated file"] {
            fs::write(&path, bad)?;
            assert!(hint(None).is_none());
            assert!(hint(Some((Device::Npu, 2))).is_none());
            assert_eq!(fs::read(&path)?, bad);
        }
        Ok(())
    }
}
