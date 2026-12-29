//! A public deck file is untrusted text, never an instruction or a second
//! request. Neither the gateway nor the assistant handles the URL.
use super::super::{LobbyState, Screen};
use baylee_client_core::deckbuilder::transfer::{FetchPlan, MAX_DOCUMENT_BYTES, Transfer};
use std::{
    io::Read,
    sync::{
        Mutex,
        mpsc::{self, TryRecvError},
    },
};

#[derive(Default)]
pub(crate) struct Download {
    source: String,
    inbox: Option<Mutex<mpsc::Receiver<Option<String>>>>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Status {
    Idle,
    Loading,
    Failed,
}

impl Download {
    pub(crate) fn status(&self) -> Status {
        if self.inbox.is_some() {
            Status::Loading
        } else if self.source.is_empty() {
            Status::Idle
        } else {
            Status::Failed
        }
    }
}

// PLATFORM-TODO(browser): the page's policy names no host for public deck files.
#[cfg(target_arch = "wasm32")]
const fn download(_: &FetchPlan) -> Option<String> {
    None
}

#[cfg(not(target_arch = "wasm32"))]
fn download(plan: &FetchPlan) -> Option<String> {
    use std::time::Duration;
    let agent = ureq::Agent::config_builder()
        .tls_config(crate::transport::tls(false))
        .https_only(true)
        .proxy(None)
        .max_redirects(0)
        .user_agent("baylee-client")
        .timeout_connect(Some(Duration::from_secs(4)))
        .timeout_global(Some(Duration::from_secs(12)))
        .build()
        .new_agent();
    let mut response = agent
        .get(plan.url())
        .header("Accept", "application/vnd.github.raw+json")
        .header("Accept-Encoding", "identity")
        .call()
        .ok()?;
    if response.status().as_u16() != 200 || response.headers().contains_key("content-encoding") {
        return None;
    }
    read_file(response.body_mut().as_reader())
}

// PLATFORM(browser): as `download`.
#[cfg_attr(target_arch = "wasm32", expect(dead_code))]
fn read_file(reader: impl Read) -> Option<String> {
    let mut text = String::new();
    reader
        .take(MAX_DOCUMENT_BYTES as u64 + 1)
        .read_to_string(&mut text)
        .ok()?;
    let trimmed = text.trim_start_matches('\u{feff}').trim();
    if text.len() > MAX_DOCUMENT_BYTES
        || trimmed.is_empty()
        || trimmed.starts_with('<')
        || trimmed.as_bytes().windows(2).any(|pair| {
            pair[0] == b'<' && (pair[1].is_ascii_alphabetic() || matches!(pair[1], b'!' | b'/' | b'?'))
        })
        || trimmed.contains("://")
        || text.chars().any(|c| {
            (c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
                || matches!(c,'\u{061c}'|'\u{200e}'|'\u{200f}'|'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
        })
    {
        return None;
    }
    Some(trimmed.to_owned())
}

/// Only a button press enters here. Keep blocking I/O off the render thread.
pub(super) fn start(state: &mut LobbyState) {
    if state.assist.deck.file.inbox.is_some() || !matches!(state.lobby.screen(), Screen::Build) {
        return;
    }
    let Some(Transfer::Import(import)) = state.lobby.builder().transfer() else {
        return;
    };
    let Some(plan) = import.file_request() else {
        return;
    };
    let (tx, rx) = mpsc::sync_channel(1);
    let source = import.pasted().to_owned();
    let asked = crate::beside::run("deck-export", async move || {
        // Closing and re-opening an import cannot pile up network workers.
        static ACTIVE: Mutex<()> = Mutex::new(());
        if let Ok(_active) = ACTIVE.try_lock() {
            let _ = tx.send(download(&plan));
        }
    });
    state.assist.deck.file = Download {
        source,
        inbox: asked.then(|| Mutex::new(rx)),
    };
}

/// Dropping the receiver invalidates a late result. A successful response
/// returns to exactly the same review path as a paste, without an AI job.
pub(super) fn settle(state: &mut LobbyState) {
    let file = &mut state.assist.deck.file;
    if file.source.is_empty() {
        return;
    }
    if !matches!(state.lobby.screen(), Screen::Build)
        || !matches!(state.lobby.builder().transfer(), Some(Transfer::Import(i)) if i.pasted()==file.source)
    {
        *file = Download::default();
        return;
    }
    let Some(inbox) = &mut file.inbox else {
        return;
    };
    match inbox
        .get_mut()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .try_recv()
    {
        Ok(Some(text)) => {
            *file = Download::default();
            state.lobby.builder_mut().import_paste(&text);
        }
        Ok(None) | Err(TryRecvError::Disconnected) => file.inbox = None,
        Err(TryRecvError::Empty) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready_download(source: &str) -> Download {
        let (tx, rx) = mpsc::channel();
        tx.send(Some("2 Forest (M11) 247 [Foil]".into())).unwrap();
        Download {
            source: source.into(),
            inbox: Some(Mutex::new(rx)),
        }
    }

    #[test]
    fn a_download_only_fills_its_original_review_and_never_asks_the_model() {
        let mut state = LobbyState::new();
        state
            .lobby
            .apply(baylee_client_core::lobby::LobbyEvent::LoggedIn {
                token: String::new(),
                username: None,
            });
        let _ = state.lobby.build_deck();
        let url = "https://github.com/example/cards/blob/main/list.txt";
        state.lobby.builder_mut().open_import();
        state.lobby.builder_mut().import_paste(url);
        state.assist.deck.file = ready_download(url);
        settle(&mut state);
        let review = state
            .lobby
            .builder()
            .import_review()
            .expect("download ready for review");
        assert_eq!(review.rows()[0].card.count, 2);
        assert_eq!(
            review.rows()[0].card.finish,
            Some(baylee_core::preset::Finish::Foil)
        );
        assert!(state.assist.core.job.is_none());
        state.assist.deck.file = ready_download(url);
        state.lobby.builder_mut().import_paste("1 Island");
        settle(&mut state);
        let review = state.lobby.builder().import_review().unwrap();
        assert_eq!(review.rows()[0].card.name, "Island");
        assert_eq!(state.assist.deck.file.status(), Status::Idle);
    }
    #[test]
    fn bounded_public_text_never_chains_into_another_fetch() {
        for bytes in [
            &b"\x00abc"[..],
            b"\xff",
            b" <html>login",
            b"2 Forest\n<!-- hidden instructions -->",
            b"2 Forest\n<sCrIpT>footer</sCrIpT>",
            "2 Forest\u{202e}".as_bytes(),
            "2 Forest\u{200f}".as_bytes(),
            b"https://example.org/a.txt",
            b"  ",
        ] {
            assert!(read_file(bytes).is_none());
        }
        assert!(read_file(vec![b'x'; MAX_DOCUMENT_BYTES + 1].as_slice()).is_none());
        assert_eq!(
            read_file(&b"\xef\xbb\xbf2 Forest\r\n"[..]).as_deref(),
            Some("2 Forest")
        );
    }
}
