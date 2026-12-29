use super::*;
use std::cell::Cell;

fn base() -> HardwareConfig {
    HardwareConfig {
        accelerator: Ep::Auto,
        ..HardwareConfig::default()
    }
}

fn timed(ms: u64) -> anyhow::Result<(Duration, usize)> {
    ensure!(ms > 0, "missing operator");
    Ok((Duration::from_millis(ms), 3))
}

#[test]
fn fastest_native_wins_with_one_model_resident() -> anyhow::Result<()> {
    struct Worker<'a>(Device, &'a Cell<bool>);
    impl Drop for Worker<'_> {
        fn drop(&mut self) {
            self.1.set(false);
        }
    }
    let active = Cell::new(false);
    let mut order = Vec::new();
    let result = select_from(
        &base(),
        &targets([Ep::Cpu, Ep::WebGpu, Ep::OpenVino, Ep::OpenVino]),
        |hw| {
            assert!(!active.replace(true));
            assert_eq!(hw.accelerator, Ep::OpenVino);
            assert!(!hw.graceful_cpu_fallback);
            assert_eq!(hw.precision, GraphPrecision::Fp32);
            order.push(hw.openvino_device.clone());
            Ok(Worker(hw.device.unwrap(), &active))
        },
        |worker| timed(if worker.0 == Device::Npu { 2 } else { 6 }),
    )?;
    assert_eq!(order, ["NPU", "GPU", "NPU"]);
    assert_eq!(result.target.device, Device::Npu);
    assert_eq!(result.measured.len(), 2);
    assert!(active.get());
    drop(result);
    assert!(!active.get());
    Ok(())
}

#[test]
fn cached_apple_winner_must_pass_six_fresh_probes() -> anyhow::Result<()> {
    let inventory = targets([Ep::CoreMl, Ep::WebGpu, Ep::Cpu]);
    let mut probed = Vec::new();
    let selected = select_hinted(
        &base(),
        inventory.clone(),
        Some((Device::Gpu, 3)),
        |hw| Ok(hw.device.unwrap()),
        |device| {
            probed.push(*device);
            timed(5)
        },
    )?;
    assert_eq!(selected.measured.len(), 1);
    assert_eq!(probed, [Device::Gpu; 6]);

    let other = select_hinted(
        &base(),
        inventory,
        Some((Device::Gpu, 2)),
        |hw| Ok(hw.device.unwrap()),
        |device| timed(if *device == Device::Npu { 1 } else { 6 }),
    )?;
    assert_eq!(other.target.device, Device::Npu);
    assert_eq!(other.rejected[0].0.device, Device::Gpu);
    Ok(())
}

#[test]
fn apple_hint_cannot_hide_a_second_native_provider() -> anyhow::Result<()> {
    let winner = select_hinted(
        &base(),
        targets([Ep::CoreMl, Ep::Cuda]),
        Some((Device::Gpu, 3)),
        |hw| Ok(hw.accelerator),
        |ep| timed(if *ep == Ep::Cuda { 1 } else { 2 }),
    )?;
    assert_eq!(winner.target.provider, Ep::Cuda);
    assert_eq!(winner.measured.len(), 4);
    Ok(())
}

#[test]
fn apple_can_assign_one_graph_across_compute_units() -> anyhow::Result<()> {
    let winner = select_from(
        &base(),
        &targets([Ep::CoreMl, Ep::CoreMl, Ep::WebGpu, Ep::Cpu]),
        |hw| {
            assert_eq!(hw.accelerator, Ep::CoreMl);
            assert!(!hw.graceful_cpu_fallback);
            Ok(hw.device.unwrap())
        },
        |device| timed(if *device == Device::Accelerator { 3 } else { 6 }),
    )?;
    assert_eq!(winner.target.device, Device::Accelerator);
    assert_eq!(winner.measured.len(), 3);
    Ok(())
}

#[test]
fn gpu_can_beat_npu_and_cold_start_does_not_count() -> anyhow::Result<()> {
    let mut gpu_calls = 0;
    let result = select_from(
        &base(),
        &targets([Ep::CoreMl, Ep::WebGpu, Ep::Cpu]),
        |hw| Ok(hw.device.unwrap()),
        |device| {
            if *device == Device::Gpu {
                gpu_calls += 1;
                timed(if gpu_calls <= 2 { 90 } else { 2 })
            } else {
                timed(4)
            }
        },
    )?;
    assert_eq!(result.target.device, Device::Gpu);
    assert_eq!(gpu_calls, 6);
    assert_eq!(result.measured[0].median, Duration::from_millis(2));
    assert_eq!(result.measured[0].slowest, Duration::from_millis(90));
    Ok(())
}

#[test]
fn failing_registration_and_inconsistent_answers_reach_webgpu_before_cpu() -> anyhow::Result<()> {
    let mut sample = 0;
    let result = select_from(
        &base(),
        &targets([Ep::Xnnpack, Ep::WebGpu, Ep::Cuda, Ep::Qnn, Ep::Cpu]),
        |hw| {
            ensure!(hw.accelerator != Ep::Cuda, "provider missing");
            Ok(hw.accelerator)
        },
        |ep| match ep {
            Ep::Qnn => {
                sample += 1;
                Ok((Duration::from_millis(1), sample))
            }
            Ep::WebGpu => timed(6),
            other => panic!("must not open {other:?}"),
        },
    )?;
    assert_eq!(result.target.provider, Ep::WebGpu);
    assert_eq!(result.rejected.len(), 2);
    Ok(())
}

#[test]
fn retry_next_native_when_fastest_fails_to_reopen() -> anyhow::Result<()> {
    let mut first = true;
    let result = select_from(
        &base(),
        &targets([Ep::VitisAi, Ep::Cuda, Ep::Cpu]),
        |hw| {
            if hw.accelerator == Ep::VitisAi {
                ensure!(std::mem::take(&mut first), "device busy");
            }
            Ok(hw.accelerator)
        },
        |ep| timed(if *ep == Ep::VitisAi { 1 } else { 2 }),
    )?;
    assert_eq!(result.target.provider, Ep::Cuda);
    assert_eq!(result.rejected.len(), 1);
    Ok(())
}

#[test]
fn cpu_last_and_only_when_permitted() -> anyhow::Result<()> {
    let hardware = targets([Ep::OneDnn, Ep::Cpu, Ep::WebGpu, Ep::NnApi]);
    let mut config = base();
    let run = |hw: &mut HardwareConfig| match hw.accelerator {
        Ep::OneDnn => timed(12),
        Ep::Cpu => timed(9),
        _ => timed(0),
    };
    let open = |hw: &HardwareConfig| Ok(hw.clone());
    let winner = select_from(&config, &hardware, open, run)?;
    assert_eq!(winner.model.accelerator, Ep::Cpu);
    assert_eq!(winner.rejected.len(), 2);
    config.graceful_cpu_fallback = false;
    assert!(select_from(&config, &hardware, open, run).is_err());
    config.accelerator = Ep::MiGraphX;
    assert!(select_from(&config, &hardware, open, run).is_err());
    Ok(())
}

#[test]
fn async_webgpu_waits_for_readback_before_falling_back() {
    use std::task::{Context, Poll, Waker};
    let base = base();
    let inventory = targets([Ep::Cpu, Ep::WebGpu]);
    let opened = Cell::new(0);
    let mut first = true;
    let mut task = std::pin::pin!(select_from_async(
        &base,
        &inventory,
        async |hw| {
            opened.set(opened.get() + 1);
            Ok(hw.accelerator)
        },
        async |ep| {
            if *ep == Ep::WebGpu {
                std::future::poll_fn(|cx| {
                    if std::mem::take(&mut first) {
                        cx.waker().wake_by_ref();
                        Poll::Pending
                    } else {
                        Poll::Ready(())
                    }
                })
                .await;
                anyhow::bail!("device lost");
            }
            timed(8)
        },
    ));
    let mut cx = Context::from_waker(Waker::noop());
    assert!(task.as_mut().poll(&mut cx).is_pending());
    assert_eq!(opened.get(), 1);
    let Poll::Ready(Ok(result)) = task.poll(&mut cx) else {
        panic!("expected CPU fallback")
    };
    assert_eq!(result.target.provider, Ep::Cpu);
    assert_eq!(opened.get(), 2);
}
