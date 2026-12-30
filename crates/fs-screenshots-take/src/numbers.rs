//! Choosing a display number and proving the server on it is ours.
//!
//! Pattern: Pure functions (the attempt is a closure, so a fake can stand in for the real server).

use crate::error::TakeError;

/// Where Xvfb writes the lock file of display `number`; its content is the process id of the server.
#[must_use]
pub fn lock_path(number: u32) -> String {
    format!("/tmp/.X{number}-lock")
}

/// The server on a display is ours only when our child still runs AND the lock file of that display names our child.
/// A foreign server that answered the connection fails one of the two.
#[must_use]
pub fn proves_ours(child_running: bool, lock_text: Option<&str>, child_pid: u32) -> bool {
    child_running && lock_text.and_then(|text| text.trim().parse::<u32>().ok()) == Some(child_pid)
}

/// Walks display numbers from `first`: skips busy ones, and takes the next number when an attempt answers `None`
/// (the server was not ours or exited). `tries` attempts at most.
///
/// # Errors
/// The error of an attempt, or `Display` when every try ended without a server of ours.
pub fn pick_display<T>(
    first: u32,
    tries: u32,
    mut busy: impl FnMut(u32) -> bool,
    mut attempt: impl FnMut(u32) -> Result<Option<T>, TakeError>,
) -> Result<T, TakeError> {
    let mut number = first;
    for _ in 0..tries {
        while busy(number) {
            number += 1;
        }
        if let Some(found) = attempt(number)? {
            return Ok(found);
        }
        number += 1;
    }
    Err(TakeError::Display(
        "no display of our own could be started".into(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lock_must_name_our_child_and_the_child_must_run() {
        assert!(proves_ours(true, Some("      4242\n"), 4242));
        assert!(
            !proves_ours(true, Some("      4243\n"), 4242),
            "another process holds the display"
        );
        assert!(
            !proves_ours(false, Some("4242"), 4242),
            "our child already exited"
        );
        assert!(!proves_ours(true, None, 4242));
        assert!(!proves_ours(true, Some("junk"), 4242));
    }

    #[test]
    fn a_foreign_server_makes_the_next_number_be_tried() {
        let mut seen = Vec::new();
        let found = pick_display(
            100,
            5,
            |n| n == 101,
            |n| {
                seen.push(n);
                Ok((n == 103).then_some(n))
            },
        );
        assert_eq!(found.unwrap(), 103);
        assert_eq!(
            seen,
            [100, 102, 103],
            "101 is busy, 100 and 102 were foreign or gone"
        );
    }

    #[test]
    fn running_out_of_tries_is_an_error() {
        let result = pick_display(100, 2, |_| false, |_| Ok::<Option<u32>, TakeError>(None));
        assert!(matches!(result, Err(TakeError::Display(_))));
    }
}
