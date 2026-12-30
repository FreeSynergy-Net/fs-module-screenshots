//! One real row: an own Xvfb and a window of `xmessage`; skipped (and says so) when either is not installed.

#![cfg(unix)]

use std::time::Duration;

use fs_screenshots_take::take::take_window;
use fs_screenshots_take::x11::XvfbDisplay;

fn installed(name: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|path| std::env::split_paths(&path).any(|dir| dir.join(name).is_file()))
}

#[test]
fn xvfb_and_xmessage_give_a_png_of_the_message_window_only() {
    if !installed("Xvfb") || !installed("xmessage") {
        eprintln!("SKIPPED: Xvfb or xmessage is not installed");
        return;
    }
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let root = dir.path().canonicalize().unwrap();
    let out = root.join("window.png");
    let run = root.join("run");
    let mut display = XvfbDisplay::new(&run, (1000, 800)).unwrap();
    let program = vec!["xmessage".to_string(), "hello".to_string()];
    let window = take_window(&mut display, &out, &program, Duration::from_secs(2)).unwrap();
    assert!(
        window.width < 1000 && window.height < 800,
        "the window, not the whole screen: {window:?}"
    );
    let info = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(&out).unwrap()))
        .read_info()
        .unwrap()
        .info()
        .clone();
    assert_eq!((info.width, info.height), (window.width, window.height));
}
