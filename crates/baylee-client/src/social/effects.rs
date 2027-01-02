//! Carry out the social machine's effects through the host services.

#[allow(clippy::wildcard_imports)] // the host's own vocabulary
use super::*;

impl SocialHost {
    /// Carries out the machine's effects.
    pub(crate) fn carry_out(&mut self, effects: Vec<Effect>) {
        let snapshot = self.vault.snapshot_owner();
        let _batch = snapshot.as_ref().and_then(|sync| sync.begin_batch());
        for effect in effects {
            self.carry_out_one(effect);
        }
    }

    fn carry_out_one(&mut self, effect: Effect) {
        let Some(session) = self.session.clone() else {
            return;
        };
        match effect {
            Effect::Http {
                tag,
                method,
                path,
                body,
            } => self.request_http(&session, tag, method, &path, body.as_ref()),
            Effect::Up(up) => self.send_up(up),
            // Only Baylee Central keeps a choice: a gateway account's is the
            // status its gateway is told.
            Effect::Choose { choice, was } => {
                central::choose(self, choice, was);
            }

            Effect::Dial => {
                if let Some(bridge) = self.central.as_mut() {
                    bridge.resume();
                    if bridge.game_registered() {
                        self.socket.want();
                    }
                    return;
                }
                self.socket.want();
            }
            Effect::Hang => {
                if let Some(bridge) = self.central.as_mut() {
                    bridge.pause();
                }
                self.socket.hang();
            }
            Effect::StoreSecrets(value) => {
                if let (Some(store), Some(machine)) = (self.store.as_ref(), self.machine.as_ref())
                    && let Err(why) = store.store(&machine.secret_slot(), value.expose())
                {
                    warn!("the chat's keys could not be kept: {why}");
                }
            }
            Effect::ForgetSecrets => {
                if let (Some(store), Some(machine)) = (self.store.take(), self.machine.as_ref()) {
                    let slot = machine.secret_slot();
                    crate::beside::run("chat-forget", async move || {
                        let _ = store.forget(&slot);
                    });
                }
            }
            Effect::SaveState(bytes) => {
                if self.vault.is_central() {
                    // Central's shutdown drain must see the latest conversation map even
                    // when macOS quits by dropping the World without an AppExit message.
                    if let Some(disk) = self.disk.as_mut() {
                        if disk.write(social::disk::STATE_FILE, &bytes).is_err() {
                            self.vault.error = Some(vault_access::Error::Io);
                        }
                        self.save = None;
                    }
                    return;
                }
                self.save = Some((SAVE_DEBOUNCE, bytes));
            }
            effect @ (Effect::SaveTables(_)
            | Effect::SaveUnopened(_)
            | Effect::AppendHistory { .. }
            | Effect::RewriteHistory { .. }
            | Effect::DeleteAllLocal) => {
                if matches!(effect, Effect::DeleteAllLocal) {
                    self.save = None;
                    self.files.leave();
                }
                if let Some(disk) = self.disk.as_mut()
                    && let Some(Err(why)) = social::disk::apply(&effect, &mut **disk)
                {
                    warn!("the chat's history could not be written: {why}");
                }
            }
            Effect::Toast(toast) => {
                self.toasts.push_back(toast);
                while self.toasts.len() > 6 {
                    self.toasts.pop_front();
                }
            }
            Effect::Sound(cue) => self.sounds.push(cue),
            Effect::OpenConversation(conv) => self.asks.push(UiAsk::Open(conv)),
            Effect::JoinTable { game, door } => self.asks.push(UiAsk::Join { game, door }),
            Effect::JoinDraft { draft, door } => {
                self.asks.push(UiAsk::JoinDraft { draft, door });
            }
            Effect::WatchTable { game } => self.asks.push(UiAsk::Watch { game }),
            Effect::FollowFriend { tag } => self.asks.push(UiAsk::Follow { tag }),
            Effect::OpenDrawer => self.asks.push(UiAsk::Drawer),
            Effect::Copy(text) => self.copy = Some(text),
        }
    }

    fn request_http(
        &mut self,
        session: &Session,
        tag: social::HttpTag,
        method: social::Method,
        path: &str,
        body: Option<&serde_json::Value>,
    ) {
        if central::request(self, &tag, method, path, body) {
            return;
        }
        if session.token.is_empty() {
            return;
        }
        transport::request(
            &self.mailbox,
            &session.gateway,
            &session.token,
            tag,
            method,
            path,
            body,
        );
    }

    fn send_up(&mut self, up: baylee_protocol::social::Up) {
        if central::up(self, &up) {
            return;
        }
        if let baylee_protocol::social::Up::Ack { upto } = &up
            && self.vault.defer_ack(*upto)
        {
            return;
        }
        if let Ok(text) = serde_json::to_string(&up)
            && !self.socket.send(text)
            && let Some(machine) = self.machine.as_mut()
        {
            // No socket: the machine keeps the send pending and
            // goes again once the link is back.
            if self.central.is_some() {
                return;
            }
            let _ = machine.on_link(SocialLink::Down, now_ms());
        }
    }
}
