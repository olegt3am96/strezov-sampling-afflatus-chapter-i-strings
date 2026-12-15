<h1 align="center">Strezov Sampling Afflatus Chapter I Strings - Cinematic String Library for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-2563eb?style=flat" alt="Version 2026"></p>

<p align="center"><i>Strezov Sampling Afflatus Chapter I Strings - cinematic strings, orchestral ensembles, section articulations, Kontakt library</i></p>

<p align="center"><img src="./assets/cover.png" alt="Strezov Sampling Afflatus Chapter I Strings on Windows, reference page banner" width="100%"></p>

<h2 align="center">▶️ Download and Install</h2>

<p align="center">
  <a href="https://olegt3am96.github.io/strezov-sampling-afflatus-chapter-i-strings/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added Adaptive Legato 2.0 with per-section transition timing for all 24 ensemble articulations.
* Fixed a memory spike when loading the full 80-piece ensemble patch in Kontakt 7.10 on Windows 11 24H2.
* Improved disk streaming for the Violas and Celli sustain pools, cutting first-note latency by roughly 40 percent.
* Removed the legacy 16-bit sample paths from the library and dropped the old preset browser panel.
* Updated the bundled Kontakt snapshot set to version 2026.2 and re-indexed all articulation mappings.

## Recent releases

| Version | Date | Highlights |
|---|---|---|
| 2026.2 | 2026-02-11 | Adaptive Legato 2.0, faster sustain streaming, snapshot re-index |
| 2025.4 | 2025-10-03 | NKI batch re-save tool, fixed CC1 smoothing, new divisi presets |
| 2025.2 | 2025-05-22 | Rewritten articulation browser, lower RAM footprint, Windows 11 fixes |
| 2024.4 | 2024-09-15 | Added Bass section shorts, corrected tuning map, faster load times |
| 2024.1 | 2024-02-27 | Section-based ensemble rework, 24-bit sample pools, new mixer routing |

## Core features

* Section-based ensembles covering an 80-piece string orchestra across violins, violas, celli, and basses.
* Articulation set spanning legato, shorts, tremolo, trills, harmonics, and measured phrases.
* Adaptive Legato engine that reacts to playing speed and note intervals.
* Divisi and solo section patches with independent microphone positions.
* Multi-mic mixer with close, room, tree, and ambient channels per section.
* Round-robin and dynamic layers mapped to mod wheel and expression CC.
* Kontakt snapshot presets for common orchestral seating configurations.
* Batch NKI re-save utility for relocating sample content on Windows drives.
​
## Migration from previous versions
​
Version 2026.2 drops the legacy 16-bit sample paths and the old preset browser panel, so any custom NKI files that reference those paths will fail to load until they are re-saved against the 24-bit pools. The settings folder moved from `Documents/Strezov Sampling/Afflatus` to `Documents/Strezov Sampling/Afflatus Chapter I`, and saved snapshot locations changed with it.

Before upgrading, back up your `Documents/Strezov Sampling/Afflatus` folder and export any custom mixer presets. After installing 2026.2, run the NKI batch re-save tool from the library toolbar, then use Import Legacy Snapshots to pull your old presets into the new folder. Confirm each patch loads before deleting the backup.

## FAQ

### Does Afflatus Chapter I Strings require the full version of Kontakt?

Yes. The library runs in Kontakt 7 or later and does not load in the free Kontakt Player.

### Can the microphone positions be rendered separately for mixing?

Yes. Each section patch exposes close, room, tree, and ambient channels, and individual channels can be soloed or muted before export.

### How large is the full library on disk?

The complete 24-bit sample content is roughly 120 GB installed, and the installer supports relocating sample folders to a secondary drive.
​
### Can I use custom mixer presets from an older version?

Saved mixer presets load in 2026.2 only after they are re-saved through the new snapshot manager, because the preset format changed.

## Notes

Strezov Sampling and Afflatus Chapter I Strings are trademarks of Strezov Sampling. Kontakt and Native Instruments are trademarks of Native Instruments GmbH. Windows is a trademark of Microsoft Corporation. This page documents release history and upgrade guidance for the Windows edition only.

<!-- m:8a0476950a -->

