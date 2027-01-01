/// Request on the UI thread after the first press. Later presses only check.
pub(crate) fn microphone(stopped: impl Fn() -> bool) -> Option<()> {
    use jni::{
        jni_sig, jni_str,
        objects::{JString, JValue},
    };
    use std::{
        sync::{
            atomic::{AtomicBool, Ordering},
            mpsc,
        },
        time::Duration,
    };
    static ASKED: AtomicBool = AtomicBool::new(false);
    let ask = !ASKED.swap(true, Ordering::AcqRel);
    for attempt in 0..80 {
        if stopped() {
            return None;
        }
        let (send, receive) = mpsc::sync_channel(1);
        crate::hud::scale::android::on_ui(move |env, activity| {
            let name = env.new_string("android.permission.RECORD_AUDIO")?;
            let granted = env
                .call_method(
                    activity,
                    jni_str!("checkSelfPermission"),
                    jni_sig!("(Ljava/lang/String;)I"),
                    &[JValue::Object(&name)],
                )?
                .i()?
                == 0;
            if !granted && ask && attempt == 0 {
                let list = env.new_object_type_array::<JString>(1, JString::null())?;
                list.set_element(env, 0, name)?;
                env.call_method(
                    activity,
                    jni_str!("requestPermissions"),
                    jni_sig!("([Ljava/lang/String;I)V"),
                    &[JValue::Object(&list), JValue::Int(4216)],
                )?;
            }
            let _ = send.send(granted);
            Ok(())
        });
        if receive.recv_timeout(Duration::from_secs(2)).ok()? {
            return Some(());
        }
        if !ask {
            return None;
        }
        std::thread::sleep(Duration::from_millis(125));
    }
    None
}
