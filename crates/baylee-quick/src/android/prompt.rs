use super::{
    GlobalRef, Int, JClass, JNIEnv, JObject, Object, Outcome, Result, STRONG, Unavailable, keystore,
};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::time::Duration;

enum Reply {
    Success(GlobalRef),
    End(Outcome),
}

// The only prompt is owned by its worker until registration drops. Late
// callbacks cannot answer a new request, even on the same activity.
static CURRENT: Mutex<Option<(GlobalRef, mpsc::Sender<Reply>)>> = Mutex::new(None);

struct Registration;
impl Drop for Registration {
    fn drop(&mut self) {
        if let Ok(mut pending) = CURRENT.lock() {
            *pending = None;
        }
    }
}

fn listener(env: &mut JNIEnv, activity: &GlobalRef) -> Result<GlobalRef> {
    let loader = env
        .call_method(activity, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?
        .l()?;
    let name = env.new_string("app.baylee.client.BayleeBiometric")?;
    let class = env
        .call_method(
            loader,
            "loadClass",
            "(Ljava/lang/String;)Ljava/lang/Class;",
            &[Object(&name)],
        )?
        .l()?;
    let listener = env.new_object(JClass::from(class), "()V", &[])?;

    env.new_global_ref(listener)
}

pub(super) fn ask(
    env: &mut JNIEnv,
    activity: &GlobalRef,
    decrypt: &GlobalRef,
    sealed: &[u8],
    reason: &str,
    stop: &AtomicBool,
) -> Result<Outcome> {
    let callback = listener(env, activity)?;
    let crypto = env.new_object(
        "android/hardware/biometrics/BiometricPrompt$CryptoObject",
        "(Ljavax/crypto/Cipher;)V",
        &[Object(decrypt.as_obj())],
    )?;

    let executor = env
        .call_method(
            activity,
            "getMainExecutor",
            "()Ljava/util/concurrent/Executor;",
            &[],
        )?
        .l()?;
    let builder = env.new_object(
        "android/hardware/biometrics/BiometricPrompt$Builder",
        "(Landroid/content/Context;)V",
        &[Object(activity.as_obj())],
    )?;
    let title = env.new_string(reason)?;
    env.call_method(
        &builder,
        "setTitle",
        "(Ljava/lang/CharSequence;)Landroid/hardware/biometrics/BiometricPrompt$Builder;",
        &[Object(&title)],
    )?;
    env.call_method(
        &builder,
        "setAllowedAuthenticators",
        "(I)Landroid/hardware/biometrics/BiometricPrompt$Builder;",
        &[Int(STRONG)],
    )?;
    let cancel = env
        .get_static_field("android/R$string", "cancel", "I")?
        .i()?;
    let label = env
        .call_method(
            activity,
            "getText",
            "(I)Ljava/lang/CharSequence;",
            &[Int(cancel)],
        )?
        .l()?;
    env.call_method(&builder,"setNegativeButton","(Ljava/lang/CharSequence;Ljava/util/concurrent/Executor;Landroid/content/DialogInterface$OnClickListener;)Landroid/hardware/biometrics/BiometricPrompt$Builder;",
            &[Object(&label),Object(&executor),Object(callback.as_obj())])?;
    let prompt = env
        .call_method(
            builder,
            "build",
            "()Landroid/hardware/biometrics/BiometricPrompt;",
            &[],
        )?
        .l()?;
    let signal = env.new_object("android/os/CancellationSignal", "()V", &[])?;
    let (send, receive) = mpsc::channel();
    {
        let Ok(mut pending) = CURRENT.lock() else {
            return Ok(Outcome::Failed);
        };
        if pending.is_some() {
            return Ok(Outcome::Failed);
        }
        *pending = Some((callback.clone(), send));
    }
    let _registration = Registration;
    if stop.load(Ordering::Acquire) {
        return Ok(Outcome::Cancelled);
    }
    env.call_method(
        prompt,
        "authenticate",
        concat!(
            "(Landroid/hardware/biometrics/BiometricPrompt$CryptoObject;",
            "Landroid/os/CancellationSignal;Ljava/util/concurrent/Executor;",
            "Landroid/hardware/biometrics/BiometricPrompt$AuthenticationCallback;)V"
        ),
        &[
            Object(&crypto),
            Object(&signal),
            Object(&executor),
            Object(callback.as_obj()),
        ],
    )?;

    loop {
        if stop.load(Ordering::Acquire) {
            env.call_method(&signal, "cancel", "()V", &[])?;
            return Ok(Outcome::Cancelled);
        }
        match receive.recv_timeout(Duration::from_millis(50)) {
            Ok(Reply::Success(result)) => return keystore::finish(env, decrypt, sealed, &result),
            Ok(Reply::End(outcome)) => return Ok(outcome),
            Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(Outcome::Failed),
            Err(mpsc::RecvTimeoutError::Timeout) => (),
        }
    }
}

fn deliver(env: &JNIEnv, listener: &JObject, reply: Reply) {
    if let Ok(pending) = CURRENT.lock()
        && let Some((callback, send)) = &*pending
        && env.is_same_object(callback, listener).unwrap_or(false)
    {
        let _ = send.send(reply);
    }
}

// SAFETY: these five unique symbols match the public native descriptors in
// classes.dex. Local references stay in their JNI frame.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_baylee_client_BayleeBiometric_onClick(
    env: JNIEnv,
    listener: JObject,
    _: JObject,
    _: i32,
) {
    deliver(&env, &listener, Reply::End(Outcome::Cancelled));
}

// SAFETY: the result crosses threads only as a VM-owned global reference.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_baylee_client_BayleeBiometric_onAuthenticationSucceeded(
    env: JNIEnv,
    listener: JObject,
    result: JObject,
) {
    let reply = env.new_global_ref(result).map_or_else(
        |_| {
            let _ = env.exception_clear();
            Reply::End(Outcome::Failed)
        },
        Reply::Success,
    );
    deliver(&env, &listener, reply);
}

// SAFETY: the final CharSequence belongs to this frame and is ignored.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_baylee_client_BayleeBiometric_onAuthenticationError(
    env: JNIEnv,
    listener: JObject,
    code: i32,
    _: JObject,
) {
    let outcome = match code {
        5 | 10 | 13 => Outcome::Cancelled,
        7 | 9 => Outcome::LockedOut,
        11 => Outcome::KeyDead,
        1 | 12 | 15 => Outcome::NotAvailable(Unavailable::NoBiometrics),
        _ => Outcome::Failed,
    };
    deliver(&env, &listener, Reply::End(outcome));
}

// SAFETY: no local reference escapes. The OS owns retries and help.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_baylee_client_BayleeBiometric_onAuthenticationFailed(
    _: JNIEnv,
    _: JObject,
) {
}

// SAFETY: matches the (int, CharSequence) virtual method, no references retained.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_baylee_client_BayleeBiometric_onAuthenticationHelp(
    _: JNIEnv,
    _: JObject,
    _: i32,
    _: JObject,
) {
}
