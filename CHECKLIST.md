# Checklist of fs-module-screenshots

- [ ] Card C6: the module word `take.window` (human_only) as a service over the crate `fs-screenshots-take`, with the consent proof; the Wayland and Windows screen parts are separate heads (cards C1, C2).
- [ ] Card C7: a Wayland-native take through the screen part of the OS family, later (then `fs-shot` is the X-only fallback).
- [ ] Card C8: the interim shell helper `.scratch/bin/shot-window` is deleted when this lands.
- [ ] Card C0: the take words `take.window` and `take.screen` (human_only) as commands of the sheet, with the module service that calls the OS screen part and stores the record; they need a crate (a sheet with commands is a package with a version and a service), so they are not in this head.
- [ ] Card C1: the consent proof of `take.screen`: a field or word input naming the per-use grant of the module `access` (target kind not released yet); the portal's own dialog counts as the person's consent where the OS gives one. Never a stored yes.
- [ ] Card C2: the pixels: the screen part of the OS family (Wayland portal in fs-os-activity-wayland, Windows Graphics Capture in fs-os-windows, no unsafe outside its calls crate); the module calls it and stores only its records.
- [ ] Card C3: copy the code of the old tool `fs-tool-capture` into these homes, then delete it in the tool wave.
- [ ] Card C5: the callers windows and release (the sheet has no code, check only for now).
- [ ] Card C4: `metainfo.xml`, `samples.toml`, `catalog/` and the German text file (Haiku translation).
