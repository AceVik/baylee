//! The composer omits the microphone on these platforms.
pub(super) const AVAILABLE: bool = false;

pub(super) fn record(_: &std::sync::Arc<super::Capture>) -> Option<Vec<i16>> {
    None
}
