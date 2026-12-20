//! The moving pictures of the website, staged and filmed (`docs/dev/media.md`
//! §"Pictures for publication"): each test plays one scene in a client of its
//! own and leaves a lossless take, which `cargo tools site film` turns into
//! the files in `web/site/img/`.
//!
//! ```sh
//! BAYLEE_SITE_FILM=$PWD/target/site-film BAYLEE_E2E_CLIENT=<client> \
//!   cargo test -p baylee-client-e2e --test site_scenes -- --ignored combat
//! ```
//!
//! Every card is dealt from the showcase decks, whose printings are pinned
//! and no Universes Beyond card. Chairs the house AI plays carry invented
//! names: the pictures show people at a table, and no real player. A scene
//! films other sleeves and playmats when `BAYLEE_DEV_LOOKS` names another
//! directory with the same keys.
mod combat;
mod deck_builder;
mod hero;
mod looks;
mod ranked;
mod studio;
