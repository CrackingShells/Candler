//! The rules of the signal guard, decided over facts. Nothing here reads the system: each function
//! takes the facts the reader of this module's sibling gathered, in the order the rules apply, and
//! answers with a verdict. A fact the reader could not read is `None`, and every rule that needs it
//! refuses.

use candler_schemas::primitives::Marker;
use candler_schemas::process::ProcessStart;

use super::ProcFacts;
use crate::supervise::platform::pid_of;

/// The refusal for a number no child can lead as a group.
pub(super) const NOT_A_GROUP: &str = "not a process group number a child can lead";
/// The refusal for a number no stray can have as a process id.
pub(super) const NOT_A_STRAY: &str = "not a process id a stray can have";

/// The caller's own process group and process id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Caller {
    /// The caller's process group.
    pub(crate) group: u32,
    /// The caller's process id.
    pub(crate) pid: u32,
}

/// What the system says about a held leader and its group now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Held {
    /// The start time the leader was recorded with.
    pub(super) recorded: ProcessStart,
    /// Whether a process with the leader's id exists.
    pub(super) leader_exists: bool,
    /// The start time of the process that has the leader's id now.
    pub(super) leader_start: ProcessStart,
    /// Whether the group has a member.
    pub(super) group_populated: bool,
}

/// The facts [`decide_group`] decides from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct GroupFacts {
    /// The caller.
    pub(super) caller: Caller,
    /// The table's entry for the group, read again from the system; `None` when the table holds
    /// no such group.
    pub(super) held: Option<Held>,
}

/// What [`decide_group`] answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum GroupVerdict {
    /// A rule refuses; nothing is sent.
    Refuse(&'static str),
    /// The group has no member; nothing is sent.
    Gone,
    /// The group may be signalled.
    Send,
}

/// The facts [`decide_marked`] and [`decide_adopted`] decide from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct StrayFacts {
    /// The caller.
    pub(super) caller: Caller,
    /// The process that is to be signalled.
    pub(super) target: Option<ProcFacts>,
    /// The caller, as a process.
    pub(super) caller_facts: Option<ProcFacts>,
    /// The leader of the target's group, when that is another process; only an adoption reads it.
    pub(super) leader: Option<ProcFacts>,
}

/// What [`decide_marked`] and [`decide_adopted`] answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum StrayVerdict {
    /// A rule refuses; nothing is sent.
    Refuse(&'static str),
    /// The process may be signalled, and then the group `group`, if any.
    Send {
        /// The group that may be signalled after the process.
        group: Option<u32>,
    },
}

/// Whether `pid` can name a process a signal reaches: not 0, not 1, and it fits a process id.
fn names_a_process(pid: u32) -> bool {
    pid > 1 && pid_of(pid).is_some()
}

/// The refusal of a child's number that the table must never hold: 0, 1, a number that is no
/// process id, the caller's own process group and the caller's own process id.
///
/// # Errors
/// The detail of the rule that refuses.
pub(super) fn decide_register(pid: u32, caller: Caller) -> Result<(), &'static str> {
    if !names_a_process(pid) {
        return Err(NOT_A_GROUP);
    }
    if pid == caller.group || pid == caller.pid {
        return Err("the caller's own process group or process id");
    }
    Ok(())
}

/// Whether the process group `pgid` may be signalled: it is a number a child can lead, it is not
/// the caller's group or id, the table holds it, and its leader is still the process that was
/// spawned or has been reaped while its group lives.
pub(super) fn decide_group(pgid: u32, facts: &GroupFacts) -> GroupVerdict {
    if !names_a_process(pgid) {
        return GroupVerdict::Refuse(NOT_A_GROUP);
    }
    if pgid == facts.caller.group {
        return GroupVerdict::Refuse("the caller's own process group");
    }
    if pgid == facts.caller.pid {
        return GroupVerdict::Refuse("the caller's own process id");
    }
    let Some(held) = &facts.held else {
        return GroupVerdict::Refuse("this supervisor did not spawn the group");
    };
    // A process id that now names another process is not ours; an unavailable start never matches.
    let spawned = held.leader_exists
        && !matches!(held.recorded, ProcessStart::Unavailable)
        && held.leader_start == held.recorded;
    if !spawned {
        if held.leader_exists {
            return GroupVerdict::Refuse("the leader's process id now names another process");
        }
        // The leader is gone and reaped. Its id cannot be reused while a member keeps the group,
        // so a group that still has members is the child's.
        if !held.group_populated {
            return GroupVerdict::Gone;
        }
    }
    GroupVerdict::Send
}

/// The process id `pid` as a target a stray can be, refusing 0, 1, a number that is no process id,
/// the caller's own process id and the caller's own process group.
fn stray_target(pid: u32, caller: Caller) -> Result<(), &'static str> {
    if !names_a_process(pid) {
        return Err(NOT_A_STRAY);
    }
    if pid == caller.pid {
        return Err("the caller's own process id");
    }
    if pid == caller.group {
        return Err("the caller's own process group");
    }
    Ok(())
}

/// The facts of the target, when its id still names the process that was read with `start`.
fn same_process<'a>(
    facts: &'a StrayFacts,
    start: &ProcessStart,
) -> Result<&'a ProcFacts, &'static str> {
    let Some(target) = &facts.target else {
        return Err("the process cannot be inspected");
    };
    if matches!(start, ProcessStart::Unavailable) || target.start != *start {
        return Err("the process id now names another process");
    }
    Ok(target)
}

/// Whether the process `pid`, a stray that left its group, may be signalled for `marker`: its
/// start is `start`, its marker is `marker` exactly and its user is the caller's.
pub(super) fn decide_marked(
    pid: u32,
    start: &ProcessStart,
    marker: &Marker,
    facts: &StrayFacts,
) -> StrayVerdict {
    match marked(pid, start, marker, facts) {
        Ok(()) => StrayVerdict::Send { group: None },
        Err(detail) => StrayVerdict::Refuse(detail),
    }
}

/// The rules of [`decide_marked`], in the order they apply.
fn marked(
    pid: u32,
    start: &ProcessStart,
    marker: &Marker,
    facts: &StrayFacts,
) -> Result<(), &'static str> {
    stray_target(pid, facts.caller)?;
    let target = same_process(facts, start)?;
    // BORROW: .as_str() compares the marker with the text read from the process
    if target.marker.as_deref() != Some(marker.as_str()) {
        return Err("the process does not carry the marker");
    }
    let Some(own) = &facts.caller_facts else {
        return Err("the caller cannot be inspected");
    };
    if target.uid != own.uid {
        return Err("the process belongs to another user");
    }
    Ok(())
}

/// Whether `facts` is an orphan this process adopted: its parent is the caller, it started no
/// earlier than the caller, it carries a well-formed marker and it belongs to the caller's user.
fn adopted(facts: &ProcFacts, caller_pid: u32, own: &ProcFacts) -> Result<(), &'static str> {
    if facts.parent != caller_pid {
        return Err("the process is not a child of the caller");
    }
    if !started_no_earlier(&facts.start, &own.start) {
        return Err("the process started before the caller");
    }
    // BORROW: .as_str() reads the marker text for the parse
    if facts
        .marker
        .as_deref()
        .is_none_or(|text| text.parse::<Marker>().is_err())
    {
        return Err("the process carries no marker");
    }
    if facts.uid != own.uid {
        return Err("the process belongs to another user");
    }
    Ok(())
}

/// Whether the process `pid`, an orphan this process adopted, may be signalled, and whether its
/// group may be signalled after it: only when the group's leader passes the same checks, and the
/// group is not 0, 1, the caller's own group or the caller's own process id.
pub(super) fn decide_adopted(pid: u32, start: &ProcessStart, facts: &StrayFacts) -> StrayVerdict {
    let (target, own) = match orphan(pid, start, facts) {
        Ok(passed) => passed,
        Err(detail) => return StrayVerdict::Refuse(detail),
    };
    let caller = &facts.caller;
    let group = Some(target.group)
        .filter(|group| *group > 1 && *group != caller.group && *group != caller.pid)
        .filter(|group| {
            *group == pid
                || facts
                    .leader
                    .as_ref()
                    .is_some_and(|leader| adopted(leader, caller.pid, own).is_ok())
        })
        .filter(|group| pid_of(*group).is_some());
    StrayVerdict::Send { group }
}

/// The rules of [`decide_adopted`] that decide the process itself, in the order they apply; the
/// facts of the target and of the caller when they pass.
fn orphan<'a>(
    pid: u32,
    start: &ProcessStart,
    facts: &'a StrayFacts,
) -> Result<(&'a ProcFacts, &'a ProcFacts), &'static str> {
    stray_target(pid, facts.caller)?;
    let target = same_process(facts, start)?;
    let Some(own) = &facts.caller_facts else {
        return Err("the caller cannot be inspected");
    };
    adopted(target, facts.caller.pid, own)?;
    Ok((target, own))
}

/// Whether `later` is a start no earlier than `earlier` of the same host and boot; two starts that
/// cannot be compared are not ordered. A Linux start counts 10 ms ticks, so a descendant spawned
/// within the supervisor's own tick shares its start, and a start on a darwin host may equal it
/// as well. The variants are read through their wire form, which is the one
/// place their members are public.
fn started_no_earlier(later: &ProcessStart, earlier: &ProcessStart) -> bool {
    let (Ok(later), Ok(earlier)) = (serde_json::to_value(later), serde_json::to_value(earlier))
    else {
        return false;
    };
    let number =
        |value: &serde_json::Value, key: &str| value.get(key).and_then(serde_json::Value::as_u64);
    match (
        later.get("kind").and_then(|kind| kind.as_str()), // BORROW: the kind is matched as text
        earlier.get("kind").and_then(|kind| kind.as_str()), // BORROW: the kind is matched as text
    ) {
        (Some("linux"), Some("linux")) => {
            later.get("boot_id") == earlier.get("boot_id")
                && number(&later, "ticks") >= number(&earlier, "ticks")
                && number(&later, "ticks").is_some()
        }
        (Some("darwin"), Some("darwin")) => {
            let key = |value: &serde_json::Value| (number(value, "sec"), number(value, "usec"));
            key(&later).0.is_some() && key(&later) >= key(&earlier)
        }
        // Two starts of different kinds, or of a kind this comparison does not know, do not order:
        // a start is never later than one it cannot be compared with.
        _ => false,
    }
}
