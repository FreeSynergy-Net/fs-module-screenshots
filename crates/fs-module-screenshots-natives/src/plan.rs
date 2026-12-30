//! The one procedure of `take.window`.
//!
//! Pattern: Template Method - validate, locate, check, ask, grab, check again, store, build the record; the first failing step refuses and nothing
//! later runs.

use crate::ports::{Pictures, Screen};
use crate::types::{
    Call, CallerKind, MAX_LABEL_CHARS, MAX_WAIT_SECONDS, Refusal, Selector, Taken, WindowFacts,
};

fn selector(call: &Call) -> Result<Selector, Refusal> {
    match (call.window, call.program.as_ref()) {
        (None, None) => Err(Refusal::NoSelector),
        (Some(_), Some(_)) => Err(Refusal::BothSelectors),
        (Some(id), None) => {
            if call.wait_seconds.is_some() {
                return Err(Refusal::BadWait);
            }
            Ok(Selector::Window(id))
        }
        (None, Some(name)) => {
            let wait_seconds = call.wait_seconds.unwrap_or(0);
            if wait_seconds > MAX_WAIT_SECONDS {
                return Err(Refusal::BadWait);
            }
            Ok(Selector::Program {
                name: name.clone(),
                wait_seconds,
            })
        }
    }
}

fn holds(facts: &WindowFacts, cap: u64) -> Result<(), Refusal> {
    if !facts.ours {
        return Err(Refusal::NotOurWindow);
    }
    if facts.minimized {
        return Err(Refusal::Minimized);
    }
    if facts.width == 0 || facts.height == 0 {
        return Err(Refusal::EmptyWindow);
    }
    if u64::from(facts.width) * u64::from(facts.height) > cap {
        return Err(Refusal::TooBig);
    }
    Ok(())
}

/// Plans one `take.window`: the record to write, or the refusal.
///
/// # Errors
/// The first failing step as a closed [`Refusal`]; after any refusal nothing was captured, or (`RecordFailed`) the picture was trashed.
pub fn take_window(
    screen: &impl Screen,
    pictures: &impl Pictures,
    call: &Call,
    write_record: impl FnOnce(&Taken) -> bool,
) -> Result<Taken, Refusal> {
    if call.caller != CallerKind::Person {
        return Err(Refusal::NotAPerson);
    }
    let chars = call.label.chars().count();
    if chars == 0 || chars > MAX_LABEL_CHARS || call.label.trim().is_empty() {
        return Err(Refusal::BadLabel);
    }
    let selector = selector(call)?;
    let cap = screen.max_pixels();
    // Consent comes AFTER the window is found, so the person sees what is captured.
    let facts = screen.locate(&selector)?;
    holds(&facts, cap)?;
    if !screen.ask(&facts, call.take)? {
        return Err(Refusal::ConsentRefused);
    }
    let grabbed = screen.grab(&facts, call.take)?;
    // The grab answered facts again: the same window, the same size, never covered.
    if grabbed.covered
        || grabbed.after.id != facts.id
        || grabbed.after.width != facts.width
        || grabbed.after.height != facts.height
        || grabbed.after.program != facts.program
    {
        return Err(Refusal::WindowChanged);
    }
    holds(&grabbed.after, cap)?;
    let expected = u64::from(facts.width)
        .checked_mul(u64::from(facts.height))
        .and_then(|pixels| pixels.checked_mul(4));
    if expected != Some(grabbed.rgba.len() as u64) {
        return Err(Refusal::BadPixels);
    }
    let picture = pictures.store(facts.width, facts.height, &grabbed.rgba)?;
    let taken = Taken {
        label: call.label.clone(),
        picture,
        window: facts.id,
        program: facts.program.clone(),
        width: facts.width,
        height: facts.height,
        moment: call.moment,
        taker: call.actor.clone(),
    };
    if write_record(&taken) {
        Ok(taken)
    } else {
        match pictures.trash(&taken.picture) {
            Ok(()) => Err(Refusal::RecordFailed),
            Err(_) => Err(Refusal::RecordFailedPictureOrphaned(taken.picture)),
        }
    }
}
