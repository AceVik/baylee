//! Files on their way out. Who sent one writes on, and it stands at the foot
//! of its conversation until its line takes the place.
use super::{
    Account, Arc, BTreeMap, Beside, ChatUi, Cipher, ConvId, Failure, FileId, Files, Flight, Lang,
    Opened, P, Page, Sealed, Social, SocialHost, TILE, Transfer, Work,
    ahead::{Found, What},
    draw::{self, Tone},
    film::film_image,
    input::Press,
    pictures::{Cut, small, within},
    sized, voice,
    worker::Done,
};
use crate::{
    hud::{UiFonts, glyph, tf},
    shellkit::tokens,
    social::zoom::{self, z, zpx},
};
use baylee_client_core::social::Intent;
use bevy::prelude::*;
use image::{RgbaImage, imageops};
use std::ops::DerefMut;

/// As many wait at once.
const MOST: usize = 12;
/// How long it waits before it tries again by itself, in milliseconds.
const AGAIN: [u64; 2] = [4_000, 20_000];

/// What goes out, and what its place shows meanwhile.
pub(super) struct Parcel {
    id: u64,
    target: ConvId,
    words: String,
    what: What,
    /// Of a recording.
    levels: Vec<u8>,
    ms: u32,
    /// Of a picture, as it will arrive.
    size: (u32, u32),
    tile: Handle<Image>,
    drawing: Option<Beside<Image>>,
    sealed: Option<Arc<Sealed>>,
    flight: Option<Flight>,
    transfer: Transfer,
    /// The upload may have landed already.
    uncertain: bool,
    tries: usize,
    at: u64,
}

/// All of them, and what the lines that follow need not fetch.
#[derive(Default)]
pub(super) struct Away {
    parcels: Vec<Parcel>,
    last: u64,
    landed: BTreeMap<[u8; 16], Opened>,
    /// The last one, for this device to keep.
    sent: Option<(FileId, Arc<Vec<u8>>)>,
}

/// The line's small picture, made from what was looked at.
fn tile(source: &RgbaImage, cut: Cut, moves: bool) -> Image {
    let most = if moves { small(cut.size()) } else { TILE };
    let (w, h) = within((cut.w, cut.h), most);
    let area = imageops::crop_imm(source, cut.x, cut.y, cut.w, cut.h);
    let little = Cut {
        x: 0,
        y: 0,
        w,
        h,
        ..cut
    };
    let little = little.apply(&imageops::thumbnail(&*area, w, h));
    if moves {
        film_image(little.dimensions(), little.into_raw())
    } else {
        sized(&little)
    }
}

impl Parcel {
    fn new(id: u64, target: ConvId, what: What, page: &mut Page) -> Self {
        let mut parcel = Self {
            id,
            target,
            words: page.input.text().trim().to_owned(),
            levels: std::mem::take(&mut page.levels),
            ms: page.time_ms,
            size: page.dims,
            tile: Handle::default(),
            drawing: None,
            sealed: None,
            flight: None,
            transfer: Transfer::Sealing(0),
            uncertain: false,
            tries: 0,
            at: 0,
            what,
        };
        if let What::Picture(_, cut) = &parcel.what {
            let (cut, moves) = (*cut, page.moves);
            parcel.size = cut.size();
            if cut.is_whole(page.dims) {
                parcel.tile = page.image.clone().unwrap_or_default();
            }
            if let Some(source) = page.source.clone() {
                parcel.drawing = Some(Beside::start(async move |_| tile(&source, cut, moves)));
            }
        }
        if let What::Video(_, (_, ms)) = &parcel.what {
            parcel.ms = *ms;
            parcel.tile = page.image.clone().unwrap_or_default();
        }
        parcel
    }

    fn failed(&self) -> Option<Failure> {
        match self.transfer {
            Transfer::Failed(reason) => Some(reason),
            _ => None,
        }
    }

    /// What it does next, if it may go out (`first`) or only be made.
    fn next(&self, first: bool, now: u64) -> Option<Work> {
        if self.flight.is_some() || self.failed().is_some() || now < self.at {
            return None;
        }
        match &self.sealed {
            Some(file) => first.then(|| Work::Upload(file.clone(), self.uncertain)),
            None => Some(self.what.clone().work()),
        }
    }

    /// Something went wrong. What a moment may mend is tried again unasked.
    fn stumble(&mut self, reason: Failure, now: u64) {
        self.uncertain |= reason == Failure::Uncertain;
        if matches!(reason, Failure::Busy | Failure::Uncertain)
            && let Some(wait) = AGAIN.get(self.tries)
        {
            (self.tries, self.at) = (self.tries + 1, now + wait);
        } else {
            self.transfer = Transfer::Failed(reason);
        }
    }

    fn body(
        &mut self,
        receipt: super::api::Stored,
        lang: Lang,
    ) -> Option<(Intent, [u8; 16], FileId)> {
        let media = self.transfer.publish(self.sealed.as_ref()?, receipt)?;
        let (id, file) = (media.id, media.file_id());
        let word = match self.what {
            What::Voice(_) => P::VoiceMessage,
            What::Picture(..) => P::MediaPicture,
            What::Video(..) => P::VideoMessage,
        };
        let body = media.body(word.text(lang), &self.words)?;
        Some((Intent::Share(self.target.clone(), body), id, file))
    }

    /// Everything its line would have to fetch and make again.
    fn opened(self) -> Option<(Opened, Arc<Vec<u8>>)> {
        let sealed = self.sealed?;
        let bytes = Arc::try_unwrap(sealed).map_or_else(|s| s.bytes.clone(), |s| s.bytes);
        let bytes = Arc::new(bytes);
        let opened = Opened {
            samples: match self.what {
                What::Voice(samples) => Some(samples),
                What::Picture(..) | What::Video(..) => None,
            },
            at: crate::social::now_ms(),
            cipher: Cipher::Here(bytes.clone()),
            tile: self.tile,
        };
        Some((opened, bytes))
    }
}

impl Files {
    /// The page's file goes out, and its sheet closes.
    pub(super) fn send(&mut self, m: &Social, ui: &mut ChatUi) {
        let p = &mut self.page;
        let target = p.target.clone().filter(|target| m.media_allowed(target));
        let (Some(target), Some(what)) = (target, What::of(p)) else {
            return;
        };
        if serde_json::to_string(p.input.text()).map_or(true, |s| s.len() > 1902)
            || baylee_client_core::social::text::needs_cleaning(p.input.text())
        {
            p.notice = Some(P::LinkTooBig);
            self.touch();
            return;
        }
        if self.away.parcels.len() >= MOST {
            self.refuse(Failure::Busy);
            return;
        }
        self.away.last += 1;
        let ahead = p.ahead.take().and_then(|ahead| ahead.take(&what));
        let mut parcel = Parcel::new(self.away.last, target, what, p);
        match ahead {
            Some(Found::Made(file)) => parcel.sealed = Some(file),
            Some(Found::Making(flight)) => parcel.flight = Some(flight),
            None => (),
        }
        self.away.parcels.push(parcel);
        self.close(ui);
        ui.follow = true;
    }

    /// Again what failed, or not at all.
    pub(super) fn parcel(&mut self, id: u64, again: bool) {
        if again {
            if let Some(p) = self.away.parcels.iter_mut().find(|p| p.id == id) {
                (p.transfer, p.tries, p.at) = (Transfer::Sealing(0), 0, 0);
            }
        } else {
            self.away.parcels.retain(|p| p.id != id);
        }
        self.bump();
    }

    /// The workers that are at it.
    pub(super) fn carried(&self) -> usize {
        let parcels = &self.away.parcels;
        parcels.iter().filter(|p| p.flight.is_some()).count()
    }

    /// What was sent from here is there already when its line is drawn.
    pub(super) fn landed(&mut self, key: &super::LineKey, id: [u8; 16]) {
        if let Some(opened) = self.away.landed.remove(&id) {
            self.keep(key.clone(), opened);
        }
    }

    /// Every parcel one step further, in the order they were sent. A later
    /// one is made while an earlier one goes out, and never overtakes it.
    pub(super) fn carry(
        &mut self,
        account: &Account,
        m: &Social,
        images: &mut Assets<Image>,
        lang: Lang,
    ) -> Option<Intent> {
        let now = crate::social::now_ms();
        let mut out = None;
        let mut first = true;
        for i in 0..self.away.parcels.len() {
            let free = self.busy() < super::WORKERS;
            let p = &mut self.away.parcels[i];
            if let Some(drawn) = p.drawing.as_mut().and_then(Beside::arrived) {
                (p.tile, p.drawing) = (images.add(drawn), None);
            }
            if let Some(flight) = &p.flight {
                p.transfer = p.transfer.at(flight.progress());
                let result = flight.poll();
                if result.is_some() {
                    p.flight = None;
                }
                match result {
                    Some(Ok(Done::Sealed(file))) => p.sealed = Some(file),
                    Some(Ok(Done::Stored(receipt))) => {
                        if !m.media_allowed(&p.target) {
                            p.transfer = Transfer::Failed(Failure::Refused);
                        } else if let Some((intent, id, file)) = p.body(receipt, lang) {
                            out = Some((i, id, file, intent));
                            break;
                        } else {
                            p.transfer = Transfer::Failed(Failure::Broken);
                        }
                    }
                    Some(Err(reason)) => {
                        if reason == Failure::Refused {
                            self.ready = false;
                        }
                        p.stumble(reason, now);
                    }
                    Some(Ok(_)) => p.transfer = Transfer::Failed(Failure::Broken),
                    None => (),
                }
            }
            let work = if free { p.next(first, now) } else { None };
            if let Some(work) = work {
                if let Work::Upload(file, _) = &work {
                    p.transfer = Transfer::Sending(0, file.upload.bytes);
                }
                p.flight = Flight::start(account, work);
            }
            first &= p.failed().is_some();
        }
        let (i, id, file, intent) = out?;
        if let Some((opened, sealed)) = self.away.parcels.remove(i).opened() {
            self.away.sent = Some((file, sealed));
            while self.away.landed.len() >= MOST {
                self.away.landed.pop_first();
            }
            self.away.landed.insert(id, opened);
        }
        Some(intent)
    }

    /// The file that was just sent stays on this device as it went out.
    pub(super) fn keep_sent(&mut self) {
        if let Some((file, sealed)) = self.away.sent.take() {
            self.kept.put(&file, &sealed);
        }
    }

    /// The account leaves this device, and its files with it.
    pub(in crate::social) fn leave(&self) {
        self.kept.burn();
    }

    /// A harness scene: one on its way, or one that came to nothing.
    #[cfg(feature = "dev-control")]
    pub(super) fn stand(&mut self, target: &ConvId, mut page: Page, failed: bool) {
        let Some(what) = What::of(&page) else { return };
        self.away.last += 1;
        let mut parcel = Parcel::new(self.away.last, target.clone(), what, &mut page);
        parcel.transfer = if failed {
            Transfer::Failed(Failure::Busy)
        } else {
            Transfer::Sealing(80)
        };
        self.away.parcels.push(parcel);
    }

    /// Tells the window which conversations show what.
    pub(super) fn tell(&self, ui: &mut impl DerefMut<Target = ChatUi>) {
        let parcels = &self.away.parcels;
        let told = ui.away.iter().map(|a| a.0);
        if !told.eq(parcels.iter().map(|p| p.id)) {
            ui.away = parcels.iter().map(|p| (p.id, p.target.clone())).collect();
        }
    }
}

/// The ground of an own line with one of them in it.
#[derive(Component)]
pub(super) struct Slot {
    id: u64,
    drawn: Option<(Option<Failure>, AssetId<Image>, Lang)>,
}

/// How far one has come.
#[derive(Component)]
pub(super) struct Bar(u64);

pub(in crate::social) fn place(c: &mut Commands, ground: Entity, id: u64) {
    c.entity(ground).insert(Slot { id, drawn: None });
}

#[allow(clippy::too_many_lines)] // One line, top to bottom.
pub(super) fn lay(
    mut c: Commands,
    host: Res<SocialHost>,
    fonts: Res<UiFonts>,
    zoom: Res<zoom::Zoom>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    mut slots: Query<(Entity, &mut Slot)>,
    mut bars: Query<(&Bar, &mut Node)>,
) {
    if slots.is_empty() {
        return;
    }
    let lang = settings.map_or(Lang::En, |s| Lang::of(&s.lang));
    let _scope = zoom::Scope::new(*zoom);
    let parcels = &host.files.away.parcels;
    for (bar, mut node) in &mut bars {
        let Some(p) = parcels.iter().find(|p| p.id == bar.0) else {
            continue;
        };
        let width = percent(f32::from(reached(p)));
        if node.width != width {
            node.width = width;
        }
    }
    for (ground, mut slot) in &mut slots {
        let Some(p) = parcels.iter().find(|p| p.id == slot.id) else {
            continue;
        };
        let stamp = (p.failed(), p.tile.id(), lang);
        if slot.drawn == Some(stamp) {
            continue;
        }
        slot.drawn = Some(stamp);
        c.entity(ground).despawn_related::<Children>();
        let word = |p: P| p.text(lang);
        let stop = draw::tool(
            &mut c,
            &fonts,
            glyph::CLOSE,
            word(P::CancelButton),
            Press::Parcel(p.id, false),
            Tone::Over,
        );
        let mut kids = Vec::new();
        if let What::Voice(_) = p.what {
            let waves = voice::still(&mut c, &p.levels);
            let time = voice::time(&mut c, &fonts, p.ms);
            let node = Node {
                align_items: AlignItems::Center,
                column_gap: zpx(9.),
                ..default()
            };
            let row = draw::group(&mut c, &[stop, waves, time], node);
            kids.push(row);
            if p.failed().is_none() {
                let bar = bar(&mut c, p, 0.);
                kids.push(bar);
            }
        } else {
            let picture = draw::tile(&mut c, p.tile.clone(), draw::fitted(p.size.0, p.size.1));
            let veil = c
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: percent(100),
                        height: percent(100),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0., 0., 0., 0.34)),
                    Pickable::IGNORE,
                ))
                .id();
            c.entity(stop).entry::<Node>().and_modify(|mut n| {
                n.position_type = PositionType::Absolute;
                n.top = zpx(6.);
                n.right = zpx(6.);
            });
            c.entity(picture).add_children(&[veil, stop]);
            if let What::Video(..) = p.what {
                let badge = draw::badge(&mut c, &fonts, voice::duration(p.ms), 14.);
                c.entity(picture).add_child(badge);
            }
            if p.failed().is_none() {
                let bar = bar(&mut c, p, 8.);
                c.entity(picture).add_child(bar);
            }
            kids.push(picture);
        }
        if let Some(reason) = p.failed() {
            let said = draw::instead(
                &mut c,
                &fonts,
                glyph::INFO,
                word(draw::reason(reason)),
                tokens::DANGER,
            );
            kids.push(said);
            if !matches!(reason, Failure::Refused | Failure::Gone) {
                let again = draw::action(
                    &mut c,
                    &fonts,
                    Some(glyph::REFRESH),
                    word(P::SendAgain),
                    Press::Parcel(p.id, true),
                    Tone::Lead,
                );
                kids.push(again);
            }
        }
        if !p.words.is_empty() {
            let words = c
                .spawn((
                    Text::new(p.words.clone()),
                    tf(&fonts, z(13.)),
                    TextColor(tokens::INK),
                    Pickable::IGNORE,
                ))
                .id();
            kids.push(words);
        }
        c.entity(ground).add_children(&kids);
    }
}

/// Making it is the shorter part of what it takes.
fn reached(p: &Parcel) -> u8 {
    let share = p.transfer.hundredths().unwrap_or(0);
    match (&p.sealed, p.transfer) {
        (Some(_), Transfer::Sending(..)) => 35 + (u16::from(share) * 65 / 100) as u8,
        (Some(_), _) => 35,
        _ => (u16::from(share) * 35 / 100) as u8,
    }
}

fn bar(c: &mut Commands, p: &Parcel, inset: f32) -> Entity {
    let over = inset > 0.;
    c.spawn((
        Node {
            position_type: if over {
                PositionType::Absolute
            } else {
                PositionType::Relative
            },
            left: zpx(inset),
            right: zpx(inset),
            bottom: zpx(inset),
            height: zpx(4.),
            align_self: AlignSelf::Stretch,
            border_radius: BorderRadius::MAX,
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(tokens::INK.with_alpha(0.28)),
        Pickable::IGNORE,
        children![(
            Bar(p.id),
            Node {
                width: percent(f32::from(reached(p))),
                height: percent(100),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(tokens::ACCENT),
        )],
    ))
    .id()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(words: &str) -> Page {
        let dims = (400, 300);
        Page {
            file: Some(Arc::new(vec![1])),
            dims,
            edit: super::super::edit::Edit::all(dims),
            input: super::super::TextBuffer::new(words),
            ..Page::default()
        }
    }

    fn parcel() -> Parcel {
        let page = &mut page(" two words ");
        let what = What::of(page).unwrap();
        Parcel::new(1, ConvId::dm("0001", "0002").unwrap(), what, page)
    }

    fn sealed() -> Arc<Sealed> {
        let about = baylee_client_core::social::media::Description {
            what: super::super::api::Kind::Picture,
            width: 400,
            height: 300,
            ms: 0,
            frames: 1,
            preview: vec![0; 36],
        };
        Arc::new(Sealed::new(about, &[7; 2000]).unwrap())
    }

    #[test]
    fn a_later_one_is_made_but_goes_out_after_the_first() {
        let mut p = parcel();
        assert_eq!(p.words, "two words");
        assert!(matches!(p.next(false, 0), Some(Work::Seal(..))));
        p.sealed = Some(sealed());
        assert!(p.next(false, 0).is_none());
        assert!(matches!(p.next(true, 0), Some(Work::Upload(_, false))));
    }

    #[test]
    fn a_lost_answer_is_looked_up_twice_before_anybody_is_asked() {
        let mut p = parcel();
        p.sealed = Some(sealed());
        let mut now = 1_000;
        for wait in AGAIN {
            p.stumble(Failure::Uncertain, now);
            assert!(p.next(true, now).is_none() && p.failed().is_none());
            now += wait;
            // The file may be there, so it is not simply sent once more.
            assert!(matches!(p.next(true, now), Some(Work::Upload(_, true))));
        }
        p.stumble(Failure::Uncertain, now);
        assert_eq!(p.failed(), Some(Failure::Uncertain));
        assert!(p.next(true, u64::MAX).is_none());

        let mut p = parcel();
        p.stumble(Failure::Broken, 0);
        assert_eq!(p.failed(), Some(Failure::Broken));
    }

    #[test]
    fn its_picture_has_the_shape_of_what_arrives() {
        let source = RgbaImage::new(1600, 900);
        let cut = Cut {
            x: 100,
            y: 0,
            w: 1200,
            h: 900,
            turns: 1,
        };
        let size = tile(&source, cut, false).texture_descriptor.size;
        assert_eq!((size.width, size.height), (420, 560));
        let size = tile(&source, cut, true).texture_descriptor.size;
        assert_eq!((size.width, size.height), (450, 600));
    }
}
