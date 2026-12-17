//! A layer-backed view on winit's own window. No extra window to place,
//! activate or close, and no dependency on the renderer or asset server.
use objc2::{AllocAnyThread, MainThreadMarker, MainThreadOnly, rc::Retained};
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSApplication, NSAutoresizingMaskOptions as Resize,
    NSBox, NSBoxType, NSColor, NSFont, NSImage, NSImageScaling, NSImageView, NSProgressIndicator,
    NSProgressIndicatorStyle, NSTextAlignment, NSTextField, NSTitlePosition, NSView,
};
use objc2_foundation::{NSData, NSPoint, NSRect, NSSize, NSString};
use std::time::Duration;

const FADE: Duration = Duration::from_millis(140);
// AppKit draws the two small vector illustrations at the display's scale.
const SKY: &[u8] = include_bytes!("dusk.svg");
const ORBIT: &[u8] = include_bytes!("orbit.svg");

pub(super) struct Labels {
    pub(super) phases: [String; 4],
    pub(super) hint: String,
}

struct Panel {
    card: Retained<NSBox>,
    orbit: Retained<NSImageView>,
    mark: Retained<NSImageView>,
    status: Retained<NSTextField>,
    steps: Retained<NSTextField>,
    hint: Retained<NSTextField>,
    spinner: Retained<NSProgressIndicator>,
    labels: Labels,
    size: NSSize,
    phase: Option<usize>,
    spinning: bool,
}

#[derive(Default)]
pub(super) struct Splash {
    panel: Option<Panel>,
    fade_start: Option<Duration>,
}

impl Splash {
    pub(super) fn show(&mut self, title: &str, labels: Labels, still: bool) -> bool {
        self.panel = attach(title, labels);
        self.update(0, still);
        self.panel.is_some()
    }

    pub(super) fn update(&mut self, phase: u8, still: bool) {
        let Some(panel) = &mut self.panel else { return };
        let size = panel.card.bounds().size;
        if size != panel.size {
            panel.layout(size);
        }
        let phase = usize::from(phase).min(panel.labels.phases.len() - 1);
        if panel.phase != Some(phase) {
            panel
                .status
                .setStringValue(&NSString::from_str(&panel.labels.phases[phase]));
            panel
                .steps
                .setStringValue(&NSString::from_str(&milestones(phase)));
            panel.phase = Some(phase);
        }
        panel.animate(!still);
    }

    /// Crossfade into the submitted frame, respecting reduced motion.
    pub(super) fn dismiss(&mut self, now: Duration, frame: Duration, still: bool) -> bool {
        let Some(panel) = &mut self.panel else {
            return true;
        };
        let elapsed = now.saturating_sub(*self.fade_start.get_or_insert(now));
        // A single stalled frame can outlast the transition. Do not spend
        // another such frame showing a fully opaque splash over a ready GPU.
        if let Some(alpha) = opacity(elapsed, still || frame >= FADE) {
            panel.card.setAlphaValue(alpha);
            return false;
        }
        panel.animate(false);
        panel.card.removeFromSuperview();
        self.panel = None;
        true
    }
}

fn opacity(elapsed: Duration, still: bool) -> Option<f64> {
    if still || elapsed >= FADE {
        return None;
    }
    let t = elapsed.div_duration_f64(FADE);
    Some(1.0 - t * t * (3.0 - 2.0 * t))
}

fn image(bytes: &[u8]) -> Option<Retained<NSImage>> {
    NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(bytes))
}

const LOGO: &[u8] = include_bytes!("../../../assets/brand/baylee-logo-192.png");

fn milestones(phase: usize) -> String {
    (0..4)
        .map(|i| if i <= phase { "◆" } else { "◇" })
        .collect::<Vec<_>>()
        .join("   ───   ")
}

fn centered(size: NSSize, y: f64, width: f64, height: f64) -> NSRect {
    NSRect::new(
        NSPoint::new(
            (size.width - width) / 2.0,
            size.height * (1.0 - y) - height / 2.0,
        ),
        NSSize::new(width, height),
    )
}

impl Panel {
    fn layout(&mut self, size: NSSize) {
        self.size = size;
        let diameter = (size.height * 0.53).min(size.width * 0.85).min(510.0);
        let font = (size.height * 0.032).clamp(15.0, 29.0);
        let small = (size.height * 0.018).clamp(11.0, 16.0);
        self.orbit
            .setFrame(centered(size, 0.41, diameter, diameter));
        self.mark
            .setFrame(centered(size, 0.41, diameter * 0.71, diameter * 0.30));
        self.spinner.setFrame(centered(size, 0.71, 20.0, 20.0));
        let face = NSFont::fontWithName_size(&NSString::from_str("Baskerville"), font)
            .unwrap_or_else(|| NSFont::systemFontOfSize(font));
        self.status.setFont(Some(&face));
        self.status
            .setFrame(centered(size, 0.766, size.width * 0.94, font * 1.32));
        self.steps
            .setFont(Some(&NSFont::systemFontOfSize(small * 0.90)));
        self.steps
            .setFrame(centered(size, 0.826, size.width, small * 1.4));
        self.hint.setFont(Some(&NSFont::systemFontOfSize(small)));
        self.hint
            .setFrame(centered(size, 0.89, size.width * 0.92, small * 1.4));
        self.hint.setHidden(size.height < 330.0);
    }

    #[allow(unsafe_code)]
    fn animate(&mut self, active: bool) {
        if self.spinning == active {
            return;
        }
        // SAFETY: AppKit allows a nil action sender for programmatic calls.
        // This !Send panel only runs on the main thread and retains the
        // indicator through both calls, even if the user requests dismissal.
        unsafe {
            if active {
                self.spinner.startAnimation(None);
            } else {
                self.spinner.stopAnimation(None);
            }
        }
        self.spinning = active;
    }
}

fn label(
    view: &NSView,
    value: &str,
    rgb: [f64; 3],
    mtm: MainThreadMarker,
) -> Retained<NSTextField> {
    let text = NSTextField::labelWithString(&NSString::from_str(value), mtm);
    text.setAlignment(NSTextAlignment::Center);
    text.setTextColor(Some(&NSColor::colorWithSRGBRed_green_blue_alpha(
        rgb[0], rgb[1], rgb[2], 1.0,
    )));
    view.addSubview(&text);
    text
}

fn picture(view: &NSView, bytes: &[u8], mtm: MainThreadMarker) -> Retained<NSImageView> {
    let picture = NSImageView::initWithFrame(NSImageView::alloc(mtm), view.bounds());
    picture.setImage(image(bytes).as_deref());
    picture.setImageScaling(NSImageScaling::ScaleProportionallyUpOrDown);
    view.addSubview(&picture);
    picture
}

fn attach(title: &str, labels: Labels) -> Option<Panel> {
    let mtm = MainThreadMarker::new()?;
    let window = NSApplication::sharedApplication(mtm)
        .windows()
        .to_vec()
        .into_iter()
        .find(|window| window.title().to_string() == title)?;
    let view = window.contentView()?;
    let panel = NSBox::initWithFrame(NSBox::alloc(mtm), view.bounds());
    panel.setBoxType(NSBoxType::Custom);
    panel.setTitlePosition(NSTitlePosition::NoTitle);
    panel.setBorderWidth(0.0);
    panel.setContentViewMargins(NSSize::new(0.0, 0.0));
    panel.setTransparent(false);
    panel.setFillColor(&NSColor::colorWithSRGBRed_green_blue_alpha(
        0.027, 0.051, 0.11, 1.0,
    ));
    panel.setAutoresizingMask(Resize::ViewWidthSizable | Resize::ViewHeightSizable);
    panel.setWantsLayer(true);
    let canvas = NSView::initWithFrame(NSView::alloc(mtm), panel.bounds());
    panel.setContentView(Some(&canvas));
    let sky = picture(&canvas, SKY, mtm);
    sky.setImageScaling(NSImageScaling::ScaleAxesIndependently);
    sky.setAutoresizingMask(Resize::ViewWidthSizable | Resize::ViewHeightSizable);
    let orbit = picture(&canvas, ORBIT, mtm);
    let mark = picture(&canvas, LOGO, mtm);
    let spinner =
        NSProgressIndicator::initWithFrame(NSProgressIndicator::alloc(mtm), NSRect::default());
    spinner.setStyle(NSProgressIndicatorStyle::Spinning);
    spinner.setIndeterminate(true);
    spinner.setDisplayedWhenStopped(false);
    spinner.setAppearance(
        NSAppearance::appearanceNamed(&NSString::from_str("NSAppearanceNameDarkAqua")).as_deref(),
    );
    canvas.addSubview(&spinner);
    let status = label(&canvas, "", [0.98, 0.91, 0.77], mtm);
    let steps = label(&canvas, "", [0.91, 0.77, 0.50], mtm);
    let hint = label(&canvas, &labels.hint, [0.71, 0.78, 0.83], mtm);
    view.addSubview(&panel);
    Some(Panel {
        card: panel,
        orbit,
        mark,
        status,
        steps,
        hint,
        spinner,
        labels,
        size: NSSize::default(),
        phase: None,
        spinning: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_logo_decodes_without_the_asset_server() {
        let size = image(LOGO).expect("bundled Baylee logo").size();
        assert!(size.width > size.height && size.height > 0.0);
    }

    #[test]
    fn native_art_is_small_and_decodes_without_bevy() {
        assert!(SKY.len() + ORBIT.len() < 8192);
        for bytes in [SKY, ORBIT] {
            let size = image(bytes).expect("vector illustration").size();
            assert!(size.width > 0.0 && size.height > 0.0);
        }
        for phase in 0..4 {
            assert_eq!(milestones(phase).matches('◆').count(), phase + 1);
        }
    }

    #[test]
    fn the_crossfade_is_monotone_and_optional() {
        assert_eq!(opacity(Duration::ZERO, true), None);
        assert_eq!(opacity(Duration::ZERO, false), Some(1.0));
        let mut last = 1.0;
        for ms in 1..140 {
            let alpha = opacity(Duration::from_millis(ms), false).unwrap();
            assert!(alpha < last && alpha > 0.0);
            last = alpha;
        }
        assert_eq!(opacity(FADE, false), None);
        assert_eq!(opacity(FADE * 2, false), None);
    }
}
