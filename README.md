<h1 align="center">Ujam Beatmaker Nemesis - Cinematic Percussion Engine on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-e11d48?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Ujam Beatmaker Nemesis - morphing drum layers, cinematic percussion, 20 drum kits, Windows VST plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ujam Beatmaker Nemesis on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Deploy on Windows 10/11</h2>

<p align="center">
  <a href="https://sergeymenon.github.io/ujam-beatmaker-nemesis/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a Morph Depth macro to the Kit page that blends between two loaded kits without switching presets.
* Fixed an audio dropout that occurred when dragging layer sliders while the host transport was running in loop mode.
* Improved kit load times by roughly 40 percent by caching decoded sample data in the local Nemesis cache folder.
* Removed the legacy 32-bit VST2 build from the installer; only 64-bit VST3 and VST2 are installed now.
* Added MIDI learn support for the layer mute and solo buttons in the Kit editor.

## Recent releases

| Version | Date | Highlights |
|---|---|---|
| 2.4.0 | 2026-02-18 | Morph Depth macro, faster kit loading, MIDI learn on layer buttons |
| 2.3.2 | 2026-01-09 | Loop dropout fix, cache cleanup tool, updated installer |
| 2.3.1 | 2025-11-21 | Crash fix on preset rename, snare layer panning correction |
| 2.3.0 | 2025-10-07 | Two new kits, per-layer pitch envelope, VST3 preset browser |
| 2.2.4 | 2025-08-26 | Reduced memory use, fixed HiDPI scaling, new factory patterns |

## Core features

* Ships with 20 kits organized into cinematic, industrial, and hybrid categories.
* Combines two drum layers per kit with a morph control for blending attack and body.
* Runs as a 64-bit VST3 and VST2 plugin inside Windows digital audio workstations.
* Includes a step sequencer with per-layer velocity, swing, and pattern chaining.
* Stores user presets in the Nemesis Presets folder under the Windows Documents directory.
* Supports MIDI learn for kit macros, layer parameters, and transport-synced pattern changes.
* Provides per-layer pitch envelopes, filter, and saturation controls in the Kit editor.
* Exports patterns as MIDI files for drag and drop into a host arrangement.
​
## Migration from previous versions

Version 2.4.0 drops the 32-bit VST2 build, so projects that referenced the 32-bit plugin will need the 64-bit equivalent loaded instead. Preset files from 2.3.x load without conversion, but preset folders moved from the plugin directory to Documents\Ujam\Nemesis Presets. Any custom kits saved inside the old plugin folder are not detected until moved.

Before upgrading, back up the old plugin folder and copy your custom kits and presets into Documents\Ujam\Nemesis Presets. Then run the 2.4.0 installer, which removes the 32-bit files and registers the 64-bit VST3. Open your host, rescan the plugin list, and reload projects that used the 32-bit build after swapping in the 64-bit plugin.
​
## FAQ

### Do my old 2.3.x presets load in 2.4.0?

Yes. Preset files from 2.3.x open without conversion once they are in Documents\Ujam\Nemesis Presets. Only the folder location changed.

### Why does my host no longer list the 32-bit plugin?

The 32-bit VST2 build was removed in 2.4.0. Rescan the plugin list and load the 64-bit VST3 or VST2 version instead.

### Where does Nemesis store decoded sample data?

Decoded sample data is cached in the local Nemesis cache folder under your Windows user profile. The 2.3.2 installer includes a cleanup tool for this cache.

### Can I export patterns to use outside the plugin?

Yes. Patterns export as standard MIDI files from the sequencer page and can be dragged into any host arrangement.

## Notes

Ujam and Beatmaker Nemesis are trademarks of UJAM Music Technology GmbH. Windows is a trademark of Microsoft Corporation. Plugin formats and host compatibility are determined by the respective vendors.

<!-- m:dcb09c0f5c -->
