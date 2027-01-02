//! Moving pictures that are looked at: in the lines of the conversation, over
//! the whole window, and before they are sent.
use super::{Files, LineKey, MOST_REELS, Reel, SocialHost, line, pictures::small};
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::PrimaryWindow,
};

/// One frame for the graphics memory alone. Frames of the same size go into
/// the same texture.
pub(super) fn film_image((width, height): (u32, u32), rgba: Vec<u8>) -> Image {
    Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

impl Files {
    /// This line's film is on the glass.
    pub(super) fn sees(&mut self, key: &LineKey) {
        self.seen.insert(key.clone());
    }

    /// Starts and ends the processes behind the films in the lines. The
    /// newest play where there are many.
    fn cast(&mut self, m: &super::Social, still: bool) {
        let seen = std::mem::take(&mut self.seen);
        if still {
            self.reels.clear();
            return;
        }
        let held = |key: &LineKey| self.history.contains_key(key);
        let on: Vec<_> = seen
            .into_iter()
            .rev()
            .filter(held)
            .take(MOST_REELS)
            .collect();
        self.reels.retain(|key, _| on.contains(key));
        for key in on {
            if self.reels.contains_key(&key) {
                continue;
            }
            let (Some((file, _)), Some(opened)) = (line(m, &key), self.history.get(&key)) else {
                continue;
            };
            let side = small((file.description.width, file.description.height));
            if let Some(reel) = Reel::received(file.clone(), opened.cipher.clone(), side) {
                self.reels.insert(key, reel);
            }
        }
    }
}

pub(super) fn play(
    time: Res<Time<Real>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut host: ResMut<SocialHost>,
    images: Option<ResMut<Assets<Image>>>,
) {
    let host = host.bypass_change_detection();
    let (Some(m), Some(mut images)) = (host.machine.as_ref(), images) else {
        return;
    };
    let files = &mut host.files;
    // Nobody looks at a window in the background, and it costs battery.
    if windows.iter().next().is_some_and(|w| !w.focused) {
        files.seen.clear();
        return;
    }
    files.cast(m, prefs.is_some_and(|p| p.all().reduce_motion));
    let now = time.elapsed();
    for (key, reel) in &mut files.reels {
        if let Some((size, rgba)) = reel.next(now)
            && let Some(opened) = files.history.get(key)
        {
            let _ = images.insert(opened.tile.id(), film_image(size, rgba));
        }
    }
    let page = &mut files.page;
    let Some((size, rgba)) = page.reel.as_mut().and_then(|reel| reel.next(now)) else {
        return;
    };
    let frame = film_image(size, rgba);
    if let (true, Some(image)) = (page.own, &page.image) {
        let _ = images.insert(image.id(), frame);
    } else {
        // Until now it was the line's own small one.
        page.image = Some(images.add(frame));
        page.own = true;
        files.touch();
    }
}
