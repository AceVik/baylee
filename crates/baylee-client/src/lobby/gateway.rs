//! Local gateway selection, independent of account-owned preferences.
#[allow(clippy::wildcard_imports)] // the lobby widget vocabulary
use super::*;
use baylee_client_core::lobby::gateway_info::Warning;
use baylee_client_core::lobby::gateway_list;

mod list;
mod row;
mod stack;
mod state;
#[cfg(test)]
mod tests;
mod toolbar;
mod words;

#[cfg(test)]
pub(super) use list::ROWS_IN_SIGHT;
use list::{bin_side, group_of, row_height};
pub(super) use list::{list, sync_virtual_rows};
#[cfg(test)]
pub(super) use row::WARNING_GLYPH;
use row::{gateway_row, picker_ready};
pub(super) use stack::stack_gateway;
pub(super) use toolbar::toolbar;
pub(super) use words::{RowWords, row_words, title_of};

/// Accept only an HTTP(S) origin/base path, with no embedded credentials.
/// The live gateway's former address is today's (`gateway_list::moved`).
pub(super) fn normalize(value: &str) -> Option<String> {
    let url = url::Url::parse(value.trim()).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return None;
    }
    Some(gateway_list::moved(url.as_str().trim_end_matches('/')).to_string())
}
