<h1 align="center">Soundiron Olympus Elements - Orchestral Choir Library on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-1f6feb?style=flat&labelColor=24292e" alt="Version 2026.1"></p>
​
<p align="center"><i>Soundiron Olympus Elements - orchestral choir library, male and female sections, polyphonic legato, vowel morphing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Soundiron Olympus Elements on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Grab the Installer</h2>

<p align="center">
  <a href="https://rosecai2006.github.io/soundiron-olympus-elements/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a vowel morph automation lane to the Performance panel so CC1 can crossfade between all five vowel positions without reopening the editor.
* Fixed a legato retrigger glitch that dropped the first syllable of male section phrases when the new phrase started under 40 ms after the previous release.
* Improved Kontakt disk streaming for the female sections, cutting first-note load time on cold patches from the default sample pool.
* Removed the legacy 16-bit sample folder from the installer, reducing the download and installed footprint on Windows.
* Updated the library to require Kontakt 7.10 or later and refreshed the snapshot presets to the new .nksn format.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-18 | Vowel morph automation lane, legato retrigger fix, smaller installer |
| 2026.1 | 2026-01-09 | Kontakt 7.10 requirement, .nksn snapshots, male section rebalance |
| 2025.4 | 2025-10-22 | Polyphonic legato voice stealing fix, new mixed choir patch |
| 2025.3 | 2025-07-14 | Vowel morph crossfade curve, Windows 11 audio driver fix |
| 2025.2 | 2025-04-03 | Female section sample refresh, preset browser tags |

## Core features

* Male and female choir sections recorded separately and playable as independent or combined patches.
* Polyphonic legato engine that tracks multiple held notes and keeps phrase transitions smooth.
* Vowel morphing across five vowel positions with real-time crossfade control.
* Sustained, marcato, and staccato articulations mapped to keyswitches inside each section patch.
* True sampled releases and round-robin variations for repeated notes.
* Snapshot presets for common cinematic choir balances, recallable from the Kontakt snapshot menu.
* Built-in reverb and stereo width controls in the Performance panel.
* NKI, NKX, and NKS-compatible library structure for Native Access registration.

## Migration from previous versions

Version 2026.2 drops the legacy 16-bit sample folder and moves snapshot presets to the .nksn format. Existing projects that reference the old 16-bit patches will prompt for a missing sample path, and any user-edited snapshot files saved as .nksp must be re-saved from the new preset menu. The library now requires Kontakt 7.10 or later, so hosts still running Kontakt 6 will not load the updated patches.

Before upgrading on Windows, open Native Access, back up your current Olympus Elements content folder and any custom .nksp snapshots to a separate drive, then run the installer and let it register the new library path. After installation, reload each saved project and re-point any missing 16-bit patch references to the corresponding 24-bit patches. Custom snapshots can be imported through the Kontakt snapshot menu once the new library is registered.

## FAQ

### Does Olympus Elements require the full version of Kontakt?

Yes. The library runs in Kontakt 7.10 or later and does not load in the free Kontakt Player.

### Can I use the male and female sections on separate MIDI channels?

Yes. Each section patch loads independently, so you can route male and female sections to different MIDI channels or separate Kontakt instances.

### How does vowel morphing interact with polyphonic legato?

The morph control applies per voice, so each held note follows its own vowel position while legato transitions continue between them.

### Are the marcato and staccato articulations available in the combined choir patch?

Yes. The combined patch exposes the same keyswitch layout as the individual section patches, including marcato and staccato.
​
## Notes

Soundiron and Olympus Elements are trademarks of Soundiron LLC. Kontakt and Native Access are trademarks of Native Instruments GmbH. Windows is a trademark of Microsoft Corporation. This page describes the Windows release of the library and is not affiliated with or endorsed by Soundiron or Native Instruments.

<!-- m:246c756b59 -->

