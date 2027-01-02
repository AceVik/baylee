//! The social machine's tests (§16).

mod fakegw;
mod smoke;

// Flows through the fake gateway (one writer).
mod archive;
mod calling;
mod check;
mod deletions;
mod delivery;
mod flows;
mod history_disk;
mod invitations;
mod media;
mod missed;
mod status;

// Pure units (another writer).
mod central_presence;
mod commands;
mod compose;
mod contacts;
mod disk;
mod drafts;
mod keys;
mod notify;
mod sealing;
mod select;
mod tables;
mod tabs;
mod text;
