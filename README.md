# fs-module-screenshots

The screenshots of a person as records of the object host (sheet only, no code of its own). The kind `screenshots` and its generic words (the take words `take.window` and `take.screen` are cards).

The pixels come from the screen part of the OS family (Wayland portal, Windows Graphics Capture); the picture is a record of the module `picture`. The program is `fs-screenshots`.

## Take a window

`fs-shot [--wait SECONDS] [--size WxH] <out.png> -- <program> [args...]` (crate `crates/fs-screenshots-take`, Linux with Xvfb installed).

It starts its own virtual X server (Xvfb) on a free display, runs the program in it, waits (default 8 seconds, screen 1400x900), takes the biggest visible top-level window and writes a PNG of exactly that window.

What it never does:

1. It never touches the person's session: no Wayland, no `DISPLAY` of the person, its own runtime, config, data and cache folders below `/srv/FreeSynergy/.scratch/shot-run/<pid>`, removed at the end; never `/tmp` for its own files.
2. It stops only the two processes it started (the program and Xvfb), by their process handles.
3. It reads no pixel of a window above 64 megapixels.
4. It never writes through a link or onto a folder or special file: the picture goes to a sibling temporary file and is renamed onto the path.

The port is the trait `Display`; the real adapter is `XvfbDisplay` (x11rb), the adapter for rows is `FakeDisplay`.

This repository is built with AI assistance (Claude), reviewed by the FreeSynergy sessions.

License: MIT OR Apache-2.0.
