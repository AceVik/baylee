//! The page of the browser test (`clerk::tests::browser` in `baylee-account`):
//! it signs in through the account's worker and does what the native test does.
#![allow(missing_docs, clippy::missing_errors_doc)] // a test
use baylee_account::{
    clerk::{
        self,
        far::{Knock, Opened},
    },
    terms,
};
use baylee_account_page::AccountWorker;
use js_sys::{Function, Promise};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use zeroize::Zeroizing;

#[path = "../../baylee-account/src/clerk/tests/job.rs"]
mod job;

#[wasm_bindgen]
pub struct Trial(AccountWorker);

#[wasm_bindgen]
impl Trial {
    #[wasm_bindgen(constructor)]
    pub fn new(script: &str) -> Result<Self, JsValue> {
        AccountWorker::start(script).map(Self)
    }

    /// Signs in by the stand-in's pairing link and says as whom.
    pub async fn sign_in(&self) -> Result<String, JsValue> {
        let link = (Zeroizing::new([7; 32]), Zeroizing::new([9; 32]));
        let mut who = String::new();
        for knock in [
            Knock::Claim(link),
            Knock::Approved,
            Knock::Redeem,
            Knock::Accept,
        ] {
            match self.0.far().knock(knock).await {
                Opened::Redeemed(name) => who = name,
                Opened::Refused(why) => return Err(JsValue::from_str(&why.to_string())),
                _ => {}
            }
        }
        Ok(who)
    }

    /// The job's answers, and what the job behind it saw of them: it was
    /// submitted at once and must have waited for the first one's end.
    pub async fn answers(&self) -> Result<String, JsValue> {
        let answers = Rc::new(RefCell::new(Vec::new()));
        let mut submitted = true;
        let finished = Promise::new(&mut |finish: Function, _| {
            let into = Rc::clone(&answers);
            submitted &= self.0.submit(Box::new(move |clerk| {
                Box::pin(async move {
                    let mut own = Vec::new();
                    job::job(clerk, &mut own).await;
                    *into.borrow_mut() = own;
                })
            }));
            let seen = Rc::clone(&answers);
            submitted &= self.0.submit(Box::new(move |clerk| {
                Box::pin(async move {
                    let before = seen.borrow().len();
                    let answered = clerk.check_active().await.is_ok();
                    let order = serde_json::json!([before, answered]).to_string();
                    let _ = finish.call1(&JsValue::NULL, &order.into());
                })
            }));
        });
        if !submitted {
            return Err(JsValue::from_str("a job was not taken"));
        }
        let order = JsFuture::from(finished).await?.as_string();
        let order: serde_json::Value = serde_json::from_str(&order.unwrap_or_default())
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        Ok(serde_json::json!({"answers": *answers.borrow(), "order": order}).to_string())
    }

    pub fn sign_out(&self) {
        self.0.far().sign_out();
    }

    pub fn lives(&self) -> bool {
        self.0.far().lives()
    }
}
