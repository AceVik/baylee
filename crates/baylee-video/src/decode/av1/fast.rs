//! `rav1d` with its assembler for ARM, twenty times as quick there as the same
//! decoder without `unsafe`. Its one interface is dav1d's for C.

#![allow(unsafe_code)]

use std::ptr::NonNull;

use rav1d::{
    include::dav1d::{
        data::Dav1dData,
        dav1d::{Dav1dContext, Dav1dLogger, Dav1dSettings},
        headers::DAV1D_PIXEL_LAYOUT_I420,
        picture::Dav1dPicture,
    },
    src::lib::{
        dav1d_close, dav1d_data_create, dav1d_data_unref, dav1d_default_settings, dav1d_flush,
        dav1d_get_picture, dav1d_open, dav1d_picture_unref, dav1d_send_data,
    },
};

use super::{Refused, Use, ahead, refused, threads};
use crate::{
    stream::Shape,
    view::{Colour, LOWER, Plane, Samples, Surface},
};

/// The library's word for "take a picture first", or "bring more".
const AGAIN: i32 = -libc::EAGAIN;

pub(in crate::decode) struct Session {
    context: Option<Dav1dContext>,
    shape: Shape,
    /// What came out and is not taken yet.
    held: Vec<(u32, Picture)>,
    ended: bool,
}

// SAFETY: a context is a counted reference to what the library's own threads
// share, and `&mut self` is all that reaches it here.
unsafe impl Send for Session {}

/// A picture the library filled, given back once.
struct Picture(Dav1dPicture);

impl Drop for Picture {
    fn drop(&mut self) {
        // SAFETY: only made of what the library filled, and only here given
        // back. An empty one may be given back too.
        unsafe { dav1d_picture_unref(Some(NonNull::from(&mut self.0))) };
    }
}

/// A packet's data, given back if the library did not take it.
struct Packet(Dav1dData);

impl Drop for Packet {
    fn drop(&mut self) {
        // SAFETY: made by the library, which has emptied what it took.
        unsafe { dav1d_data_unref(Some(NonNull::from(&mut self.0))) };
    }
}

impl Session {
    pub(in crate::decode) fn open(shape: Shape, of: Use) -> Result<Self, Refused> {
        let mut settings = std::mem::MaybeUninit::<Dav1dSettings>::uninit();
        // SAFETY: writes a whole value to a place of ours, and reads nothing.
        let mut settings = unsafe {
            dav1d_default_settings(NonNull::new_unchecked(settings.as_mut_ptr()));
            settings.assume_init()
        };
        settings.n_threads = threads().cast_signed();
        settings.max_frame_delay = ahead(of).cast_signed();
        settings.frame_size_limit = shape.size.0 * shape.size.1;
        settings.all_layers = 0;
        // SAFETY: without a function there is nothing to call.
        settings.logger = unsafe { Dav1dLogger::new(None, None) };
        let mut context = None;
        // SAFETY: two places of ours that live for the call.
        let code = unsafe {
            dav1d_open(
                Some(NonNull::from(&mut context)),
                Some(NonNull::from(&mut settings)),
            )
        };
        if code.0 != 0 || context.is_none() {
            return Err(refused("a decoder"));
        }
        Ok(Self {
            context,
            shape,
            held: Vec::new(),
            ended: false,
        })
    }

    /// Puts the next picture on the shelf, if there is one.
    fn receive(&mut self) -> Result<bool, Refused> {
        let mut picture = Picture(Dav1dPicture::default());
        // SAFETY: an open context and an empty picture of ours.
        let code = unsafe { dav1d_get_picture(self.context, Some(NonNull::from(&mut picture.0))) };
        match code.0 {
            0 => {
                let ms = u32::try_from(picture.0.m.timestamp);
                let ms = ms.map_err(|_| refused("a picture's time"))?;
                // Nobody would ever take it away again.
                if self.held.iter().any(|(held, _)| *held == ms) {
                    return Err(refused("one picture at a time"));
                }
                self.held.push((ms, picture));
                Ok(true)
            }
            AGAIN => Ok(false),
            _ => Err(refused("a picture")),
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.held.clear();
        // SAFETY: opened in `open` and closed only here, after every picture.
        unsafe { dav1d_close(Some(NonNull::from(&mut self.context))) };
    }
}

impl crate::decode::Decoder for Session {
    fn push(&mut self, coded: &[u8], ms: u32) -> Result<(), Refused> {
        if coded.is_empty() {
            return Err(refused("a picture"));
        }
        let mut packet = Packet(Dav1dData::default());
        // SAFETY: an empty packet of ours, which gets memory of this length.
        // It is filled from a slice that is as long and lies elsewhere.
        unsafe {
            let to = dav1d_data_create(Some(NonNull::from(&mut packet.0)), coded.len());
            if to.is_null() {
                return Err(refused("memory"));
            }
            std::ptr::copy_nonoverlapping(coded.as_ptr(), to, coded.len());
        }
        packet.0.m.timestamp = ms.into();
        loop {
            // SAFETY: an open context, and a packet with data in it.
            let code = unsafe { dav1d_send_data(self.context, Some(NonNull::from(&mut packet.0))) };
            match code.0 {
                0 if packet.0.sz == 0 => break,
                0 | AGAIN => {
                    if !self.receive()? {
                        return Err(refused("room for a picture"));
                    }
                }
                _ => return Err(refused("a picture")),
            }
        }
        while self.receive()? {}
        Ok(())
    }

    fn end(&mut self) -> Result<(), Refused> {
        self.ended = true;
        // Asked twice with nothing new, the library waits for what its threads
        // still work on.
        while self.receive()? || self.receive()? {}
        Ok(())
    }

    fn take(&mut self, ms: u32, look: &mut dyn FnMut(&Surface<'_>)) -> Result<bool, Refused> {
        let Some(at) = self.held.iter().position(|(held, _)| *held == ms) else {
            return Ok(false);
        };
        let (_, picture) = self.held.swap_remove(at);
        look(&lay_out(&picture, self.shape)?);
        Ok(true)
    }

    fn reset(&mut self) -> Result<(), Refused> {
        self.held.clear();
        self.ended = false;
        let context = self.context.ok_or(refused("a decoder"))?;
        // SAFETY: an open context.
        unsafe { dav1d_flush(context) };
        Ok(())
    }
}

/// Where everything lies in a picture.
fn lay_out(picture: &Picture, shape: Shape) -> Result<Surface<'_>, Refused> {
    let Dav1dPicture {
        data, stride, p, ..
    } = &picture.0;
    let size = (p.w.cast_unsigned(), p.h.cast_unsigned());
    if size != shape.size || p.layout != DAV1D_PIXEL_LAYOUT_I420 || !matches!(p.bpc, 8 | 10) {
        return Err(refused("a picture of this size"));
    }
    let each = if p.bpc == 8 { 1 } else { 2 };
    let plane = |at: usize| {
        let wrong = refused("a picture's memory");
        let (wide, high) = match at {
            0 => (size.0 as usize, size.1 as usize),
            _ => (size.0.div_ceil(2) as usize, size.1.div_ceil(2) as usize),
        };
        let pitch = usize::try_from(stride[at.min(1)]).map_err(|_| wrong)?;
        let base = data[at].ok_or(wrong)?.as_ptr();
        if pitch < wide * each || !pitch.is_multiple_of(each) || !base.addr().is_multiple_of(each) {
            return Err(wrong);
        }
        let len = pitch / each * (high - 1) + wide;
        // SAFETY: the library has filled this many lines, `pitch` bytes apart
        // and each at least this long, and nobody writes to them as long as
        // the picture is held: it only refers to them for later ones.
        let samples = unsafe {
            if each == 1 {
                Samples::Eight(std::slice::from_raw_parts(base.cast(), len))
            } else {
                Samples::Ten(std::slice::from_raw_parts(base.cast(), len), LOWER)
            }
        };
        Ok(Plane {
            samples,
            pitch: pitch / each,
        })
    };
    Ok(Surface {
        size: (size.0 as usize, size.1 as usize),
        bright: plane(0)?,
        colour: Colour::Apart([plane(1)?, plane(2)?]),
    })
}
