//! What became of a request to the assistant.
use central_api::assistant::{Answer, Cause, Declined};

/// What asking the assistant came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Started {
    /// A job runs; poll it, at most once a second.
    Job {
        /// Its handle.
        job: [u8; 16],
        /// The longest it takes before it fails.
        within_secs: u16,
    },
    /// None started.
    Declined(Declined),
    /// None started and nothing counted: Central's catalogue does not have the
    /// cards at these places of a zone's ask. The same ask without them may.
    Unlisted(Vec<u8>),
}

/// Where a job of the assistant's stands.
pub enum Polled {
    /// The job runs.
    Pending {
        /// Seconds since it started.
        secs: u16,
    },
    /// Its answer, checked against the ask.
    Done {
        /// It.
        answer: Answer,
        /// Requests the account has left today.
        left: u16,
    },
    /// It failed.
    Failed(Cause),
    /// No such job of this account any more.
    Gone,
}

#[cfg(feature = "client")]
impl From<central_client::assistant::Started> for Started {
    fn from(started: central_client::assistant::Started) -> Self {
        use central_client::assistant::Started as Theirs;
        match started {
            Theirs::Job { job, within_secs } => Self::Job { job, within_secs },
            Theirs::Declined(why) => Self::Declined(why),
            Theirs::Unlisted(cards) => Self::Unlisted(cards),
        }
    }
}

#[cfg(feature = "client")]
impl From<central_client::assistant::Polled> for Polled {
    fn from(polled: central_client::assistant::Polled) -> Self {
        use central_client::assistant::Polled as Theirs;
        match polled {
            Theirs::Pending { secs } => Self::Pending { secs },
            Theirs::Done { answer, left } => Self::Done { answer, left },
            Theirs::Failed(cause) => Self::Failed(cause),
            Theirs::Gone => Self::Gone,
        }
    }
}
