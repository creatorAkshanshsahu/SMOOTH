# SMOOTH — Aura Music (Windows `.exe` & Android `.apk`)

Cross-platform Hi-Res & Lossless music player with a **Windows Frosted-Glass Desktop UI** (`windows/`) and an **Obsidian + Acid-Lime Mobile UI** (`android/`).

## Features
- **Lossless & Hi-Res Streaming:** Muzo Data API (`24-bit` / `16-bit` FLAC with `STREAMINFO` parsing), Jamendo FLAC, Internet Archive 24-bit FLAC, Radio Browser FLAC Live Radio, and local FLAC/WAV/MP3 playback.
- **Audio & DSP:** 31-band & 10-band EQ, AutoEQ (`ParametricEQ.txt`) import, Tube Warmth, Limiter, and Stereo / Atmos / 360 RA virtualizer.
- **Metadata & Lyrics:** LRCLIB synced lyrics, MusicBrainz release credits, TheAudioDB artist bios, and Audiometa.io BPM/key support.
- **UI Modes:** Toggle between **Windows .exe** and **Mobile UI** on desktop, plus Retro Player Skins (`circle`, `turntable`, `cassette`) and **AI DJ Pulse**.

## Automated Builds
Every push to `main` runs `.github/workflows/build.yml` and publishes:
- `aura-music.exe` (Windows x64)
- `aura-music-mobile.apk` (Signed Android APK)
