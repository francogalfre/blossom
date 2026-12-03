use blossom_application::connection::HooksFault;

use super::document::{Kind, Member, Node};

pub(super) const EVENTS: &str = "events";
pub(super) const SWITCH_ON: &str = "\"enabled\": true";
const SWITCH: &str = "enabled";
const ON: &str = "true";

pub(super) fn events<'node>(
    text: &str,
    nest: &'node Node,
) -> Result<Option<&'node Node>, HooksFault> {
    if !matches!(nest.kind, Kind::Object(_)) {
        return Err(HooksFault::NotUnderstood);
    }
    if nest
        .member(SWITCH)
        .is_some_and(|switch| !is_on(text, &switch.value))
    {
        return Err(HooksFault::TurnedOff);
    }
    Ok(nest.member(EVENTS).map(|member| &member.value))
}

pub(super) fn lacks_the_switch(nest: &Node) -> bool {
    nest.member(SWITCH).is_none()
}

pub(super) fn is_the_switch_on(text: &str, member: &Member) -> bool {
    member.key == SWITCH && is_on(text, &member.value)
}

pub(super) fn template_events<'node>(text: &str, nest: &'node Node) -> Option<&'node Node> {
    let Kind::Object(members) = &nest.kind else {
        return None;
    };
    let events = nest.member(EVENTS)?;
    (members.len() == 2
        && nest
            .member(SWITCH)
            .is_some_and(|switch| is_the_switch_on(text, switch)))
    .then_some(&events.value)
}

fn is_on(text: &str, value: &Node) -> bool {
    &text[value.start..value.end] == ON
}
