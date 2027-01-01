//! PNG interchange. A copied file is read through the same bounds as a drop.
use crate::filepick::Answer;

pub(super) const DESKTOP: bool = true;

pub(crate) fn paste() -> Answer {
    if let Some(path) = arboard::Clipboard::new()
        .ok()
        .and_then(|mut c| c.get().file_list().ok())
        .and_then(|files| files.into_iter().next())
    {
        return crate::filepick::read(&path, crate::filepick::Kind::Chat.most());
    }
    platform::read().map_or(Answer::Nothing, Answer::Chosen)
}

pub(crate) fn copy(pixels: &image::RgbaImage) -> bool {
    let mut buffer = std::io::Cursor::new(Vec::new());
    pixels
        .write_to(&mut buffer, image::ImageFormat::Png)
        .is_ok()
        && platform::write(buffer.into_inner())
}

#[cfg(target_os = "linux")]
mod platform {
    use wl_clipboard_rs::{copy, paste};
    const MIME: &str = "image/png";
    pub fn read() -> Option<Vec<u8>> {
        use std::io::Read;
        if let Ok((reader, _)) = paste::get_contents(
            paste::ClipboardType::Regular,
            paste::Seat::Unspecified,
            paste::MimeType::Specific(MIME),
        ) {
            let mut data = Vec::new();
            reader
                .take(crate::filepick::Kind::Chat.most() + 1)
                .read_to_end(&mut data)
                .ok()?;
            return Some(data);
        }
        super::x11::read()
    }

    pub fn write(data: Vec<u8>) -> bool {
        if std::env::var_os("WAYLAND_DISPLAY").is_some()
            && copy::Options::new()
                .copy(
                    copy::Source::Bytes(data.clone().into_boxed_slice()),
                    copy::MimeType::Specific(MIME.into()),
                )
                .is_ok()
        {
            return true;
        }
        super::x11::write(data).is_some()
    }
}

#[cfg(target_os = "linux")]
mod x11;

#[cfg(windows)]
mod platform {
    use clipboard_win::{formats::RawData, raw};
    pub fn read() -> Option<Vec<u8>> {
        let format = raw::register_format("PNG")?.get();
        let _access = clipboard_win::Clipboard::new_attempts(3).ok()?;
        if raw::size(format)?.get() > 40_000_000 {
            return None;
        }
        clipboard_win::get(RawData(format)).ok()
    }
    pub fn write(data: Vec<u8>) -> bool {
        raw::register_format("PNG").is_some_and(|format| {
            clipboard_win::set_clipboard(RawData(format.get()), data.as_slice()).is_ok()
        })
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use objc2_app_kit::NSPasteboard;
    use objc2_foundation::{NSData, NSString};
    pub fn read() -> Option<Vec<u8>> {
        let board = NSPasteboard::generalPasteboard();
        let bytes = board.dataForType(&NSString::from_str("public.png"))?;
        (bytes.len() <= 40_000_000).then(|| bytes.to_vec())
    }
    pub fn write(data: Vec<u8>) -> bool {
        let board = NSPasteboard::generalPasteboard();
        board.clearContents();
        board.setData_forType(
            Some(&NSData::with_bytes(&data)),
            &NSString::from_str("public.png"),
        )
    }
}
