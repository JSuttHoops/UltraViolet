# Working on UltraViolet

This repository is the native VioletOS app `ultraviolet`. Keep that ID stable so an upgrade finds the existing roll. Follow the [build and testing guide](docs/testing.md). The ARM64 build uses the SDK pinned in `tools/prepare.py`. Change app code here and leave the cached OS checkout alone.

## Code map

- `src/device.rs` owns camera permission, input, the system keyboard and foreground lifetime. Release the camera when the finder closes.
- `src/app/intro.rs` and `src/ui/intro.rs` handle the first launch and film tips. Keep existing installs on the camera and defer camera access until **Open camera** on a new install.
- `tools/foley.rs` renders the short sounds at build time. The device sends the selected cue to the system audio output and uses the VioletOS haptics API.
- `src/draw/rail.rs` moves the selected tab. `src/ui/transition.rs` reuses the displayed frame during switches and capture. Keep touch targets fixed and honor reduced motion. Run `tests/motion.rs` to compare partial updates with full redraws.
- `src/draw/typeface.rs` renders the pinned SDK fonts on demand. Release the glyph cache on suspension and low memory. For changes to fonts or the ARM64 allocator, measure how long it takes to open the camera, switch films and open a JPEG in the emulator.
- `src/sensor.rs` handles camera packets. `src/image.rs` owns framing and JPEG conversion. Keep creative processing out of both.
- `src/film.rs` and `src/effects.rs` develop a frame. A recipe contains data and one optional effect. Preserve existing codes and supply compatible defaults for new fields.
- `src/studio.rs`, `src/control.rs` and `src/ui/scale.rs` share the slider ranges, touch mapping and drawing. Use the same recipe in previews and exports.
- `src/store.rs` writes JPEGs before committing their album entry. Keep pairs together. `src/app/photos.rs` loads photos on one worker and discards canceled requests.
- `src/preview.rs` runs the real UI against local JPEGs on a desktop. Its inputs and outputs stay out of the device build.

## Before handing off

Run the Rust and Python tests, build the ARM64 executable and exercise the changed path in the emulator. After dependency changes, review licenses, regenerate `THIRD_PARTY.txt` with `python tools/notices.py` from the app root and run the same command with `--check`.

For a camera or editor change, verify Both, Film and Unprocessed, compare the original bytes after saving a copy, and reopen a custom film after restarting. For a UI change, inspect the 720 × 1600 capture with the system status bar visible. Distinguish emulator observations from physical phone tests.

This repository is public. Keep personal photos, raw captures, emulator state, SDK copies, executables, local paths and credentials out of Git. Use synthetic frames or licensed sample images in a disposable profile. Only include reviewed documentation media in `docs/media/` and credit the source. Publish the checked ARM64 executable through GitHub Releases.
