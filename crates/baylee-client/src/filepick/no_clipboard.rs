//! A page and a phone have no clipboard images and no dropped files.
pub(super) const DESKTOP: bool = false;
pub(crate) fn paste() -> super::Answer {
    super::Answer::Nothing
}
pub(crate) fn copy(_: &image::RgbaImage) -> bool {
    false
}
