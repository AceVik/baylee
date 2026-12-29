//! `baylee-gateway schema`: every migration this build brings, as JSON, and
//! for each the oldest release that still works on a database holding it.
//!
//! The supervisor asks a new release before it installs it: one that leaves
//! no way back is not installed by itself (`baylee_companions::wire::Schema`).
//! It opens no database and reads no setting.

use baylee_companions::wire::{Migration, Schema};

/// Prints it on one line.
pub(crate) fn print() {
    let schema = Schema {
        migrations: baylee_db::migration::names()
            .into_iter()
            .map(|name| Migration {
                name,
                // Nobody has said yet: then nothing older reads it.
                readable_by: None,
            })
            .collect(),
    };
    println!(
        "{}",
        serde_json::to_string(&schema).expect("strings serialize")
    );
}
