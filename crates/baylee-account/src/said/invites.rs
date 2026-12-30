//! Friend invites as the client shows and makes them.
use central_api::social::{FriendInviteSummary, SocialBadge};
use zeroize::Zeroizing;

/// The longest e-mail address an invite is addressed to (RFC 5321's path
/// limit); Central checks the rest.
pub const MAX_INVITE_EMAIL: usize = 254;

/// The account's invites, as Central lists them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FriendInvites {
    /// Newest first, at most [`LISTED`].
    pub invites: Vec<FriendInviteSummary>,
    /// How many may be open at once.
    pub active_limit: u32,
    /// Whether Central can send an invite by e-mail.
    pub mail_available: bool,
    /// The account's progress as a recruiter, where Central says it.
    pub recruiter: Option<SocialBadge>,
}

/// What a new invite asks for. Empty texts are sent as none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewInvite {
    /// A name only the account sees, to know whom it was for.
    pub label: Option<String>,
    /// A greeting the invited person reads on the invite's page.
    pub note: Option<String>,
    /// Where Central mails the invite, if it should.
    pub email: Option<String>,
    /// The mail's language (`en`, `de`).
    pub lang: String,
    /// How many days the link holds, `1..=14`.
    pub days: u8,
}

/// A just-made invite and its code, the one time Central gives it.
#[derive(Clone, PartialEq, Eq)]
pub struct CreatedInvite {
    /// The invite as the list will show it.
    pub invite: FriendInviteSummary,
    /// The code the link carries; wiped when dropped.
    pub code: Zeroizing<String>,
    /// Central handed the invite to its mailer.
    pub mail_sent: bool,
}

impl std::fmt::Debug for CreatedInvite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CreatedInvite")
            .field("invite", &self.invite)
            .field("code", &"[REDACTED]")
            .field("mail_sent", &self.mail_sent)
            .finish()
    }
}

/// Whether `address` looks like an e-mail address: one `@` with a name
/// before it and a dotted domain after it, nothing that is space or a
/// control character, and within [`MAX_INVITE_EMAIL`]. Central decides.
#[must_use]
pub fn plausible_email(address: &str) -> bool {
    let Some((name, domain)) = address.split_once('@') else {
        return false;
    };
    address.len() <= MAX_INVITE_EMAIL
        && !name.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !address
            .chars()
            .any(|ch| ch.is_whitespace() || ch.is_control())
}
