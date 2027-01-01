//! An untrusted display name never selects a different account's actions.
use crate::social::rows::person_link;
use baylee_client_core::social::{Body, Social, tag_of};
use bevy::prelude::*;

fn identity<'a>(body: &'a Body, text: &str) -> Option<&'a str> {
    let handle = text
        .strip_prefix("[@")
        .and_then(|s| s.strip_suffix(']'))
        .or_else(|| text.strip_prefix('@'))?;
    let tag = tag_of(handle);
    let mut matching = body
        .mentions
        .iter()
        .filter(|m| body.span_text(m.at) == text);
    let first = matching.next()?;
    if !baylee_protocol::social::valid_tag(&first.tag)
        || (handle.contains('#') && tag != Some(first.tag.as_str()))
        || matching.any(|m| m.tag != first.tag)
    {
        return None;
    }
    Some(&first.tag)
}

pub(in crate::social) fn mention(
    c: &mut Commands,
    span: Entity,
    machine: &Social,
    body: &Body,
    text: &str,
) {
    let Some(tag) = identity(body, text) else {
        return;
    };
    if machine.contacts().is_blocked(tag) {
        return;
    }
    let person = machine.person(tag);
    let handle = text
        .trim_start_matches('[')
        .trim_end_matches(']')
        .trim_start_matches('@');
    let short = person
        .handle
        .split_once('#')
        .map_or(person.handle.as_str(), |(s, _)| s);
    if tag_of(handle).is_none() && !short.eq_ignore_ascii_case(handle) {
        return;
    }
    c.entity(span).insert(Pickable::default());
    person_link(c, span, &person.handle, person.guest, false);
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::social::BodyMention;
    #[test]
    fn text_cannot_point_at_another_account() {
        let text = "[@Echo#1000]";
        let mut body = Body {
            text: text.to_owned(),
            mentions: vec![BodyMention {
                at: [0, text.len()],
                tag: "1001".to_owned(),
            }],
            ..default()
        };
        assert_eq!(identity(&body, text), None);
        "1000".clone_into(&mut body.mentions[0].tag);
        assert_eq!(identity(&body, text), Some("1000"));
        body.mentions[0].at[1] = usize::MAX;
        assert_eq!(identity(&body, "@Echo"), None);
    }
}
