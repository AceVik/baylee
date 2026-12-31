//! Asking for contacts' keys, and what the answer changes (§10.2).

#[allow(clippy::wildcard_imports)] // the machine's own vocabulary
use super::*;

impl Social {
    // ---- keys ----

    pub(super) fn request_keys(&mut self, tags: &[String], out: &mut Vec<Effect>) {
        let wanted: Vec<String> = tags
            .iter()
            .filter(|t| baylee_protocol::social::valid_tag(t) && !self.is_fetching(t))
            .cloned()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        for chunk in wanted.chunks(MAX_KEY_TAGS) {
            for tag in chunk {
                self.fetching.insert(tag.clone(), self.last_now);
            }
            self.step(Step::KeysAsked {
                game: self.game_keys_active,
                people: chunk.len(),
            });
            out.push(http(
                if self.game_keys_active {
                    HttpTag::GameKeys(chunk.to_vec())
                } else {
                    HttpTag::Keys(chunk.to_vec())
                },
                Method::Get,
                format!("/social/keys?tag={}", chunk.join(",")),
                None,
            ));
        }
    }

    /// Whether `tag`'s keys are on their way. A request nobody answered in a
    /// minute is not waited for: it went with its connection.
    pub(super) fn is_fetching(&self, tag: &str) -> bool {
        self.fetching
            .get(tag)
            .is_some_and(|since| self.last_now.saturating_sub(*since) < BACKOFF_MS)
    }

    pub(super) fn keys_diff(&mut self, diff: &KeyDiff, now_ms: u64, out: &mut Vec<Effect>) {
        if diff.tag == self.me.tag {
            let ids: Vec<String> = self
                .state
                .keys
                .get(&diff.tag)
                .map_or_default(|k| k.devices.iter().map(|d| d.id.clone()).collect());
            let known = std::mem::replace(&mut self.state.own_devices, ids);
            // A device the account didn't have when this one last looked
            // (and that isn't this one): the new-device notice (§4.5).
            if !known.is_empty() {
                for device in &diff.added {
                    if device.id != self.device.device_id() && !known.contains(&device.id) {
                        out.push(Effect::Toast(ChatToast {
                            phrase: ChatPhrase::OwnDeviceAdded,
                            args: vec![device.label.clone(), day_month(device.added_at)],
                            about: About::Devices,
                            actions: Vec::new(),
                            until_answered: true,
                            line: None,
                        }));
                    }
                }
            }
            self.prune_own_game_devices(out);
            self.dirty = true;
            return;
        }
        if !diff.changed() {
            return;
        }
        // One quiet line, and one that asks to compare again when the player
        // had verified them by hand.
        let phrase = if diff.was_verified {
            ChatPhrase::VerifyAgain
        } else if diff.added.is_empty() {
            ChatPhrase::DeviceRemoved
        } else {
            ChatPhrase::NewKey
        };
        let person = self.person_of(&diff.tag);
        let name = self.shown_name(&person);
        let convs: Vec<ConvId> = self
            .convs
            .iter()
            .filter(|c| {
                !self.account_transport || super::scope::game(&c.id) == self.game_keys_active
            })
            .filter(|c| {
                c.id.partner(&self.me.tag) == Some(diff.tag.as_str()) || c.has_member(&diff.tag)
            })
            .map(|c| c.id.clone())
            .collect();
        for conv in convs {
            self.notice(&conv, phrase, vec![name.clone()], now_ms);
        }
    }

    /// Whether this account's own devices at the game gateway are this
    /// machine's to tidy: a Central account, the game gateway's directory.
    pub(super) fn prunes_own_devices(&self) -> bool {
        self.account_transport && self.game_keys_active && self.trusted_own_devices.is_some()
    }

    /// Asks the game gateway to remove each own device it lists that is not
    /// this identity. A Central account has one identity at a gateway, the
    /// one every installation derives (`docs/accounts/central-chat-sync.md`
    /// §"Key ownership and local migration"); any other was left by an
    /// installation from before Baylee Central (or put there by the
    /// gateway). Until it goes, the whitelist holds every table send, and
    /// five of them leave no room for this identity at all.
    pub(super) fn prune_own_game_devices(&mut self, out: &mut Vec<Effect>) {
        if !self.prunes_own_devices() {
            return;
        }
        let listed = self.state.keys.get(&self.me.tag).map_or_default(|keys| {
            let ids = keys.devices.iter().map(|device| device.id.clone());
            ids.collect()
        });
        self.prune_game_devices(listed, out);
    }

    /// Asks the game gateway for the ids of this account's devices there. Its
    /// key directory is not enough: a device from before Baylee Central was
    /// registered under the tag the account had then, so its statement no
    /// longer holds and the key cache leaves it out.
    pub(super) fn list_own_game_devices(&self, out: &mut Vec<Effect>) {
        if self.account_transport && self.trusted_own_devices.is_some() {
            out.push(http(
                HttpTag::GameDevices,
                Method::Get,
                "/social/devices".into(),
                None,
            ));
        }
    }

    /// Asks for each of `listed`, this account's devices at the game gateway,
    /// to go unless it is this identity.
    pub(super) fn prune_game_devices(&mut self, listed: Vec<String>, out: &mut Vec<Effect>) {
        for id in listed {
            if id == self.device.device_id() || self.this_run.pruned.contains(&id) {
                continue;
            }
            if self.this_run.pruned.len() >= MAX_PRUNED {
                break;
            }
            self.this_run.pruned.insert(id.clone());
            self.this_run.pruning.insert(id.clone());
            let path = format!("/social/devices/{}", super::segment(&id));
            out.push(http(HttpTag::PruneDevice(id), Method::Delete, path, None));
        }
    }

    /// Whether `tag`'s keys are cached and not known to be out of date.
    pub(super) fn keys_fresh(&self, tag: &str) -> bool {
        self.state.keys.has(tag) && !self.stale.contains(tag)
    }

    /// Whether a line may be sealed for `tag`'s devices as they are known.
    pub(super) fn keys_confirmed(&self, tag: &str) -> bool {
        let Some(contact) = self.state.keys.get(tag) else {
            return false;
        };
        self.confirmed_keyset(tag, contact)
    }

    pub(super) fn confirmed_keyset(&self, tag: &str, contact: &ContactKeys) -> bool {
        if tag == self.me.tag
            && let Some(trusted) = &self.trusted_own_devices
        {
            let current = (self.device.ik(), self.device.dk());
            return trusted.contains(&current)
                && contact
                    .devices
                    .iter()
                    .any(|device| (device.ik, device.dk) == current)
                && contact
                    .devices
                    .iter()
                    .all(|device| trusted.contains(&(device.ik, device.dk)));
        }
        !contact.devices.is_empty() && !contact.requires_confirmation
    }

    /// Tags a key answer has nothing for: left out, since this account may not
    /// write to them, or a list that cannot be read. What is known of them
    /// stays, and sends waiting on them fail as `phrase`.
    pub(super) fn keys_refused(&mut self, tags: &[String], phrase: ChatPhrase, now_ms: u64) {
        if tags.is_empty() {
            return;
        }
        self.step(Step::KeysWithheld {
            game: self.game_keys_active,
            people: tags.len(),
        });
        self.stale.extend(tags.iter().cloned());
        let failing: Vec<usize> = self
            .outbox
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                p.wait == Wait::Keys
                    && (!self.account_transport
                        || super::scope::game(&p.key.conv) == self.game_keys_active)
                    && self
                        .members(&p.key.conv)
                        .is_some_and(|m| m.iter().any(|t| tags.contains(t) && !self.keys_fresh(t)))
            })
            .map(|(i, _)| i)
            .collect();
        for i in failing.into_iter().rev() {
            let p = self.outbox.remove(i);
            self.fail(&p.key, phrase, now_ms);
        }
    }
}
