//! Which window is the one to take: the biggest by area.
//!
//! Pattern: Pure function.

use crate::display::WindowInfo;

/// The window with the biggest area; the first one wins a tie.
#[must_use]
pub fn biggest(windows: &[WindowInfo]) -> Option<WindowInfo> {
    windows
        .iter()
        .copied()
        .filter(|window| window.area() > 0)
        .fold(None, |best: Option<WindowInfo>, next| match best {
            Some(current) if current.area() >= next.area() => Some(current),
            _ => Some(next),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn win(id: u32, width: u32, height: u32) -> WindowInfo {
        WindowInfo { id, width, height }
    }

    #[test]
    fn biggest_area_wins_not_biggest_side() {
        let chosen = biggest(&[win(1, 1000, 10), win(2, 200, 200), win(3, 5, 5)]);
        assert_eq!(chosen, Some(win(2, 200, 200)));
    }

    #[test]
    fn first_wins_a_tie() {
        assert_eq!(
            biggest(&[win(1, 10, 20), win(2, 20, 10)]),
            Some(win(1, 10, 20))
        );
    }

    #[test]
    fn nothing_and_empty_windows_give_none() {
        assert_eq!(biggest(&[]), None);
        assert_eq!(biggest(&[win(1, 0, 50)]), None);
    }
}
