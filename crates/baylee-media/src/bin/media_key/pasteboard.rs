//! Temporary, local-only handoff to the operator's password manager.
//! Concealed and transient types are advisory to clipboard managers. Other
//! applications on this Mac can still read the general pasteboard.

use objc2::{rc::autoreleasepool, runtime::ProtocolObject};
use objc2_app_kit::{NSPasteboard, NSPasteboardContentsOptions, NSPasteboardItem};
use objc2_foundation::{NSArray, NSData, NSString, ns_string};

const FAILED: &str = "Die lokale Zwischenablage ist nicht verfügbar.";

struct ClearIfUnchanged<Count: Fn() -> isize, Clear: Fn()> {
    written: isize,
    count: Count,
    clear: Clear,
}

impl<Count: Fn() -> isize, Clear: Fn()> Drop for ClearIfUnchanged<Count, Clear> {
    fn drop(&mut self) {
        if (self.count)() == self.written {
            (self.clear)();
        }
    }
}

pub(super) fn with_seed<T>(
    seed: &[u8; 64],
    wait: impl FnOnce() -> Result<T, &'static str>,
) -> Result<T, &'static str> {
    if !seed.iter().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err("Ungültiges Schlüsselformat.");
    }
    autoreleasepool(|_| {
        // Publish all types together, never a separate, unmarked text item.
        // The extra type identifies our own write without reading any text.
        let marker = NSString::from_str(&format!("app.baylee.media-key-{}", std::process::id()));
        let types = NSArray::from_slice(&[&*marker]);
        let item = NSPasteboardItem::new();
        let empty = NSData::with_bytes(&[]);
        if !item.setData_forType(&empty, ns_string!("org.nspasteboard.ConcealedType"))
            || !item.setData_forType(&empty, ns_string!("org.nspasteboard.TransientType"))
            || !item.setData_forType(&empty, &marker)
            || !item.setData_forType(
                &NSData::with_bytes(seed),
                ns_string!("public.utf8-plain-text"),
            )
        {
            return Err(FAILED);
        }
        let objects = NSArray::from_slice(&[ProtocolObject::from_ref(&*item)]);
        let board = NSPasteboard::generalPasteboard();
        let prepared =
            board.prepareForNewContentsWithOptions(NSPasteboardContentsOptions::CurrentHostOnly);
        if board.changeCount() != prepared {
            return Err(FAILED);
        }
        let written = board.writeObjects(&objects);
        let count = board.changeCount();
        if board.availableTypeFromArray(&types).is_none() {
            return Err(FAILED);
        }
        let _guard = ClearIfUnchanged {
            written: count,
            count: || board.changeCount(),
            clear: || {
                board.clearContents();
            },
        };
        if !written || board.changeCount() != count {
            return Err(FAILED);
        }
        wait()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn cleanup_preserves_other_copies_even_on_early_return() {
        for replacement in [false, true] {
            let count = Cell::new(1);
            let cleared = Cell::new(false);
            let finish = || -> Result<(), ()> {
                let _guard = ClearIfUnchanged {
                    written: count.get(),
                    count: || count.get(),
                    clear: || cleared.set(true),
                };
                if replacement {
                    count.set(2);
                }
                Err(())
            };
            assert!(finish().is_err());
            assert_eq!(cleared.get(), !replacement);
        }
    }
}
