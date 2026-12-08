use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackInfo {
    pub id: String,
    pub path: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_secs: f64,
    pub sample_rate: u32,
    pub bit_depth: u32,
    pub channels: u32,
    pub format: String,
    pub quality_label: String,
    pub is_hi_res: bool,
}

/// 31-band 1/3-octave ISO audiophile frequencies (Hz)
pub const EQ_FREQS: [f32; 31] = [
    20.0, 25.0, 31.5, 40.0, 50.0, 63.0, 80.0, 100.0, 125.0, 160.0, 200.0, 250.0, 315.0, 400.0,
    500.0, 630.0, 800.0, 1000.0, 1250.0, 1600.0, 2000.0, 2500.0, 3150.0, 4000.0, 5000.0, 6300.0,
    8000.0, 10000.0, 12500.0, 16000.0, 20000.0,
];

#[derive(Debug, Clone)]
pub struct DspSettings {
    pub eq_enabled: bool,
    pub bands_db: [f32; 31],
    pub spatial_mode: String, // "stereo", "atmos", "360"
    pub bass_boost: f32,      // 0.0 .. 1.0
    pub tube_warmth: f32,     // 0.0 .. 1.0
    pub limiter: bool,
}

impl Default for DspSettings {
    fn default() -> Self {
        Self {
            eq_enabled: false,
            bands_db: [0.0; 31],
            spatial_mode: "stereo".to_string(),
            bass_boost: 0.0,
            tube_warmth: 0.0,
            limiter: true,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct BiquadState {
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

#[derive(Clone, Copy)]
struct BiquadCoeffs {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
}

impl BiquadCoeffs {
    fn peaking(freq: f32, sample_rate: f32, q: f32, gain_db: f32) -> Self {
        if gain_db.abs() < 0.05 || freq >= sample_rate * 0.49 {
            return Self {
                b0: 1.0,
                b1: 0.0,
                b2: 0.0,
                a1: 0.0,
                a2: 0.0,
            };
        }
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * std::f32::consts::PI * freq / sample_rate;
        let alpha = w0.sin() / (2.0 * q);
        let cos_w0 = w0.cos();

        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos_w0;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha / a;

        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }

    #[inline]
    fn process(&self, x: f32, s: &mut BiquadState) -> f32 {
        let y = self.b0 * x + self.b1 * s.x1 + self.b2 * s.x2 - self.a1 * s.y1 - self.a2 * s.y2;
        s.x2 = s.x1;
        s.x1 = x;
        s.y2 = s.y1;
        s.y1 = y;
        y
    }
}

/// Real-time 31-band Parametric/Graphic EQ + Tube/Bass + Spatial Virtualizer
pub struct DspSource<S> {
    inner: S,
    dsp: Arc<Mutex<DspSettings>>,
    sample_rate: u32,
    channels: u16,
    ch_idx: u16,
    states: Vec<[BiquadState; 31]>,
    coeffs: [BiquadCoeffs; 31],
    last_bands: [f32; 31],
    eq_enabled: bool,
    spatial_mode: String,
    bass_boost: f32,
    tube_warmth: f32,
    limiter: bool,
    prev_l: f32,
    prev_r: f32,
    counter: usize,
}

impl<S: Source<Item = f32>> DspSource<S> {
    pub fn new(inner: S, dsp: Arc<Mutex<DspSettings>>) -> Self {
        let sample_rate = inner.sample_rate().max(44100);
        let channels = inner.channels().max(1);
        let settings = dsp.lock().unwrap().clone();
        let mut coeffs = [BiquadCoeffs::peaking(1000.0, sample_rate as f32, 2.8, 0.0); 31];
        for (i, &f) in EQ_FREQS.iter().enumerate() {
            coeffs[i] = BiquadCoeffs::peaking(f, sample_rate as f32, 2.8, settings.bands_db[i]);
        }
        Self {
            inner,
            dsp,
            sample_rate,
            channels,
            ch_idx: 0,
            states: vec![[BiquadState::default(); 31]; channels as usize],
            coeffs,
            last_bands: settings.bands_db,
            eq_enabled: settings.eq_enabled,
            spatial_mode: settings.spatial_mode,
            bass_boost: settings.bass_boost,
            tube_warmth: settings.tube_warmth,
            limiter: settings.limiter,
            prev_l: 0.0,
            prev_r: 0.0,
            counter: 0,
        }
    }

    fn refresh_params(&mut self) {
        if let Ok(guard) = self.dsp.try_lock() {
            self.eq_enabled = guard.eq_enabled;
            self.spatial_mode = guard.spatial_mode.clone();
            self.bass_boost = guard.bass_boost;
            self.tube_warmth = guard.tube_warmth;
            self.limiter = guard.limiter;
            if guard.bands_db != self.last_bands {
                self.last_bands = guard.bands_db;
                for (i, &f) in EQ_FREQS.iter().enumerate() {
                    self.coeffs[i] =
                        BiquadCoeffs::peaking(f, self.sample_rate as f32, 2.8, self.last_bands[i]);
                }
            }
        }
    }
}

impl<S: Source<Item = f32>> Iterator for DspSource<S> {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let mut sample = self.inner.next()?;
        self.counter = self.counter.wrapping_add(1);
        if self.counter & 511 == 0 {
            self.refresh_params();
        }

        let ch = (self.ch_idx as usize).min(self.states.len().saturating_sub(1));

        if self.eq_enabled {
            for band in 0..31 {
                if self.last_bands[band].abs() >= 0.05 {
                    sample = self.coeffs[band].process(sample, &mut self.states[ch][band]);
                }
            }
        }

        // Tube Amp soft harmonic saturation
        if self.tube_warmth > 0.01 {
            let drive = 1.0 + self.tube_warmth * 1.8;
            sample = (sample * drive).tanh() / drive.tanh();
        }

        // Subtle spatial widening / binaural crossfeed for Atmos / 360 RA preview on stereo headphones
        if self.channels == 2 && self.spatial_mode != "stereo" {
            let width = if self.spatial_mode == "atmos" { 0.16 } else { 0.22 };
            if ch == 0 {
                let out = sample * (1.0 + width) - self.prev_r * width;
                self.prev_l = sample;
                sample = out;
            } else {
                let out = sample * (1.0 + width) - self.prev_l * width;
                self.prev_r = sample;
                sample = out;
            }
        }

        if self.limiter {
            sample = sample.tanh();
        }

        self.ch_idx = (self.ch_idx + 1) % self.channels;
        Some(sample.clamp(-0.99, 0.99))
    }
}

impl<S: Source<Item = f32>> Source for DspSource<S> {
    fn current_frame_len(&self) -> Option<usize> {
        self.inner.current_frame_len()
    }
    fn channels(&self) -> u16 {
        self.channels
    }
    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }
    fn try_seek(&mut self, pos: Duration) -> Result<(), rodio::source::SeekError> {
        self.inner.try_seek(pos)
    }
}

pub struct AudioEngine {
    stream_handle: OutputStreamHandle,
    sink: Option<Sink>,
    pub dsp: Arc<Mutex<DspSettings>>,
    pub current_track: Option<TrackInfo>,
    pub volume: f32,
}

impl AudioEngine {
    pub fn new() -> Result<(OutputStream, Self), String> {
        let (stream, stream_handle) =
            OutputStream::try_default().map_err(|e| format!("Audio init error: {e}"))?;
        Ok((
            stream,
            Self {
                stream_handle,
                sink: None,
                dsp: Arc::new(Mutex::new(DspSettings::default())),
                current_track: None,
                volume: 0.85,
            },
        ))
    }

    pub fn play_track(&mut self, track: TrackInfo) -> Result<(), String> {
        if let Some(old) = self.sink.take() {
            old.stop();
        }
        let file = File::open(&track.path).map_err(|e| format!("Open failed: {e}"))?;
        let decoder =
            Decoder::new(BufReader::new(file)).map_err(|e| format!("Decode failed: {e}"))?;
        let dsp_source = DspSource::new(decoder.convert_samples::<f32>(), self.dsp.clone());
        let sink =
            Sink::try_new(&self.stream_handle).map_err(|e| format!("Sink failed: {e}"))?;
        sink.set_volume(self.volume);
        sink.append(dsp_source);
        sink.play();
        self.sink = Some(sink);
        self.current_track = Some(track);
        Ok(())
    }

    pub fn play_bytes(&mut self, bytes: Vec<u8>, track: TrackInfo) -> Result<(), String> {
        if let Some(old) = self.sink.take() {
            old.stop();
        }
        let cursor = std::io::Cursor::new(bytes);
        let decoder = Decoder::new(cursor).map_err(|e| format!("FLAC decode failed: {e}"))?;
        let dsp_source = DspSource::new(decoder.convert_samples::<f32>(), self.dsp.clone());
        let sink =
            Sink::try_new(&self.stream_handle).map_err(|e| format!("Sink failed: {e}"))?;
        sink.set_volume(self.volume);
        sink.append(dsp_source);
        sink.play();
        self.sink = Some(sink);
        self.current_track = Some(track);
        Ok(())
    }

    pub fn pause(&self) {
        if let Some(sink) = &self.sink {
            sink.pause();
        }
    }

    pub fn resume(&self) {
        if let Some(sink) = &self.sink {
            sink.play();
        }
    }

    pub fn seek(&self, secs: f64) {
        if let Some(sink) = &self.sink {
            let _ = sink.try_seek(Duration::from_secs_f64(secs.max(0.0)));
        }
    }

    pub fn set_volume(&mut self, vol: f32) {
        self.volume = vol.clamp(0.0, 1.0);
        if let Some(sink) = &self.sink {
            sink.set_volume(self.volume);
        }
    }

    pub fn is_paused(&self) -> bool {
        self.sink.as_ref().map(|s| s.is_paused()).unwrap_or(true)
    }

    pub fn is_empty(&self) -> bool {
        self.sink.as_ref().map(|s| s.empty()).unwrap_or(true)
    }

    pub fn position_secs(&self) -> f64 {
        self.sink
            .as_ref()
            .map(|s| s.get_pos().as_secs_f64())
            .unwrap_or(0.0)
    }
}

pub fn scan_audio_folder(folder: &Path) -> Vec<TrackInfo> {
    let mut tracks = Vec::new();
    let exts = ["flac", "wav", "mp3", "ogg", "m4a", "aac"];

    for entry in WalkDir::new(folder)
        .max_depth(4)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        if !exts.contains(&ext.as_str()) {
            continue;
        }
        if let Some(info) = probe_track(path, &ext) {
            tracks.push(info);
        }
        if tracks.len() >= 250 {
            break;
        }
    }
    tracks
}

fn probe_track(path: &Path, ext: &str) -> Option<TrackInfo> {
    let file = File::open(path).ok()?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    hint.with_extension(ext);

    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .ok()?;

    let mut format = probed.format;
    let track = format.default_track()?;
    let params = &track.codec_params;

    let sample_rate = params.sample_rate.unwrap_or(44100);
    let bit_depth = params.bits_per_sample.unwrap_or(16);
    let channels = params.channels.map(|c| c.count() as u32).unwrap_or(2);
    let duration_secs = match (params.n_frames, params.sample_rate) {
        (Some(frames), Some(sr)) if sr > 0 => frames as f64 / sr as f64,
        _ => 0.0,
    };

    let mut title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown Track")
        .to_string();
    let mut artist = "Local Library".to_string();
    let mut album = path
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown Album")
        .to_string();

    if let Some(meta) = format.metadata().current() {
        for tag in meta.tags() {
            match tag.std_key {
                Some(symphonia::core::meta::StandardTagKey::TrackTitle) => {
                    title = tag.value.to_string();
                }
                Some(symphonia::core::meta::StandardTagKey::Artist) => {
                    artist = tag.value.to_string();
                }
                Some(symphonia::core::meta::StandardTagKey::Album) => {
                    album = tag.value.to_string();
                }
                _ => {}
            }
        }
    }

    let is_hi_res = bit_depth >= 24 || sample_rate > 48000;
    let khz = (sample_rate as f64 / 1000.0).to_string();
    let quality_label = format!("{}-bit / {} kHz {}", bit_depth, khz, ext.to_uppercase());

    Some(TrackInfo {
        id: path.to_string_lossy().to_string(),
        path: path.to_string_lossy().to_string(),
        title,
        artist,
        album,
        duration_secs,
        sample_rate,
        bit_depth,
        channels,
        format: ext.to_uppercase(),
        quality_label,
        is_hi_res,
    })
}
