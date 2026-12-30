//! What this particular graphics driver cannot be trusted with.
//!
//! Three entries, and the hope is that it stays three. The rule for anything
//! that lands here: it is a **measured** defect in a named driver, not a guess
//! and not a precaution, and the measurement is written down beside it
//! (`docs/mobile.md` for the phones' two; the third, a software rasteriser
//! asked for every feature it lists, in [`render_settings`]).
//!
//! The condition should be the *adapter* wherever it can be, and not the
//! operating system: a GPU family is what has a bug, so `cfg(target_os =
//! "android")` takes a workaround away from every other device that shares
//! the family and hands it to every device that does not. Bevy asks the
//! adapter too — `is_non_supported_android_device` reads an Adreno model and
//! a Mali driver version — and `is_preprocessing_only_android_device` is the
//! cautionary tale beside it, because it asks through
//! `get_pixel10_driver_version`, which compares the name against one literal
//! string. A Pixel 11 is not that string, falls through, and crashes on its
//! first frame. [`disabled_features`] is the one thing here that *cannot*
//! ask, and it says why; [`render_settings`] is built at the same moment and
//! asks anyway, by looking the adapter up once before bevy does.

use bevy::core_pipeline::core_3d::CORE_3D_DEPTH_FORMAT;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::renderer::{RenderAdapter, RenderDevice};
use bevy::render::settings::{WgpuFeatures, WgpuSettings, WgpuSettingsPriority};
use bevy::render::view::Msaa;
use std::time::Duration;

/// The multisampling a camera should ask for on this adapter.
///
/// [`Msaa::Off`] on `PowerVR`, [`Msaa::Sample4`] — bevy's own default —
/// everywhere else.
///
/// This is a **mitigation and not a fix**, which is the first thing to know
/// about it. On a Pixel 11 Pro XL (`"PowerVR C-Series CXTP-48-1536 MC1"`,
/// `25.3@6908880`) the UI pass is broken either way: with bevy's default
/// `Sample4` a full-screen sign-in form drew six glyph fragments and nothing
/// else, and with multisampling off the same form draws its title and its
/// field labels, truncates a string in the middle, puts one glyph at several
/// times its size, and still omits every solid quad — the panel behind the
/// form, the sign-in button. A different subset every frame. What is *not*
/// affected is the custom material behind it: the backdrop shader draws
/// perfectly in both, which is why this looked for so long like a font that
/// had failed to load. It is not one — the Vulkan validation layers,
/// synchronisation checks included, report the client's commands as valid.
///
/// Measured on two phones, same APK, clock stopped, two screenshots five
/// seconds apart — differing pixels, then lit pixels where the text is:
///
/// | | Pixel 11 Pro XL (`PowerVR`) | Pixel 6 Pro (Mali-G78) |
/// | --- | --- | --- |
/// | `Sample4` | 105 000 / 1 200 | 0 / 180 077 |
/// | `Off` | 4 300 / 4 700 | 0 / 180 209 |
///
/// So the 4x column is unusable and the `Off` column is merely bad, and it is
/// taken because it is the better of two. The Mali column is why this asks
/// the adapter instead of asking Android: 4x costs that phone nothing, and a
/// blanket rule would have taken smooth edges off every non-`PowerVR` Android
/// device to work around a driver they do not have.
///
/// `None` — no renderer, which is how the lobby's decisions are tested —
/// answers with the default, because a headless app draws nothing to spoil.
#[must_use]
pub fn msaa(adapter: Option<&bevy::render::renderer::RenderAdapterInfo>) -> Msaa {
    match adapter {
        Some(info) if info.name.starts_with("PowerVR") => Msaa::Off,
        _ => Msaa::Sample4,
    }
}

/// Whether the chip can take two samples of a pixel for the table's targets.
///
/// WebGPU promises one and four; two are a chip's own offer, and a target it
/// cannot make ends the client: a Mali-G78 has one, four and eight.
#[must_use]
pub fn two_samples(adapter: &RenderAdapter, device: &RenderDevice) -> bool {
    device
        .features()
        .contains(WgpuFeatures::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES)
        // The table's picture, the adventure's (its camera is `Hdr`) and the
        // depth of both: one setting smooths all of them.
        && [
            TextureFormat::Rgba8UnormSrgb,
            TextureFormat::Rgba16Float,
            CORE_3D_DEPTH_FORMAT,
        ]
        .into_iter()
        .all(|format| {
            let features = adapter.get_texture_format_features(format);
            features.flags.sample_count_supported(2)
        })
}

/// Features to refuse regardless of what the adapter claims to support.
///
/// [`WgpuFeatures::INDIRECT_FIRST_INSTANCE`] on Android, which is how bevy
/// reads `culling_feature_support` in
/// `GpuPreprocessingSupport::from_world` — and it reads that feature nowhere
/// else, so dropping it asks for `GpuPreprocessingMode::PreprocessingOnly`
/// and clamps no limit.
///
/// That mode has no depth pyramid, and therefore no `mesh_preprocess.wgsl`,
/// and therefore no sampled image inside a compute shader — which is the one
/// thing `PowerVR`'s SPIR-V compiler aborts on, in
/// `spvcompiler::getMangledImageTypeString` under
/// `IMG_vkCreateComputePipelines`. Bevy already holds this GPU family to that
/// mode; it just recognises it by a literal comparison against the Pixel
/// 10's adapter name.
///
/// Unlike [`msaa`] this one **cannot** ask the adapter: `WgpuSettings` is
/// built before a device exists, so there is nothing to name yet. Android-wide
/// is therefore the widest honest gate, and it is wider than the defect —
/// every Android device pays for a driver only one family has.
///
/// What that costs is **not** measured, and should not be written down as if
/// it were: no build has ever run a Mali phone with the feature left on, so
/// the Pixel 6 Pro's flawless lobby says the workaround is harmless there and
/// says nothing about what it took away. The argument for paying it anyway is
/// arithmetic rather than a reading — what moves to CPU-side culling is a
/// table of a few dozen cards. If that ever stops being true, the way out is
/// bevy's own: ask for the feature, and put the phone back on
/// `PreprocessingOnly` from the render world once there is an adapter to name.
#[must_use]
pub fn disabled_features() -> Option<WgpuFeatures> {
    // PLATFORM(android): a fault in one maker's driver, told above.
    if cfg!(target_os = "android") {
        Some(WgpuFeatures::INDIRECT_FIRST_INSTANCE)
    } else {
        None
    }
}

/// The renderer's settings: [`disabled_features`], and on a software
/// rasteriser WebGPU's features and limits instead of everything the
/// adapter reports.
///
/// bevy's default (`WgpuSettingsPriority::Functionality`) asks the device for
/// every feature the adapter lists. On a GPU's driver that is what the
/// driver has been tested with. On lavapipe it is not: on Ubuntu 26.04 ARM in
/// a Parallels VM (no 3D for a Linux guest there) the adapter listed a
/// feature that `wgpu-hal` then could not turn on, and the client stopped
/// before its first frame; with `WGPU_SETTINGS_PRIO=webgpu` the same build
/// drew the lobby, the deck builder and the lists (04.12.2026, the ARM
/// profile runner). A player on Linux without a GPU driver gets lavapipe the
/// same way, from Mesa's own package, and so the same stop.
///
/// The client asks for nothing beyond WebGPU anyway: the browser build runs
/// on exactly that set, and everything bevy would gain from the rest
/// (indirect first instance, multi-draw) is speed a CPU does not have to
/// give. So a CPU adapter gets WebGPU's set, and a GPU keeps bevy's default.
///
/// The settings are built before a device exists, so the adapter is asked
/// first, with the options bevy will ask with ([`AdapterProbe::ask`]): a
/// second instance, dropped before bevy makes its own, and what it took is
/// logged. A `WGPU_SETTINGS_PRIO` in the environment is a choice somebody
/// made, and stands without asking. A browser has no software adapter of
/// ours to ask about, and is not asked.
#[must_use]
pub fn render_settings() -> (WgpuSettings, Option<AdapterProbe>) {
    let mut settings = WgpuSettings {
        disabled_features: disabled_features(),
        ..default()
    };
    if crate::quality::MOBILE {
        // Blocks of 4 MB instead of 64 to 128. The lobby's paintings are given back at
        // a table, and a block goes only when nothing is left in it: what is larger
        // than one has its own. A phone closes the largest app first when another is
        // opened. Half of these sizes is what memory the processor can see gets, all
        // of it on a phone, and the allocator goes no lower than 4 MB.
        settings.memory_hints = bevy::render::settings::MemoryHints::Manual {
            suballocated_device_memory_block_size: 4 << 20..8 << 20,
        };
    }
    let explicit_priority = bevy::render::settings::settings_priority_from_env().is_some();
    // PLATFORM(android): the driver's faults below are asked about in any case.
    if explicit_priority && !cfg!(target_os = "android") {
        return (settings, None);
    }
    let probe = AdapterProbe::ask(&settings);
    // PLATFORM(android): two drivers fail with wgpu's debugging flags (`android_instance_flags`).
    #[cfg(target_os = "android")]
    if let Some(adapter) = &probe {
        let driver =
            android_system_properties::AndroidSystemProperties::new().get("ro.hardware.vulkan");
        settings.instance_flags =
            android_instance_flags(settings.instance_flags, adapter, driver.as_deref());
    }
    if !explicit_priority && probe.as_ref().is_some_and(|probe| probe.software) {
        settings.priority = WgpuSettingsPriority::WebGPU;
    }
    (settings, probe)
}

// PowerVR's compiler aborts on the WGSL OpSource emitted by DEBUG on the
// Pixel 11 Pro XL. The ranchu Vulkan bridge faults when DEBUG names a swap
// chain image view through VK_EXT_debug_utils, including with a host GPU.
// The emulator advertises the host's adapter name, so check the driver.
// PLATFORM(android): these two drivers only.
#[cfg(any(target_os = "android", test))]
fn android_instance_flags(
    mut flags: wgpu::InstanceFlags,
    adapter: &AdapterProbe,
    vulkan_driver: Option<&str>,
) -> wgpu::InstanceFlags {
    if adapter.software
        || adapter.name.starts_with("PowerVR")
        || (adapter.backend == "Vulkan" && vulkan_driver == Some("ranchu"))
    {
        flags.remove(wgpu::InstanceFlags::DEBUG);
    }
    flags
}

/// What [`render_settings`] found when it asked for the adapter.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct AdapterProbe {
    /// The adapter's name, as `RenderAdapterInfo` will give it.
    pub name: String,
    /// Its backend (`Vulkan`, `Dx12`, `Metal`).
    pub backend: String,
    /// It rasterises on the CPU (lavapipe, WARP, `SwiftShader`): asked for
    /// WebGPU's features and limits.
    pub software: bool,
    /// How long asking took, instance included.
    pub took: Duration,
}

impl AdapterProbe {
    /// Asks for the adapter bevy's `initialize_renderer` will be given: the
    /// same backends, power preference and fallback, the same
    /// `WGPU_ADAPTER_NAME`, and no surface, because at `RenderPlugin::build`
    /// the window does not exist yet and bevy has none either. The
    /// instance's debugging flags are left out: they make an instance slower
    /// and change no adapter. `None` when no backend is set or no adapter
    /// answers, and bevy then says so itself.
    // PLATFORM(browser): a page may not wait for an answer, and has no adapter of ours to ask about.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn ask(settings: &WgpuSettings) -> Option<Self> {
        let backends = settings.backends?;
        let started = std::time::Instant::now();
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends,
            flags: settings
                .instance_flags
                .difference(wgpu::InstanceFlags::advanced_debugging()),
            memory_budget_thresholds: settings.instance_memory_budget_thresholds,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let adapter = bevy::tasks::block_on(pick_adapter(&instance, settings, backends))?;
        let info = adapter.get_info();
        Some(Self {
            software: is_software(info.device_type),
            name: info.name,
            backend: format!("{:?}", info.backend),
            took: started.elapsed(),
        })
    }

    /// A browser build: never asked.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn ask(_settings: &WgpuSettings) -> Option<Self> {
        None
    }

    /// The log line, once there is a logger.
    #[must_use]
    pub fn line(&self) -> String {
        let asked = if self.software {
            "a software rasteriser, asked for WebGPU's features and limits"
        } else {
            "asked for every feature it has"
        };
        format!(
            "adapter {} ({}), looked up in {} ms: {asked}",
            self.name,
            self.backend,
            self.took.as_millis()
        )
    }
}

/// Says what [`render_settings`] found, at `Startup`: it ran before
/// `LogPlugin` was built.
pub fn say_what_was_probed(probe: Option<Res<AdapterProbe>>) {
    if let Some(probe) = probe {
        info!("{}", probe.line());
    }
}

/// Whether an adapter of this type gets WebGPU's set: only one that
/// rasterises on the CPU.
#[must_use]
pub fn is_software(device: wgpu::DeviceType) -> bool {
    device == wgpu::DeviceType::Cpu
}

/// bevy's own choice of adapter (`initialize_renderer`): by name when
/// `WGPU_ADAPTER_NAME` (or the settings) names one and an adapter's name
/// holds it, else the instance's pick.
// PLATFORM(browser): as `AdapterProbe::ask`.
#[cfg(not(target_arch = "wasm32"))]
async fn pick_adapter(
    instance: &wgpu::Instance,
    settings: &WgpuSettings,
    backends: wgpu::Backends,
) -> Option<wgpu::Adapter> {
    let named = std::env::var("WGPU_ADAPTER_NAME")
        .ok()
        .map(|name| name.to_lowercase())
        .or_else(|| settings.adapter_name.clone());
    if let Some(named) = named {
        for adapter in instance.enumerate_adapters(backends).await {
            if adapter
                .get_info()
                .name
                .to_lowercase()
                .contains(&named.to_lowercase())
            {
                return Some(adapter);
            }
        }
    }
    let force_fallback_adapter = std::env::var("WGPU_FORCE_FALLBACK_ADAPTER")
        .map_or(settings.force_fallback_adapter, |v| {
            !(v.is_empty() || v == "0" || v == "false")
        });
    instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: settings.power_preference,
            force_fallback_adapter,
            compatible_surface: None,
            apply_limit_buckets: false,
        })
        .await
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranchu_host_vulkan_omits_debug_names_and_keeps_validation() {
        use wgpu::InstanceFlags as Flags;
        let flags = Flags::DEBUG | Flags::VALIDATION;
        let mut gpu = AdapterProbe {
            name: "Apple M1 Max".into(),
            backend: "Vulkan".into(),
            software: false,
            took: Duration::ZERO,
        };
        let ranchu = Some("ranchu");
        assert_eq!(
            android_instance_flags(flags, &gpu, ranchu),
            Flags::VALIDATION
        );
        assert_eq!(android_instance_flags(flags, &gpu, None), flags);
        assert_eq!(android_instance_flags(flags, &gpu, Some("adreno")), flags);
        gpu.backend = "Gl".into();
        assert_eq!(android_instance_flags(flags, &gpu, ranchu), flags);
    }

    #[test]
    fn only_a_cpu_adapter_is_asked_for_webgpu_s_set() {
        assert!(is_software(wgpu::DeviceType::Cpu));
        for gpu in [
            wgpu::DeviceType::DiscreteGpu,
            wgpu::DeviceType::IntegratedGpu,
            wgpu::DeviceType::VirtualGpu,
            wgpu::DeviceType::Other,
        ] {
            assert!(!is_software(gpu), "{gpu:?}");
        }
    }

    #[test]
    fn the_log_line_says_what_was_asked_for() {
        let probe = AdapterProbe {
            name: "llvmpipe (LLVM 20.1.2, 128 bits)".into(),
            backend: "Vulkan".into(),
            software: true,
            took: Duration::from_millis(37),
        };
        assert_eq!(
            probe.line(),
            "adapter llvmpipe (LLVM 20.1.2, 128 bits) (Vulkan), looked up in 37 ms: \
             a software rasteriser, asked for WebGPU's features and limits"
        );
        let gpu = AdapterProbe {
            software: false,
            ..probe
        };
        assert!(gpu.line().ends_with("asked for every feature it has"));
    }
}
