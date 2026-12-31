//! Cutting the square of a profile picture out of a photo: where the square
//! is, how it moves, and what is sent.
//!
//! The rules are Baylee Central's (its
//! `central:docs/accounts/profile-pictures.md`): a square PNG of 256 to 512
//! pixels, which Central keeps at 256. The client reads the file, turns it
//! upright, cuts the square and encodes it anew, so nothing else that was in
//! the file leaves the device, the place it was taken included.

/// The largest file read: a camera's photo is below this.
pub const MAX_FILE: u64 = 25 * 1024 * 1024;
/// The longest side a file may claim.
pub const MAX_SIDE: u32 = 16_384;
/// The most pixels a file may claim: 64 megapixels are 256 MB decoded.
pub const MAX_PIXELS: u64 = 64_000_000;
/// The shortest side a picture may have.
pub const MIN_SIDE: u32 = 16;
/// How far the square zooms in.
pub const MAX_ZOOM: f32 = 8.0;
/// The PNG's side, at least and at most.
const OUT: (u32, u32) = (256, 512);

/// Whether a picture of these sides is read at all, asked before a pixel of
/// it is decoded.
#[must_use]
pub fn sides_ok(width: u32, height: u32) -> bool {
    let sides = MIN_SIDE..=MAX_SIDE;
    sides.contains(&width)
        && sides.contains(&height)
        && u64::from(width) * u64::from(height) <= MAX_PIXELS
}

/// The square within an upright picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crop {
    width: f32,
    height: f32,
    /// The square's middle, in the picture's pixels.
    middle: (f32, f32),
    zoom: f32,
}

impl Crop {
    /// The largest square, in the middle.
    #[must_use]
    #[allow(clippy::cast_precision_loss)] // sides are at most `MAX_SIDE`
    pub fn new(width: u32, height: u32) -> Self {
        let (width, height) = (width.max(1) as f32, height.max(1) as f32);
        Self {
            width,
            height,
            middle: (width / 2.0, height / 2.0),
            zoom: 1.0,
        }
    }

    /// The square's side in the picture's pixels.
    #[must_use]
    pub fn side(&self) -> f32 {
        self.width.min(self.height) / self.zoom
    }

    /// The square's left and upper edge in the picture's pixels.
    #[must_use]
    pub fn corner(&self) -> (f32, f32) {
        let half = self.side() / 2.0;
        (self.middle.0 - half, self.middle.1 - half)
    }

    /// How far it is zoomed in, from 1 to [`MAX_ZOOM`].
    #[must_use]
    pub const fn zoom(&self) -> f32 {
        self.zoom
    }

    /// Zoomed around its own middle; anything that is no number is ignored.
    pub fn set_zoom(&mut self, zoom: f32) {
        if zoom.is_finite() {
            self.zoom = zoom.clamp(1.0, MAX_ZOOM);
            self.keep_inside();
        }
    }

    /// The picture is dragged under the square: `dx` and `dy` are shares of
    /// the square's side, right and down.
    pub fn drag(&mut self, dx: f32, dy: f32) {
        if dx.is_finite() && dy.is_finite() {
            let side = self.side();
            self.middle.0 -= dx * side;
            self.middle.1 -= dy * side;
            self.keep_inside();
        }
    }

    /// The same detail after the picture was turned a quarter to the right.
    #[must_use]
    pub const fn turned(self) -> Self {
        Self {
            width: self.height,
            height: self.width,
            middle: (self.height - self.middle.1, self.middle.0),
            zoom: self.zoom,
        }
    }

    fn keep_inside(&mut self) {
        let half = self.side() / 2.0;
        self.middle.0 = self.middle.0.clamp(half, self.width - half);
        self.middle.1 = self.middle.1.clamp(half, self.height - half);
    }

    /// The square in whole pixels: its left and upper edge and its side,
    /// always inside the picture.
    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn pixels(&self) -> (u32, u32, u32) {
        let (width, height) = (self.width as u32, self.height as u32);
        let side = (self.side().round() as u32).clamp(1, width.min(height));
        let (x, y) = self.corner();
        (
            (x.round().max(0.0) as u32).min(width - side),
            (y.round().max(0.0) as u32).min(height - side),
            side,
        )
    }

    /// The side of the PNG that is sent: the square's own, within Central's
    /// bounds.
    #[must_use]
    pub fn out(&self) -> u32 {
        self.pixels().2.clamp(OUT.0, OUT.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inside(crop: &Crop) {
        let (x, y, side) = crop.pixels();
        assert!(side >= 1);
        assert!(f64::from(x + side) <= f64::from(crop.width), "{crop:?}");
        assert!(f64::from(y + side) <= f64::from(crop.height), "{crop:?}");
    }

    #[test]
    fn it_starts_as_the_largest_square_in_the_middle() {
        assert_eq!(Crop::new(4000, 3000).pixels(), (500, 0, 3000));
        assert_eq!(Crop::new(300, 1000).pixels(), (0, 350, 300));
        assert_eq!(Crop::new(4000, 3000).out(), 512);
        assert_eq!(Crop::new(300, 1000).out(), 300);
        assert_eq!(Crop::new(40, 60).out(), 256, "a small one is enlarged");
    }

    /// The picture follows the pointer, and the square never leaves it.
    #[test]
    fn it_follows_a_drag_and_stays_inside() {
        let mut crop = Crop::new(4000, 3000);
        crop.set_zoom(2.0);
        assert_eq!(crop.pixels(), (1250, 750, 1500));
        crop.drag(0.1, -0.2);
        assert_eq!(crop.pixels(), (1100, 1050, 1500));
        for (dx, dy) in [(9.0, 9.0), (-9.0, -9.0), (f32::NAN, 0.0)] {
            crop.drag(dx, dy);
            inside(&crop);
        }
        assert_eq!(crop.pixels(), (2500, 1500, 1500));
        // Zoomed out again at the edge, it is pushed back inside.
        crop.set_zoom(1.0);
        assert_eq!(crop.pixels(), (1000, 0, 3000));
        crop.set_zoom(f32::NAN);
        crop.set_zoom(99.0);
        assert!((crop.zoom() - MAX_ZOOM).abs() < f32::EPSILON);
        inside(&crop);
    }

    /// A quarter turn keeps the detail; four are none.
    #[test]
    fn turning_keeps_the_detail() {
        let mut crop = Crop::new(4000, 3000);
        crop.set_zoom(3.0);
        crop.drag(1.0, 0.5);
        // The square's upper left corner is the upper right one now.
        let ((x, y), side) = (crop.corner(), crop.side());
        let turned = crop.turned();
        let (tx, ty) = turned.corner();
        assert!((tx - (3000.0 - y - side)).abs() < 0.01 && (ty - x).abs() < 0.01);
        inside(&turned);
        assert_eq!(turned.turned().turned().turned().pixels(), crop.pixels());
    }

    #[test]
    fn a_file_with_impossible_sides_is_not_decoded() {
        assert!(sides_ok(4000, 3000) && sides_ok(16, 16));
        for (width, height) in [(0, 100), (15, 100), (16_385, 100), (16_000, 16_000)] {
            assert!(!sides_ok(width, height), "{width}×{height}");
        }
    }
}
