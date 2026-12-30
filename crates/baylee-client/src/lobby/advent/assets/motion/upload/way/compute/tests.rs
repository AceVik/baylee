use super::*;
use crate::cosmetic_frames::Frame;
use baylee_avif::{Frame as Planes, Matrix};
use bevy::tasks::block_on;

#[test]
fn growth_has_bounded_slack_and_never_wraps() {
    assert_eq!(capacity(0), None);
    assert_eq!(capacity(1), Some(65_536));
    assert_eq!(capacity(65_536), Some(65_536));
    assert_eq!(capacity(65_537), Some(131_072));
    assert_eq!(capacity(LIMIT), Some(LIMIT));
    assert_eq!(capacity(LIMIT + 1), None);
    assert_eq!(capacity(u64::MAX), None);
}

#[test]
fn the_conversion_is_valid_wgsl_and_downlevel_devices_keep_worker_conversion() {
    let shader = naga::front::wgsl::parse_str(SHADER).unwrap();
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&shader)
    .unwrap();
    assert_eq!(shader.entry_points[0].workgroup_size, [WORKGROUP, 1, 1]);
    assert!(!supported(&wgpu::Limits::downlevel_webgl2_defaults()));
    assert_eq!(
        supported(&wgpu::Limits::default()),
        cfg!(target_endian = "little")
    );
}

struct Example {
    frame: Frame,
    expected: Vec<u8>,
    texture: wgpu::Texture,
}

fn example(device: &Device, i: u8) -> Example {
    // Includes an odd last row/column and a tail in a second dispatch tile.
    let (width, height) = if i == 0 { (1, 1) } else { (257, 129) };
    let mut planes = Planes {
        width,
        height,
        full_range: i & 1 != 0,
        matrix: if i & 2 != 0 {
            Matrix::Bt709
        } else {
            Matrix::Bt601
        },
        ..Planes::default()
    };
    let luma = width * height;
    let chroma = planes.chroma_width() * planes.chroma_height();
    let data = |len, stride: u32| {
        (0..len)
            .map(|p: u32| p.wrapping_mul(stride).to_le_bytes()[0].wrapping_add(i))
            .collect()
    };
    planes.y = data(luma, 113);
    planes.u = data(chroma, 37);
    planes.v = data(chroma, 59);
    planes.alpha = (i & 4 != 0).then(|| data(luma, 41));
    let frame = Frame::for_gpu(&planes);
    let mut expected = Vec::new();
    planes.to_rgba(&mut expected);
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: LABEL,
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    Example {
        frame,
        expected,
        texture,
    }
}

#[test]
#[ignore = "requires a compute adapter, no surface"]
fn compute_matches_the_worker_in_the_actual_srgb_textures() {
    let instance = wgpu::Instance::default();
    let adapter =
        block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).unwrap();
    let (device, queue) =
        block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).unwrap();
    let mut kernel = Kernel::new(&device).unwrap();
    let examples: Vec<_> = (0..8).map(|i| example(&device, i)).collect();
    let mut batch = Batch::default();
    for case in &examples {
        batch.push(&case.texture, case.frame.packed.unwrap(), &case.frame.data);
    }
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    kernel
        .convert(&device, &queue, &mut encoder, &batch)
        .unwrap();
    let output = device.create_buffer(&wgpu::BufferDescriptor {
        label: LABEL,
        size: u64::from(batch.output),
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    for pic in batch.pictures.iter().flatten() {
        encoder.copy_texture_to_buffer(
            pic.texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &output,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: u64::from(pic.offset),
                    bytes_per_row: Some(pic.pitch),
                    rows_per_image: Some(pic.texture.height()),
                },
            },
            pic.texture.size(),
        );
    }
    queue.submit([encoder.finish()]);
    output
        .slice(..)
        .map_async(wgpu::MapMode::Read, Result::unwrap);
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    let bytes = output.get_mapped_range(..).unwrap();
    for (pic, case) in batch.pictures.iter().flatten().zip(&examples) {
        let width = pic.texture.width() as usize * 4;
        for (row, expected) in case.expected.chunks_exact(width).enumerate() {
            let at = pic.offset as usize + row * pic.pitch as usize;
            for (i, (&a, &b)) in bytes[at..at + width].iter().zip(expected).enumerate() {
                // Floating-point contraction on a GPU can move a rounding tie
                // by one code. Alpha is a direct byte copy, so it must match.
                assert!(
                    a.abs_diff(b) <= u8::from(i % 4 != 3),
                    "channel {i}, row {row}: {a} versus {b}"
                );
            }
        }
    }
    for _ in 0..RELEASE_AFTER {
        kernel.idle();
    }
    assert!(kernel.scratch.is_none());
}
