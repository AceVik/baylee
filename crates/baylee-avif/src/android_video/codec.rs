//! Only platform-reported hardware codecs are candidates. Selection and
//! submission use the framework `MediaCodec` API, available to more devices
//! than the API 36 NDK codec store. No component is classified by its name.

use super::{
    Attempt, Failed, buffers,
    decoder::{Output, attached},
    packets::{MAX_CONFIG, Packet},
};
use crate::{Bounds, Track};
use jni::{
    Env, jni_sig, jni_str,
    objects::{JObject, JObjectArray, JValue},
    refs::Global,
};

// Android's COLOR_FormatYUV420Flexible enables Image output with separate
// plane buffers, including devices using interleaved chroma internally.
const FLEXIBLE: i32 = 0x7f42_0888;
const TRY_AGAIN: i32 = -1;
const FORMAT_CHANGED: i32 = -2;
const BUFFERS_CHANGED: i32 = -3;
const POLL_US: i64 = 4_000;

pub(super) struct Codec {
    handle: Global<JObject<'static>>,
    info: Global<JObject<'static>>,
    width: u32,
    height: u32,
}

fn release(env: &mut Env, codec: &JObject) -> Attempt<()> {
    env.call_method(codec, jni_str!("release"), jni_sig!("()V"), &[])?;
    Ok(())
}

impl Drop for Codec {
    fn drop(&mut self) {
        let _ = attached(|env| release(env, self.handle.as_obj()));
    }
}

fn format<'a>(
    env: &mut Env<'a>,
    track: &Track,
    mime: &JObject,
    config: &[u8],
) -> Attempt<JObject<'a>> {
    let (w, h) = (track.width, track.height);
    if !Bounds::SHIPPED_LOOP.contains_frame(w, h) || (w | h) & 1 != 0 || config.len() > MAX_CONFIG {
        return Err(Failed);
    }
    let format = env
        .call_static_method(
            jni_str!("android/media/MediaFormat"),
            jni_str!("createVideoFormat"),
            jni_sig!("(Ljava/lang/String;II)Landroid/media/MediaFormat;"),
            &[
                JValue::Object(mime),
                JValue::Int(w as i32),
                JValue::Int(h as i32),
            ],
        )?
        .l()?;
    let max = track
        .samples
        .iter()
        .map(|sample| sample.len)
        .max()
        .ok_or(Failed)?;
    if max == 0 || max > Bounds::SHIPPED_LOOP.max_bytes {
        return Err(Failed);
    }
    for (name, value) in [("color-format", FLEXIBLE), ("max-input-size", max as i32)] {
        let key = env.new_string(name)?;
        env.call_method(
            &format,
            jni_str!("setInteger"),
            jni_sig!("(Ljava/lang/String;I)V"),
            &[JValue::Object(&key), JValue::Int(value)],
        )?;
    }
    if !config.is_empty() {
        let bytes = env.byte_array_from_slice(config)?;
        let csd = env
            .call_static_method(
                jni_str!("java/nio/ByteBuffer"),
                jni_str!("wrap"),
                jni_sig!("([B)Ljava/nio/ByteBuffer;"),
                &[JValue::Object(&bytes)],
            )?
            .l()?;
        let key = env.new_string("csd-0")?;
        env.call_method(
            &format,
            jni_str!("setByteBuffer"),
            jni_sig!("(Ljava/lang/String;Ljava/nio/ByteBuffer;)V"),
            &[JValue::Object(&key), JValue::Object(&csd)],
        )?;
    }
    Ok(format)
}

fn hardware(env: &mut Env, info: &JObject) -> Attempt<bool> {
    Ok(env
        .call_method(
            info,
            jni_str!("isHardwareAccelerated"),
            jni_sig!("()Z"),
            &[],
        )?
        .z()?
        && !env
            .call_method(info, jni_str!("isSoftwareOnly"), jni_sig!("()Z"), &[])?
            .z()?)
}

fn candidate(env: &mut Env, info: &JObject, mime: &JObject) -> Attempt<bool> {
    if env
        .call_method(info, jni_str!("isEncoder"), jni_sig!("()Z"), &[])?
        .z()?
        || !hardware(env, info)?
    {
        return Ok(false);
    }
    let values = env
        .call_method(
            info,
            jni_str!("getSupportedTypes"),
            jni_sig!("()[Ljava/lang/String;"),
            &[],
        )?
        .l()?;
    let types = env.cast_local::<JObjectArray>(values)?;
    for index in 0..types.len(env)?.min(64) {
        let kind = types.get_element(env, index)?;
        if env
            .call_method(
                mime,
                jni_str!("equalsIgnoreCase"),
                jni_sig!("(Ljava/lang/String;)Z"),
                &[JValue::Object(&kind)],
            )?
            .z()?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn configure(
    env: &mut Env,
    codec: &JObject,
    format: &JObject,
) -> Attempt<Global<JObject<'static>>> {
    // Re-check the actual instance. An alias or a platform substitution
    // must not turn a software decoder into a reported hardware success.
    let actual = env
        .call_method(
            codec,
            jni_str!("getCodecInfo"),
            jni_sig!("()Landroid/media/MediaCodecInfo;"),
            &[],
        )?
        .l()?;
    if !hardware(env, &actual)? {
        return Err(Failed);
    }
    let null = JObject::null();
    env.call_method(
        codec,
        jni_str!("configure"),
        jni_sig!(
            "(Landroid/media/MediaFormat;Landroid/view/Surface;Landroid/media/MediaCrypto;I)V"
        ),
        &[
            JValue::Object(format),
            JValue::Object(&null),
            JValue::Object(&null),
            JValue::Int(0),
        ],
    )?;
    env.call_method(codec, jni_str!("start"), jni_sig!("()V"), &[])?;
    Ok(env.new_global_ref(codec)?)
}

fn open_candidate(
    env: &mut Env,
    info: &JObject,
    mime: &JObject,
    format: &JObject,
) -> Attempt<Option<Global<JObject<'static>>>> {
    if !candidate(env, info, mime)? {
        return Ok(None);
    }
    let name = env
        .call_method(
            info,
            jni_str!("getName"),
            jni_sig!("()Ljava/lang/String;"),
            &[],
        )?
        .l()?;
    let codec = env
        .call_static_method(
            jni_str!("android/media/MediaCodec"),
            jni_str!("createByCodecName"),
            jni_sig!("(Ljava/lang/String;)Landroid/media/MediaCodec;"),
            &[JValue::Object(&name)],
        )?
        .l()?;
    match configure(env, &codec, format) {
        Ok(global) => Ok(Some(global)),
        Err(failure) => {
            if env.exception_check() {
                env.exception_clear();
            }
            release(env, &codec)?;
            Err(failure)
        }
    }
}

impl Codec {
    pub(super) fn open(env: &mut Env, track: &Track, kind: &str, config: &[u8]) -> Attempt<Self> {
        let sdk = env
            .get_static_field(
                jni_str!("android/os/Build$VERSION"),
                jni_str!("SDK_INT"),
                jni_sig!("I"),
            )?
            .i()?;
        if sdk < 29 {
            return Err(Failed);
        }
        let mime = env.new_string(kind)?;
        let format = format(env, track, &mime, config)?;
        let list = env.new_object(
            jni_str!("android/media/MediaCodecList"),
            jni_sig!("(I)V"),
            &[JValue::Int(0)],
        )?;
        let values = env
            .call_method(
                &list,
                jni_str!("getCodecInfos"),
                jni_sig!("()[Landroid/media/MediaCodecInfo;"),
                &[],
            )?
            .l()?;
        let codecs = env.cast_local::<JObjectArray>(values)?;
        let info = env.new_object(
            jni_str!("android/media/MediaCodec$BufferInfo"),
            jni_sig!("()V"),
            &[],
        )?;
        let info = env.new_global_ref(info)?;
        for index in 0..codecs.len(env)?.min(1024) {
            let opened = env.with_local_frame(80, |env| {
                let descriptor = codecs.get_element(env, index)?;
                open_candidate(env, &descriptor, &mime, &format)
            });
            if env.exception_check() {
                env.exception_clear();
            }
            if let Ok(Some(handle)) = opened {
                return Ok(Self {
                    handle,
                    info,
                    width: track.width,
                    height: track.height,
                });
            }
        }
        Err(Failed)
    }

    pub(super) fn feed(
        &mut self,
        env: &mut Env,
        packet: &Packet<'_>,
        empty: bool,
    ) -> Attempt<bool> {
        let codec = self.handle.as_obj();
        let index = env
            .call_method(
                codec,
                jni_str!("dequeueInputBuffer"),
                jni_sig!("(J)I"),
                // Never wait on an input while an output could be ready.
                &[JValue::Long(if empty { POLL_US } else { 0 })],
            )?
            .i()?;
        if index == TRY_AGAIN {
            return Ok(false);
        }
        if index < 0 {
            return Err(Failed);
        }
        let buffer = env
            .call_method(
                codec,
                jni_str!("getInputBuffer"),
                jni_sig!("(I)Ljava/nio/ByteBuffer;"),
                &[JValue::Int(index)],
            )?
            .l()?;
        buffers::write(env, buffer, packet.bytes)?;
        env.call_method(
            codec,
            jni_str!("queueInputBuffer"),
            jni_sig!("(IIIJI)V"),
            &[
                JValue::Int(index),
                JValue::Int(0),
                JValue::Int(packet.bytes.len() as i32),
                JValue::Long(packet.pts),
                JValue::Int(i32::from(packet.sync)),
            ],
        )?;
        Ok(true)
    }

    pub(super) fn receive(
        &mut self,
        env: &mut Env,
        pts: i64,
        output: &mut Output<'_>,
        fed: bool,
    ) -> Attempt<bool> {
        let codec = self.handle.as_obj();
        let info = self.info.as_obj();
        let index = env
            .call_method(
                codec,
                jni_str!("dequeueOutputBuffer"),
                jni_sig!("(Landroid/media/MediaCodec$BufferInfo;J)I"),
                &[
                    JValue::Object(info),
                    JValue::Long(if fed { 0 } else { POLL_US }),
                ],
            )?
            .i()?;
        if index < 0 {
            return match index {
                TRY_AGAIN | BUFFERS_CHANGED => Ok(false),
                FORMAT_CHANGED => {
                    self.validate_output(env)?;
                    Ok(false)
                }
                _ => Err(Failed),
            };
        }
        let result = self.copy(env, index, pts, output);
        if env.exception_check() {
            env.exception_clear();
        }
        // releaseOutputBuffer also invalidates the returned Image and planes.
        // Never hold a JNI address or a platform buffer across a pause.
        env.call_method(
            codec,
            jni_str!("releaseOutputBuffer"),
            jni_sig!("(IZ)V"),
            &[JValue::Int(index), JValue::Bool(false)],
        )?;
        result
    }

    fn validate_output(&self, env: &mut Env) -> Attempt<()> {
        let format = env
            .call_method(
                self.handle.as_obj(),
                jni_str!("getOutputFormat"),
                jni_sig!("()Landroid/media/MediaFormat;"),
                &[],
            )?
            .l()?;
        // These movie tracks are authored in limited range BT.709.
        // Missing optional metadata keeps that authored interpretation.
        for (name, expected) in [("color-standard", 1), ("color-range", 2)] {
            let key = env.new_string(name)?;
            let found = env
                .call_method(
                    &format,
                    jni_str!("getInteger"),
                    jni_sig!("(Ljava/lang/String;I)I"),
                    &[JValue::Object(&key), JValue::Int(expected)],
                )?
                .i()?;
            if found != expected {
                return Err(Failed);
            }
        }
        Ok(())
    }

    fn copy(&self, env: &mut Env, index: i32, pts: i64, output: &mut Output<'_>) -> Attempt<bool> {
        let info = self.info.as_obj();
        let flags = env.get_field(info, jni_str!("flags"), jni_sig!("I"))?.i()?;
        if flags & 4 != 0 {
            return Err(Failed);
        }
        if flags & 2 != 0 {
            return Ok(false);
        }
        let received = env
            .get_field(info, jni_str!("presentationTimeUs"), jni_sig!("J"))?
            .j()?;
        if received != pts {
            return Err(Failed);
        }
        if !matches!(output, Output::Discard) {
            let image = env
                .call_method(
                    self.handle.as_obj(),
                    jni_str!("getOutputImage"),
                    jni_sig!("(I)Landroid/media/Image;"),
                    &[JValue::Int(index)],
                )?
                .l()?;
            buffers::copy(env, &image, self.width, self.height, output)?;
        }
        Ok(true)
    }
}
