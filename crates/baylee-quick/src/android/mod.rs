//! The activity's loader knows the packaged class. A worker waits for the
//! callback and finishes the cipher. No JNI call runs on the render thread.
mod keystore;
mod prompt;

use crate::{
    Blob, Error as SealError, Outcome, Request, Sealer, Secret, Store, Unavailable, Window,
};
use jni::{
    JNIEnv, JavaVM,
    errors::{Error, Result},
    objects::{
        GlobalRef, JClass, JObject, JString,
        JValueGen::{Bool, Int, Object},
    },
};
use std::sync::Arc;

const STRONG: i32 = 15; // BiometricManager.Authenticators.BIOMETRIC_STRONG
const SIZE: usize = 16 + 256;

/// One activity lifetime. Recreate this adapter when Android replaces the activity.
#[derive(Clone)]
pub struct Native {
    vm: Arc<JavaVM>,
    activity: GlobalRef,
}

fn name(id: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut alias = String::from("app.baylee.quick.");
    for byte in id {
        let _ = write!(alias, "{byte:02x}");
    }
    alias
}

impl Native {
    /// Keep a reference to the current NativeActivity. Call during android_main.
    ///
    /// # Errors
    /// The VM could not attach the worker or retain the activity.
    pub fn current() -> std::result::Result<Self, SealError> {
        let context = ndk_context::android_context();
        let raw: jni::sys::jobject = context.context().cast();
        // SAFETY: android-activity keeps this VM alive for the process and
        // this global reference for android_main. JObject is transparent over
        // jobject. Borrow the handle only until new_global_ref has retained it.
        // JObject::from_raw would require an owned local reference.
        let (vm, activity) = unsafe {
            (
                JavaVM::from_raw(context.vm().cast()),
                &*std::ptr::from_ref(&raw).cast::<JObject<'_>>(),
            )
        };
        let vm = vm.map_err(|_| SealError::Failed)?;
        let env = vm.attach_current_thread().map_err(|_| SealError::Failed)?;
        Self::new(&env, activity)
    }

    /// Borrow the current activity from its JNI frame and hold a global reference.
    ///
    /// # Errors
    /// The VM could not retain the activity.
    pub fn new(env: &JNIEnv, activity: &JObject) -> std::result::Result<Self, SealError> {
        Ok(Self {
            vm: Arc::new(env.get_java_vm().map_err(|_| SealError::Failed)?),
            activity: env
                .new_global_ref(activity)
                .map_err(|_| SealError::Failed)?,
        })
    }

    fn call<T>(
        &self,
        work: impl FnOnce(&mut JNIEnv) -> Result<T>,
    ) -> std::result::Result<T, Outcome> {
        let mut env = self
            .vm
            .attach_current_thread()
            .map_err(|_| Outcome::Failed)?;
        env.with_local_frame(96, work).map_err(|_: Error| {
            let exception = env.exception_occurred();
            let _ = env.exception_clear();
            let dead = exception.is_ok_and(|ex| {
                !ex.is_null()
                    && env
                        .is_instance_of(
                            ex,
                            "android/security/keystore/KeyPermanentlyInvalidatedException",
                        )
                        .unwrap_or(false)
            });
            let _ = env.exception_clear();
            if dead {
                Outcome::KeyDead
            } else {
                Outcome::Failed
            }
        })
    }

    /// The OS excludes this private directory from backup and device transfer.
    ///
    /// # Errors
    /// No writable private directory or another process holds the lock.
    pub fn store(&self, _: &std::path::Path) -> std::result::Result<Store, SealError> {
        let path: String = self
            .call(|env| {
                let file = env
                    .call_method(
                        &self.activity,
                        "getNoBackupFilesDir",
                        "()Ljava/io/File;",
                        &[],
                    )?
                    .l()?;
                let path = JString::from(
                    env.call_method(file, "getAbsolutePath", "()Ljava/lang/String;", &[])?
                        .l()?,
                );
                Ok(env.get_string(&path)?.into())
            })
            .map_err(|_| SealError::Io)?;
        Store::at(std::path::Path::new(&path))
    }

    fn status(&self, env: &mut JNIEnv) -> Result<Option<Unavailable>> {
        if env
            .get_static_field("android/os/Build$VERSION", "SDK_INT", "I")?
            .i()?
            < 30
        {
            return Ok(Some(Unavailable::AndroidTooOld));
        }
        let service = env.new_string("biometric")?;
        let manager = env
            .call_method(
                &self.activity,
                "getSystemService",
                "(Ljava/lang/String;)Ljava/lang/Object;",
                &[Object(&service)],
            )?
            .l()?;
        let status = env
            .call_method(manager, "canAuthenticate", "(I)I", &[Int(STRONG)])?
            .i()?;
        Ok(match status {
            0 => None,
            7 | 9 => Some(Unavailable::LockedOut),
            11 => Some(Unavailable::NotEnrolled),
            _ => Some(Unavailable::NoBiometrics),
        })
    }
}

impl Sealer for Native {
    fn device_name(&self) -> Option<String> {
        self.call(|env| {
            let resolver = env
                .call_method(
                    &self.activity,
                    "getContentResolver",
                    "()Landroid/content/ContentResolver;",
                    &[],
                )?
                .l()?;
            let key = env.new_string("device_name")?;
            let name = env
                .call_static_method(
                    "android/provider/Settings$Global",
                    "getString",
                    "(Landroid/content/ContentResolver;Ljava/lang/String;)Ljava/lang/String;",
                    &[Object(&resolver), Object(&key)],
                )?
                .l()?;
            if name.is_null() {
                return Ok(None);
            }
            let name = JString::from(name);
            let text: String = env.get_string(&name)?.into();
            Ok(Some(text))
        })
        .ok()
        .flatten()
    }

    fn available(&self) -> std::result::Result<(), Unavailable> {
        match self.call(|env| self.status(env)) {
            Ok(None) => Ok(()),
            Ok(Some(why)) => Err(why),
            Err(_) => Err(Unavailable::NoBiometrics),
        }
    }

    fn seal(&self, secret: &[u8; 32]) -> std::result::Result<Blob, SealError> {
        self.available().map_err(SealError::NotAvailable)?;
        let mut id = [0; 16];
        getrandom::fill(&mut id).map_err(|_| SealError::Failed)?;
        let alias = name(&id);
        match self.call(|env| keystore::seal(env, &self.activity, &alias, secret)) {
            Ok(ciphertext) if ciphertext.len() == 256 => {
                Ok(Blob([id.as_slice(), &ciphertext].concat()))
            }
            _ => {
                let _ = self.call(|env| keystore::delete(env, &alias));
                Err(SealError::Failed)
            }
        }
    }

    fn unseal(&self, blob: &Blob, _: Window, reason: &str) -> Request {
        if blob.0.len() != SIZE || !(1..=256).contains(&reason.len()) || reason.contains('\0') {
            return Request::ready(Outcome::Failed);
        }
        let this = self.clone();
        let blob = blob.0.clone();
        let reason = reason.to_owned();
        Request::start(move |stop| {
            this.call(|env| {
                if let Some(why) = this.status(env)? {
                    return Ok(match why {
                        Unavailable::LockedOut => Outcome::LockedOut,
                        Unavailable::NotEnrolled => Outcome::KeyDead,
                        _ => Outcome::NotAvailable(why),
                    });
                }
                let Some(decrypt) = keystore::prepare(env, &name(&blob[..16]))? else {
                    return Ok(Outcome::KeyDead);
                };
                prompt::ask(env, &this.activity, &decrypt, &blob[16..], &reason, stop)
            })
            .unwrap_or_else(|reply| reply)
        })
    }

    fn forget(&self, blob: &Blob) -> std::result::Result<(), SealError> {
        if blob.0.len() != SIZE {
            return Err(SealError::Invalid);
        }
        match self.call(|env| keystore::delete(env, &name(&blob.0[..16]))) {
            Ok(false) => Ok(()),
            _ => Err(SealError::Failed),
        }
    }
}
