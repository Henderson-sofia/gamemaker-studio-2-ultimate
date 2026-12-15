<h1 align="center">Gamemaker Studio 2 Ultimate - 2D Game Development Environment on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0969da?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Gamemaker Studio 2 Ultimate - 2D game engine, GML scripting, drag and drop editor, multi-platform export</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Gamemaker Studio 2 Ultimate on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Quick Setup for Windows</h2>

<p align="center">
  <a href="https://henderson-sofia.github.io/gamemaker-studio-2-ultimate/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added a new Room Editor layer panel that supports per-layer parallax factors and depth sorting in the same view.
* Fixed a crash in the Sprite Editor when importing Aseprite files with more than 64 frames into an existing sprite.
* Improved the GML compiler so large switch statements over enum values no longer trigger "too many cases" warnings.
* Updated the bundled Android export module to target API level 34 and refreshed its NDK toolchain.
* Removed the deprecated HTML5 Audio Legacy option from Game Options, mixing now always uses the Web Audio path.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.3.1 | 2026-02-19 | Layer panel parallax, Aseprite import fix, Android API 34 |
| 2026.3.0 | 2026-01-28 | New Room Editor, GML enum validation, tilemap brush presets |
| 2026.2.4 | 2025-12-11 | Hotfix for Windows export signing, debugger stack view |
| 2026.2.0 | 2025-11-04 | GML function pages, particle editor rework, asset compressor |
| 2025.4.2 | 2025-09-16 | Font editor kerning pairs, macOS export entitlement fix |

## Core features

* Drag and drop editing for sprites, objects, rooms and events without writing code.
* GML scripting with a code editor, function auto-completion and inline error checking.
* Multi-platform export to Windows, macOS, Linux, Android, iOS and HTML5.
* Sprite Editor with frame timeline, collision mask editing and Aseprite import.
* Room Editor with layers, tilemap painting and object instance placement.
* Built-in debugger with breakpoints, watch variables and step-through execution.
* Local asset repository with project-wide search and dependency tracking.
* Version control integration for Git, with diff views for GML source files.

## Migration from previous versions

Projects saved in version 2025.4 or earlier are converted automatically on first open, moving sprite collision masks into the new mask layer format inside the Room Editor. The Game Options window no longer exposes the HTML5 Audio Legacy toggle, so check any project that relied on it, and custom `.yy` include paths now resolve relative to the project root instead of the installation directory. Two removed export presets for legacy Windows Phone targets are dropped during conversion without blocking the open.

Before upgrading, copy your `%LOCALAPPDATA%\GameMakerStudio2` and `%APPDATA%\GameMakerStudio2` folders to a backup location, then close every open instance. Run the installer from the download page, launch the IDE, and use File > Import Configuration to bring back your export credentials and preferences. Open projects one at a time and let the conversion dialog finish before saving, so the old `.yy` files can be kept alongside the backups if you need to roll back.

## FAQ

### Can I open a project created in the older 2025.4 release without losing my rooms?

Yes. The IDE converts the project copy into the current format on open and keeps a `.backup` folder next to the `.yyp` file. Rename or delete the backup once a project builds and runs cleanly.

### Which GML functions changed behavior in 2026.3?

Enum validation is stricter, and string comparisons against an enum member now raise a compile error where they previously produced a runtime warning. Check the in-IDE release notes page for the short list of renamed arguments in `surface_` and `buffer_` functions.
​
### Do I need to update the Android export module separately?

The module ships with the IDE, so a standard update covers it. If you selected a custom NDK path in Preferences, clear that entry and reopen Game Options so the bundled toolchain is picked up.

### Where does the local asset repository store imported sprites?

Imported assets are written to the project's `sprites` folder and indexed in the `.assetrepo` file at the project root. Moving that file with the project keeps search and dependency tracking working.

## Notes

GameMaker Studio 2 Ultimate and GML are trademarks of their respective owner. This page describes a Windows build distributed independently of the vendor, and it is not affiliated with or endorsed by the trademark holder. Feature names are used for identification only.

<!-- m:70ddd78d33 -->

