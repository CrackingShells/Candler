//! Guards of the session id that stands in a command line, and of the close action that holds it.

use candler_schemas::trace::SessionId;

use super::{Action, CommandSpec, CommandSpecError, SESSION_ID_PLACEHOLDER};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// Guards: a session id stands in a command line only as a plain path segment, so `.` and `..` are
/// refused with the same variant as any other unsafe id. Oracle: the ids below, written by hand
/// with the verdict of each. Bite: let `plain_segment` accept `.` and `..`.
#[test]
fn a_dot_segment_is_not_a_session_id() -> Res<()> {
    let spec = CommandSpec::builder()
        .argv(vec![String::from("run"), SESSION_ID_PLACEHOLDER.to_owned()])
        .build()?;
    for (id, ok) in [
        ("abc-1.2_x", true),
        ("-x", true),
        (".", false),
        ("..", false),
        ("a/b", false),
    ] {
        let result = spec.with_session_id(&id.parse::<SessionId>()?);
        match (ok, result) {
            (true, Ok(_)) => {}
            (false, Err(CommandSpecError::UnsafeSessionId { id: refused })) => {
                assert_eq!(refused, id);
            }
            (_, other) => return Err(format!("{id:?}: unexpected {other:?}").into()),
        }
    }
    Ok(())
}

/// Guards: R01 §Session runner — a close action that holds the session placeholder is resolved
/// with a plain id and no longer holds it, and an id that is not a plain segment is refused.
/// Oracle: the argv below, written by hand, and the ids `ses_ok` and `a;b`.
/// Bite: make `Action::with_session_id` return the action unchanged, or skip the segment check.
#[test]
fn a_close_action_is_resolved_with_a_plain_id_and_refuses_an_unsafe_one() -> Res<()> {
    let closing = Action::exec(
        CommandSpec::builder()
            .argv(vec![String::from("x"), String::from("{session_id}")])
            .build()?,
    );
    assert!(closing.uses_session_id());
    let filled = closing.with_session_id(&"ses_ok".parse::<SessionId>()?)?;
    assert!(!filled.uses_session_id());
    assert!(
        closing
            .with_session_id(&"a;b".parse::<SessionId>()?)
            .is_err()
    );
    Ok(())
}
