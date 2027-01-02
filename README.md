<div align="center">

<img src="assets/nixtify-logo.png" width="112" alt="Nixtify logo">

# Nixtify

**Your music. Your space. A native music experience built in Rust.**

[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-367bf5?style=flat-square)](#platform-support)
[![License: MIT](https://img.shields.io/badge/license-MIT-2ea44f?style=flat-square)](LICENSE)
[![Status](https://img.shields.io/badge/status-active%20development-8b5cf6?style=flat-square)](#project-status)

[Features](#features) · [Roadmap](#roadmap) · [License](#license)

</div>

---

## A different kind of music desktop

Nixtify is a native desktop music application built with Rust and GPU-accelerated rendering. It brings streaming playback, your local music collection, rich listening controls, discovery, and deep visual customization into one focused workspace.

The goal is simple: make a music player that feels personal, responsive, expressive, and genuinely useful every day. Nixtify is being developed as an independent project, with its own identity and direction.

> **Development status:** Nixtify is currently being rebranded and reworked. Features described below are present in the imported codebase, but the new Nixtify identity, packaging, and release pipeline are still being completed. There is no official Nixtify release download yet.

## Features

### Playback and your library
- Stream music through Spotify account integration.
- Browse playlists, albums, artists, saved tracks, and listening history.
- Add local music folders and play common formats alongside streamed tracks.
- Queue controls, shuffle modes, crossfade, playback history, and offline-oriented local playback.
- Compact mini-player and full-screen listening views.

### Sound and audio
- Built-in multi-band equalizer with presets.
- Live audio spectrum visualization.
- Pitch and key controls.
- Loudness normalization and per-device audio preferences.
- Native playback pipeline designed for responsive listening.

### Lyrics and discovery
- Timed lyrics with word-level highlighting where timing data is available.
- Romanization support for selected languages.
- Music discovery shelves, recommendations, and followed-artist updates.
- Friend activity and listening insights.

### Personalization
- Custom themes, colors, and layout options.
- Liquid Glass visual mode and a theme gallery.
- JavaScript extensions with a sandboxed runtime.
- Adjustable panels, mini-player layout, and interface preferences.

### Speakers and devices
- Spotify Connect device control.
- Google Cast, Sonos, and DLNA/UPnP casting support where compatible.
- Device-aware audio settings and local-network discovery.

*Availability can vary by platform, account, network, and connected device. Spotify is a third-party service and its own account requirements and terms apply.*


## Platform support

Nixtify currently supports **Windows 10 and Windows 11 only**. Linux and macOS are not supported or tested targets at this stage. Support for additional platforms may be considered in the future, but there is no commitment or schedule. No official Nixtify release download is published yet.

## Roadmap

Nixtify is intended to grow beyond a straight rebrand. Planned work includes:

- Complete Nixtify naming across the app, installer, system integration, and diagnostics.
- A refreshed visual language built around the new Nixtify identity.
- More distinctive playback, library, and discovery experiences.
- Expanded customization and extension capabilities.
- Performance, reliability, accessibility, and Windows compatibility improvements.
- A clean release and update process under the Nixtify project.

Roadmap items are goals, not promises or release commitments. Priorities may change as development progresses.

## Project status

This repository is maintained as an independent Nixtify project. Development happens directly in this repository, and future changes will be shaped by the Nixtify roadmap.

The codebase includes existing third-party components and resources. Their required license notices and attribution are retained in the repository. See [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) and the individual NOTICE files for details.

## License

Nixtify is distributed under the MIT License. The existing MIT copyright and permission notices are preserved in [LICENSE](LICENSE), as required for this derived codebase. Third-party assets and components may be governed by their own terms; those terms continue to apply.
