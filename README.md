<h1 align="center">Epic Games Realitycapture - Photogrammetry and 3D Reconstruction on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-166534?style=flat&labelColor=24292e" alt="Version 2026"></p>

<p align="center"><i>Epic Games Realitycapture - photogrammetry software, drone image processing, laser scan registration, textured mesh export</i></p>

<p align="center"><img src="./assets/cover.png" alt="Epic Games Realitycapture on Windows, reference page banner" width="100%"></p>

<h2 align="center">✅ Start the Installer</h2>

<p align="center">
  <a href="https://labrainflux.github.io/epic-games-realitycapture/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added native support for importing DJI Zenmuse L2 laser scan data directly into the registration pipeline with automatic georeferencing.
* Improved alignment speed on large aerial datasets by up to 30 percent through a reworked feature-matching thread scheduler.
* Fixed a crash when exporting textured meshes to FBX from models containing more than 500 registered images.
* Removed the legacy Ortho Photo preview pane from the View menu and replaced it with the unified 2D View tab.
* Updated the bundled CUDA runtime to 12.4 for better stability on newer NVIDIA driver branches.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2025.3.0 | 2025-11-18 | Zenmuse L2 support, faster alignment, FBX export fix |
| 2025.2.1 | 2025-09-04 | Registration stability, CUDA 12.2 runtime, 2D View fixes |
| 2025.2.0 | 2025-07-22 | Unified 2D View, control point snapping, faster texturing |
| 2025.1.2 | 2025-04-30 | Laser scan merging fix, OBJ export normalization, UI polish |
| 2025.1.0 | 2025-02-11 | New project format, batch reconstruction queue redesign |

## Core features

* Reconstructs textured meshes from aerial drone image sets and ground-level photo collections.
* Registers laser scan data alongside imagery in a single alignment component.
* Supports control points, ground control imports and georeferencing via coordinate systems.
* Exports to OBJ, FBX, PLY, glTF and 3D Tiles with texture atlas control.
* Builds orthographic maps and digital surface models from registered imagery.
* Runs reconstruction on GPU acceleration with configurable CUDA device selection.
* Provides a batch queue for processing multiple datasets without manual intervention.
* Includes a CLI for scripted alignment, reconstruction and export workflows.
​
## Migration from previous versions

Version 2025.1 introduced a new project file format that stores reconstruction settings in a single project container instead of separate XML sidecar files. Projects created in 2024.x versions open in read-only mode and must be converted before reconstruction can be saved. The legacy Ortho Photo preview pane and its related export presets were removed in 2025.3.0, so any scripts referencing those presets need to target the 2D View export commands instead.

Before upgrading, back up your project folders and export any custom reconstruction presets to a shared location outside the application data directory. After installing the new version, open each existing project once and run File > Convert Project to migrate it to the current format. Custom presets can be re-imported through the Settings dialog under Reconstruction Presets.
​
## FAQ

### Which image formats can be added to a reconstruction?

RealityCapture reads JPEG, TIFF, PNG and RAW formats from most camera and drone manufacturers. EXIF data is parsed automatically for focal length and GPS coordinates, and XMP sidecars are honored when present.

### Can laser scans be combined with drone imagery in one project?

Yes. Register laser scan components and image components in the same reconstruction, then align them together using shared control points or automatic feature matching. Both data types contribute to the final textured mesh.

### How do I move a project to another Windows machine?

Copy the entire project folder, including the project container file and any linked image or scan directories, to the target machine. If absolute paths are stored, relink source data through the Data Sources panel after opening the project.
​
### Does the command line tool cover the full reconstruction pipeline?

The CLI supports alignment, reconstruction, texturing and export commands, so a complete pipeline can be scripted. Interactive steps such as manual control point placement remain limited to the desktop interface.

## Notes

RealityCapture is a trademark of Epic Games, Inc. Windows is a trademark of Microsoft Corporation. This page provides release notes and upgrade guidance for the Windows desktop application. Product names and version numbers referenced here belong to their respective owners.

<!-- m:bec5b2db3e -->

