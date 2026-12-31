# Changelog

## Unreleased

- First head (AI-written, Claude Sonnet 5.5): the sheet of the kind `screenshots` (records, trash, a human-only delete); built beside the old tool `fs-tool-capture`, unused until the tool wave.
- Crate `fs-screenshots-take` with the tool `fs-shot` (AI-written, Claude Sonnet 5.5): takes a PNG of one program window in a private Xvfb (x11rb capture, `png` encoder), behind a `Display` port with a real and a fake adapter; 64-megapixel cap, no link as output path, temporary file then rename. Workspace `Cargo.toml` added.
- `fs-shot`: the display number is proven ours (our child runs and the lock file holds its pid), the Xvfb runs with a cookie file (0600), the program runs in its own process group that is killed whole, the work folder is `--work-dir` or below the caller's XDG folders (no fixed path), and an output path with a link in any parent folder is refused.
- Crates `fs-module-screenshots-natives` (the pure plan of the word `take.window`: closed refusals, consent before the grab, no record without consent, a failed record trashes the picture) and `fs-module-screenshots-glue` (the `Screen` port over the OS screen part of fs-core-os: one consent proof per take and one grab per proof, a program window found by polling `window_of`), AI-written, Claude Sonnet 5.5. The sheet word itself and the picture adapter follow.
- The sheet word `take.window` (human_only, creates one Screenshot; params label, window or program, wait) with its texts and the generated `catalog/commands.json` (AI-written, Claude Sonnet 5.5).
