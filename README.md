# UltraViolet

A film camera for VioletOS. Load a roll, tune it in the viewfinder and keep an unprocessed JPEG alongside the developed frame if you like.

**Tested on Windows with the ARM64 VioletOS emulator.** The emulator supplies a synthetic camera image. Real photos in the editor tests came from the library. Handset color, capture speed, lens switching and haptics still need a physical phone.

## Take a photo

On your first launch, swipe through the canisters and choose what to save. **Film** is selected by default. Tap **Open camera** to save your choices. VioletOS then asks for camera access. If you already have a film or photos, the app opens the camera directly.

Tap the canister on the right to browse films, or swipe across the viewfinder to switch films. Hold the photo to compare it with the unprocessed version. The last photo on the left opens your library.

The film shelf and studio show tips on your first visit. To see them again, open **Settings → Field guide → Replay introduction**. Tap Back to leave your choices unchanged.

| Mode | What gets saved |
| --- | --- |
| Both | Two JPEGs from the same frame, grouped together in the library |
| Film | One JPEG with the selected film applied |
| Unprocessed | One JPEG without the film, added grain, creative exposure adjustments or effects |

**Unprocessed** still converts the sensor data to color and saves a JPEG. The app does not save RAW files. In Both mode, the camera encodes each version directly from the same frame.

UltraViolet compresses photos automatically. Tap **Settings → JPEG quality** to cycle through **High (94)**, **Very high (98)** and **Compact (88)**. These are quality settings. File size depends on the scene and film. Changing quality leaves the pixel dimensions alone.

Pinch the finder for 1× to 4× digital zoom, or tap **1×** for steps. Zoom crops pixels. At 2×, a 480 × 640 emulator frame saves at 240 × 320. Use **Full** at 1× to keep the whole frame. Tap the viewfinder to adjust exposure in Film or Both.

The shutter sinks as you press it. Release to take a photo. You’ll hear one click, even when Both saves two files. With the timer on, the click comes at the end of the countdown. Tap the shutter again during the countdown to cancel.

In **Settings**, you can turn **Camera sounds**, **Haptics** and **Animations** on or off independently. VioletOS controls playback volume. Its reduced motion setting also turns off the shutter movement and tab transitions.

## Make a film

Open **Film shelf → + Create** for a randomized starting point, or choose **Customize** on an existing roll. Tap the small gallery button to use a library image as a reference. For pairs, the studio starts with the unprocessed version.

1. Adjust light, color and texture. Lock any sliders you want to keep before tapping **Remix film**. Undo and redo work one gesture at a time.
2. In **Looks**, choose one effect. **Mix** blends it with your base film. **Remix look** changes only that effect. Choose **Original** to remove it.
3. Tap **Next**. Pick the paper, ink and decoration, tap the name and save. Your roll appears under **My films**. You can edit it later or save a variant.

The shelf has eight classic films and seven specialty rolls. Each specialty has its own controls in addition to Mix.

| Look | Controls |
| --- | --- |
| Heat | Five color palettes, heat offset and bands |
| Infrared | Foliage, sky and blush |
| Black & White | Six lens filters, depth and tone |
| Warp | Bend, twist and radius |
| Retro | Glow, color bleed and scan lines |
| Duotone | Shadow hue, light hue and balance |
| Prism | Channel split, angle and falloff |

Heat maps visible brightness to color. Infrared simulates false-color film. Neither measures temperature or captures invisible wavelengths.

## Library

Swipe between photos, pinch to inspect a detail or hold a pair to compare versions. **Edit photo** opens the same film controls plus crop, rotate and flip. **Save copy** preserves the source. **Save as film** keeps the recipe for another shot.

Favorites and Pairs are filters. Trash keeps both versions until you restore or permanently delete the entry. Photos and recipes stay in the app’s local storage. UltraViolet uses the camera and audio output. It has no microphone or network access. Back up your files before uninstalling.

## Build and test

Use a Windows development workspace with Git, Python 3.12 or later, a recent stable Rust toolchain and the VioletOS emulator CLI. Clone this repository as `apps/ultraviolet` and run these commands from the workspace root.

```powershell
rustup target add aarch64-unknown-linux-musl
python apps/ultraviolet/tools/prepare.py
cargo test --locked --manifest-path apps/ultraviolet/Cargo.toml
python -m unittest discover -s apps/ultraviolet/tools -v
python apps/ultraviolet/tools/build.py
```

Preparation fetches the [pinned VioletOS SDK](https://github.com/Immortal-Protocols/VioletOS/tree/f463ad0a553aa2a6525db57d155348500a086d3d) and installs Zig 0.14.1 under the app’s ignored `build/` directory. To reuse a local Git checkout containing that revision, set `VIOLETOS_SRC` to its path first. The checked executable is `apps/ultraviolet/build/release/ultraviolet-aarch64.elf`.

```powershell
.\violet.cmd emulator start
.\violet.cmd app dev ultraviolet
.\violet.cmd app test ultraviolet
```

On a fresh profile, tap **Open camera**. Approve the emulator camera prompt when it appears, including after a test install. The smoke test opens Settings, previews the introduction, cancels it and visits the film shelf without taking a photo.

To copy visible JPEGs from the local emulator, choose a **new** output folder. This includes both halves of a pair and skips Trash. The helper leaves the guest files alone. For compatibility with earlier versions, Unprocessed still uses `Clean` in the catalog and `.clean.jpg` for the second file in a pair.

```powershell
python apps/ultraviolet/tools/export.py captures/ultraviolet-roll
```

[Development notes](AGENTS.md) · [Third-party notices](THIRD_PARTY.txt)
