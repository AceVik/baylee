//! Since Android 14 the system warns only an app that is off the screen. One
//! that is being played has to ask, so this asks every ten seconds.

use crate::hud::scale::android::on_ui;
use bevy::prelude::*;
use jni::{
    Env,
    errors::Result,
    jni_sig, jni_str,
    objects::{JObject, JValue},
};
use std::time::Duration;

/// How often the system is asked.
const EVERY: Duration = Duration::from_secs(10);

/// Asks whether memory is short, and warns for as long as it is.
pub(super) fn watch(time: Res<Time<Real>>, mut next: Local<Duration>) {
    let now = time.elapsed();
    if now < *next {
        return;
    }
    *next = now + EVERY;
    on_ui(|env, activity| {
        if short(env, activity)? {
            super::warned();
        }
        Ok(())
    });
}

/// `ActivityManager.MemoryInfo.lowMemory`: the system is about to end apps.
fn short(env: &mut Env<'_>, activity: &JObject<'_>) -> Result<bool> {
    let name = env.new_string("activity")?;
    let manager = env
        .call_method(
            activity,
            jni_str!("getSystemService"),
            jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
            &[JValue::Object(&name)],
        )?
        .l()?;
    let memory = env.new_object(
        jni_str!("android/app/ActivityManager$MemoryInfo"),
        jni_sig!("()V"),
        &[],
    )?;
    env.call_method(
        &manager,
        jni_str!("getMemoryInfo"),
        jni_sig!("(Landroid/app/ActivityManager$MemoryInfo;)V"),
        &[JValue::Object(&memory)],
    )?;
    env.get_field(&memory, jni_str!("lowMemory"), jni_sig!("Z"))?
        .z()
}
