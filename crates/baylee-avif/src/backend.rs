/// The decoder serving a loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    /// Platform AV1 hardware, from the primary AVIF.
    HardwareAv1,
    /// Platform HEVC hardware.
    HardwareHevc,
    /// The same AVIF on the CPU: bounded rav1d, or a browser's own decoder.
    SoftwareAv1,
}
