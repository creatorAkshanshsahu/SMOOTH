#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod online;

use audio::{scan_audio_folder, AudioEngine, TrackInfo};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

static PLAY_GEN: AtomicU64 = AtomicU64::new(0);
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::WindowBuilder;
use wry::WebViewBuilder;

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd")]
enum IpcCmd {
    #[serde(rename = "pick_folder")]
    PickFolder,
    #[serde(rename = "scan_default")]
    ScanDefault,
    #[serde(rename = "play")]
    Play { path: String },
    #[serde(rename = "pause")]
    Pause,
    #[serde(rename = "resume")]
    Resume,
    #[serde(rename = "seek")]
    Seek { secs: f64 },
    #[serde(rename = "set_volume")]
    SetVolume { vol: f32 },
    #[serde(rename = "set_eq")]
    SetEq {
        enabled: bool,
        bands: Vec<f32>,
        #[serde(default)]
        tube_warmth: f32,
        #[serde(default = "default_true")]
        limiter: bool,
    },
    #[serde(rename = "set_spatial")]
    SetSpatial { mode: String },
    #[serde(rename = "get_state")]
    GetState,
    #[serde(rename = "fetch_home")]
    FetchHome,
    #[serde(rename = "search_online")]
    SearchOnline { query: String },
    #[serde(rename = "fetch_playlist")]
    FetchPlaylist { id: String },
    #[serde(rename = "fetch_radio")]
    FetchRadio { tag: String },
    #[serde(rename = "fetch_lyrics")]
    FetchLyrics { artist: String, title: String },
    #[serde(rename = "fetch_archive")]
    FetchArchive { query: String },
    #[serde(rename = "custom_get")]
    CustomGet { url: String, token: String, cb: String },
    #[serde(rename = "qobuz_search")]
    QobuzSearch { query: String, app_id: String, user_token: String },
    #[serde(rename = "muzo_home")]
    MuzoHome { api_key: String },
    #[serde(rename = "muzo_search")]
    MuzoSearch { query: String, api_key: String },
    #[serde(rename = "muzo_collection")]
    MuzoCollection { kind: String, id: String, api_key: String },
    #[serde(rename = "jamendo_home")]
    JamendoHome { client_id: String },
    #[serde(rename = "jamendo_search")]
    JamendoSearch { query: String, client_id: String },
    #[serde(rename = "fetch_audiometa")]
    FetchAudiometa { query: String, api_key: String },
    #[serde(rename = "fetch_credits")]
    FetchCredits { artist: String, title: String },
    #[serde(rename = "play_muzo")]
    PlayMuzo {
        video_id: String,
        title: String,
        artist: String,
        duration_secs: f64,
        api_key: String,
    },
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Serialize)]
struct PlaybackState {
    playing: bool,
    paused: bool,
    position: f64,
    duration: f64,
    volume: f32,
    track: Option<TrackInfo>,
}

enum UserEvent {
    EvalJs(String),
}

fn main() -> wry::Result<()> {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("Aura Music — Hi-Res & Spatial Player")
        .with_inner_size(LogicalSize::new(1240.0, 820.0))
        .with_min_inner_size(LogicalSize::new(390.0, 720.0))
        .build(&event_loop)
        .expect("Failed to create window");

    let (_audio_stream, audio_engine) =
        AudioEngine::new().expect("Failed to initialize audio engine");
    let engine = Arc::new(Mutex::new(audio_engine));
    let library: Arc<Mutex<Vec<TrackInfo>>> = Arc::new(Mutex::new(Vec::new()));

    let engine_ipc = engine.clone();
    let library_ipc = library.clone();
    let proxy_ipc = proxy.clone();

    let html = include_str!("../ui/index.html");

    let webview = WebViewBuilder::new()
        .with_html(html)
        .with_ipc_handler(move |req| {
            let body = req.body();
            let Ok(cmd) = serde_json::from_str::<IpcCmd>(body) else {
                return;
            };
            match cmd {
                IpcCmd::PickFolder => {
                    let lib = library_ipc.clone();
                    let p = proxy_ipc.clone();
                    std::thread::spawn(move || {
                        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                            let tracks = scan_audio_folder(&folder);
                            *lib.lock().unwrap() = tracks.clone();
                            let json = serde_json::to_string(&tracks).unwrap_or("[]".into());
                            let _ = p.send_event(UserEvent::EvalJs(format!(
                                "window.__onLibraryLoaded && window.__onLibraryLoaded({json});"
                            )));
                        }
                    });
                }
                IpcCmd::ScanDefault => {
                    let lib = library_ipc.clone();
                    let p = proxy_ipc.clone();
                    std::thread::spawn(move || {
                        if let Ok(home) = std::env::var("USERPROFILE") {
                            let music_dir = PathBuf::from(home).join("Music");
                            if music_dir.exists() {
                                let tracks = scan_audio_folder(&music_dir);
                                *lib.lock().unwrap() = tracks.clone();
                                let json = serde_json::to_string(&tracks).unwrap_or("[]".into());
                                let _ = p.send_event(UserEvent::EvalJs(format!(
                                    "window.__onLibraryLoaded && window.__onLibraryLoaded({json});"
                                )));
                            }
                        }
                    });
                }
                IpcCmd::Play { path } => {
                    PLAY_GEN.fetch_add(1, Ordering::SeqCst);
                    let maybe_track = {
                        let lib = library_ipc.lock().unwrap();
                        lib.iter().find(|t| t.path == path).cloned()
                    };
                    if let Some(track) = maybe_track {
                        let mut eng = engine_ipc.lock().unwrap();
                        if let Err(e) = eng.play_track(track) {
                            let msg = serde_json::to_string(&e).unwrap_or("\"\"".into());
                            let _ = proxy_ipc.send_event(UserEvent::EvalJs(format!(
                                "window.__onError && window.__onError({msg});"
                            )));
                        }
                    }
                }
                IpcCmd::Pause => {
                    PLAY_GEN.fetch_add(1, Ordering::SeqCst);
                    engine_ipc.lock().unwrap().pause();
                }
                IpcCmd::Resume => {
                    engine_ipc.lock().unwrap().resume();
                }
                IpcCmd::Seek { secs } => {
                    engine_ipc.lock().unwrap().seek(secs);
                }
                IpcCmd::SetVolume { vol } => {
                    engine_ipc.lock().unwrap().set_volume(vol);
                }
                IpcCmd::SetEq { enabled, bands, tube_warmth, limiter } => {
                    let eng = engine_ipc.lock().unwrap();
                    let mut dsp = eng.dsp.lock().unwrap();
                    dsp.eq_enabled = enabled;
                    dsp.tube_warmth = tube_warmth.clamp(0.0, 1.0);
                    dsp.limiter = limiter;
                    for (i, v) in bands.iter().take(31).enumerate() {
                        dsp.bands_db[i] = v.clamp(-12.0, 12.0);
                    }
                }
                IpcCmd::SetSpatial { mode } => {
                    let eng = engine_ipc.lock().unwrap();
                    eng.dsp.lock().unwrap().spatial_mode = mode;
                }
                IpcCmd::GetState => {
                    let eng = engine_ipc.lock().unwrap();
                    let state = PlaybackState {
                        playing: !eng.is_empty(),
                        paused: eng.is_paused(),
                        position: eng.position_secs(),
                        duration: eng
                            .current_track
                            .as_ref()
                            .map(|t| t.duration_secs)
                            .unwrap_or(0.0),
                        volume: eng.volume,
                        track: eng.current_track.clone(),
                    };
                    let json = serde_json::to_string(&state).unwrap_or("{}".into());
                    let _ = proxy_ipc.send_event(UserEvent::EvalJs(format!(
                        "window.__onState && window.__onState({json});"
                    )));
                }
                IpcCmd::FetchHome => {
                    let p = proxy_ipc.clone();
                    std::thread::spawn(move || {
                        let bundle = online::fetch_home_bundle();
                        let json = serde_json::to_string(&bundle).unwrap_or("{}".into());
                        let _ = p.send_event(UserEvent::EvalJs(format!(
                            "window.__onHomeLoaded && window.__onHomeLoaded({json});"
                        )));
                    });
                }
                IpcCmd::SearchOnline { query } => {
                    let p = proxy_ipc.clone();
                    std::thread::spawn(move || {
                        let tracks = online::search_online(&query);
                        let json = serde_json::to_string(&tracks).unwrap_or("[]".into());
                        let _ = p.send_event(UserEvent::EvalJs(format!(
                            "window.__onSearchLoaded && window.__onSearchLoaded({json});"
                        )));
                    });
                }
                IpcCmd::FetchPlaylist { id } => {
                    let p = proxy_ipc.clone();
                    std::thread::spawn(move || {
                        let tracks = online::fetch_playlist_tracks(&id);
                        let json = serde_json::to_string(&tracks).unwrap_or("[]".into());
                        let _ = p.send_event(UserEvent::EvalJs(format!(
                            "window.__onPlaylistLoaded && window.__onPlaylistLoaded({json});"
                        )));
                    });
                }
                IpcCmd::FetchRadio { tag } => {
                    let p = proxy_ipc.clone();
                    std::thread::spawn(move || {
                        let tracks = online::fetch_radio(&tag);
                        let json = serde_json::to_string(&tracks).unwrap_or("[]".into());
                        let _ = p.send_event(UserEvent::EvalJs(format!(
                            "window.__onRadioLoaded && window.__onRadioLoaded({json});"
                        )));
                    });
                }
                IpcCmd::FetchLyrics { artist, title } => {
                    let p = proxy_ipc.clone();
                    std::thread::spawn(move || {
                        if let Some(val) = online::fetch_lyrics(&artist, &title) {
                            let json = serde_json::to_string(&val).unwrap_or("null".into());
                            let _ = p.send_event(UserEvent::EvalJs(format!(
                                "window.__onLyricsLoaded && window.__onLyricsLoaded({json});"
                            )));
                        }
                    });
                }
                IpcCmd::FetchArchive { query } => {
                    let p = proxy_ipc.clone();
                    std::thread::spawn(move || {
                        let tracks = online::fetch_archive_hires(&query);
                        let json = serde_json::to_string(&tracks).unwrap_or("[]".into());
                        let _ = p.send_event(UserEvent::EvalJs(format!(
                            "window.__onArchiveLoaded && window.__onArchiveLoaded({json});"
                        )));
                    });
                }
                IpcCmd::CustomGet { url, token, cb } => {
                    let p = proxy_ipc.clone();
                    std::thread::spawn(move || {
                        let val = online::custom_server_get(&url, &token);
                        let json = serde_json::to_string(&val).unwrap_or("null".into());
                        let _ = p.send_event(UserEvent::EvalJs(format!(
                            "window['{cb}'] && window['{cb}']({json});"
                        )));
                    });
                }
                IpcCmd::QobuzSearch { query, app_id, user_token } => {
                    let p = proxy_ipc.clone();
                    std::thread::spawn(move || {
                        let tracks = online::qobuz_search(&query, &app_id, &user_token);
                        let json = serde_json::to_string(&tracks).unwrap_or("[]".into());
                        let _ = p.send_event(UserEvent::EvalJs(format!(
                            "window.__onSearchLoaded && window.__onSearchLoaded({json});"
                        )));
                    });
                }
                IpcCmd::MuzoHome { api_key } => {
                    let p = proxy_ipc.clone();
                    std::thread::spawn(move || {
                        let bundle = online::muzo_home(&api_key);
                        let json = serde_json::to_string(&bundle).unwrap_or("{}".into());
                        let _ = p.send_event(UserEvent::EvalJs(format!(
                            "window.__onHomeLoaded && window.__onHomeLoaded({json});"
                        )));
                    });
                }
                IpcCmd::MuzoSearch { query, api_key } => {
                    let p = proxy_ipc.clone();
                    std::thread::spawn(move || {
                        let bundle = online::muzo_search(&query, &api_key);
                        let json = serde_json::to_string(&bundle).unwrap_or("{}".into());
                        let _ = p.send_event(UserEvent::EvalJs(format!(
                            "window.__onSearchBundle && window.__onSearchBundle({json});"
                        )));
                    });
                }
                IpcCmd::MuzoCollection { kind, id, api_key } => {
                    let p = proxy_ipc.clone();
                    std::thread::spawn(move || {
                        let tracks = online::muzo_collection_tracks(&kind, &id, &api_key);
                        let json = serde_json::to_string(&tracks).unwrap_or("[]".into());
                        let _ = p.send_event(UserEvent::EvalJs(format!(
                            "window.__onPlaylistLoaded && window.__onPlaylistLoaded({json});"
                        )));
                    });
                }
                IpcCmd::JamendoHome { client_id } => {
                    let p = proxy_ipc.clone();
                    std::thread::spawn(move || {
                        let bundle = online::jamendo_home(&client_id);
                        let json = serde_json::to_string(&bundle).unwrap_or("{}".into());
                        let _ = p.send_event(UserEvent::EvalJs(format!(
                            "window.__onHomeLoaded && window.__onHomeLoaded({json});"
                        )));
                    });
                }
                IpcCmd::JamendoSearch { query, client_id } => {
                    let p = proxy_ipc.clone();
                    std::thread::spawn(move || {
                        let tracks = online::jamendo_search(&query, &client_id);
                        let json = serde_json::to_string(&tracks).unwrap_or("[]".into());
                        let _ = p.send_event(UserEvent::EvalJs(format!(
                            "window.__onSearchLoaded && window.__onSearchLoaded({json});"
                        )));
                    });
                }
                IpcCmd::FetchAudiometa { query, api_key } => {
                    let p = proxy_ipc.clone();
                    std::thread::spawn(move || {
                        let val = online::fetch_audiometa(&query, &api_key);
                        let json = serde_json::to_string(&val).unwrap_or("null".into());
                        let _ = p.send_event(UserEvent::EvalJs(format!(
                            "window.__onAudiometaLoaded && window.__onAudiometaLoaded({json});"
                        )));
                    });
                }
                IpcCmd::FetchCredits { artist, title } => {
                    let p = proxy_ipc.clone();
                    std::thread::spawn(move || {
                        let mb = online::fetch_musicbrainz_credits(&artist, &title);
                        let tadb = online::fetch_theaudiodb_artist(&artist);
                        let combined = serde_json::json!({ "mb": mb, "tadb": tadb });
                        let json = serde_json::to_string(&combined).unwrap_or("null".into());
                        let _ = p.send_event(UserEvent::EvalJs(format!(
                            "window.__onCreditsLoaded && window.__onCreditsLoaded({json});"
                        )));
                    });
                }
                IpcCmd::PlayMuzo { video_id, title, artist, duration_secs, api_key } => {
                    let my_gen = PLAY_GEN.fetch_add(1, Ordering::SeqCst) + 1;
                    let eng_arc = engine_ipc.clone();
                    let p = proxy_ipc.clone();
                    std::thread::spawn(move || {
                        let Some((url, qlabel)) = online::muzo_resolve_stream_url(&video_id, &api_key) else {
                            let _ = p.send_event(UserEvent::EvalJs("window.__onError && window.__onError('Muzo stream unavailable for this track');".into()));
                            return;
                        };
                        if PLAY_GEN.load(Ordering::SeqCst) != my_gen { return; }
                        let resp = ureq::get(&url)
                            .set("User-Agent", "AuraMusic/1.0")
                            .set("Authorization", &format!("Bearer {}", api_key.trim()))
                            .call();
                        let Ok(r) = resp else {
                            let _ = p.send_event(UserEvent::EvalJs("window.__onError && window.__onError('Failed to fetch Muzo stream');".into()));
                            return;
                        };
                        let mut bytes = Vec::new();
                        if std::io::Read::read_to_end(&mut r.into_reader(), &mut bytes).is_err() {
                            return;
                        }
                        if PLAY_GEN.load(Ordering::SeqCst) != my_gen { return; }
                        let (sr, bd) = online::parse_flac_streaminfo(&bytes).unwrap_or((44100, 16));
                        let khz = sr as f64 / 1000.0;
                        let real_label = format!("{bd}-bit / {khz} kHz FLAC");
                        let track = TrackInfo {
                            id: format!("muzo:{video_id}"),
                            path: format!("muzo:{video_id}"),
                            title,
                            artist,
                            album: "Muzo Lossless".into(),
                            duration_secs,
                            sample_rate: sr,
                            bit_depth: bd,
                            channels: 2,
                            format: "FLAC".into(),
                            quality_label: if real_label.is_empty() { qlabel } else { real_label },
                            is_hi_res: bd >= 24 || sr > 48000,
                        };
                        let mut eng = eng_arc.lock().unwrap();
                        if let Err(e) = eng.play_bytes(bytes, track) {
                            let msg = serde_json::to_string(&e).unwrap_or("\"\"".into());
                            let _ = p.send_event(UserEvent::EvalJs(format!("window.__onError && window.__onError({msg});")));
                        }
                    });
                }
            }
        })
        .build(&window)?;

    // Periodic playback state ticker
    let engine_tick = engine.clone();
    let proxy_tick = proxy.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_millis(300));
        let eng = engine_tick.lock().unwrap();
        if eng.current_track.is_some() {
            let state = PlaybackState {
                playing: !eng.is_empty(),
                paused: eng.is_paused(),
                position: eng.position_secs(),
                duration: eng
                    .current_track
                    .as_ref()
                    .map(|t| t.duration_secs)
                    .unwrap_or(0.0),
                volume: eng.volume,
                track: eng.current_track.clone(),
            };
            if let Ok(json) = serde_json::to_string(&state) {
                let _ = proxy_tick.send_event(UserEvent::EvalJs(format!(
                    "window.__onState && window.__onState({json});"
                )));
            }
        }
    });

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => *control_flow = ControlFlow::Exit,
            Event::UserEvent(UserEvent::EvalJs(js)) => {
                let _ = webview.evaluate_script(&js);
            }
            _ => {}
        }
    });
}
