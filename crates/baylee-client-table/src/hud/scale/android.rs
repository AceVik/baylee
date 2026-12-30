//! NativeActivity owns the window on the Android UI thread. Only the measured
//! cutout crosses back into Bevy, in physical pixels, after Android relayout.
use super::{SafeEdges, follow_the_window};
use bevy::{
    android::{ANDROID_APP, android_activity::AndroidApp},
    prelude::*,
};
use jni::{
    Env, JavaVM,
    errors::Result,
    jni_sig, jni_str,
    objects::{JObject, JValue},
    refs::Global,
};
use std::sync::mpsc::{self, Receiver, Sender};

mod memory;
mod pads;

pub(crate) fn install(app: &mut App) {
    let (send, receive) = mpsc::channel();
    app.init_resource::<SafeEdges>()
        .insert_non_send(Measurements { send, receive })
        .add_systems(PreUpdate, refresh.before(follow_the_window))
        .add_systems(PreUpdate, memory::watch.before(crate::memory::hear));
    pads::install(app);
}

struct Measurements {
    send: Sender<SafeEdges>,
    receive: Receiver<SafeEdges>,
}

fn refresh(
    windows: Query<&Window>,
    bridge: NonSend<Measurements>,
    mut edges: ResMut<SafeEdges>,
    mut previous: Local<Option<UVec2>>,
    mut settle: Local<u8>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    for measured in bridge.receive.try_iter() {
        edges.set_if_neq(measured);
    }
    if !window.focused {
        *previous = None;
        return;
    }
    let size = window.physical_size();
    let configure = *previous != Some(size);
    if configure {
        *previous = Some(size);
        *settle = 4;
    } else if *settle == 0 {
        return;
    } else {
        *settle -= 1;
        if *settle > 0 {
            return;
        }
    }
    let sender = bridge.send.clone();
    on_ui(move |env, activity| {
        if let Some(value) = apply(env, activity, configure)? {
            let _ = sender.send(value);
        }
        Ok(())
    });
}

/// Keep all window and editor access on the activity's main thread.
pub fn on_ui(action: impl FnOnce(&mut Env<'_>, &JObject<'_>) -> Result<()> + Send + 'static) {
    let Some(app) = ANDROID_APP.get() else { return };
    let activity = app.clone();
    app.run_on_java_main_thread(Box::new(move || {
        let result = JavaVM::singleton().and_then(|vm| {
            vm.attach_current_thread(|env| {
                let raw = activity.activity_as_ptr().cast();
                // SAFETY: AndroidApp owns this global reference and the captured
                // clone outlives the borrow. JNI sees it only on the UI thread.
                let activity = unsafe { env.as_cast_raw::<Global<JObject>>(&raw)? };
                let result = action(env, activity.as_ref());
                if result.is_err() && env.exception_check() {
                    env.exception_clear();
                }
                result
            })
        });
        if result.is_err() {
            warn!("Android window operation failed");
        }
    }));
}

/// Use the system's touch feedback setting. No vibrator permission or override.
pub(crate) fn selection_feedback() {
    on_ui(|env, activity| {
        let (_, decor) = window_and_decor(env, activity)?;
        let key = env
            .get_static_field(
                jni_str!("android/view/HapticFeedbackConstants"),
                jni_str!("VIRTUAL_KEY"),
                jni_sig!("I"),
            )?
            .i()?;
        env.call_method(
            &decor,
            jni_str!("performHapticFeedback"),
            jni_sig!("(I)Z"),
            &[JValue::Int(key)],
        )?;
        Ok(())
    });
}

fn window_and_decor<'a>(
    env: &mut Env<'a>,
    activity: &JObject<'_>,
) -> Result<(JObject<'a>, JObject<'a>)> {
    let window = env
        .call_method(
            activity,
            jni_str!("getWindow"),
            jni_sig!("()Landroid/view/Window;"),
            &[],
        )?
        .l()?;
    let decor = env
        .call_method(
            &window,
            jni_str!("getDecorView"),
            jni_sig!("()Landroid/view/View;"),
            &[],
        )?
        .l()?;
    Ok((window, decor))
}

fn apply(env: &mut Env<'_>, activity: &JObject<'_>, configure: bool) -> Result<Option<SafeEdges>> {
    let sdk = AndroidApp::sdk_version();
    let (window, decor) = window_and_decor(env, activity)?;
    if configure {
        // ADJUST_NOTHING. Bevy pans the focused field using the real IME inset.
        env.call_method(
            &window,
            jni_str!("setSoftInputMode"),
            jni_sig!("(I)V"),
            &[JValue::Int(0x30)],
        )?;
        if sdk >= 28 {
            let attributes = env
                .call_method(
                    &window,
                    jni_str!("getAttributes"),
                    jni_sig!("()Landroid/view/WindowManager$LayoutParams;"),
                    &[],
                )?
                .l()?;
            // ALWAYS on Android 11+, SHORT_EDGES on Android 9 and 10.
            let mode = if sdk >= 30 { 3 } else { 1 };
            env.set_field(
                &attributes,
                jni_str!("layoutInDisplayCutoutMode"),
                jni_sig!("I"),
                JValue::Int(mode),
            )?;
            env.call_method(
                &window,
                jni_str!("setAttributes"),
                jni_sig!("(Landroid/view/WindowManager$LayoutParams;)V"),
                &[JValue::Object(&attributes)],
            )?;
        }
        if sdk >= 30 {
            env.call_method(
                &window,
                jni_str!("setDecorFitsSystemWindows"),
                jni_sig!("(Z)V"),
                &[JValue::Bool(false)],
            )?;
            let controller = env
                .call_method(
                    &window,
                    jni_str!("getInsetsController"),
                    jni_sig!("()Landroid/view/WindowInsetsController;"),
                    &[],
                )?
                .l()?;
            let bars = env
                .call_static_method(
                    jni_str!("android/view/WindowInsets$Type"),
                    jni_str!("systemBars"),
                    jni_sig!("()I"),
                    &[],
                )?
                .i()?;
            // BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE preserves system navigation.
            env.call_method(
                &controller,
                jni_str!("setSystemBarsBehavior"),
                jni_sig!("(I)V"),
                &[JValue::Int(2)],
            )?;
            env.call_method(
                &controller,
                jni_str!("hide"),
                jni_sig!("(I)V"),
                &[JValue::Int(bars)],
            )?;
        } else {
            // IMMERSIVE_STICKY, layout stable, fullscreen and hide navigation.
            env.call_method(
                &decor,
                jni_str!("setSystemUiVisibility"),
                jni_sig!("(I)V"),
                &[JValue::Int(0x1706)],
            )?;
        }
        return Ok(None);
    }
    if sdk < 28 {
        return Ok(Some(SafeEdges::default()));
    }
    let insets = env
        .call_method(
            &decor,
            jni_str!("getRootWindowInsets"),
            jni_sig!("()Landroid/view/WindowInsets;"),
            &[],
        )?
        .l()?;
    if insets.is_null() {
        return Ok(None);
    }
    let cutout = env
        .call_method(
            &insets,
            jni_str!("getDisplayCutout"),
            jni_sig!("()Landroid/view/DisplayCutout;"),
            &[],
        )?
        .l()?;
    if cutout.is_null() {
        return Ok(Some(SafeEdges::default()));
    }
    let mut inset = |name: &jni::strings::JNIStr| -> Result<u32> {
        let value = env.call_method(&cutout, name, jni_sig!("()I"), &[])?.i()?;
        Ok(u32::try_from(value).unwrap_or_default())
    };
    Ok(Some(SafeEdges::from_cutout(
        inset(jni_str!("getSafeInsetLeft"))?,
        inset(jni_str!("getSafeInsetTop"))?,
        inset(jni_str!("getSafeInsetRight"))?,
        inset(jni_str!("getSafeInsetBottom"))?,
    )))
}
