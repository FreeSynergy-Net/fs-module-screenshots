//! Rows of the adapter over the fake OS screen part (they run only with the rustc cfg `fs_os_fake`, which a test run sets).
#![cfg(fs_os_fake)]

use fs_core_os::kit::{FakeScreen, Window};
use fs_core_os::{ScreenWays, WindowFacts, WindowGrab, WindowOwner, WindowSize, WindowView};
use fs_core_value::ProgramName;
use fs_module_screenshots_natives::{Refusal, Screen, Selector, TakeId};

use fs_module_screenshots_glue::OsScreen;

fn window(owner: WindowOwner, program: &str) -> Window {
    Window {
        facts: WindowFacts::new(
            owner,
            WindowView::Clear,
            WindowGrab::OwnBuffer,
            Some(ProgramName::of_installed(program).expect("program")),
            WindowSize::new(2, 2).expect("size"),
        ),
        grey: 90,
    }
}

fn screen(agrees: bool) -> OsScreen<FakeScreen> {
    let fake = FakeScreen::new(Ok(ScreenWays::new(true, false)))
        .with_window(7, window(WindowOwner::Ours, "fs-notes"))
        .with_window(9, window(WindowOwner::Foreign, "fs-other"));
    OsScreen::new(if agrees { fake } else { fake.person_refuses() })
}

#[test]
fn a_program_is_found_by_its_name_and_a_foreign_window_is_not_ours() {
    let os = screen(true);
    let found = os
        .locate(&Selector::Program {
            name: "fs-notes".into(),
            wait_seconds: 0,
        })
        .expect("found");
    assert_eq!(
        (found.id, found.ours, found.program.as_str()),
        (7, true, "notes")
    );
    assert!(!os.locate(&Selector::Window(9)).expect("facts").ours);
    assert_eq!(
        os.locate(&Selector::Program {
            name: "fs-none".into(),
            wait_seconds: 0
        })
        .unwrap_err(),
        Refusal::UnknownWindow
    );
}

#[test]
fn one_yes_allows_one_grab_for_that_take_only() {
    let os = screen(true);
    let facts = os.locate(&Selector::Window(7)).expect("facts");
    assert_eq!(os.ask(&facts, TakeId([1; 16])), Ok(true));
    assert_eq!(
        os.grab(&facts, TakeId([2; 16])).unwrap_err(),
        Refusal::ConsentRefused
    );
    let got = os.grab(&facts, TakeId([1; 16])).expect("grab");
    assert_eq!(got.rgba.len(), 16);
    assert_eq!(
        os.grab(&facts, TakeId([1; 16])).unwrap_err(),
        Refusal::ConsentRefused
    );
}

#[test]
fn a_no_leaves_no_proof_and_no_pixels() {
    let os = screen(false);
    let facts = os.locate(&Selector::Window(7)).expect("facts");
    assert_eq!(os.ask(&facts, TakeId([3; 16])), Ok(false));
    assert_eq!(
        os.grab(&facts, TakeId([3; 16])).unwrap_err(),
        Refusal::ConsentRefused
    );
}

#[test]
fn a_proof_for_one_window_never_grabs_another() {
    let os = screen(true);
    let ours = os.locate(&Selector::Window(7)).expect("facts");
    let mut other = ours.clone();
    other.id = 9;
    assert_eq!(os.ask(&ours, TakeId([4; 16])), Ok(true));
    assert_eq!(
        os.grab(&other, TakeId([4; 16])).unwrap_err(),
        Refusal::WindowChanged
    );
}

#[test]
fn asked_and_unused_proofs_are_bounded() {
    let os = screen(true);
    let facts = os.locate(&Selector::Window(7)).expect("facts");
    for take in 0..8u8 {
        assert_eq!(os.ask(&facts, TakeId([take; 16])), Ok(true));
    }
    assert_eq!(
        os.ask(&facts, TakeId([99; 16])).unwrap_err(),
        Refusal::ConsentRefused
    );
    // A used proof makes room again.
    os.grab(&facts, TakeId([0; 16])).expect("grab");
    assert_eq!(os.ask(&facts, TakeId([99; 16])), Ok(true));
}
