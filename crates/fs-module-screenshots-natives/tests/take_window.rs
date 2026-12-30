//! Rows of `take.window`, with a fake OS part and a fake picture module.

mod common;

use common::{FakePictures, FakeScreen, facts};
use fs_module_screenshots_natives::WindowFacts;
use fs_module_screenshots_natives::{Call, CallerKind, PictureRef, Refusal, TakeId, take_window};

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
#[test]
fn wrong_buffer_length_never_reaches_the_picture_store() {
    let p = FakePictures::default();
    for len in [399, 401, 0, 800] {
        let mut s = FakeScreen::ok();
        s.len = len;
        assert_eq!(
            take_window(&s, &p, &call(), |_| true),
            Err(Refusal::BadPixels)
        );
    }
    assert_eq!(*p.stored.borrow(), 0);
}
#[test]
fn failed_trash_names_the_orphan() {
    let s = FakeScreen::ok();
    let p = FakePictures {
        trash_fails: true,
        ..FakePictures::default()
    };
    assert_eq!(
        take_window(&s, &p, &call(), |_| false),
        Err(Refusal::RecordFailedPictureOrphaned(PictureRef(
            "p1".into()
        )))
    );
}
#[test]
fn a_window_without_area_is_refused_before_ask() {
    let mut s = FakeScreen::ok();
    s.found = Ok(WindowFacts {
        width: 0,
        ..facts(1, true)
    });
    let p = FakePictures::default();
    assert_eq!(
        take_window(&s, &p, &call(), |_| true),
        Err(Refusal::EmptyWindow)
    );
    assert_eq!(*s.asked.borrow(), 0);
}
#[test]
fn another_program_after_the_grab_is_refused() {
    let mut s = FakeScreen::ok();
    s.after_program = Some("fs-other".into());
    let p = FakePictures::default();
    assert_eq!(
        take_window(&s, &p, &call(), |_| true),
        Err(Refusal::WindowChanged)
    );
    assert_eq!(*p.stored.borrow(), 0);
}
