//! Rows of the take without X: the fake display, the output file and the refusals.

use std::fs;
use std::path::Path;
use std::time::Duration;

use fs_screenshots_take::TakeError;
use fs_screenshots_take::display::WindowInfo;
use fs_screenshots_take::fake::FakeDisplay;
use fs_screenshots_take::take::take_window;

/// A test folder; its path is canonical (no link in it), as the output check wants.
fn folder() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let root = dir.path().canonicalize().unwrap();
    (dir, root)
}

fn program() -> Vec<String> {
    vec!["prog".into()]
}

fn fake(windows: Vec<WindowInfo>) -> FakeDisplay {
    FakeDisplay {
        windows,
        colour: [10, 20, 30],
        ..FakeDisplay::default()
    }
}

fn win(id: u32, width: u32, height: u32) -> WindowInfo {
    WindowInfo { id, width, height }
}

fn decode(path: &Path) -> (png::OutputInfo, Vec<u8>) {
    let mut reader = png::Decoder::new(std::io::BufReader::new(fs::File::open(path).unwrap()))
        .read_info()
        .unwrap();
    let mut bytes = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut bytes).unwrap();
    (info, bytes)
}

#[test]
fn the_biggest_window_becomes_the_png_and_the_display_is_stopped() {
    let (_dir, dir) = folder();
    let out = dir.join("sub/a.png");
    let mut display = fake(vec![win(1, 4, 4), win(2, 6, 3), win(3, 2, 2)]);
    let taken = take_window(&mut display, &out, &program(), Duration::ZERO).unwrap();
    assert_eq!(taken.id, 2);
    let (info, bytes) = decode(&out);
    assert_eq!((info.width, info.height), (6, 3));
    assert_eq!(&bytes[..4], &[30, 20, 10, 255], "red, green, blue, opaque");
    assert_eq!(
        display.calls,
        ["start", "launch prog", "wait", "windows", "image 2", "stop"]
    );
    let names: Vec<_> = fs::read_dir(out.parent().unwrap()).unwrap().collect();
    assert_eq!(names.len(), 1, "no temporary file is left");
}

#[test]
fn a_window_above_the_cap_is_refused_before_pixels_are_read() {
    let (_dir, dir) = folder();
    let out = dir.join("a.png");
    let mut display = fake(vec![win(1, 20_000, 20_000)]);
    let result = take_window(&mut display, &out, &program(), Duration::ZERO);
    assert!(matches!(result, Err(TakeError::TooLarge { .. })));
    assert_eq!(display.images_made, 0);
    assert_eq!(display.calls.last().map(String::as_str), Some("stop"));
    assert!(!out.exists());
}

#[test]
fn no_window_and_a_failing_start_stop_the_display_too() {
    let (_dir, dir) = folder();
    let out = dir.join("a.png");
    let mut empty = fake(vec![]);
    assert!(matches!(
        take_window(&mut empty, &out, &program(), Duration::ZERO),
        Err(TakeError::NoWindow)
    ));
    assert_eq!(empty.calls.last().map(String::as_str), Some("stop"));
    let mut broken = FakeDisplay {
        fail_start: Some("no".into()),
        ..FakeDisplay::default()
    };
    assert!(matches!(
        take_window(&mut broken, &out, &program(), Duration::ZERO),
        Err(TakeError::Display(_))
    ));
    assert_eq!(broken.calls, ["start", "stop"]);
}

#[cfg(unix)]
#[test]
fn a_link_or_a_folder_as_output_is_refused_and_nothing_starts() {
    let (_dir, dir) = folder();
    let target = dir.join("target.txt");
    fs::write(&target, "keep").unwrap();
    let link = dir.join("link.png");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let mut display = fake(vec![win(1, 2, 2)]);
    assert!(matches!(
        take_window(&mut display, &link, &program(), Duration::ZERO),
        Err(TakeError::BadOutput(_))
    ));
    assert!(matches!(
        take_window(&mut display, &dir, &program(), Duration::ZERO),
        Err(TakeError::BadOutput(_))
    ));
    assert_eq!(fs::read_to_string(&target).unwrap(), "keep");
    assert_eq!(display.calls, Vec::<String>::new());
}

#[test]
fn a_regular_file_is_replaced_by_a_rename() {
    let (_dir, dir) = folder();
    let out = dir.join("a.png");
    fs::write(&out, "old").unwrap();
    let mut display = fake(vec![win(1, 2, 2)]);
    take_window(&mut display, &out, &program(), Duration::ZERO).unwrap();
    assert_eq!(decode(&out).0.width, 2);
}

#[cfg(unix)]
#[test]
fn the_run_folder_has_a_private_runtime_dir_and_goes_away() {
    use fs_screenshots_take::run_folder::RunFolder;
    use std::os::unix::fs::PermissionsExt;
    let (_dir, dir) = folder();
    let root = {
        let run = RunFolder::create(&dir).unwrap();
        let mode = fs::metadata(run.root().join("runtime"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o700);
        assert!(
            run.environment()
                .iter()
                .all(|(_, path)| path.starts_with(&dir))
        );
        run.root().to_path_buf()
    };
    assert!(!root.exists());
}

#[cfg(unix)]
#[test]
fn a_link_in_a_parent_folder_is_refused_at_any_level() {
    let (_dir, dir) = folder();
    let real = dir.join("real/deeper");
    fs::create_dir_all(&real).unwrap();
    std::os::unix::fs::symlink(dir.join("real"), dir.join("alias")).unwrap();
    let mut display = fake(vec![win(1, 2, 2)]);
    let through_link = dir.join("alias/deeper/a.png");
    let result = take_window(&mut display, &through_link, &program(), Duration::ZERO);
    assert!(matches!(result, Err(TakeError::BadOutput(_))));
    assert!(!real.join("a.png").exists());
    assert_eq!(display.calls, Vec::<String>::new());
}
