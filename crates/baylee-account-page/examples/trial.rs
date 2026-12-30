//! The page of the browser test (`clerk::tests::browser` in `baylee-account`):
//! it signs in through the account's worker, does what the native test does and
//! hands its server what came of it.
#![allow(missing_docs)] // a test
use baylee_account::{
    clerk::{
        self,
        far::{Knock, Opened},
    },
    terms,
};
use baylee_account_page::{AccountWorker, leave};
use js_sys::{Array, Function, Promise, Uint8Array, WebAssembly};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast as _, prelude::*};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    BroadcastChannel, MessageEvent, RequestInit, Window, Worker, WorkerOptions, WorkerType,
};

#[path = "../../baylee-account/src/clerk/tests/job.rs"]
mod job;

/// Where a visit leaves what the test saw so far for the one after it.
const SAID: &str = "said";

/// One visit of the page. It takes four: nobody is signed in, back from the
/// website, loaded again, and after the sign-out.
#[wasm_bindgen]
pub async fn run() {
    let mut said = json!({"who": [null, null, null, null]});
    match visit(&mut said).await {
        Ok(true) => return,
        Ok(false) => {}
        Err(why) => said["error"] = format!("{why:?}").into(),
    }
    let _ = post("/said", &said.to_string().into()).await;
}

/// Whether the page comes again.
async fn visit(said: &mut Value) -> Result<bool, JsValue> {
    let window = window()?;
    let kept = window.session_storage()?.ok_or("no storage")?;
    if let Some(before) = kept.get_item(SAID)? {
        *said = read(&before);
    }
    let visits = said["visits"].as_u64().unwrap_or(0) + 1;
    said["visits"] = visits.into();
    let account = open(&window)?;
    let who = account.far().knock(Knock::Who).await;
    said["who"][usize::try_from(visits).unwrap_or(0) - 1] = match &who {
        Opened::Nobody => "nobody".into(),
        Opened::Signed(who) => format!("{:?}", who.public_id).into(),
        Opened::Website(_) => "the website".into(),
        Opened::Refused(why) => why.to_string().into(),
        Opened::NotYours => "not yours".into(),
    };
    match visits {
        1 => {
            // The script that ships must start the program, and asks the
            // Central of the page's own address.
            let shipped = AccountWorker::start(&beside_the_page(&window, "start.js")?)?;
            let nobody = shipped.far().knock(Knock::Who).await;
            said["listens"] = matches!(nobody, Opened::Nobody).into();
            let Opened::Website(address) = account.far().knock(Knock::Begin).await else {
                return Err("no sign-in begins".into());
            };
            said["beside"] = opened_beside(&window)?;
            // The website brings the page back. A reload would overtake it.
            kept.set_item(SAID, &said.to_string())?;
            leave::for_the_website(&address)?;
            return Ok(true);
        }
        2 => {
            // The code is out of the address before anything else runs.
            said["address"] = window.location().hash()?.into();
            post("/signed-in", &JsValue::UNDEFINED).await?;
            let (answers, order) = answers(&account).await?;
            said["answers"] = answers.into();
            said["order"] = order;
            let memory: WebAssembly::Memory = wasm_bindgen::memory().dyn_into()?;
            post("/memory", &Uint8Array::new(&memory.buffer()).into()).await?;
            let worker = BroadcastChannel::new("memory")?;
            let shown = Promise::new(&mut |shown, _| worker.set_onmessage(Some(&shown)));
            worker.post_message(&"show".into())?;
            JsFuture::from(shown).await?;
        }
        3 => {
            account.far().sign_out();
            for _ in 0..100 {
                if !account.far().lives() {
                    break;
                }
                let soon = Promise::new(&mut |soon, _| {
                    let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&soon, 50);
                });
                JsFuture::from(soon).await?;
            }
            said["lives"] = account.far().lives().into();
            said["kept"] = read(&first_word("start-store.js?keep").await?);
        }
        _ => {
            said["after"] = read(&first_word("start-store.js").await?);
            return Ok(false);
        }
    }
    kept.set_item(SAID, &said.to_string())?;
    window.location().reload()?;
    Ok(true)
}

/// What the browser is told of a link the game opens.
fn opened_beside(window: &Window) -> Result<Value, JsValue> {
    let told = Rc::new(RefCell::new(Value::Null));
    let open = Closure::<dyn FnMut(JsValue, JsValue, JsValue)>::new({
        let told = Rc::clone(&told);
        move |address: JsValue, place: JsValue, how: JsValue| {
            *told.borrow_mut() = json!([address, place, how].map(|word| word.as_string()));
        }
    });
    js_sys::Reflect::set(window, &"open".into(), open.as_ref())?;
    leave::beside("https://example.org/")?;
    Ok(told.take())
}

/// A worker's script, told the same Central as the page (`local.rs` of the
/// worker): a build for the test starts with no other.
fn beside_the_page(window: &Window, script: &str) -> Result<String, JsValue> {
    Ok(format!("{script}{}", window.location().search()?))
}

/// Starts the account's worker as `web/boot.js` of the client does: the
/// address's fragment goes to it, and is gone from the address.
fn open(window: &Window) -> Result<AccountWorker, JsValue> {
    let place = window.location();
    let fragment = place.hash()?;
    let bare = format!("{}{}", place.pathname()?, place.search()?);
    window
        .history()?
        .replace_state_with_url(&JsValue::NULL, "", Some(&bare))?;
    let options = WorkerOptions::new();
    options.set_type(WorkerType::Module);
    let script = beside_the_page(window, "start-trial.js")?;
    let worker = Worker::new_with_options(&script, &options)?;
    worker.post_message(&fragment.into())?;
    Ok(AccountWorker::adopt(worker, &Array::new()))
}

/// The job's answers, and what the job behind it saw of them: it was submitted
/// at once and must have waited for the first one's end.
async fn answers(account: &AccountWorker) -> Result<(Vec<String>, Value), JsValue> {
    let answers = Rc::new(RefCell::new(Vec::new()));
    let mut submitted = true;
    let finished = Promise::new(&mut |finish: Function, _| {
        let into = Rc::clone(&answers);
        submitted &= account.submit(Box::new(move |clerk| {
            Box::pin(async move {
                let mut own = Vec::new();
                job::job(clerk, &mut own).await;
                *into.borrow_mut() = own;
            })
        }));
        let seen = Rc::clone(&answers);
        submitted &= account.submit(Box::new(move |clerk| {
            Box::pin(async move {
                let before = seen.borrow().len();
                let answered = clerk.check_active().await.is_ok();
                let order = json!([before, answered]).to_string();
                let _ = finish.call1(&JsValue::NULL, &order.into());
            })
        }));
    });
    if !submitted {
        return Err("a job was not taken".into());
    }
    let order = JsFuture::from(finished).await?.as_string();
    Ok((answers.take(), read(&order.unwrap_or_default())))
}

/// Starts a worker, waits for the first thing it says and ends it.
async fn first_word(script: &str) -> Result<String, JsValue> {
    let options = WorkerOptions::new();
    options.set_type(WorkerType::Module);
    let worker = Worker::new_with_options(script, &options)?;
    let word = Promise::new(&mut |word, failed| {
        worker.set_onmessage(Some(&word));
        worker.set_onerror(Some(&failed));
    });
    let word = JsFuture::from(word).await;
    worker.terminate();
    let word: MessageEvent = word?.dyn_into()?;
    Ok(word.data().as_string().unwrap_or_default())
}

async fn post(path: &str, body: &JsValue) -> Result<(), JsValue> {
    let request = RequestInit::new();
    request.set_method("POST");
    request.set_body(body);
    JsFuture::from(window()?.fetch_with_str_and_init(path, &request)).await?;
    Ok(())
}

fn window() -> Result<Window, JsValue> {
    web_sys::window().ok_or_else(|| "no window".into())
}

/// What is no JSON is a complaint, and stands in the answer as it is.
fn read(json: &str) -> Value {
    serde_json::from_str(json).unwrap_or_else(|_| json.into())
}
