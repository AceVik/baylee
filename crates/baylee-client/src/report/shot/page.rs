//! A page's picture, scaled and written by its browser.

use bevy::prelude::Image;
use wasm_bindgen::{Clamped, JsCast as _, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::js_sys::Uint8Array;
use web_sys::{Blob, ImageData, OffscreenCanvas, OffscreenCanvasRenderingContext2d};

/// The picture as the renderer read it back, on a canvas nobody sees.
pub(super) struct Frame(OffscreenCanvas);

impl Frame {
    pub(super) fn of(image: Image) -> Option<Self> {
        let picture = image.try_into_dynamic().ok()?.into_rgba8();
        let (width, height) = picture.dimensions();
        let mut pixels = picture.into_raw();
        // The page behind the window's picture is not in it.
        for pixel in pixels.chunks_exact_mut(4) {
            pixel[3] = u8::MAX;
        }
        let lay = || -> Result<OffscreenCanvas, JsValue> {
            let (canvas, brush) = canvas(width, height)?;
            let pixels = Clamped(pixels.as_slice());
            let pixels = ImageData::new_with_u8_clamped_array_and_sh(pixels, width, height)?;
            brush.put_image_data(&pixels, 0.0, 0.0)?;
            Ok(canvas)
        };
        lay().ok().map(Self)
    }

    pub(super) fn size(&self) -> (u32, u32) {
        (self.0.width(), self.0.height())
    }

    /// The picture at this size as a PNG, which every browser can write.
    pub(super) async fn png(&self, width: u32, height: u32) -> Option<Vec<u8>> {
        self.written(width, height).await.ok()
    }

    async fn written(&self, width: u32, height: u32) -> Result<Vec<u8>, JsValue> {
        let blob = if (width, height) == self.size() {
            self.0.convert_to_blob()?
        } else {
            let (canvas, brush) = canvas(width, height)?;
            brush.draw_image_with_offscreen_canvas_and_dw_and_dh(
                &self.0,
                0.0,
                0.0,
                f64::from(width),
                f64::from(height),
            )?;
            canvas.convert_to_blob()?
        };
        let blob: Blob = JsFuture::from(blob).await?.dyn_into()?;
        let bytes = JsFuture::from(blob.array_buffer()).await?;
        Ok(Uint8Array::new(&bytes).to_vec())
    }
}

fn canvas(
    width: u32,
    height: u32,
) -> Result<(OffscreenCanvas, OffscreenCanvasRenderingContext2d), JsValue> {
    let canvas = OffscreenCanvas::new(width, height)?;
    let brush = canvas.get_context("2d")?.ok_or(JsValue::NULL)?;
    Ok((canvas, brush.dyn_into()?))
}
