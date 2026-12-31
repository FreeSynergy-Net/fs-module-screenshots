//! `OsScreen`: the plan's `Screen` over an OS screen part.
//!
//! Pattern: Adapter - `locate` is `window_of` (polled for a program) plus `window_facts`; `ask` is `ask_consent` and keeps the proof; `grab` spends it.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use fs_core_os::{
    CONSENT_LIFETIME, ConsentProof, ConsentRequest, MAX_PIXELS, ScreenPart, ScreenTarget,
    TakeId as OsTake, WindowId, ask_consent, grab,
};
use fs_core_value::ProgramName;
use fs_module_screenshots_natives::{Grabbed, Refusal, Screen, Selector, TakeId, WindowFacts};

use crate::map;

/// How many asked-and-unused proofs the adapter keeps at once.
const MAX_OPEN_PROOFS: usize = 8;

/// The plan's `Screen` over one OS screen part.
pub struct OsScreen<P: ScreenPart> {
    part: P,
    proofs: Mutex<HashMap<[u8; 16], (ConsentProof, WindowId, Instant)>>,
    poll: Duration,
}

impl<P: ScreenPart> OsScreen<P> {
    /// The adapter over `part`; a program window is looked for once a second.
    pub fn new(part: P) -> Self {
        Self::with_poll(part, Duration::from_secs(1))
    }

    /// The adapter with another polling step.
    pub fn with_poll(part: P, poll: Duration) -> Self {
        Self {
            part,
            proofs: Mutex::new(HashMap::new()),
            poll,
        }
    }

    fn find(&self, selector: &Selector) -> Result<WindowId, Refusal> {
        match selector {
            Selector::Window(id) => Ok(WindowId(*id)),
            Selector::Program { name, wait_seconds } => {
                let name = ProgramName::of_installed(name).map_err(|_| Refusal::UnknownWindow)?;
                let until = Instant::now() + Duration::from_secs(u64::from(*wait_seconds));
                loop {
                    match self.part.window_of(&name) {
                        Ok(id) => return Ok(id),
                        Err(fs_core_os::Refusal::Refused(fs_core_os::RefusedReason::Gone))
                            if Instant::now() < until =>
                        {
                            std::thread::sleep(self.poll);
                        }
                        Err(other) => return Err(map::refusal(other)),
                    }
                }
            }
        }
    }
}

impl<P: ScreenPart> Screen for OsScreen<P> {
    fn max_pixels(&self) -> u64 {
        MAX_PIXELS
    }

    fn locate(&self, selector: &Selector) -> Result<WindowFacts, Refusal> {
        let id = self.find(selector)?;
        let facts = self.part.window_facts(id).map_err(map::refusal)?;
        Ok(map::facts(id, &facts))
    }

    fn ask(&self, facts: &WindowFacts, take: TakeId) -> Result<bool, Refusal> {
        let request = ConsentRequest {
            target: ScreenTarget::Window(WindowId(facts.id)),
            take: OsTake(take.0),
        };
        // The room is checked BEFORE the person is asked: a proof the plan never used (a refusal after the ask) dies with its lifetime
        // (the OS part also refuses an old proof in `grab`: it spends the proof against its own clock), and at most `MAX_OPEN_PROOFS` are kept.
        {
            let mut proofs = self.proofs.lock().expect("the proof lock");
            proofs.retain(|_, (_, _, made)| made.elapsed() < CONSENT_LIFETIME);
            if proofs.len() >= MAX_OPEN_PROOFS {
                return Err(Refusal::ConsentRefused);
            }
        }
        match ask_consent(&self.part, &request) {
            Ok(proof) => {
                // Two takes can ask at the same time: the room is checked again in the SAME lock scope as the insert (K4).
                let mut proofs = self.proofs.lock().expect("the proof lock");
                proofs.retain(|_, (_, _, made)| made.elapsed() < CONSENT_LIFETIME);
                if proofs.len() >= MAX_OPEN_PROOFS {
                    return Err(Refusal::ConsentRefused);
                }
                proofs.insert(take.0, (proof, WindowId(facts.id), Instant::now()));
                Ok(true)
            }
            Err(fs_core_os::Refusal::Refused(fs_core_os::RefusedReason::NotTrusted)) => Ok(false),
            Err(other) => Err(map::refusal(other)),
        }
    }

    fn grab(&self, facts: &WindowFacts, take: TakeId) -> Result<Grabbed, Refusal> {
        // One proof, one grab: the entry leaves the map here, for this take and this window only.
        let (proof, window, _) = self
            .proofs
            .lock()
            .expect("the proof lock")
            .remove(&take.0)
            .ok_or(Refusal::ConsentRefused)?;
        if window.0 != facts.id {
            return Err(Refusal::WindowChanged);
        }
        let picture = grab(&self.part, proof, &OsTake(take.0)).map_err(map::refusal)?;
        let after = self.part.window_facts(window).map_err(map::refusal)?;
        Ok(Grabbed {
            after: map::facts(window, &after),
            covered: map::covered(&after),
            rgba: map::rgba(picture.pixels()),
        })
    }
}
