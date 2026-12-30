# fs-module-screenshots

The screenshots of a person as records of the object host (sheet only, no code of its own). The kind `screenshots` and its generic words (the take words `take.window` and `take.screen` are cards).

The pixels come from the screen part of the OS family (Wayland portal, Windows Graphics Capture); the picture is a record of the module `picture`. The program is `fs-screenshots`.

## Take a window

`fs-shot [--wait SECONDS] [--size WxH] [--work-dir FOLDER] <out.png> -- <program> [args...]` (crate `crates/fs-screenshots-take`, Linux with Xvfb installed).

It starts its own virtual X server (Xvfb) on a free display, runs the program in it, waits (default 8 seconds, screen 1400x900), takes the biggest visible top-level window and writes a PNG of exactly that window.

What it never does:

1. It never touches the person's session: no Wayland, no `DISPLAY` of the person. Its runtime, config, data and cache folders live in `<work folder>/<pid>` (mode 0700) and are removed at the end. The work folder is `--work-dir`, else `fs-shot` below `XDG_RUNTIME_DIR`, else below `XDG_CACHE_HOME`, else `~/.cache`; there is no fixed path.
2. Its Xvfb runs with a random cookie in a file of mode 0600, so no other local user can read the screen or send input. A server on the display number that does not answer to that cookie and whose lock file does not name our Xvfb is never used; the next number is tried.
3. It stops only what it started: the Xvfb and the program with its whole process group.
4. It reads no pixel of a window above 64 megapixels.
5. It never writes through a link (the file or any parent folder) or onto a folder or special file: the picture goes to a sibling temporary file and is renamed onto the path.

The port is the trait `Display`; the real adapter is `XvfbDisplay` (x11rb), the adapter for rows is `FakeDisplay`.

This repository is built with AI assistance (Claude), reviewed by the FreeSynergy sessions.

License: MIT OR Apache-2.0.
