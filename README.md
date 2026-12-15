<h1 align="center">Red Giant Vfx Suite 2026 - Compositing and Keying Plugin Bundle for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-0a7ea4?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Red Giant Vfx Suite 2026 - keying plugins, planar motion tracking, optical glow, lens distortion tools</i></p>

<p align="center"><img src="./assets/cover.png" alt="Red Giant Vfx Suite 2026 on Windows, reference page banner" width="100%"></p>

<h2 align="center">▶️ Get It for Windows 10/11</h2>

<p align="center">
  <a href="https://bigproxydebug.github.io/red-giant-vfx-suite-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added GPU-accelerated rendering for Primatte Keyer in After Effects 2025 and newer, cutting 4K key passes by roughly a third.
* Fixed a crash in Spot Clone Tracker when the tracked source layer was precomposed and renamed mid-session.
* Improved the Optical Glow threshold control so that values above 200 no longer clip highlights in 32-bit float projects.
* Removed the legacy 32-bit installer stub and the deprecated Lens Distortion Matcher preset browser entry.
* Updated the bundled GPU driver check to recognize Intel Arc and Arc Pro adapters on Windows 11 24H2.

## Recent releases
​
| Version | Date | Highlights |
|---|---|---|
| 2026.3 | 2026-02-10 | Primatte GPU render path, Spot Clone crash fix, Arc GPU detection |
| 2026.2 | 2025-11-18 | Optical glow threshold fix, new tracker solver, presets reorganized |
| 2026.1.1 | 2025-09-30 | Host plugin crash fix, license check retry, installer cleanup |
| 2026.1 | 2025-09-09 | 2026 release, 32-bit float pipeline, planar tracker rebuild |
| 2025.4.2 | 2025-06-24 | Keying edge refinement, glow color picker, project load fix |
​
## Core features

* Keys green and blue screens with Primatte Keyer, including spill suppression and light wrap controls.
* Tracks surfaces and points with the planar motion tracker, supporting corner pin and transform output.
* Applies editable glare and bloom with Optical Glow, with color tint and streak controls.
* Matches and corrects lens distortion across plates using the Lens Distortion Matcher and its lens profiles.
* Clones and removes objects with Spot Clone Tracker, following a tracked reference point.
* Composites layers in 32-bit float color and writes back to After Effects and Premiere Pro timelines.
* Ships GPU acceleration for supported effects on Windows 10 and Windows 11.
* Saves and recalls look presets per effect inside the host application's effects panel.

## Migration from previous versions

Projects opened in 2026.x keep effect instances intact, but the legacy Lens Distortion Matcher presets were retired, so any comp relying on the old preset browser entry now loads as a default distortion setup and needs the profile reapplied. Preset folders moved from the per-user documents directory to the shared program data location, and the 32-bit installer stub is gone, so 32-bit host workflows are no longer supported.

Before upgrading, back up your existing preset and license folders on Windows by copying them to a separate drive. Install 2026.3 over the previous install, launch your host once to let the plugin create the new shared preset directory, then copy your saved presets into that new folder and reapply any lens distortion profiles in older comps.

## FAQ

### Do old After Effects projects open with effects intact in 2026.3?
Yes. Effect instances and their parameter values carry over, with the exception of comps that referenced retired lens distortion presets, which load with default values and need the profile set again.

### Can the planar tracker output to multiple layers at once?
The tracker writes a corner pin and a transform to the layer you choose, and you can copy the track to additional layers from the tracker panel.

### Does the suite work with Premiere Pro as well as After Effects?
Primatte Keyer and Optical Glow run in Premiere Pro. Tracking and lens distortion tools are limited to After Effects.

### How do I move my saved effect presets to a new Windows machine?
Copy the shared preset folder from your old drive to the same program data path on the new machine, then restart the host application so the presets appear.

## Notes

Red Giant and Vfx Suite are trademarks of their respective owners. Product names, host application names, and installed tool names are used for identification only. Feature availability follows the version installed on your Windows system.

<!-- m:980d688b52 -->
