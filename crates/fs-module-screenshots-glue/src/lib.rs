//! The glue of `take.window`: the `Screen` port of the plan over the OS screen part.
//!
//! Pattern: Adapter + Keyed hand-over - [`OsScreen`] answers the plan's `Screen` from an `fs-core-os` `ScreenPart`; the consent proof the OS part
//! makes in `ask` is kept for exactly that one `TakeId` and taken out again by the one `grab` (a second grab, or a grab for a take whose ask was
//! no, finds nothing and refuses). The program lookup polls `window_of` (the wait is owned here, the OS part has none).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod map;
mod screen;

pub use screen::OsScreen;
