//! An answer is addressed by the card, never by the chat window's target.
use super::{ChatUi, Notices, Place, SocialHost};
use crate::social::Field;
use baylee_client_core::notices::About;
use baylee_client_core::social::{ChatTab, GroupRef, Intent, Target};
use baylee_client_core::textbuf::TextBuffer;
use baylee_protocol::social::Conv;

#[derive(Debug)]
pub(crate) struct Reply {
    pub(super) id: u64,
    conv: Conv,
    pub(crate) words: TextBuffer,
}

pub(super) fn begin(notices: &Notices, ui: &mut ChatUi, id: u64) {
    if notices.place != Place::Lobby || ui.at_table || notices.held {
        return;
    }
    let Some(About::Chat(conv @ (Conv::Dm { .. } | Conv::Group { .. }))) = notices
        .lane
        .up(false)
        .find(|i| i.id == id)
        .map(|i| &i.about)
    else {
        return;
    };
    if ui.reply.as_ref().is_none_or(|r| r.id != id) {
        ui.reply = Some(Reply {
            id,
            conv: conv.clone(),
            words: TextBuffer::default(),
        });
    }
    ui.typing = true;
    ui.walking = false;
    ui.field = Field::Reply;
}

pub(crate) fn answer(host: &mut SocialHost, ui: &mut ChatUi) {
    let Some(reply) = &ui.reply else { return };
    let text = reply.words.text().trim();
    if text.is_empty() || ui.at_table || ui.sheet.is_some() {
        return;
    }
    let Some(machine) = host.machine.as_mut() else {
        return;
    };
    let conv = &reply.conv;
    if machine.conversation(conv).is_none() || machine.settled(&About::Chat(conv.clone())) {
        return;
    }
    let target = match conv {
        Conv::Dm { .. } => {
            let Some(tag) = conv.partner(&machine.me().tag) else {
                return;
            };
            Target::Whisper(format!("#{tag}"))
        }
        Conv::Group { id } => {
            let Some(n) = machine
                .contacts()
                .groups
                .iter()
                .position(|g| g.id == *id)
                .and_then(|i| u8::try_from(i + 1).ok())
            else {
                return;
            };
            Target::Group(GroupRef::Number(n))
        }
        _ => return,
    };
    if machine.target_conv(&target).as_ref() != Some(conv) {
        return;
    }
    // A private tab overrides the chip. Only step out of such a tab if
    // necessary, without opening the notice's conversation or reading it.
    let (open, active) = machine.panel();
    let restore = active
        .filter(|id| matches!(id, Conv::Dm { .. } | Conv::Group { .. }) && *id != conv)
        .cloned();
    let original = std::mem::take(machine.composer_mut());
    if restore.is_some() {
        host.act(Intent::AwaitRecipient(ChatTab::All));
    }
    if let Some(machine) = host.machine.as_mut() {
        let scratch = machine.composer_mut();
        scratch.set_target(target);
        scratch.typed(text);
        // A slash here is part of the message, even after input cleaning.
        if scratch.text().trim_start().starts_with('/') {
            let literal = format!("/{}", scratch.text().trim_start());
            scratch.written(&literal, literal.len(), None);
        }
        if machine.target_conv(&Target::Sticky).as_ref() == Some(conv) {
            host.act(Intent::Submit);
        }
    }
    if let Some(id) = restore {
        host.act(Intent::Panel(Some(id)));
        if !open {
            host.act(Intent::Panel(None));
        }
    }
    if let Some(machine) = host.machine.as_mut() {
        let sent = machine.composer_mut().text().is_empty();
        *machine.composer_mut() = original;
        if !sent {
            return;
        }
    }
    ui.answered = Some(reply.id);
    ui.reply = None;
    ui.typing = false;
    ui.field = Field::Composer;
    ui.swallow = true;
}
