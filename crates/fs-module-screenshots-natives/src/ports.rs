//! The two ports the glue implements: the OS screen part and the module `picture`.
//!
//! Pattern: Ports and adapters - the plan sees only these traits; the glue adapts the OS family and the picture module to them.

use crate::types::{Grabbed, PictureRef, Refusal, Selector, TakeId, WindowFacts};

/// The OS screen part, as the plan needs it.
pub trait Screen {
    /// The largest number of pixels a grab may allocate (data of the OS part).
    fn max_pixels(&self) -> u64;

    /// Finds the window; for a program waits up to the selector's wait. Facts come from the OS.
    ///
    /// # Errors
    /// `UnknownWindow`, `NoScreenWay`.
    fn locate(&self, selector: &Selector) -> Result<WindowFacts, Refusal>;

    /// The host or OS consent flow, bound to this window id and this one take; returns whether the person said yes. The flow is never drawn by the
    /// program and an AI seat cannot answer it.
    ///
    /// # Errors
    /// `NoScreenWay`.
    fn ask(&self, facts: &WindowFacts, take: TakeId) -> Result<bool, Refusal>;

    /// Grabs the window's own buffer, once, for this take.
    ///
    /// # Errors
    /// Any refusal the OS part names.
    fn grab(&self, facts: &WindowFacts, take: TakeId) -> Result<Grabbed, Refusal>;
}

/// The module `picture`.
pub trait Pictures {
    /// Stores the pixels as a new Picture, owner-only.
    ///
    /// # Errors
    /// `PictureFailed`.
    fn store(&self, width: u32, height: u32, rgba: &[u8]) -> Result<PictureRef, Refusal>;

    /// Moves a picture to the trash (the failure path of a record that was not written).
    ///
    /// # Errors
    /// Any refusal; the plan then names the orphan.
    fn trash(&self, picture: &PictureRef) -> Result<(), Refusal>;
}
