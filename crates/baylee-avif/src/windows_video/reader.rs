//! The source reader returns frames in presentation order, including HEVC
//! B-frames. The selected adapter must expose an appropriate VLD profile,
//! support this size and produce actual NV12 decoder surfaces. Merely
//! requesting hardware transforms can still yield a software decoder.
#![allow(unsafe_code)]

use windows::{
    Win32::{
        Foundation::HMODULE,
        Graphics::{
            Direct3D::D3D_DRIVER_TYPE_UNKNOWN,
            Direct3D11::{
                D3D11_BIND_DECODER, D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
                D3D11_DECODER_PROFILE_AV1_VLD_PROFILE0, D3D11_DECODER_PROFILE_HEVC_VLD_MAIN,
                D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_VIDEO_DECODER_DESC,
                D3D11CreateDevice, ID3D11Device, ID3D11Multithread, ID3D11Texture2D,
                ID3D11VideoDevice,
            },
            Dxgi::{
                Common::DXGI_FORMAT_NV12, CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE,
                IDXGIAdapter1, IDXGIFactory1,
            },
        },
        Media::MediaFoundation::{
            IMF2DBuffer, IMFByteStream, IMFDXGIBuffer, IMFSourceReader, MF_MT_FRAME_SIZE,
            MF_MT_MAJOR_TYPE, MF_MT_SUBTYPE, MF_MT_VIDEO_NOMINAL_RANGE, MF_MT_YUV_MATRIX,
            MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, MF_SOURCE_READER_D3D_MANAGER,
            MF_SOURCE_READER_DISABLE_DXVA, MF_SOURCE_READER_FIRST_VIDEO_STREAM,
            MF_SOURCE_READERF_ENDOFSTREAM, MF_SOURCE_READERF_ERROR, MFMediaType_Video,
            MFVideoFormat_NV12,
        },
        System::Com::StructuredStorage::PROPVARIANT,
    },
    core::{GUID, Interface},
};

use super::{api::Runtime, mp4, nv12::Picture, source};
use crate::{AlignedPlanes, Error, Frame, Hevc, Track};

const VIDEO: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;

pub(super) fn checked<T>(value: windows::core::Result<T>) -> Result<T, Error> {
    value.map_err(|_| Error::Decode("Windows hardware decoding unavailable"))
}

pub(crate) struct Decoder {
    stream: Stream,
    // Drop order matters. Release all COM objects before shutdown/unload.
    _runtime: Runtime,
}

struct Stream {
    reader: IMFSourceReader,
    device: ID3D11Device,
    visible: (u32, u32),
    frames: usize,
    next: usize,
    picture: Picture,
}

impl Decoder {
    pub(crate) fn av1(bytes: &[u8], track: &Track, av1c: &[u8]) -> Result<Self, Error> {
        Self::open(
            bytes,
            track,
            &mp4::av1(bytes, track, av1c)?,
            D3D11_DECODER_PROFILE_AV1_VLD_PROFILE0,
        )
    }

    pub(crate) fn hevc(bytes: &[u8], movie: &Hevc) -> Result<Self, Error> {
        Self::open(
            bytes,
            &movie.track,
            &mp4::hevc(bytes, movie)?,
            D3D11_DECODER_PROFILE_HEVC_VLD_MAIN,
        )
    }

    fn open(bytes: &[u8], track: &Track, header: &[u8], profile: GUID) -> Result<Self, Error> {
        let runtime = Runtime::start()?;
        // SAFETY: the generic result selects the matching requested DXGI IID.
        let factory: IDXGIFactory1 = checked(unsafe { CreateDXGIFactory1() })?;
        // Try all physical adapters for this codec before downgrading. A
        // laptop's display and its best AV1 decoder need not use the same GPU.
        for index in 0..16 {
            // SAFETY: factory is live and a missing index terminates the scan.
            let Ok(adapter) = (unsafe { factory.EnumAdapters1(index) }) else {
                break;
            };
            let Ok(gpu) = device(&adapter, track, profile) else {
                continue;
            };
            let movie = source::movie(&runtime, header, bytes, track)?;
            if let Ok(stream) = Stream::start(&runtime, gpu, &movie, track) {
                return Ok(Self {
                    stream,
                    _runtime: runtime,
                });
            }
        }
        Err(Error::Decode("no suitable DXVA video decoder"))
    }

    pub(crate) fn advance(&mut self, out: &mut Frame) -> Result<(), Error> {
        self.stream.step(true)?;
        self.stream.picture.unpack(out)
    }

    pub(crate) fn advance_aligned(&mut self, out: &mut AlignedPlanes) -> Result<(), Error> {
        self.stream.step(true)?;
        self.stream.picture.unpack_aligned(out)
    }

    pub(crate) fn discard(&mut self) -> Result<(), Error> {
        self.stream.step(false)
    }
}

fn device(adapter: &IDXGIAdapter1, track: &Track, profile: GUID) -> Result<ID3D11Device, Error> {
    let mut device = None;
    // SAFETY: query this live adapter, with the D3D-required UNKNOWN type
    // for an explicit adapter and an initialized, writable result pointer.
    unsafe {
        if checked(adapter.GetDesc1())?.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
            return Err(Error::Decode("software DXGI adapter"));
        }
        checked(D3D11CreateDevice(
            adapter,
            D3D_DRIVER_TYPE_UNKNOWN,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&raw mut device),
            None,
            None,
        ))?;
    }
    let device = device.ok_or(Error::Decode("no D3D11 video device"))?;
    let video: ID3D11VideoDevice = checked(device.cast())?;
    let desc = D3D11_VIDEO_DECODER_DESC {
        Guid: profile,
        SampleWidth: track.width,
        SampleHeight: track.height,
        OutputFormat: DXGI_FORMAT_NV12,
    };
    // SAFETY: the profile and decoder descriptor remain live for both device
    // queries. Protect the immediate context before sharing with MF workers.
    unsafe {
        if !checked(video.CheckVideoDecoderFormat(&raw const profile, DXGI_FORMAT_NV12))?.as_bool()
            || checked(video.GetVideoDecoderConfigCount(&raw const desc))? == 0
        {
            return Err(Error::Decode("no DXVA support for this track"));
        }
        let lock: ID3D11Multithread = checked(checked(device.GetImmediateContext())?.cast())?;
        let _ = lock.SetMultithreadProtected(true);
        if !lock.GetMultithreadProtected().as_bool() {
            return Err(Error::Decode("unprotected video context"));
        }
    }
    Ok(device)
}

impl Stream {
    fn start(
        runtime: &Runtime,
        device: ID3D11Device,
        movie: &IMFByteStream,
        track: &Track,
    ) -> Result<Self, Error> {
        let (manager, token) = runtime.manager()?;
        let attrs = runtime.attributes()?;
        let ty = runtime.media_type()?;
        // SAFETY: use the fresh manager's own token with this D3D11 device.
        // SetUnknown retains its reference. All GUIDs are static values.
        unsafe {
            checked(manager.ResetDevice(&device, token))?;
            checked(attrs.SetUnknown(&MF_SOURCE_READER_D3D_MANAGER, &manager))?;
            checked(attrs.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1))?;
            checked(attrs.SetUINT32(&MF_SOURCE_READER_DISABLE_DXVA, 0))?;
            checked(ty.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video))?;
            checked(ty.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_NV12))?;
        }
        let reader = runtime.reader(movie, &attrs)?;
        // SAFETY: the sole track in our movie is video, and the media type is
        // valid throughout negotiation. No video processor or scaling.
        checked(unsafe { reader.SetCurrentMediaType(VIDEO, None, &ty) })?;
        let mut stream = Self {
            reader,
            device,
            visible: (track.width, track.height),
            frames: track.samples.len(),
            next: 0,
            picture: Picture::default(),
        };
        // Prove the decoder actually produces usable hardware surfaces before
        // committing the player. Keep this frame to avoid decoding it twice.
        stream.read(true)?;
        Ok(stream)
    }

    fn step(&mut self, copy: bool) -> Result<(), Error> {
        if self.next == self.frames {
            let start = PROPVARIANT::from(0_i64);
            // SAFETY: synchronous reader, no request outstanding. VT_I8 zero
            // in the default time format seeks to the sole leading keyframe.
            checked(unsafe {
                self.reader
                    .SetCurrentPosition(&GUID::zeroed(), &raw const start)
            })?;
        }
        if self.next != 0 {
            self.read(copy)?;
        }
        self.next = if self.next == self.frames {
            1
        } else {
            self.next + 1
        };
        Ok(())
    }

    fn read(&mut self, copy: bool) -> Result<(), Error> {
        // A stream tick or format change can have no sample. Corrupt input
        // cannot force an unbounded retry loop or an implicit stream switch.
        for _ in 0..8 {
            let mut sample = None;
            let mut flags = 0;
            // SAFETY: no callback was installed. Both synchronous outputs are
            // initialized, distinct and valid through the call.
            checked(unsafe {
                self.reader.ReadSample(
                    VIDEO,
                    0,
                    None,
                    Some(&raw mut flags),
                    None,
                    Some(&raw mut sample),
                )
            })?;
            if flags & MF_SOURCE_READERF_ERROR.0 as u32 != 0 {
                break;
            }
            if let Some(sample) = sample {
                // SAFETY: read the one live sample's first and only buffer.
                let buffer = unsafe {
                    if checked(sample.GetBufferCount())? != 1 {
                        return Err(Error::Decode("unexpected number of video buffers"));
                    }
                    checked(sample.GetBufferByIndex(0))?
                };
                let dxgi: IMFDXGIBuffer = checked(buffer.cast())?;
                let desc = surface(&dxgi, &self.device)?;
                let contiguous: IMF2DBuffer = checked(buffer.cast())?;
                let coded = self.dimensions()?;
                // SAFETY: only initialized bytes in a checked, tightly bounded
                // destination are exposed. The source remains referenced. The
                // copy API takes its exact length and no mapped pointer escapes.
                unsafe {
                    self.picture.prepare(
                        self.visible,
                        coded,
                        (desc.Width, desc.Height),
                        checked(contiguous.GetContiguousLength())?,
                    )?;
                    if copy {
                        checked(contiguous.ContiguousCopyTo(&mut self.picture.bytes))?;
                    }
                }
                return Ok(());
            }
            if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                break;
            }
        }
        Err(Error::Decode("unexpected end of video stream"))
    }

    fn dimensions(&self) -> Result<(u32, u32), Error> {
        // SAFETY: inspect the currently negotiated video type on this worker.
        // Unspecified color fields inherit the input's verified limited BT.709.
        unsafe {
            let ty = checked(self.reader.GetCurrentMediaType(VIDEO))?;
            if checked(ty.GetGUID(&MF_MT_SUBTYPE))? != MFVideoFormat_NV12
                || !matches!(ty.GetUINT32(&MF_MT_YUV_MATRIX), Err(_) | Ok(0 | 1))
                || !matches!(ty.GetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE), Err(_) | Ok(0 | 2))
            {
                return Err(Error::Decode("unexpected output video format"));
            }
            let packed = checked(ty.GetUINT64(&MF_MT_FRAME_SIZE))?;
            Ok(((packed >> 32) as u32, packed as u32))
        }
    }
}

fn surface(buffer: &IMFDXGIBuffer, device: &ID3D11Device) -> Result<D3D11_TEXTURE2D_DESC, Error> {
    let mut raw = std::ptr::null_mut();
    let mut desc = D3D11_TEXTURE2D_DESC::default();
    // SAFETY: the requested IID exactly matches from_raw. On success
    // GetResource returns an owned reference, adopted once and released
    // by the typed wrapper. The texture outlives both descriptor queries.
    unsafe {
        checked(buffer.GetResource(&ID3D11Texture2D::IID, &raw mut raw))?;
        if raw.is_null() {
            return Err(Error::Decode("missing video surface"));
        }
        let texture = ID3D11Texture2D::from_raw(raw);
        texture.GetDesc(&raw mut desc);
        if desc.Format != DXGI_FORMAT_NV12
            || desc.BindFlags & D3D11_BIND_DECODER.0 as u32 == 0
            || checked(texture.GetDevice())? != *device
        {
            return Err(Error::Decode("expected a hardware decoder surface"));
        }
    }
    Ok(desc)
}
