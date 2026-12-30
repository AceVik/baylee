//! Draws a decoded picture into a texture.
//!
// PLATFORM(browser): WebGPU reads a decoded picture where it lies, as an
// external texture, and `wgpu` 30 has that for the desktop alone, so the few
// calls it takes are made here, on `wgpu`'s own device. What `wgpu` offers
// instead is a copy. In WebKit that goes through the page's one thread: 14.9 ms
// for a picture of 3840 × 2160 against 1.4 ms drawn (23.12.2026, M1 Max);
// Chrome takes 0.7 and 0.6 ms.

use super::object;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::VideoFrame;
use web_sys::js_sys::{Array, Object, Promise};

/// Everything a device may say against an order.
const ERRORS: [&str; 3] = ["validation", "internal", "out-of-memory"];

/// Gives `device`, a `GPUDevice`, the orders of `work` and catches what it says
/// against them. An error nobody catches is the end of the program on the
/// game's own device. It is said later: ask [`is_clean`].
///
/// # Errors
///
/// The browser throws at the work, or has no such device any more.
pub fn caught<T>(
    device: &JsValue,
    work: impl FnOnce() -> Result<T, JsValue>,
) -> Result<(T, Promise), JsValue> {
    let device = device.unchecked_ref::<Device>();
    for kind in ERRORS {
        device.push_error_scope(kind)?;
    }
    let done = work();
    // Every scope is closed, whatever came of the work.
    let told = ERRORS.map(|_| device.pop_error_scope());
    let all = Array::new();
    for told in told {
        let told: JsValue = told?.into();
        all.push(&told);
    }
    Ok((done?, Promise::all(&all)))
}

/// Whether the device took the orders [`caught`] handed it.
pub async fn is_clean(told: Promise) -> bool {
    let told = JsFuture::from(told).await;
    told.is_ok_and(|told| Array::from(&told).iter().all(|error| error.is_null()))
}

/// Copies `picture`, an `ImageBitmap`, into `texture`, a `GPUTexture` of its
/// size. `wgpu` has this order too, and panics when the browser throws at it.
///
/// # Errors
///
/// The browser throws at it.
pub fn copy(
    device: &JsValue,
    picture: &JsValue,
    texture: &JsValue,
    (width, height): (u32, u32),
) -> Result<(), JsValue> {
    device.unchecked_ref::<Device>().queue().copy_picture(
        &object(&[("source", picture.clone())]),
        &object(&[("texture", texture.clone())]),
        &Array::of2(&width.into(), &height.into()),
    )
}

/// The one pipeline that draws pictures on a device.
pub struct Painter {
    device: Device,
    pipeline: Pipeline,
    layout: JsValue,
}

impl Painter {
    /// For `device`, a `GPUDevice`.
    ///
    /// # Errors
    ///
    /// The browser throws at one of its parts.
    pub fn new(device: &JsValue) -> Result<Self, JsValue> {
        let device = device.unchecked_ref::<Device>().clone();
        let code = include_str!("picture.wgsl").into();
        let module = device.create_shader_module(&object(&[("code", code)]))?;
        let target = object(&[("format", "rgba8unorm-srgb".into())]);
        let fragment = object(&[
            ("module", module.clone()),
            ("targets", Array::of1(&target).into()),
        ]);
        let pipeline = device.create_render_pipeline(&object(&[
            ("layout", "auto".into()),
            ("vertex", object(&[("module", module)]).into()),
            ("fragment", fragment.into()),
        ]))?;
        let layout = pipeline.layout(0)?;
        Ok(Self {
            device,
            pipeline,
            layout,
        })
    }

    /// Draws `picture` into each of `onto`, all of them `GPUTexture`s of its
    /// size.
    ///
    /// # Errors
    ///
    /// The browser refuses the picture, and nothing is drawn then.
    pub fn paint(&self, picture: &VideoFrame, onto: &[&JsValue]) -> Result<(), JsValue> {
        let picture = self
            .device
            .import_external_texture(&object(&[("source", picture.into())]))?;
        let entry = object(&[("binding", 0.into()), ("resource", picture)]);
        let group = self.device.create_bind_group(&object(&[
            ("layout", self.layout.clone()),
            ("entries", Array::of1(&entry).into()),
        ]))?;
        let orders = self.device.create_command_encoder()?;
        for texture in onto {
            let attachment = object(&[
                ("view", texture.unchecked_ref::<Texture>().create_view()?),
                ("loadOp", "clear".into()),
                ("storeOp", "store".into()),
            ]);
            let attachments = Array::of1(&attachment).into();
            let pass = orders.begin_render_pass(&object(&[("colorAttachments", attachments)]))?;
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &group);
            pass.draw(3);
            pass.end();
        }
        self.device.queue().submit(&Array::of1(&orders.finish()?))
    }
}

#[wasm_bindgen]
extern "C" {
    #[derive(Clone)]
    type Device;
    #[wasm_bindgen(method, getter)]
    fn queue(this: &Device) -> Queue;
    #[wasm_bindgen(method, catch, js_name = pushErrorScope)]
    fn push_error_scope(this: &Device, filter: &str) -> Result<(), JsValue>;
    #[wasm_bindgen(method, catch, js_name = popErrorScope)]
    fn pop_error_scope(this: &Device) -> Result<Promise, JsValue>;
    #[wasm_bindgen(method, catch, js_name = createShaderModule)]
    fn create_shader_module(this: &Device, descriptor: &Object) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(method, catch, js_name = createRenderPipeline)]
    fn create_render_pipeline(this: &Device, descriptor: &Object) -> Result<Pipeline, JsValue>;
    #[wasm_bindgen(method, catch, js_name = importExternalTexture)]
    fn import_external_texture(this: &Device, descriptor: &Object) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(method, catch, js_name = createBindGroup)]
    fn create_bind_group(this: &Device, descriptor: &Object) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(method, catch, js_name = createCommandEncoder)]
    fn create_command_encoder(this: &Device) -> Result<Encoder, JsValue>;

    type Queue;
    #[wasm_bindgen(method, catch)]
    fn submit(this: &Queue, orders: &Array) -> Result<(), JsValue>;
    #[wasm_bindgen(method, catch, js_name = copyExternalImageToTexture)]
    fn copy_picture(this: &Queue, from: &Object, to: &Object, size: &Array) -> Result<(), JsValue>;

    type Texture;
    #[wasm_bindgen(method, catch, js_name = createView)]
    fn create_view(this: &Texture) -> Result<JsValue, JsValue>;

    type Pipeline;
    #[wasm_bindgen(method, catch, js_name = getBindGroupLayout)]
    fn layout(this: &Pipeline, group: u32) -> Result<JsValue, JsValue>;

    type Encoder;
    #[wasm_bindgen(method, catch, js_name = beginRenderPass)]
    fn begin_render_pass(this: &Encoder, descriptor: &Object) -> Result<Pass, JsValue>;
    #[wasm_bindgen(method, catch)]
    fn finish(this: &Encoder) -> Result<JsValue, JsValue>;

    type Pass;
    #[wasm_bindgen(method, js_name = setPipeline)]
    fn set_pipeline(this: &Pass, pipeline: &Pipeline);
    #[wasm_bindgen(method, js_name = setBindGroup)]
    fn set_bind_group(this: &Pass, index: u32, group: &JsValue);
    #[wasm_bindgen(method)]
    fn draw(this: &Pass, corners: u32);
    #[wasm_bindgen(method)]
    fn end(this: &Pass);
}
