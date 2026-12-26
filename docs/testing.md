# Build and test UltraViolet

For a phone install, [use Violet Store](../README.md#install-from-violet-store). These steps are for contributors.

## Verified on the emulator

We installed [v0.1.0](https://github.com/JSuttHoops/UltraViolet/releases/tag/v0.1.0) through **Store → Search → Get** in a fresh ARM64 VioletOS profile on Windows. The Store receipt matched the release tag, commit, SHA-256 and 1,627,170-byte download. A clean Windows checkout produced the same executable and notices archive.

The app requested camera access after **Open camera**. In **Both** mode it saved a pair from the emulator’s synthetic frame. The album index and both 480 × 640 JPEGs were byte-for-byte identical after a full emulator restart. Handset testing is still pending.

## Standalone checkout

Use Windows with Git, Python 3.12 or newer, pip and a recent stable Rust toolchain (1.89 or newer). Use the MSVC host toolchain with the Visual Studio C++ build tools. From this repository’s root, prepare the SDK before running Cargo.

```powershell
rustup target add aarch64-unknown-linux-musl
python tools/prepare.py
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
python -m unittest discover -s tools -v
python tools/build.py
```

Preparation downloads the [pinned VioletOS SDK](https://github.com/Immortal-Protocols/VioletOS/tree/f463ad0a553aa2a6525db57d155348500a086d3d) and Zig 0.14.1 into the ignored `build/` directory. To reuse a local Git checkout containing that revision, set `VIOLETOS_SRC` before running the script. The build checks the ARM64 executable, size and permission trailer. The installable file is `build/release/ultraviolet-aarch64.elf`.

For a desktop preview, put a sample JPEG you can share at `build/sample.jpg` and run `cargo run --locked --release -- build/preview build/sample.jpg`. The desktop target renders the actual controls to PPM files. It uses the sample as camera input. Only the ARM64 target opens a VioletOS camera.

## Try the camera

The ARM64 emulator uses a synthetic camera frame. Use a disposable profile for erase, upgrade and low-storage tests. Keep test images and device logs out of Git.

- On first launch, choose a film and open the camera. Try denying access and granting it again. Confirm that the app releases the camera when you leave.
- Save one shot in each mode. Check that **Both** makes one library entry with two JPEGs. At 2×, the 480 × 640 emulator frame produces a 240 × 320 crop at the same aspect ratio.
- Create a film, lock a setting, remix the rest and design a canister. Restart and reopen the film. Edit a pair, save a copy and compare the original bytes before and after. Check that restoring a pair recovers both versions.
- Try the timer and cancel it. Check the shutter, film changes and tab transitions with reduced motion on and off. Use a phone to assess color, lens switching, haptics and real capture speed.

### Optional Windows emulator workspace

These commands are specific to a development workspace with `violet.cmd` and the `vdev` Python package. If you use that workspace, place this checkout at `apps/ultraviolet` and run from the workspace root.

```powershell
.\violet.cmd emulator start
.\violet.cmd app dev ultraviolet
.\violet.cmd app test ultraviolet
```

Tap **Open camera** and approve any permission prompt before testing. The [smoke test](../test.json) visits Settings, the introduction and the film shelf without taking a photo. Local builds replace the installed executable, so test the Store download in a separate profile.

To export the emulator library, close the camera and run `python apps/ultraviolet/tools/export.py captures/ultraviolet-roll` with a new destination. The helper copies visible JPEGs, including both halves of each pair, and skips Trash. It leaves guest files alone. The catalog uses `Clean` and the suffix `.clean.jpg` for the unprocessed member of a pair.

## Prepare a Store release

From a standalone checkout with the ARM64 target installed, run the following commands.

```powershell
rustup component add rust-docs
python tools/release.py
```

After changing dependencies, review their licenses and run `python tools/notices.py` to refresh [the notices](../THIRD_PARTY.txt). The release script checks them against the locked dependencies, builds the app and stages three files in `build/release/`.

- `ultraviolet-aarch64.elf` is the standalone app with its camera and audio output request.
- `UltraViolet-notices.zip` contains the app license, dependency notices and runtime credits.
- `SHA256SUMS` covers both downloads.

Attach all three files to a stable GitHub release tagged at the tested commit. Follow the [Violet Store release guide](https://github.com/Immortal-Protocols/VioletOS/blob/main/docs/store-releases.md). Compare the public downloads with the checksums and install through **Get** in a fresh ARM64 profile. Check the Store receipt, then take a pair and reopen it after a restart.
