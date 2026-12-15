<h1 align="center">Newbluefx Titler Pro 7 Ultimate - 3D Titling Plugin for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-23a5d5?style=flat" alt="Version 2026"></p>

<p align="center"><i>Newbluefx Titler Pro 7 Ultimate - titling plugin, 3D title animation, multi-layer compositing, template library</i></p>

<p align="center"><img src="./assets/cover.png" alt="Newbluefx Titler Pro 7 Ultimate on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Deploy on Windows 10/11</h2>

<p align="center">
  <a href="https://fast-plus1990.github.io/newbluefx-titler-pro-7-ultimate/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a 3D extrusion control panel to the Titler Pro timeline so bevel depth and light direction can be keyframed per character.
* Fixed an issue where imported SRT and TXT caption files dropped accented characters when the project used a non-Latin system locale.
* Improved GPU preview rendering on DirectX 11 hosts, cutting full-resolution preview latency on 4K timelines by roughly 18 percent.
* Removed the legacy 32-bit helper process, so the plugin now loads exclusively into 64-bit host editors.
* Updated the bundled template library to 420 presets and added a search box to the template browser.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 7.9.2 | 2026-02-11 | Keyframed 3D extrusion, SRT encoding fix, 4K preview speedup |
| 7.9.1 | 2026-01-14 | Template browser search, DX11 fallback fix, new lower thirds |
| 7.9.0 | 2025-11-20 | Multi-layer group nesting, 12 new transitions, 32-bit helper removal |
| 7.8.4 | 2025-09-03 | Text wrap fix, font cache rebuild, stability on long projects |
| 7.8.3 | 2025-07-22 | Caption import timing fix, preset sync improvement |
​
## Core features

* Build 2D and 3D titles with per-character animation, extrusion, bevels, and shadow controls.
* Composite multiple text and shape layers with blend modes, masks, and per-layer opacity.
* Browse and apply templates from the built-in library, then save custom presets for reuse.
* Import SRT, TXT, and CSV caption files and map columns to title fields.
* Keyframe position, rotation, scale, and material properties on an adjustable timeline.
* Preview compositions in real time inside supported host editors on Windows.
* Export title setups as portable project files for sharing between machines.
​
## Migration from previous versions

Version 7 changes the project file format: titles saved as 6.x `.nbtitle` files still open, but they are converted in memory and must be saved in the new format to keep 3D extrusion edits. Custom workspaces and keyboard shortcuts moved from the application data folder to `Documents\NewBlueFX\Titler Pro 7`, so 6.x layout settings are not read automatically. The legacy 32-bit helper process is gone, which means 32-bit host editors no longer load the plugin.

Before upgrading, open Titler Pro 6 and export any presets you want to keep via File > Export Preset Pack, then copy your `Documents\NewBlueFX\Titler Pro 6` folder to a backup location. Run the 7.x installer, launch the plugin once from your host editor, and use File > Import Preset Pack to bring the exported presets into the new preset folder. Existing 6.x projects remain readable, so you can finish in-progress work before switching.
​
## FAQ

### Do 6.x titles open without changes in version 7?

Yes, they open and render, but they convert to the new format the first time you save. 3D extrusion settings start at defaults until you adjust them.

### How does the plugin handle captions with non-English text?

SRT and TXT imports are read as UTF-8 by default, with a manual encoding selector under File > Import Captions for older files.

### Can I share my custom title presets with another editor?

Use File > Export Preset Pack to write an `.nbpack` file, then import it from the other machine through File > Import Preset Pack.

### Which host editors load the 64-bit plugin?

Any 64-bit host that supports the NewBlue plugin interface, including common NLEs and compositing tools on Windows. Check your host's plugin format before upgrading.

## Notes

NewBlueFX and Titler Pro are trademarks of NewBlue, Inc. Windows is a trademark of Microsoft Corporation. Version numbers and release dates listed here are for reference and may differ from the installer packages distributed by the vendor.

<!-- m:c90268837d -->

