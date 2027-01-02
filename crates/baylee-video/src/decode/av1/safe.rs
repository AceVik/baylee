//! `rav1d` without `unsafe`.
#![forbid(unsafe_code)]

use rav1d_safe::{
    Decoder, Frame, Packet, PixelLayout, Planes, ReceiveStatus, SendStatus, Settings,
};

use super::{Refused, Use, ahead, refused, threads};
use crate::{
    stream::Shape,
    view::{Colour, LOWER, Plane, Samples, Surface},
};

pub(in crate::decode) struct Session {
    decoder: Decoder,
    shape: Shape,
    /// What came out and is not taken yet.
    held: Vec<(u32, Frame)>,
}

impl Session {
    pub(in crate::decode) fn open(shape: Shape, of: Use) -> Result<Self, Refused> {
        let mut settings = Settings::default();
        settings.threads = threads();
        settings.max_frame_delay = ahead(of);
        settings.all_layers = false;
        settings.frame_size_limit = shape.size.0 * shape.size.1;
        // Eight to refer to, those in the making and those that wait, each
        // with an edge around it.
        let pixels = (shape.size.0 as usize + 256) * (shape.size.1 as usize + 256);
        settings.max_picture_bytes = Some(pixels * 3 * 20);
        Ok(Self {
            decoder: Decoder::with_settings(settings).map_err(|_| refused("a decoder"))?,
            shape,
            held: Vec::new(),
        })
    }

    fn collect(&mut self) -> Result<(), Refused> {
        while let ReceiveStatus::Frame(frame) =
            self.decoder.receive().map_err(|_| refused("a picture"))?
        {
            let ms = u32::try_from(frame.timestamp()).map_err(|_| refused("a picture's time"))?;
            self.held.push((ms, frame));
        }
        Ok(())
    }
}

impl crate::decode::Decoder for Session {
    fn push(&mut self, coded: &[u8], ms: u32) -> Result<(), Refused> {
        let mut packet = Packet::new(coded.to_vec())
            .map_err(|_| refused("memory"))?
            .with_timestamp(ms.into());
        loop {
            match self.decoder.send_packet(&mut packet) {
                Ok(SendStatus::Accepted) => return self.collect(),
                Ok(_) => {
                    let before = self.held.len();
                    self.collect()?;
                    if self.held.len() == before {
                        return Err(refused("a picture"));
                    }
                }
                Err(_) => return Err(refused("a picture")),
            }
        }
    }

    fn end(&mut self) -> Result<(), Refused> {
        self.decoder.end_input();
        self.collect()
    }

    fn take(&mut self, ms: u32, look: &mut dyn FnMut(&Surface<'_>)) -> Result<bool, Refused> {
        let Some(at) = self.held.iter().position(|(held, _)| *held == ms) else {
            return Ok(false);
        };
        let (_, frame) = self.held.swap_remove(at);
        let size = (frame.width(), frame.height());
        if size != self.shape.size || frame.pixel_layout() != PixelLayout::I420 {
            return Err(refused("a picture of this size"));
        }
        let size = (size.0 as usize, size.1 as usize);
        match frame.planes() {
            Planes::Depth8(planes) => {
                let (Some(blue), Some(red)) = (planes.u(), planes.v()) else {
                    return Err(refused("a picture's colours"));
                };
                let bright = planes.y();
                let plane = |samples, pitch| Plane {
                    samples: Samples::Eight(samples),
                    pitch,
                };
                look(&Surface {
                    size,
                    bright: plane(bright.as_slice(), bright.stride()),
                    colour: Colour::Apart([
                        plane(blue.as_slice(), blue.stride()),
                        plane(red.as_slice(), red.stride()),
                    ]),
                });
            }
            Planes::Depth16(planes) => {
                let (Some(blue), Some(red)) = (planes.u(), planes.v()) else {
                    return Err(refused("a picture's colours"));
                };
                let bright = planes.y();
                let plane = |samples, pitch| Plane {
                    samples: Samples::Ten(samples, LOWER),
                    pitch,
                };
                look(&Surface {
                    size,
                    bright: plane(bright.as_slice(), bright.stride()),
                    colour: Colour::Apart([
                        plane(blue.as_slice(), blue.stride()),
                        plane(red.as_slice(), red.stride()),
                    ]),
                });
            }
        }
        Ok(true)
    }

    fn reset(&mut self) -> Result<(), Refused> {
        self.decoder.reset();
        self.held.clear();
        Ok(())
    }
}
