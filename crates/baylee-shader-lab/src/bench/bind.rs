//! A scene made ready to be drawn: its vertex stage, written to fit what the
//! fragment stage reads, its uniforms filled field by field, its pictures.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context as _, Result, anyhow, bail};
use image::RgbaImage;
use naga::{AddressSpace, Binding, ImageClass, Module, ShaderStage, TypeInner};
use wgpu::util::DeviceExt as _;

use super::geometry::{Camera, FLOATS, shape};
use super::{Card, Stand, TARGET, View};
use crate::scenes::{Blend, Picture, Scene, Shape, Values};

/// Writes `values` over the scalars of a uniform's type, in order.
struct Filler<'a> {
    module: &'a Module,
    layouts: naga::proc::Layouter,
}

impl Filler<'_> {
    fn slots(&self, ty: naga::Handle<naga::Type>, at: u32, out: &mut Vec<u32>) {
        match &self.module.types[ty].inner {
            TypeInner::Scalar(_) => out.push(at),
            TypeInner::Vector { size, .. } => {
                out.extend((0..*size as u32).map(|lane| at + lane * 4));
            }
            TypeInner::Matrix { columns, rows, .. } => {
                let stride = if *rows as u32 == 2 { 8 } else { 16 };
                for column in 0..*columns as u32 {
                    out.extend((0..*rows as u32).map(|lane| at + column * stride + lane * 4));
                }
            }
            TypeInner::Array { base, size, stride } => {
                let naga::ArraySize::Constant(count) = size else {
                    return;
                };
                for number in 0..count.get() {
                    self.slots(*base, at + number * stride, out);
                }
            }
            TypeInner::Struct { members, .. } => {
                for member in members {
                    self.slots(member.ty, at + member.offset, out);
                }
            }
            _ => {}
        }
    }

    /// The bytes of the uniform `name` of type `ty`, `named` written in.
    fn bytes(
        &self,
        name: &str,
        ty: naga::Handle<naga::Type>,
        named: &[(String, Values)],
    ) -> Result<Vec<u8>> {
        let mut bytes = vec![0u8; self.layouts[ty].size as usize];
        for (path, values) in named {
            let (head, field) = path.split_once('.').unwrap_or((path, ""));
            if head != name {
                continue;
            }
            let mut slots = Vec::new();
            if field.is_empty() {
                self.slots(ty, 0, &mut slots);
            } else {
                let TypeInner::Struct { members, .. } = &self.module.types[ty].inner else {
                    bail!("{name} has no fields");
                };
                let member = members
                    .iter()
                    .find(|member| member.name.as_deref() == Some(field))
                    .ok_or_else(|| anyhow!("{name} has no field {field}"))?;
                self.slots(member.ty, member.offset, &mut slots);
            }
            let words: Vec<[u8; 4]> = match values {
                Values::F(values) => values.iter().map(|v| v.to_le_bytes()).collect(),
                Values::U(values) => values.iter().map(|v| v.to_le_bytes()).collect(),
            };
            if words.len() > slots.len() {
                bail!("{path} holds {} numbers, not {}", slots.len(), words.len());
            }
            for (slot, word) in slots.into_iter().zip(words) {
                bytes[slot as usize..slot as usize + 4].copy_from_slice(&word);
            }
        }
        Ok(bytes)
    }
}

/// What each input of the fragment is fed with, by its name.
fn vertex_stage(module: &Module) -> Result<String> {
    let entry = module
        .entry_points
        .iter()
        .find(|entry| entry.stage == ShaderStage::Fragment)
        .context("no fragment stage")?;
    let mut fields = String::new();
    let mut writes = String::new();
    let mut take = |name: Option<&str>, ty: naga::Handle<naga::Type>, binding: Option<&Binding>| {
        let Some(Binding::Location {
            location,
            interpolation,
            ..
        }) = binding
        else {
            return Ok(());
        };
        let name = name.unwrap_or_default();
        let (kind, zero) = match &module.types[ty].inner {
            TypeInner::Scalar(scalar) if scalar.kind == naga::ScalarKind::Float => {
                ("f32".to_owned(), "0.0".to_owned())
            }
            TypeInner::Scalar(_) => ("u32".to_owned(), "0u".to_owned()),
            TypeInner::Vector { size, .. } => {
                let kind = format!("vec{}<f32>", *size as u8);
                (kind.clone(), format!("{kind}()"))
            }
            other => bail!("cannot feed {name}: {other:?}"),
        };
        let flat = if matches!(interpolation, Some(naga::Interpolation::Flat)) {
            "@interpolate(flat) "
        } else {
            ""
        };
        let _ = writeln!(fields, "@location({location}) {flat}f{location}: {kind},");
        let value = match name {
            "uv" => "uv".to_owned(),
            "size" => "frame.size".to_owned(),
            "world_position" => "world".to_owned(),
            "world_normal" => "normal".to_owned(),
            "local_pos" => "world.xyz".to_owned(),
            // A die's own (`baylee_dice/dice.wesl`).
            "mark" => "uv".to_owned(),
            "facing" => "normal".to_owned(),
            "place" | "rim_cell" | "eye" | "turn_x" | "turn_y" => name.to_owned(),
            _ => zero,
        };
        let _ = writeln!(writes, "out.f{location} = {value};");
        Ok(())
    };
    for argument in &entry.function.arguments {
        if let TypeInner::Struct { members, .. } = &module.types[argument.ty].inner {
            for member in members {
                take(member.name.as_deref(), member.ty, member.binding.as_ref())?;
            }
        } else {
            take(
                argument.name.as_deref(),
                argument.ty,
                argument.binding.as_ref(),
            )?;
        }
    }
    Ok(format!(
        "struct Frame {{ size: vec2<f32>, spare: vec2<f32> }}
@group(0) @binding(99) var<uniform> frame: Frame;
struct Out {{ @builtin(position) position: vec4<f32>,\n{fields}}}
@vertex fn vertex(@location(0) clip: vec4<f32>, @location(1) world: vec4<f32>,
    @location(2) normal: vec3<f32>, @location(3) uv: vec2<f32>,
    @location(4) place: vec3<f32>, @location(5) rim_cell: vec2<f32>, @location(6) eye: vec3<f32>,
    @location(7) turn_x: vec3<f32>, @location(8) turn_y: vec3<f32>) -> Out {{
    var out: Out;
    out.position = clip;
    let size = frame.size;
    {writes}return out;
}}"
    ))
}

impl Card {
    fn texture(&self, root: &Path, picture: &Picture) -> Result<(wgpu::Texture, bool)> {
        let painted = |size: [u32; 2]| {
            RgbaImage::from_fn(size[0], size[1], |x, y| {
                let (u, v) = (x as f32 / size[0] as f32, y as f32 / size[1] as f32);
                let broad = (u * 7.0 + (v * 5.0).sin()).sin() * 0.5 + 0.5;
                let fine = (x as f32 * 0.9).sin() * (y as f32 * 0.7).cos() * 0.12;
                let level = |k: f32| ((broad * k + v * 0.4 + fine).clamp(0.0, 1.0) * 255.0) as u8;
                image::Rgba([level(0.55), level(0.4), level(0.35), 255])
            })
        };
        let (levels, colour, repeats) = match picture {
            Picture::Numbers {
                size,
                format,
                levels,
                repeats,
                bytes,
            } => {
                let texture = self.device.create_texture_with_data(
                    &self.queue,
                    &descriptor(*size, *levels, *format),
                    wgpu::util::TextureDataOrder::LayerMajor,
                    bytes,
                );
                return Ok((texture, *repeats));
            }
            Picture::Painting(size) => (vec![painted(*size)], true, false),
            Picture::File {
                path,
                colour,
                mips,
                repeats,
            } => {
                let first = image::open(root.join(path))
                    .with_context(|| format!("opening {}", path.display()))?
                    .to_rgba8();
                let mut levels = vec![first];
                let halvings = if *mips {
                    levels[0].width().max(levels[0].height()).ilog2()
                } else {
                    0
                };
                for _ in 0..halvings {
                    let last = levels.last().expect("one");
                    let (w, h) = (last.width(), last.height());
                    let next = image::imageops::resize(
                        last,
                        (w / 2).max(1),
                        (h / 2).max(1),
                        image::imageops::FilterType::Triangle,
                    );
                    levels.push(next);
                }
                (levels, *colour, *repeats)
            }
        };
        let format = if colour {
            wgpu::TextureFormat::Rgba8UnormSrgb
        } else {
            wgpu::TextureFormat::Rgba8Unorm
        };
        let bytes: Vec<u8> = levels
            .iter()
            .flat_map(|level| level.as_raw().clone())
            .collect();
        let size = [levels[0].width(), levels[0].height()];
        let texture = self.device.create_texture_with_data(
            &self.queue,
            &descriptor(size, levels.len() as u32, format),
            wgpu::util::TextureDataOrder::LayerMajor,
            &bytes,
        );
        Ok((texture, repeats))
    }

    /// Makes `scene` ready with the composed shader `wgsl`.
    ///
    /// # Errors
    /// If the scene and the shader do not fit each other.
    pub fn stand(
        &self,
        root: &Path,
        scene: &Scene,
        wgsl: &str,
        module: &Module,
        view: View,
        see_through: bool,
    ) -> Result<Stand> {
        let size = view.size(scene);
        let screen = size.map(|side| side as f32);
        let vertex = self
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("vertex"),
                source: wgpu::ShaderSource::Wgsl(vertex_stage(module)?.into()),
            });
        let fragment = self
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(scene.name),
                source: wgpu::ShaderSource::Wgsl(wgsl.into()),
            });
        let entry = module
            .entry_points
            .iter()
            .find(|entry| entry.stage == ShaderStage::Fragment)
            .context("no fragment stage")?;
        let over = wgpu::BlendFactor::OneMinusSrcAlpha;
        let blend = |colour: wgpu::BlendFactor, under: wgpu::BlendFactor| wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: colour,
                dst_factor: under,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: under,
                operation: wgpu::BlendOperation::Add,
            },
        };
        let blend = match scene.blend {
            _ if see_through => None,
            Blend::Opaque => None,
            Blend::Alpha => Some(blend(wgpu::BlendFactor::SrcAlpha, over)),
            Blend::Premultiplied => Some(blend(wgpu::BlendFactor::One, over)),
            Blend::Added => Some(blend(wgpu::BlendFactor::SrcAlpha, wgpu::BlendFactor::One)),
        };
        let pipeline = self
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(scene.name),
                layout: None,
                vertex: wgpu::VertexState {
                    module: &vertex,
                    entry_point: Some("vertex"),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: FLOATS * 4,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![
                            0 => Float32x4, 1 => Float32x4, 2 => Float32x3, 3 => Float32x2,
                            4 => Float32x3, 5 => Float32x2, 6 => Float32x3, 7 => Float32x3,
                            8 => Float32x3
                        ],
                    })],
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &fragment,
                    entry_point: Some(&entry.name),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: TARGET,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            });
        let (corners, pixels) = shape(scene, size);
        let mut bytes = Vec::new();
        for corner in &corners {
            corner.push(&mut bytes);
        }
        let vertices = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: &bytes,
                usage: wgpu::BufferUsages::VERTEX,
            });
        let eye = match &scene.shape {
            Shape::Panel | Shape::Die(_) => [0.0; 3],
            Shape::Slab(span) => Camera::over(*span, screen).eye,
            Shape::Lying(..) => Camera::over([38.0, 24.0], screen).eye,
        };
        let groups = self.groups(root, scene, module, &pipeline, view, screen, eye)?;
        Ok(Stand {
            pipeline,
            groups,
            vertices,
            corners: corners.len() as u32,
            pixels,
        })
    }

    fn uniform(&self, name: &str, contents: &[u8]) -> wgpu::Buffer {
        self.device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(name),
                contents,
                usage: wgpu::BufferUsages::UNIFORM,
            })
    }

    fn sampler(&self, repeats: bool) -> wgpu::Sampler {
        let mode = if repeats {
            wgpu::AddressMode::Repeat
        } else {
            wgpu::AddressMode::ClampToEdge
        };
        self.device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: mode,
            address_mode_v: mode,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn groups(
        &self,
        root: &Path,
        scene: &Scene,
        module: &Module,
        pipeline: &wgpu::RenderPipeline,
        view: View,
        screen: [f32; 2],
        eye: [f32; 3],
    ) -> Result<Vec<(u32, wgpu::BindGroup)>> {
        let mut named: Vec<(String, Values)> = scene
            .values
            .iter()
            .map(|(name, values)| ((*name).to_owned(), values.clone()))
            .collect();
        named.push((
            "globals.time".into(),
            Values::F(vec![view.time.unwrap_or(scene.time)]),
        ));
        named.push(("view.world_position".into(), Values::F(eye.to_vec())));
        let port = vec![0.0, 0.0, screen[0], screen[1]];
        named.push(("view.viewport".into(), Values::F(port.clone())));
        named.push(("view.main_pass_viewport".into(), Values::F(port)));
        let mut layouts = naga::proc::Layouter::default();
        layouts
            .update(module.to_ctx())
            .map_err(|error| anyhow!("{error:?}"))?;
        let filler = Filler { module, layouts };
        let used = used_globals(module);
        let mut unread: Vec<&str> = scene.pictures.iter().map(|(name, _)| *name).collect();
        let mut known: Vec<String> = Vec::new();
        let mut held: HashMap<u32, Vec<(u32, Held)>> = HashMap::new();
        let mut repeats = false;
        for (at, global) in module.global_variables.iter() {
            let (Some(binding), Some(name)) = (&global.binding, &global.name) else {
                continue;
            };
            // An import composed into another module carries its module's
            // name before its own; ours are written into the entry itself.
            let name = ["_view", "_globals"]
                .iter()
                .find(|own| name.ends_with(**own))
                .map_or(name.trim_end_matches('_'), |own| &own[1..]);
            known.push(name.to_owned());
            unread.retain(|picture| *picture != name);
            if !used.contains(&at) {
                continue;
            }
            let entry = match (&global.space, &module.types[global.ty].inner) {
                (AddressSpace::Uniform, _) => {
                    Held::Buffer(self.uniform(name, &filler.bytes(name, global.ty, &named)?))
                }
                (_, TypeInner::Image { class, .. }) => {
                    if !matches!(class, ImageClass::Sampled { .. }) {
                        bail!("{name}: no picture of that kind");
                    }
                    let (_, picture) = scene
                        .pictures
                        .iter()
                        .find(|(picture, _)| *picture == name)
                        .ok_or_else(|| anyhow!("{}: no picture for {name}", scene.name))?;
                    let (texture, again) = self.texture(root, picture)?;
                    repeats |= again;
                    Held::Texture(texture.create_view(&wgpu::TextureViewDescriptor::default()))
                }
                (_, TypeInner::Sampler { .. }) => Held::Sampler,
                (space, _) => bail!("{name}: {space:?}"),
            };
            held.entry(binding.group)
                .or_default()
                .push((binding.binding, entry));
        }
        if let Some(name) = unread.first() {
            bail!("{} has no picture {name}", scene.shader);
        }
        for (path, _) in &scene.values {
            let head = path.split('.').next().unwrap_or(path);
            if !known.iter().any(|name| name == head) {
                bail!("{} has no uniform {head}", scene.shader);
            }
        }
        let sampler = self.sampler(repeats);
        let frame: Vec<u8> = [screen[0], screen[1], 0.0, 0.0]
            .iter()
            .flat_map(|v: &f32| v.to_le_bytes())
            .collect();
        let frame = self.uniform("frame", &frame);
        held.entry(0).or_default().push((99, Held::Buffer(frame)));
        let mut groups = Vec::new();
        for (group, entries) in held {
            let entries: Vec<wgpu::BindGroupEntry> = entries
                .iter()
                .map(|(binding, held)| wgpu::BindGroupEntry {
                    binding: *binding,
                    resource: match held {
                        Held::Buffer(buffer) => buffer.as_entire_binding(),
                        Held::Texture(view) => wgpu::BindingResource::TextureView(view),
                        Held::Sampler => wgpu::BindingResource::Sampler(&sampler),
                    },
                })
                .collect();
            groups.push((
                group,
                self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: None,
                    layout: &pipeline.get_bind_group_layout(group),
                    entries: &entries,
                }),
            ));
        }
        Ok(groups)
    }
}

enum Held {
    Buffer(wgpu::Buffer),
    Texture(wgpu::TextureView),
    Sampler,
}

/// The bindings the fragment stage reads: a pipeline laid out by its shader
/// has no place for the others.
fn used_globals(module: &Module) -> Vec<naga::Handle<naga::GlobalVariable>> {
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(module)
    .expect("validated when it was composed");
    let at = module
        .entry_points
        .iter()
        .position(|entry| entry.stage == ShaderStage::Fragment)
        .expect("a fragment stage");
    let info = info.get_entry_point(at);
    module
        .global_variables
        .iter()
        .map(|(global, _)| global)
        .filter(|global| !info[*global].is_empty())
        .collect()
}

pub fn descriptor(
    size: [u32; 2],
    levels: u32,
    format: wgpu::TextureFormat,
) -> wgpu::TextureDescriptor<'static> {
    wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: levels,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    }
}
