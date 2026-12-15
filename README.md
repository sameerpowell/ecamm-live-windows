<h1 align="center">Ecamm Live Windows - Live Streaming and Screen Capture Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-1668b0?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><i>Ecamm Live Windows - live streaming software, screen capture, webcam production, multi-camera broadcasting</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ecamm Live Windows on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Download and Install</h2>

<p align="center">
  <a href="https://sameerpowell.github.io/ecamm-live-windows/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added per-source audio routing in the Mixer panel so each webcam, capture card, and application audio source can be assigned to a separate output bus.
* Fixed a crash when switching between two Display Capture sources while a NDI output was active.
* Improved encoder startup time by roughly 30 percent when streaming to RTMP destinations with hardware encoding enabled.
* Removed the legacy virtual camera driver from the installer, replaced by the signed Virtual Camera 2 component in Settings > Video.
* Added support for importing Stream Deck profiles saved under the new `.ecammprofile` format.

## Recent releases

| Version | Date | Highlights |
|---|---|---|
| 2026.3.1 | 2026-03-18 | Per-source audio routing, Virtual Camera 2, faster encoder start |
| 2026.2.4 | 2026-02-09 | Display Capture crash fix, NDI output stability, Stream Deck profiles |
| 2026.1.0 | 2026-01-14 | New mixer layout, RTMP reconnect logic, H.265 output option |
| 2025.11.2 | 2025-11-20 | Screen Recording permissions prompt fix, scene transition timing |
| 2025.10.1 | 2025-10-07 | Multi-camera grid snapping, guest link invite expiry controls |

## Core features

* Stream to RTMP destinations including YouTube, Twitch, and custom ingest servers.
* Capture full displays, individual windows, and application audio through the Display Capture source.
* Switch between multiple webcams and capture cards in a scene grid with live cropping.
* Route audio through the Mixer panel with per-source volume, mute, and gain controls.
* Record local MP4 and MOV files alongside or instead of a live stream.
* Invite remote guests into a show through browser-based guest links.
* Output program video and audio to other machines over NDI.
* Control scenes, sources, and audio from an Elgato Stream Deck profile.

## Migration from previous versions
​
The 2026 series replaces the legacy virtual camera driver with Virtual Camera 2 and moves scene collections from the old `.ecamm` bundle format to the `.ecammproject` package. Legacy `.ecamm` bundles open in read-only mode and must be saved as `.ecammproject` before editing. The old virtual camera entry disappears from Apps after upgrade, so apps that referenced it by name need to select the Virtual Camera 2 device instead.

Before upgrading, back up your scene collections and settings by using Export Settings from the Settings menu, which writes a `.ecammsettings` file you can keep on a separate drive. After installing 2026.3.1, open Import Settings and point it at that file, then re-save each read-only scene collection as `.ecammproject`. Existing streaming keys, guest link presets, and Stream Deck bindings carry over during import.

## FAQ

### Can I keep streaming to two destinations at once after upgrading to 2026.3.1?

Yes. Multiple RTMP destinations are configured under Settings > Streaming, and each destination can override the video encoder settings set for the primary output.

### Where did the old virtual camera entry go in the Apps list?

The legacy virtual camera driver is no longer installed. Use the Virtual Camera 2 device, which appears after you enable it under Settings > Video.

### Do guest invites created in older versions still work?

Guest links created in 2025 releases remain valid until their configured expiry. New invites created in 2026.3.1 can be set to expire after a fixed duration from the Invite Guest dialog.

### Can I record locally and stream at the same time with different audio routing?

Yes. Recording output can be assigned its own audio bus in the Mixer panel, so the local file and the live stream can carry different source mixes.
​
## Notes

Ecamm and Ecamm Live are trademarks of Ecamm Network, LLC. Screen capture, NDI output, and hardware encoding behavior depend on Windows Display settings and installed graphics drivers. Destination platforms and Stream Deck are trademarks of their respective owners.

<!-- m:c118ae972c -->

