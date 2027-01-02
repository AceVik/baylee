//! The graphics card, and how pictures come from it.

use windows::{
    Win32::{
        Foundation::HMODULE,
        Graphics::{
            Direct3D::D3D_DRIVER_TYPE_UNKNOWN,
            Direct3D11::{
                D3D11_BOX, D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                D3D11_CREATE_DEVICE_VIDEO_SUPPORT, D3D11_MAP_READ, D3D11_MAPPED_SUBRESOURCE,
                D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING, D3D11CreateDevice,
                ID3D11Device, ID3D11DeviceContext, ID3D11Multithread, ID3D11Texture2D,
                ID3D11VideoDevice,
            },
            Dxgi::{
                Common::{DXGI_FORMAT, DXGI_FORMAT_NV12, DXGI_FORMAT_P010, DXGI_SAMPLE_DESC},
                CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIAdapter1, IDXGIFactory1,
            },
        },
    },
    core::{Error, GUID, Interface, Result},
};

use crate::view::{Colour, Plane, Samples, Surface, UPPER};

/// As many cards are looked at.
const CARDS: u32 = 8;
/// As much memory for pictures on their way stays for the next ones.
const SPARE: usize = 8;

/// How pictures of eight or ten bits lie in a card's memory: brightness, and
/// behind it the colours in pairs.
pub(crate) const fn layout(deep: bool) -> DXGI_FORMAT {
    if deep {
        DXGI_FORMAT_P010
    } else {
        DXGI_FORMAT_NV12
    }
}

/// A card, with what reads pictures from it.
pub(crate) struct Card {
    pub device: ID3D11Device,
    pub context: ID3D11DeviceContext,
    spare: Vec<Fetched>,
}

/// A picture on its way from the card's memory to ours.
pub(crate) struct Fetched {
    memory: ID3D11Texture2D,
    size: (u32, u32),
    deep: bool,
}

// SAFETY: the device and its context may be used from any thread, as every
// call on them is guarded by a lock of their own, see `open`.
unsafe impl Send for Card {}
// SAFETY: the same.
unsafe impl Send for Fetched {}

impl Card {
    /// The first one that `fits`.
    pub(crate) fn find(fits: impl Fn(&ID3D11VideoDevice) -> bool) -> Option<Self> {
        // SAFETY: an object that is then ours.
        let all: IDXGIFactory1 = unsafe { CreateDXGIFactory1() }.ok()?;
        (0..CARDS)
            // SAFETY: a number. The one after the last is an error.
            .map_while(|at| unsafe { all.EnumAdapters1(at) }.ok())
            .filter_map(|card| Self::open(&card).ok())
            .find(|card| card.device.cast().is_ok_and(|device| fits(&device)))
    }

    fn open(card: &IDXGIAdapter1) -> Result<Self> {
        let (mut device, mut context) = (None, None);
        // SAFETY: a live card, whose kind is then not said, and places of ours
        // for two objects that are then ours.
        unsafe {
            if card.GetDesc1()?.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0.cast_unsigned() != 0 {
                return Err(Error::empty());
            }
            D3D11CreateDevice(
                card,
                D3D_DRIVER_TYPE_UNKNOWN,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_VIDEO_SUPPORT | D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&raw mut device),
                None,
                Some(&raw mut context),
            )?;
        }
        let device: ID3D11Device = device.ok_or_else(Error::empty)?;
        let context: ID3D11DeviceContext = context.ok_or_else(Error::empty)?;
        let lock: ID3D11Multithread = context.cast()?;
        // SAFETY: the system's own threads use the device as well from now on,
        // and every call waits for the one before.
        unsafe {
            let _ = lock.SetMultithreadProtected(true);
            if !lock.GetMultithreadProtected().as_bool() {
                return Err(Error::empty());
            }
        }
        Ok(Self {
            device,
            context,
            spare: Vec::new(),
        })
    }

    /// Lets the card copy the upper left part of picture `at` of `from` to
    /// where it can be read, which it does by itself.
    pub(crate) fn fetch(
        &mut self,
        from: &ID3D11Texture2D,
        at: u32,
        size: (u32, u32),
        deep: bool,
    ) -> Result<Fetched> {
        let mut about = D3D11_TEXTURE2D_DESC::default();
        // SAFETY: a question to a live object, and a place of ours.
        unsafe { from.GetDesc(&raw mut about) };
        if about.Format != layout(deep)
            || at >= about.ArraySize
            || about.MipLevels != 1
            || about.Width < size.0
            || about.Height < size.1
        {
            return Err(Error::empty());
        }
        let fits = |spare: &Fetched| spare.size == size && spare.deep == deep;
        let to = match self.spare.iter().position(fits) {
            Some(at) => self.spare.swap_remove(at),
            None => self.room(size, deep)?,
        };
        let part = D3D11_BOX {
            left: 0,
            top: 0,
            front: 0,
            right: size.0,
            bottom: size.1,
            back: 1,
        };
        // SAFETY: two live pictures of one layout, and a part of even sides
        // that lies in both.
        unsafe {
            self.context.CopySubresourceRegion(
                &to.memory,
                0,
                0,
                0,
                0,
                from,
                at,
                Some(&raw const part),
            );
            self.context.Flush();
        }
        Ok(to)
    }

    fn room(&self, size: (u32, u32), deep: bool) -> Result<Fetched> {
        let about = D3D11_TEXTURE2D_DESC {
            Width: size.0,
            Height: size.1,
            MipLevels: 1,
            ArraySize: 1,
            Format: layout(deep),
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_STAGING,
            BindFlags: 0,
            CPUAccessFlags: D3D11_CPU_ACCESS_READ.0.cast_unsigned(),
            MiscFlags: 0,
        };
        let mut memory = None;
        // SAFETY: a description, no first content, and a place of ours.
        unsafe {
            self.device
                .CreateTexture2D(&raw const about, None, Some(&raw mut memory))
        }?;
        Ok(Fetched {
            memory: memory.ok_or_else(Error::empty)?,
            size,
            deep,
        })
    }

    /// Waits for the picture and hands it to `look`.
    pub(crate) fn read(&mut self, from: Fetched, look: &mut dyn FnMut(&Surface<'_>)) -> Result<()> {
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        // SAFETY: a live picture that the processor may read, unlocked again
        // below, and a place of ours for where it lies.
        unsafe {
            self.context
                .Map(&from.memory, 0, D3D11_MAP_READ, 0, Some(&raw mut mapped))
        }?;
        let pitch = mapped.RowPitch as usize;
        let lines = from.size.1 as usize;
        let len = pitch * (lines + lines / 2);
        let surface = (!mapped.pData.is_null())
            // SAFETY: both planes of such a picture lie behind each other with
            // the same pitch, and can be read until the picture is unlocked.
            .then(|| unsafe { std::slice::from_raw_parts(mapped.pData.cast::<u8>(), len) })
            .and_then(|all| lay_out(all, pitch, lines, from.size, from.deep));
        if let Some(surface) = &surface {
            look(surface);
        }
        let seen = surface.map(|_| ()).ok_or_else(Error::empty);
        // SAFETY: locked above, and nobody looks any more.
        unsafe { self.context.Unmap(&from.memory, 0) };
        self.keep(from);
        seen
    }

    /// Takes back what nobody reads.
    pub(crate) fn keep(&mut self, fetched: Fetched) {
        if self.spare.len() < SPARE {
            self.spare.push(fetched);
        }
    }
}

/// Where the planes of a picture lie in `all`: lines of `pitch` bytes, of
/// which the first `lines` are for brightness.
pub(crate) fn lay_out(
    all: &[u8],
    pitch: usize,
    lines: usize,
    size: (u32, u32),
    deep: bool,
) -> Option<Surface<'_>> {
    let (wide, high) = (size.0 as usize, size.1 as usize);
    let each = if deep { 2 } else { 1 };
    let none = wide == 0 || high < 2;
    if none || pitch < wide * each || !pitch.is_multiple_of(each) || lines < high {
        return None;
    }
    let plane = |from: usize, high: usize| {
        let bytes = all
            .get(from * pitch..)?
            .get(..pitch * (high - 1) + wide * each)?;
        let samples = if deep {
            // SAFETY: any two bytes are such a number.
            let (before, samples, after) = unsafe { bytes.align_to::<u16>() };
            if !before.is_empty() || !after.is_empty() {
                return None;
            }
            Samples::Ten(samples, UPPER)
        } else {
            Samples::Eight(bytes)
        };
        Some(Plane {
            samples,
            pitch: pitch / each,
        })
    };
    Some(Surface {
        size: (wide, high),
        bright: plane(0, high)?,
        colour: Colour::Pairs(plane(lines, high / 2)?),
    })
}

/// Whether `device` decodes such pictures of this size.
pub(crate) fn decodes(
    device: &ID3D11VideoDevice,
    profile: GUID,
    size: (u32, u32),
    deep: bool,
) -> bool {
    use windows::Win32::Graphics::Direct3D11::D3D11_VIDEO_DECODER_DESC;
    let about = D3D11_VIDEO_DECODER_DESC {
        Guid: profile,
        SampleWidth: size.0,
        SampleHeight: size.1,
        OutputFormat: layout(deep),
    };
    // SAFETY: two questions to a live object, with values of ours.
    unsafe {
        device
            .CheckVideoDecoderFormat(&raw const profile, layout(deep))
            .is_ok_and(windows::core::BOOL::as_bool)
            && device
                .GetVideoDecoderConfigCount(&raw const about)
                .is_ok_and(|count| count > 0)
    }
}
