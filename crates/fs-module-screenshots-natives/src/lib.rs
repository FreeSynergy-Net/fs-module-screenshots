//! The pure natives of the word `take.window`: validates the call, drives the ports in the one safe order, builds the record.
//!
//! Pattern: Template Method over ports (`Screen`, `Pictures`) + closed refusals - no host, no clock, no screen: the glue implements the ports
//! over the OS screen part and the module `picture`, so every rule is pinned here with a fake.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod plan;
mod ports;
mod types;

pub use plan::take_window;
pub use ports::{Pictures, Screen};
pub use types::{
    Call, CallerKind, Grabbed, MAX_LABEL_CHARS, MAX_WAIT_SECONDS, PictureRef, Refusal, Selector,
    TakeId, Taken, WindowFacts,
};
