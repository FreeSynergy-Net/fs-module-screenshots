# Changelog

## Unreleased

- First head (AI-written, Claude Sonnet 5.5): the sheet of the kind `screenshots` (records, trash, a human-only delete); built beside the old tool `fs-tool-capture`, unused until the tool wave.
- Crate `fs-screenshots-take` with the tool `fs-shot` (AI-written, Claude Sonnet 5.5): takes a PNG of one program window in a private Xvfb (x11rb capture, `png` encoder), behind a `Display` port with a real and a fake adapter; 64-megapixel cap, no link as output path, temporary file then rename. Workspace `Cargo.toml` added.
