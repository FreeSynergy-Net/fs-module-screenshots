//! The port: what the take needs from a display, and the facts about one window.
//!
//! Pattern: Port (trait) with adapters `x11::XvfbDisplay` (real) and `fake::FakeDisplay` (rows).

use std::time::Duration;

use crate::error::TakeError;

/// One top-level window as the display reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowInfo {
    /// The window id of the display.
    pub id: u32,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

impl WindowInfo {
    /// Pixels of the window; the product cannot overflow in 64 bits.
    #[must_use]
    pub fn area(&self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }
}

/// The pixels of one window: four bytes per pixel, blue, green, red, unused, row after row, no padding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bgrx {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// The bytes, `width * height * 4` of them.
    pub bytes: Vec<u8>,
}

/// A display the program runs in and the picture is taken from.
pub trait Display {
    /// Starts the display server (only a process of its own, never the person's session).
    ///
    /// # Errors
    /// When the server does not come up.
    fn start(&mut self) -> Result<(), TakeError>;
    /// Starts the program in this display; `program[0]` is the file, the rest its arguments.
    ///
    /// # Errors
    /// When the program cannot be started.
    fn launch(&mut self, program: &[String]) -> Result<(), TakeError>;
    /// Lets the program draw.
    fn wait(&mut self, time: Duration);
    /// The visible top-level windows.
    ///
    /// # Errors
    /// When the server cannot be asked.
    fn windows(&mut self) -> Result<Vec<WindowInfo>, TakeError>;
    /// The pixels of one window.
    ///
    /// # Errors
    /// When the server refuses or answers pixels of the wrong shape.
    fn image(&mut self, window: &WindowInfo) -> Result<Bgrx, TakeError>;
    /// Stops what `start` and `launch` started, by process id, and nothing else; safe to call twice.
    fn stop(&mut self);
}
