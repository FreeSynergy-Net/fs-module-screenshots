//! Rows of `take.window`, with a fake OS part and a fake picture module.

use std::cell::RefCell;

use fs_module_screenshots_natives::{
    Call, CallerKind, Grabbed, PictureRef, Pictures, Refusal, Screen, Selector, TakeId,
    WindowFacts, take_window,
};

fn facts(id: u64, ours: bool) -> WindowFacts {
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

struct FakeScreen {
    found: Result<WindowFacts, Refusal>,
    yes: bool,
    covered: bool,
    after_id: Option<u64>,
    asked: RefCell<u32>,
    grabbed: RefCell<u32>,
    cap: u64,
}
impl FakeScreen {
    fn ok() -> Self {
        Self {
            found: Ok(facts(1, true)),
            yes: true,
            covered: false,
            after_id: None,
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
        Ok(Grabbed {
            after,
            covered: self.covered,
            rgba: vec![0; 400],
        })
    }
}
#[derive(Default)]
struct FakePictures {
    stored: RefCell<u32>,
    trashed: RefCell<u32>,
    fail: bool,
}
impl Pictures for FakePictures {
    fn store(&self, _: u32, _: u32, _: &[u8]) -> Result<PictureRef, Refusal> {
        if self.fail {
            return Err(Refusal::PictureFailed);
        }
        *self.stored.borrow_mut() += 1;
        Ok(PictureRef("p1".into()))
    }
    fn trash(&self, _: &PictureRef) {
        *self.trashed.borrow_mut() += 1;
    }
}
fn call() -> Call {
    Call {
        caller: CallerKind::Person,
        actor: "a".into(),
        label: "shot".into(),
        window: Some(1),
        program: None,
        wait_seconds: None,
        moment: 5,
        take: TakeId([1; 16]),
    }
}

#[test]
fn takes_with_facts_from_the_os() {
    let (s, p) = (FakeScreen::ok(), FakePictures::default());
    let t = take_window(&s, &p, &call(), |_| true).unwrap();
    assert_eq!(
        (t.window, t.program.as_str(), t.taker.as_str()),
        (1, "fs-notes", "a")
    );
}
#[test]
fn ai_caller_is_refused_before_anything() {
    let (s, p) = (FakeScreen::ok(), FakePictures::default());
    let mut c = call();
    c.caller = CallerKind::Ai;
    assert_eq!(take_window(&s, &p, &c, |_| true), Err(Refusal::NotAPerson));
    assert_eq!(*s.asked.borrow(), 0);
}
#[test]
fn foreign_window_is_refused_without_ask() {
    let mut s = FakeScreen::ok();
    s.found = Ok(facts(1, false));
    let p = FakePictures::default();
    assert_eq!(
        take_window(&s, &p, &call(), |_| true),
        Err(Refusal::NotOurWindow)
    );
    assert_eq!(*s.asked.borrow(), 0);
}
#[test]
fn no_consent_captures_nothing_and_writes_nothing() {
    let mut s = FakeScreen::ok();
    s.yes = false;
    let p = FakePictures::default();
    assert_eq!(
        take_window(&s, &p, &call(), |_| panic!("no record")),
        Err(Refusal::ConsentRefused)
    );
    assert_eq!((*s.grabbed.borrow(), *p.stored.borrow()), (0, 0));
}
#[test]
fn too_big_is_refused_before_ask() {
    let mut s = FakeScreen::ok();
    s.cap = 99;
    let p = FakePictures::default();
    assert_eq!(take_window(&s, &p, &call(), |_| true), Err(Refusal::TooBig));
    assert_eq!(*s.asked.borrow(), 0);
}
#[test]
fn consent_for_a_does_not_take_b() {
    let mut s = FakeScreen::ok();
    s.after_id = Some(2);
    let p = FakePictures::default();
    assert_eq!(
        take_window(&s, &p, &call(), |_| true),
        Err(Refusal::WindowChanged)
    );
    assert_eq!(*p.stored.borrow(), 0);
}
#[test]
fn popup_during_the_grab_never_reaches_the_picture() {
    let mut s = FakeScreen::ok();
    s.covered = true;
    let p = FakePictures::default();
    assert_eq!(
        take_window(&s, &p, &call(), |_| true),
        Err(Refusal::WindowChanged)
    );
    assert_eq!(*p.stored.borrow(), 0);
}
#[test]
fn failed_record_trashes_the_picture() {
    let (s, p) = (FakeScreen::ok(), FakePictures::default());
    assert_eq!(
        take_window(&s, &p, &call(), |_| false),
        Err(Refusal::RecordFailed)
    );
    assert_eq!((*p.stored.borrow(), *p.trashed.borrow()), (1, 1));
}
#[test]
fn params_are_checked() {
    let (s, p) = (FakeScreen::ok(), FakePictures::default());
    let mut c = call();
    c.window = None;
    assert_eq!(take_window(&s, &p, &c, |_| true), Err(Refusal::NoSelector));
    c.window = Some(1);
    c.program = Some("x".into());
    assert_eq!(
        take_window(&s, &p, &c, |_| true),
        Err(Refusal::BothSelectors)
    );
    let mut c = call();
    c.wait_seconds = Some(1);
    assert_eq!(take_window(&s, &p, &c, |_| true), Err(Refusal::BadWait));
    let mut c = call();
    c.window = None;
    c.program = Some("x".into());
    c.wait_seconds = Some(61);
    assert_eq!(take_window(&s, &p, &c, |_| true), Err(Refusal::BadWait));
    let mut c = call();
    c.label = String::new();
    assert_eq!(take_window(&s, &p, &c, |_| true), Err(Refusal::BadLabel));
}
