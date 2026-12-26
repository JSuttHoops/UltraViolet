# <img src="docs/media/iris.svg" width="40" height="40" alt="" align="middle"> UltraViolet

UltraViolet is a modern, retro-inspired camera for [VioletOS](https://github.com/Immortal-Protocols/VioletOS). Pick a film preset, make your own roll or keep the scene as you saw it. One press of the shutter can save both the film shot and an unprocessed JPEG.

[![UltraViolet’s viewfinder, film shelf and Heat controls on three Moto G Play 2024 mockups.](docs/media/camera.png)](docs/media/camera.png)

> **A note from the developer**
>
> I’m still waiting for my Violet Phone. I’ve tested UltraViolet in the ARM64 VioletOS emulator on Windows, and I’ll test it on the phone as soon as it arrives. If you have one, I’d love for you to try it and [tell me how it went](https://github.com/JSuttHoops/UltraViolet/issues/new). I’m especially curious about shutter timing, color and switching cameras.

## Install from Violet Store

1. Open **Store** on your Violet Phone and search for **UltraViolet**.
2. Choose **UltraViolet by JSuttHoops** and tap **Get**. If it isn’t listed yet, choose **Add an app** and enter `github.com/JSuttHoops/UltraViolet`.
3. Open UltraViolet, swipe to choose a film and tap **Open camera**. Allow camera access when VioletOS asks.

**Permissions.** Store may display “It uses nothing of the phone.” UltraViolet [uses the camera and audio output](manifest.txt) for photos and sound effects. It requests no network or microphone access.

The [latest release](https://github.com/JSuttHoops/UltraViolet/releases/latest) includes the ARM64 app, checksums and license notices. After you open UltraViolet, its dotted iris appears on Home and in Store if you have a free custom icon slot. It keeps any icon you’ve drawn.

## From the first roll to the first shot

<p align="center">
  <a href="docs/media/choose.gif"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/media/choose.png"><img src="docs/media/choose.gif" width="32%" alt="Swipe from Solstice 200 to Velvet 400, choose Both and open the camera."></picture></a>
  <a href="docs/media/design.gif"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/media/design.png"><img src="docs/media/design.gif" width="32%" alt="Change the paper, ink and decoration on a custom canister, then save the film."></picture></a>
  <a href="docs/media/compare.gif"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/media/compare.png"><img src="docs/media/compare.gif" width="32%" alt="Take a photo in Both mode, open the library and switch between the monochrome and unprocessed versions."></picture></a>
</p>

Tap the canister on the right to browse films, or swipe across the viewfinder to switch rolls. Hold the image to preview the scene without the film. The thumbnail on the left opens your library.

| Mode | What you keep |
| --- | --- |
| **Both** | Two JPEGs from the same frame, grouped in the library |
| **Film** (default) | One JPEG with the selected film applied |
| **Unprocessed** | One JPEG with no added exposure adjustment, grain or film effects |

**Unprocessed** still uses color conversion and JPEG compression. UltraViolet doesn’t save RAW files. In **Both**, each version comes directly from the same camera frame.

Pinch to zoom from 1× to 4× or tap **1×** to step through the zoom levels. Digital zoom crops pixels. Choose **Full** at **1×** for the whole frame. In Film or Both, tap the viewfinder to adjust exposure.

## Make a film

Start with one of eight classic films or seven specialty rolls. On the film shelf, tap **Customize** to change the current roll or **+ Create** for a randomized starting point.

1. **Adjust the image.** Set the light, color and texture. Lock the sliders you like, then tap **Remix film** to try another combination. Use the gallery button to preview it on a photo you already know.
2. **Try a look.** Choose Heat, Infrared, Black & White, Warp, Retro, Duotone or Prism. Each has its own controls. Use **Mix** to blend the effect or **Original** to remove it. Heat and Infrared simulate the look with visible light.
3. **Design the canister.** Tap **Next**, choose the paper, ink and decoration, then name your roll. Find it under **My films** the next time you shoot.

## Keep the original

Open a pair to compare versions. **Edit photo** gives you the film controls plus crop, rotate and flip. **Save copy** leaves the original alone. **Save as film** keeps the recipe for another day.

Photos and films stay in UltraViolet’s local storage. **Trash** keeps both versions of a pair until you restore or permanently erase them. **Back up your photos before uninstalling.** Removing the app also removes its data.

In **Settings**, choose a Graphite or Pearl body, turn on the grid or self-timer, or change **JPEG quality**. High (94) is the default. Very high (98) and Compact (88) change compression without resizing the photo. You can switch sounds, haptics and animations on or off separately. To see the tour again, open **Field guide → Replay introduction**.

## Contribute

See the [build and test guide](docs/testing.md) and [contribution guidelines](CONTRIBUTING.md). We welcome contributions to [VioletOS](https://github.com/Immortal-Protocols/VioletOS) too. Improvements to camera drivers, frame delivery and the emulator help every camera app on the platform.

## License and images

[MIT](LICENSE) © 2026 JSuttHoops and UltraViolet contributors. [Third-party notices](THIRD_PARTY.txt) cover the SDK, fonts and dependencies.

The Rust app rendered the screenshots and GIFs using sample photos. The Moto G Play (2024) frames and status bars are illustrative. The [street by Ralawin60](https://commons.wikimedia.org/wiki/File:Narrow_Urban_Street_with_Mediterranean_Architecture.jpg) and [Amalfi coast by Jan Tielens](https://commons.wikimedia.org/wiki/File:Amalfi_Coast,_Amalfi,_Italy_(Unsplash_a2-FEzCN84Q).jpg) are [CC0](https://creativecommons.org/publicdomain/zero/1.0/). UltraViolet cropped and applied film effects to the examples.
