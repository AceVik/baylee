//! The screenshot a report may carry: taken as the form opens, kept on this
//! machine unless its box is ticked.
//!
//! PNG only, shrunk until it fits a budget well inside the 2 MB the gateway
//! takes for the whole `client` object; a picture that will not fit even
//! small is dropped rather than sent cut. A page has its browser write the
//! PNG, so nothing is linked for it.

use bevy::prelude::*;

// PLATFORM(browser): the browser scales the frame and writes the PNG, beside the page's thread.
#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(not(target_arch = "wasm32"))]
use native::Frame;
// PLATFORM(browser): the other half of the two lines above.
#[cfg(target_arch = "wasm32")]
mod page;
#[cfg(target_arch = "wasm32")]
use page::Frame;

/// The renderer's request and a bounded wait for its readback.
pub(super) struct Capture {
    entity: Entity,
    frames: u8,
}

/// Cancels an old or timed-out readback. Its observer also checks identity,
/// so a late answer cannot capture the dialog or overwrite a newer report.
pub(super) fn cancel(commands: &mut Commands, desk: &mut super::ReportDesk) {
    if let Some(capture) = desk.capture.take() {
        commands.entity(capture.entity).try_despawn();
        desk.shooting = false;
    }
}

/// Keep the form out of the frame until readback, but never strand the player
/// when the renderer cannot produce a screenshot (including headless tests).
pub(super) fn awaiting_frame(commands: &mut Commands, desk: &mut super::ReportDesk) -> bool {
    if !desk.open {
        cancel(commands, desk);
        return false;
    }
    let Some(capture) = desk.capture.as_mut() else {
        return false;
    };
    capture.frames += 1;
    if capture.frames <= 30 {
        return true;
    }
    cancel(commands, desk);
    false
}

/// Asks for the current frame. Encoding can continue while the form is up;
/// only the GPU readback must precede drawing it.
pub(super) fn take(commands: &mut Commands, opening: u64) -> Capture {
    use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
    let entity = commands
        .spawn(Screenshot::primary_window())
        .observe(
            move |captured: On<ScreenshotCaptured>, mut desk: ResMut<super::ReportDesk>| {
                if !desk.open
                    || desk.opening != opening
                    || desk
                        .capture
                        .as_ref()
                        .is_none_or(|capture| capture.entity != captured.entity)
                {
                    return;
                }
                desk.capture = None;
                let image = captured.image.clone();
                desk.shot_encoding = Some(
                    bevy::tasks::AsyncComputeTaskPool::get()
                        .spawn(async move { (opening, encode(image).await) }),
                );
            },
        )
        .id();
    Capture { entity, frames: 0 }
}

/// The frame as a PNG light enough to send, or `None`.
async fn encode(image: Image) -> Option<baylee_client_core::bugreport::Screenshot> {
    /// The most the encoded picture may weigh, before base64.
    const BUDGET: usize = 900_000;
    /// The widths tried, widest first.
    const WIDTHS: [u32; 3] = [1280, 960, 640];
    let frame = Frame::of(image)?;
    let (wide, high) = frame.size();
    for most in WIDTHS {
        let (width, height) = if wide > most {
            (most, (high * most / wide.max(1)).max(1))
        } else {
            (wide, high)
        };
        let bytes = frame.png(width, height).await?;
        if bytes.len() <= BUDGET {
            return Some(baylee_client_core::bugreport::Screenshot {
                width,
                height,
                png_base64: baylee_client_core::bugreport::base64_encode(&bytes),
            });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::view::screenshot::ScreenshotCaptured;

    #[test]
    fn readback_releases_the_form_before_encoding_finishes() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<super::super::ReportDesk>();
        let capture = take(&mut app.world_mut().commands(), 1);
        let entity = capture.entity;
        {
            let mut desk = app.world_mut().resource_mut::<super::super::ReportDesk>();
            desk.open = true;
            desk.opening = 1;
            desk.shooting = true;
            desk.capture = Some(capture);
        }
        app.world_mut().flush();
        app.world_mut().trigger(ScreenshotCaptured {
            entity,
            image: Image::default(),
        });
        let desk = app.world().resource::<super::super::ReportDesk>();
        assert!(desk.capture.is_none());
        assert!(desk.shot_encoding.is_some());
        assert!(desk.shooting);
    }
}
