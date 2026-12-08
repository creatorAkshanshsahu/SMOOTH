# SMOOTH

SMOOTH is a responsive music-player prototype inspired by the supplied mobile and desktop references. The browser preview is dependency-free. An Electron desktop shell and Windows installer configuration are also included.

## Run it

From this directory, start a static server:

```bash
python3 -m http.server 8000 --bind 0.0.0.0
```

Then open the local preview. The app is designed to adapt from a Windows-style desktop layout to a narrow mobile layout.

## Windows desktop shell

On Windows, install the desktop dependencies and start the app:

```bash
npm install
npm start
```

To build a Windows installer:

```bash
npm run dist:win
```

The installer is written to `release/`. `npm run pack:win` creates an unpacked Windows app directory for testing. The Electron shell has isolated preload APIs and blocks remote navigation. This repository contains the build configuration, not a precompiled `.exe`; the installer should be built and tested on Windows before distribution. The `Build Windows installer` GitHub Actions workflow also builds on pushes to this branch, pull requests to `main`, or a manual Actions run, then uploads the `.exe` as a downloadable workflow artifact for 14 days.

## In this prototype

- Responsive Home, Explore, Library, Radio, Pulse DJ, Song Sketch, Equalizer, and Devices screens.
- Import and play browser-supported audio files locally. Files are not uploaded; they are available only for the current browser session.
- A 31-band Web Audio equalizer for imported audio, with a few editable presets.
- Favorites, track navigation, queue, playback progress, and volume controls.
- A scripted DJ conversation with an optional browser-generated speech sample.
- A song-prompt brief composer. It creates text only; it does not generate audio.
- Hi-Res, Dolby Atmos, Android Auto, Android TV, retro widgets, and Windows packaging are represented in the UI, with their integration limits called out.

The demo catalogue is sample interface data and has no attached recordings or streaming provider. The player will ask you to import a local file before it can make sound. No VANTA gateway, third-party IP, community stream endpoint, or provider account token is configured or contacted.

A production streaming catalogue requires provider-approved API access, content playback rights, and a secure OAuth/backend design. Do not put service secrets or shared account tokens in the desktop renderer. Provider-specific integration should use documented, authorized APIs; it is intentionally not wired to private or reverse-engineered endpoints in this prototype.

## Audio and platform limits

A browser can only play formats supported by its own codecs and device. This prototype cannot inspect or guarantee a file's actual bit depth, provide a 24-bit output path, decode or pass through Dolby Atmos, select platform output routes, or connect to a licensed music catalogue. The Atmos switch is illustrative, not an Atmos processor. A production release would need a native audio engine, licensed provider APIs and content rights, and platform-specific decoding/output support.

The Windows title-bar controls work in the Electron shell and are visual-only in the browser preview. Android Auto / TV cards and retro widget selectors remain design surfaces only; this repository does not contain a packaged Windows EXE or native Android app.

## VANTA reference check

The linked [VANTA Music repository](https://github.com/drewk312/VantaMusic) is a public releases/news repository; its README says the app source code is not available. The README describes local FLAC, ALAC, and WAV playback, including FLAC up to 24-bit, and says Spotify/Apple Music sign-in is used to bring playlists and Liked Songs into VANTA's library. It says VANTA only reads that library and does not host, store, sell, or distribute music.

The public repository advertises Dolby Atmos and other spatial formats, but it does **not** document a licensed Hi-Res/Atmos streaming provider or publish the app's decoder/source implementation. So the public material is not evidence that VANTA streams a Hi-Res or Atmos music catalogue from Spotify or Apple Music; those integrations are described as library imports. The exact playback/source path cannot be confirmed from the release-only repository.
