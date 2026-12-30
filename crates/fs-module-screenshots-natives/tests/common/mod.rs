//! Fakes for the rows of `take.window`: an OS part and a picture module.

use std::cell::RefCell;

use fs_module_screenshots_natives::{
    Grabbed, PictureRef, Pictures, Refusal, Screen, Selector, TakeId, WindowFacts,
};

pub fn facts(id: u64, ours: bool) -> WindowFacts {
    WindowFacts {
        id,
        title: "t".into(),
        program: "fs-notes".into(),
        ours,
        minimized: false,
        width: 10,
        height: 10,
    }
}

pub struct FakeScreen {
    pub len: usize,
    pub found: Result<WindowFacts, Refusal>,
    pub yes: bool,
    pub covered: bool,
    pub after_id: Option<u64>,
    pub after_program: Option<String>,
    pub asked: RefCell<u32>,
    pub grabbed: RefCell<u32>,
    pub cap: u64,
}
impl FakeScreen {
    pub fn ok() -> Self {
        Self {
            len: 400,
            found: Ok(facts(1, true)),
            yes: true,
            covered: false,
            after_id: None,
            after_program: None,
            asked: 0.into(),
            grabbed: 0.into(),
            cap: 1_000_000,
        }
    }
}
impl Screen for FakeScreen {
    fn max_pixels(&self) -> u64 {
        self.cap
    }
    fn locate(&self, _: &Selector) -> Result<WindowFacts, Refusal> {
        self.found.clone()
    }
    fn ask(&self, _: &WindowFacts, _: TakeId) -> Result<bool, Refusal> {
        *self.asked.borrow_mut() += 1;
        Ok(self.yes)
    }
    fn grab(&self, f: &WindowFacts, _: TakeId) -> Result<Grabbed, Refusal> {
        *self.grabbed.borrow_mut() += 1;
        let mut after = f.clone();
        if let Some(id) = self.after_id {
            after.id = id;
        }
        if let Some(program) = &self.after_program {
            after.program.clone_from(program);
        }
        Ok(Grabbed {
            after,
            covered: self.covered,
            rgba: vec![0; self.len],
        })
    }
}
#[derive(Default)]
pub struct FakePictures {
    pub stored: RefCell<u32>,
    pub trashed: RefCell<u32>,
    pub fail: bool,
    pub trash_fails: bool,
}
impl Pictures for FakePictures {
    fn store(&self, _: u32, _: u32, _: &[u8]) -> Result<PictureRef, Refusal> {
        if self.fail {
            return Err(Refusal::PictureFailed);
        }
        *self.stored.borrow_mut() += 1;
        Ok(PictureRef("p1".into()))
    }
    fn trash(&self, _: &PictureRef) -> Result<(), Refusal> {
        if self.trash_fails {
            return Err(Refusal::PictureFailed);
        }
        *self.trashed.borrow_mut() += 1;
        Ok(())
    }
}
