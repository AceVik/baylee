//! `baylee-driver` — Multi-hardware Baylee AI runtime driver & tiered NPU/GPU/CPU session multiplexer.
//!
//! Designed to be compiled both into the seat host, the laptop (AMD Ryzen 7 PRO
//! 7840U: Radeon 780M iGPU, XDNA NPU) and directly into player client binaries
//! across Windows (`DirectML`, `CUDA`, `OpenVINO`, `Vitis AI`), macOS/iOS
//! (`CoreML` Apple Neural Engine / M-series GPU), Linux (`OpenVINO`, `Vitis AI`,
//! `ROCm`, `MIGraphX`, `CUDA`, `OneDNN`), and Android (`QNN`, `NNAPI`).
//! Native ORT WebGPU uses Dawn. A browser supplies its own execution adapter
//! to the portable selector. No dependency on `baylee-train` or model weights.

#![warn(missing_docs)]

pub mod config;
pub mod fp16;
pub mod hardware;
pub mod metrics;
pub mod mux;
#[cfg(feature = "onnx")]
pub mod ort_env;
pub mod rowdump;
pub mod scheduler;
pub mod selection;
pub mod snapshot;
pub mod swap_store;
pub mod worker_pool;

pub use config::{MuxConfig4, SessionUrgency4};
pub use hardware::{AcceleratorKind, GraphPrecision, HardwareConfig};
pub use metrics::{MuxMetrics4, MuxSummary4};
pub use mux::{ActWaveItem4, NpuMuxService4, ObserveWaveItem4};
pub use scheduler::{PooledSession4, SessionCheckout4, SharedSessionPool4, TieredSessionPool4};
pub use snapshot::{SnapshottableBrain, SnapshottableState};
pub use swap_store::{KeyedSwapStore4, SwapHandle4};
pub use worker_pool::{NpuWorkerPool4, WaveSlotOutput4};
