//! The mapping of the facts and refusals of the OS part to the plan's.
//!
//! Pattern: Anti-corruption layer - the plan never sees an `fs-core-os` type.

use fs_core_os::{
    Pixels, Refusal as OsRefusal, RefusedReason, WindowFacts as OsFacts, WindowId, WindowOwner,
    WindowView,
};
use fs_core_value::{CheckedName, ProgramName};
use fs_module_screenshots_natives::{Refusal, WindowFacts};

/// The facts of the plan from the facts of the OS; a window without a program name is not ours in the plan's eyes.
pub fn facts(id: WindowId, os: &OsFacts) -> WindowFacts {
    let ours = os.owner() == WindowOwner::Ours;
    WindowFacts {
        id: id.0,
        program: os
            .program()
            .map(|name: &ProgramName| name.as_str().to_owned())
            .unwrap_or_default(),
        ours,
        minimized: os.view() == WindowView::Minimized,
        width: os.size().width(),
        height: os.size().height(),
    }
}

/// Whether the pixels cover the whole window of these facts.
pub fn covered(os: &OsFacts) -> bool {
    os.view() == WindowView::Covered
}

/// The plan's refusal for one refusal of the OS part.
pub fn refusal(os: OsRefusal) -> Refusal {
    match os {
        OsRefusal::Refused(reason) => match reason {
            RefusedReason::Gone => Refusal::UnknownWindow,
            RefusedReason::NotOurWindow => Refusal::NotOurWindow,
            RefusedReason::Minimized => Refusal::Minimized,
            RefusedReason::TooLarge => Refusal::TooBig,
            RefusedReason::NotTrusted => Refusal::ConsentRefused,
            // A cover, an expired or foreign proof, a changed target: the take no longer holds.
            _ => Refusal::WindowChanged,
        },
        // An `Away` of any kind: this family has no screen way.
        _ => Refusal::NoScreenWay,
    }
}

/// The pixels as the plan's RGBA bytes.
pub fn rgba(pixels: &Pixels) -> Vec<u8> {
    pixels.rgba().to_vec()
}
