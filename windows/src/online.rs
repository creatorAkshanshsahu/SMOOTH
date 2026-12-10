use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnlineTrack {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub cover: String,
    pub duration_secs: f64,
    pub stream_url: String,
    pub source: String,       // "Audius" | "Deezer" | "Radio"
    pub quality_label: String,
    pub badge: String,        // "FULL" | "320K" | "RADIO"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnlinePlaylist {
    pub id: String,
    pub title: String,
    pub creator: String,
    pub cover: String,
    pub nb_tracks: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnlineArtist {
    pub id: String,
    pub name: String,
    pub picture: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HomeBundle {
    pub tracks: Vec<OnlineTrack>,
    pub playlists: Vec<OnlinePlaylist>,
    pub albums: Vec<OnlinePlaylist>,
    pub artists: Vec<OnlineArtist>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchBundle {
    pub tracks: Vec<OnlineTrack>,
    pub albums: Vec<OnlinePlaylist>,
    pub playlists: Vec<OnlinePlaylist>,
    pub artists: Vec<OnlineArtist>,
}

fn get_json(url: &str) -> Option<Value> {
    let resp = ureq::get(url)
        .set("User-Agent", "AuraMusic/0.1")
        .call()
        .ok()?;
    resp.into_json::<Value>().ok()
}

fn enc(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char)
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn parse_deezer_tracks(arr: &[Value]) -> Vec<OnlineTrack> {
    arr.iter()
        .filter_map(|t| {
            let title = t.get("title")?.as_str()?.to_string();
            let id = t.get("id")?.to_string();
            let artist = t
                .get("artist")
                .and_then(|a| a.get("name"))
                .and_then(|n| n.as_str())
                .unwrap_or("Unknown")
                .to_string();
            let album = t
                .get("album")
                .and_then(|a| a.get("title"))
                .and_then(|n| n.as_str())
                .unwrap_or("")
                .to_string();
            let cover = t
                .get("album")
                .and_then(|a| a.get("cover_medium").or_else(|| a.get("cover")))
                .and_then(|c| c.as_str())
                .unwrap_or("")
                .to_string();
            let preview = t.get("preview").and_then(|p| p.as_str()).unwrap_or("").to_string();
            let dur = t.get("duration").and_then(|d| d.as_f64()).unwrap_or(30.0);
            if preview.is_empty() {
                return None;
            }
            Some(OnlineTrack {
                id: format!("dz:{id}"),
                title,
                artist,
                album,
                cover,
                duration_secs: dur,
                stream_url: preview,
                source: "Deezer Preview".to_string(),
                quality_label: "Deezer · 30s Preview".to_string(),
                badge: "PREVIEW".to_string(),
            })
        })
        .collect()
}

fn parse_audius_tracks(arr: &[Value]) -> Vec<OnlineTrack> {
    arr.iter()
        .filter_map(|t| {
            let id = t.get("id")?.as_str()?.to_string();
            let title = t.get("title")?.as_str()?.to_string();
            let artist = t
                .get("user")
                .and_then(|u| u.get("name"))
                .and_then(|n| n.as_str())
                .unwrap_or("Independent Artist")
                .to_string();
            let cover = t
                .get("artwork")
                .and_then(|a| a.get("480x480").or_else(|| a.get("150x150")))
                .and_then(|c| c.as_str())
                .unwrap_or("")
                .to_string();
            let dur = t.get("duration").and_then(|d| d.as_f64()).unwrap_or(180.0);
            Some(OnlineTrack {
                id: format!("au:{id}"),
                title,
                artist,
                album: t
                    .get("genre")
                    .and_then(|g| g.as_str())
                    .unwrap_or("Audius")
                    .to_string(),
                cover,
                duration_secs: dur,
                stream_url: format!(
                    "https://api.audius.co/v1/tracks/{id}/stream?app_name=AuraMusic"
                ),
                source: "Audius".to_string(),
                quality_label: "320 kbps Full Stream".to_string(),
                badge: "FULL 320K".to_string(),
            })
        })
        .collect()
}

pub fn fetch_home_bundle() -> HomeBundle {
    let mut tracks = Vec::new();
    let mut playlists = Vec::new();
    let mut artists = Vec::new();

    std::thread::scope(|s| {
        let h_audius = s.spawn(|| {
            let mut list = Vec::new();
            if let Some(v) = get_json("https://api.audius.co/v1/tracks/trending?app_name=AuraMusic&limit=10") {
                if let Some(arr) = v.get("data").and_then(|d| d.as_array()) {
                    list.extend(parse_audius_tracks(arr));
                }
            }
            list
        });
        let h_itunes = s.spawn(fetch_itunes_charts);
        let h_dz_t = s.spawn(|| {
            let mut list = Vec::new();
            if let Some(v) = get_json("https://api.deezer.com/chart/0/tracks?limit=12") {
                if let Some(arr) = v.get("data").and_then(|d| d.as_array()) {
                    list.extend(parse_deezer_tracks(arr));
                }
            }
            list
        });
        let h_dz_p = s.spawn(|| {
            let mut list = Vec::new();
            if let Some(v) = get_json("https://api.deezer.com/chart/0/playlists?limit=8") {
                if let Some(arr) = v.get("data").and_then(|d| d.as_array()) {
                    for p in arr {
                        if let (Some(id), Some(title)) = (p.get("id"), p.get("title").and_then(|s| s.as_str())) {
                            list.push(OnlinePlaylist {
                                id: id.to_string(),
                                title: title.to_string(),
                                creator: p.get("user").and_then(|u| u.get("name")).and_then(|n| n.as_str()).unwrap_or("Curated").to_string(),
                                cover: p.get("picture_medium").and_then(|c| c.as_str()).unwrap_or("").to_string(),
                                nb_tracks: p.get("nb_tracks").and_then(|n| n.as_u64()).unwrap_or(0),
                            });
                        }
                    }
                }
            }
            list
        });
        let h_dz_a = s.spawn(|| {
            let mut list = Vec::new();
            if let Some(v) = get_json("https://api.deezer.com/chart/0/artists?limit=10") {
                if let Some(arr) = v.get("data").and_then(|d| d.as_array()) {
                    for a in arr {
                        if let (Some(id), Some(name)) = (a.get("id"), a.get("name").and_then(|s| s.as_str())) {
                            list.push(OnlineArtist {
                                id: id.to_string(),
                                name: name.to_string(),
                                picture: a.get("picture_medium").and_then(|c| c.as_str()).unwrap_or("").to_string(),
                            });
                        }
                    }
                }
            }
            list
        });

        tracks.extend(h_itunes.join().unwrap_or_default());
        tracks.extend(h_audius.join().unwrap_or_default());
        tracks.extend(h_dz_t.join().unwrap_or_default());
        playlists.extend(h_dz_p.join().unwrap_or_default());
        artists.extend(h_dz_a.join().unwrap_or_default());
    });

    // If Deezer artists/playlists are geo-blocked, derive unique artists from loaded tracks
    if artists.is_empty() {
        let mut seen = std::collections::HashSet::new();
        for t in &tracks {
            if seen.insert(t.artist.clone()) {
                artists.push(OnlineArtist {
                    id: t.id.clone(),
                    name: t.artist.clone(),
                    picture: t.cover.clone(),
                });
                if artists.len() >= 10 { break; }
            }
        }
    }

    HomeBundle {
        tracks,
        playlists,
        albums: Vec::new(),
        artists,
    }
}

pub fn search_online(query: &str) -> Vec<OnlineTrack> {
    let q = enc(query.trim());
    if q.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    std::thread::scope(|s| {
        let h_it = s.spawn(|| {
            let mut list = Vec::new();
            if let Some(v) = get_json(&format!("https://itunes.apple.com/search?term={q}&entity=song&limit=16")) {
                if let Some(arr) = v.get("results").and_then(|r| r.as_array()) {
                    for t in arr {
                        let Some(title) = t.get("trackName").and_then(|x| x.as_str()) else { continue };
                        let Some(preview) = t.get("previewUrl").and_then(|x| x.as_str()) else { continue };
                        let id = t.get("trackId").map(|x| x.to_string()).unwrap_or_default();
                        let cover = t.get("artworkUrl100").and_then(|x| x.as_str()).unwrap_or("").replace("100x100", "600x600");
                        list.push(OnlineTrack {
                            id: format!("it:{id}"),
                            title: title.to_string(),
                            artist: t.get("artistName").and_then(|x| x.as_str()).unwrap_or("Apple Music").to_string(),
                            album: t.get("collectionName").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                            cover,
                            duration_secs: t.get("trackTimeMillis").and_then(|m| m.as_f64()).unwrap_or(30000.0) / 1000.0,
                            stream_url: preview.to_string(),
                            source: "iTunes / Apple".to_string(),
                            quality_label: "Apple AAC · Preview".to_string(),
                            badge: "APPLE".to_string(),
                        });
                    }
                }
            }
            list
        });
        let h_au = s.spawn(|| {
            let mut list = Vec::new();
            if let Some(v) = get_json(&format!(
                "https://api.audius.co/v1/tracks/search?query={q}&app_name=AuraMusic&limit=12"
            )) {
                if let Some(arr) = v.get("data").and_then(|d| d.as_array()) {
                    list.extend(parse_audius_tracks(arr));
                }
            }
            list
        });
        let h_dz = s.spawn(|| {
            let mut list = Vec::new();
            if let Some(v) = get_json(&format!("https://api.deezer.com/search?q={q}&limit=12")) {
                if let Some(arr) = v.get("data").and_then(|d| d.as_array()) {
                    list.extend(parse_deezer_tracks(arr));
                }
            }
            list
        });
        out.extend(h_it.join().unwrap_or_default());
        out.extend(h_au.join().unwrap_or_default());
        out.extend(h_dz.join().unwrap_or_default());
    });
    out
}

pub fn fetch_playlist_tracks(playlist_id: &str) -> Vec<OnlineTrack> {
    let url = format!("https://api.deezer.com/playlist/{playlist_id}/tracks?limit=35");
    if let Some(v) = get_json(&url) {
        if let Some(arr) = v.get("data").and_then(|d| d.as_array()) {
            return parse_deezer_tracks(arr);
        }
    }
    Vec::new()
}

pub fn fetch_radio(tag: &str) -> Vec<OnlineTrack> {
    let url = if tag.eq_ignore_ascii_case("flac") {
        "https://de1.api.radio-browser.info/json/stations/search?codec=FLAC&limit=20&order=votes&reverse=true&hidebroken=true".to_string()
    } else {
        let t = enc(tag);
        format!(
            "https://de1.api.radio-browser.info/json/stations/bytag/{t}?limit=15&order=votes&reverse=true&hidebroken=true"
        )
    };
    let mut out = Vec::new();
    if let Some(v) = get_json(&url) {
        if let Some(arr) = v.as_array() {
            for s in arr {
                let Some(name) = s.get("name").and_then(|x| x.as_str()) else { continue };
                let Some(stream) = s.get("url_resolved").and_then(|x| x.as_str()) else { continue };
                if stream.is_empty() { continue; }
                let codec = s.get("codec").and_then(|x| x.as_str()).unwrap_or("MP3");
                let br = s.get("bitrate").and_then(|x| x.as_u64()).unwrap_or(128);
                let is_flac = codec.eq_ignore_ascii_case("FLAC");
                out.push(OnlineTrack {
                    id: format!("radio:{}", s.get("stationuuid").and_then(|x| x.as_str()).unwrap_or(name)),
                    title: name.trim().to_string(),
                    artist: s.get("country").and_then(|x| x.as_str()).unwrap_or("Live Radio").to_string(),
                    album: tag.to_string(),
                    cover: s.get("favicon").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                    duration_secs: 0.0,
                    stream_url: stream.to_string(),
                    source: "Radio Browser".to_string(),
                    quality_label: if is_flac { "Live Lossless FLAC".to_string() } else { format!("Live {codec} · {br} kbps") },
                    badge: if is_flac { "FLAC LIVE".to_string() } else { "LIVE".to_string() },
                });
            }
        }
    }
    out
}

pub fn fetch_archive_hires(query: &str) -> Vec<OnlineTrack> {
    let q_str = if query.trim().is_empty() {
        "mediatype:etree AND format:24bit FLAC".to_string()
    } else {
        format!("({}) AND mediatype:etree AND format:FLAC", query.trim())
    };
    let search_url = format!(
        "https://archive.org/advancedsearch.php?q={}&fl[]=identifier,title,creator&rows=10&page=1&output=json",
        enc(&q_str)
    );
    let mut out = Vec::new();
    let Some(v) = get_json(&search_url) else { return out; };
    let Some(docs) = v.get("response").and_then(|r| r.get("docs")).and_then(|d| d.as_array()) else {
        return out;
    };

    for doc in docs.iter().take(6) {
        let Some(ident) = doc.get("identifier").and_then(|x| x.as_str()) else { continue };
        let artist = doc.get("creator").and_then(|x| x.as_str()).unwrap_or("Live Archive").to_string();
        let album = doc.get("title").and_then(|x| x.as_str()).unwrap_or(ident).to_string();
        let meta_url = format!("https://archive.org/metadata/{ident}/files");
        if let Some(meta) = get_json(&meta_url) {
            if let Some(files) = meta.get("result").and_then(|r| r.as_array()) {
                for f in files {
                    let Some(name) = f.get("name").and_then(|n| n.as_str()) else { continue };
                    let fmt = f.get("format").and_then(|x| x.as_str()).unwrap_or("");
                    if !name.to_lowercase().ends_with(".flac") { continue; }
                    let is_24 = fmt.contains("24bit") || name.contains("24bit");
                    let title = f.get("title").and_then(|t| t.as_str()).unwrap_or(name).to_string();
                    out.push(OnlineTrack {
                        id: format!("ia:{ident}/{name}"),
                        title,
                        artist: artist.clone(),
                        album: album.clone(),
                        cover: format!("https://archive.org/services/img/{ident}"),
                        duration_secs: f.get("length").and_then(|l| l.as_str()).and_then(|s| s.parse::<f64>().ok()).unwrap_or(240.0),
                        stream_url: format!("https://archive.org/download/{ident}/{}", enc(name)),
                        source: "Internet Archive".to_string(),
                        quality_label: if is_24 { "24-bit Hi-Res FLAC (Archive)".to_string() } else { "16-bit Lossless FLAC (Archive)".to_string() },
                        badge: if is_24 { "24-BIT FLAC".to_string() } else { "FLAC".to_string() },
                    });
                    if out.len() >= 18 { return out; }
                    break; // 1 sample track per concert/release for fast loading
                }
            }
        }
    }
    out
}

pub fn custom_connect(base_url: &str, token: &str) -> Value {
    let base = base_url.trim().trim_end_matches('/');
    if base.is_empty() {
        return serde_json::json!({ "ok": false, "error": "URL is empty" });
    }
    let mut last_err = String::from("Could not reach server");
    for suffix in ["/api/home", "/manifest.json", "/status", ""] {
        let url = format!("{base}{suffix}");
        let mut req = ureq::get(&url).set("User-Agent", "AuraMusic/1.0");
        if !token.trim().is_empty() {
            req = req.set("Authorization", &format!("Bearer {}", token.trim()));
        }
        match req.call() {
            Ok(resp) => {
                if let Ok(v) = resp.into_json::<Value>() {
                    return serde_json::json!({ "ok": true, "endpoint": url, "data": v });
                }
            }
            Err(ureq::Error::Status(code, _)) => {
                last_err = format!("HTTP {code} on {suffix}");
            }
            Err(e) => {
                last_err = format!("{e}");
            }
        }
    }
    serde_json::json!({ "ok": false, "error": last_err })
}

pub fn bitchord_search(base_url: &str, query: &str) -> Vec<OnlineTrack> {
    let base = base_url.trim().trim_end_matches('/');
    let mut out = Vec::new();
    if base.is_empty() || query.trim().is_empty() {
        return out;
    }
    let url = format!("{base}/search?q={}", enc(query.trim()));
    let Some(v) = get_json(&url) else { return out; };
    let arr = v
        .as_array()
        .or_else(|| v.get("results").and_then(|x| x.as_array()))
        .or_else(|| v.get("tracks").and_then(|x| x.as_array()))
        .or_else(|| v.get("items").and_then(|x| x.as_array()));
    let Some(items) = arr else { return out; };
    for (i, t) in items.iter().enumerate() {
        let id = t.get("id").map(|x| x.to_string().trim_matches('"').to_string()).unwrap_or_else(|| i.to_string());
        let title = t.get("title").or_else(|| t.get("name")).and_then(|x| x.as_str()).unwrap_or("Track").to_string();
        let artist = t.get("artist").or_else(|| t.get("performer")).and_then(|x| x.as_str()).unwrap_or("BitChord Addon").to_string();
        let album = t.get("album").and_then(|x| x.as_str()).unwrap_or("").to_string();
        let cover = t.get("cover").or_else(|| t.get("artwork")).or_else(|| t.get("thumbnail")).and_then(|x| x.as_str()).unwrap_or("").to_string();
        let q = t.get("quality").or_else(|| t.get("format")).and_then(|x| x.as_str()).unwrap_or("FLAC").to_string();
        let direct = t.get("url").or_else(|| t.get("streamUrl")).or_else(|| t.get("audioUrl")).and_then(|x| x.as_str()).unwrap_or("");
        let stream_url = if !direct.is_empty() {
            if direct.starts_with("http") { direct.to_string() } else { format!("{base}{direct}") }
        } else {
            format!("bitchord:{base}|{id}")
        };
        out.push(OnlineTrack {
            id: format!("bc:{id}"),
            title,
            artist,
            album,
            cover,
            duration_secs: t.get("duration").and_then(|d| d.as_f64()).unwrap_or(200.0),
            stream_url,
            source: "BitChord Addon".to_string(),
            quality_label: q.clone(),
            badge: if q.to_lowercase().contains("atmos") { "ATMOS".into() } else if q.to_lowercase().contains("24") { "24-BIT".into() } else { "ADDON".into() },
        });
    }
    out
}

pub fn bitchord_resolve_stream(base_url: &str, track_id: &str) -> Option<String> {
    let base = base_url.trim().trim_end_matches('/');
    if let Some(v) = get_json(&format!("{base}/stream/{}", enc(track_id))) {
        if let Some(u) = v.get("url").or_else(|| v.get("streamUrl")).or_else(|| v.get("audioUrl")).and_then(|x| x.as_str()) {
            return Some(if u.starts_with("http") { u.to_string() } else { format!("{base}{u}") });
        }
    }
    Some(format!("{base}/audio/{}", enc(track_id)))
}

fn muzo_get(path: &str, api_key: &str) -> Option<Value> {
    let url = format!("https://data.kouzu.in{path}");
    ureq::get(&url)
        .set("User-Agent", "AuraMusic/1.0")
        .set("x-api-key", api_key.trim())
        .call()
        .ok()?
        .into_json::<Value>()
        .ok()
}

fn parse_muzo_all(v: &Value) -> SearchBundle {
    let mut tracks = Vec::new();
    let mut albums = Vec::new();
    let mut playlists = Vec::new();
    let mut artists = Vec::new();
    let mut seen_artists = std::collections::HashSet::new();

    if let Some(sections) = v.get("sections").and_then(|s| s.as_array()) {
        for sec in sections {
            let Some(items) = sec.get("items").and_then(|i| i.as_array()) else { continue; };
            for it in items {
                let typ = it.get("type").and_then(|t| t.as_str()).unwrap_or("song");
                let Some(id) = it.get("id").or_else(|| it.get("videoId")).and_then(|x| x.as_str()) else { continue; };
                let Some(title) = it.get("title").and_then(|x| x.as_str()) else { continue; };
                let artist = it
                    .get("artists")
                    .and_then(|a| a.as_array())
                    .and_then(|arr| arr.first())
                    .and_then(|a| a.get("name"))
                    .and_then(|n| n.as_str())
                    .or_else(|| it.get("subtitle").and_then(|s| s.as_str()))
                    .unwrap_or("Muzo")
                    .to_string();
                let cover = it
                    .get("thumbnails")
                    .and_then(|t| t.as_array())
                    .and_then(|arr| arr.last())
                    .and_then(|t| t.get("url"))
                    .and_then(|u| u.as_str())
                    .unwrap_or("")
                    .to_string();

                if typ == "song" || typ == "video" {
                    tracks.push(OnlineTrack {
                        id: format!("muzo:{id}"),
                        title: title.to_string(),
                        artist: artist.clone(),
                        album: sec.get("title").and_then(|t| t.as_str()).unwrap_or("Muzo").to_string(),
                        cover: cover.clone(),
                        duration_secs: it.get("durationSeconds").and_then(|d| d.as_f64()).unwrap_or(200.0),
                        stream_url: format!("muzo:{id}"),
                        source: "Muzo Lossless".to_string(),
                        quality_label: "Lossless FLAC (Muzo)".to_string(),
                        badge: "FLAC".to_string(),
                    });
                } else if typ == "album" {
                    albums.push(OnlinePlaylist {
                        id: id.to_string(),
                        title: title.to_string(),
                        creator: artist,
                        cover,
                        nb_tracks: 0,
                    });
                } else if typ == "playlist" {
                    playlists.push(OnlinePlaylist {
                        id: id.to_string(),
                        title: title.to_string(),
                        creator: artist,
                        cover,
                        nb_tracks: 0,
                    });
                } else if typ == "artist" && seen_artists.insert(title.to_string()) {
                    artists.push(OnlineArtist {
                        id: id.to_string(),
                        name: title.to_string(),
                        picture: cover,
                    });
                }
            }
        }
    }

    if artists.is_empty() {
        for t in &tracks {
            if seen_artists.insert(t.artist.clone()) {
                artists.push(OnlineArtist {
                    id: t.id.clone(),
                    name: t.artist.clone(),
                    picture: t.cover.clone(),
                });
                if artists.len() >= 10 { break; }
            }
        }
    }

    SearchBundle { tracks, albums, playlists, artists }
}

pub fn muzo_home(api_key: &str) -> HomeBundle {
    if !api_key.trim().is_empty() {
        if let Some(v) = muzo_get("/api/v1/ytm/home", api_key) {
            let b = parse_muzo_all(&v);
            if !b.tracks.is_empty() {
                return HomeBundle {
                    tracks: b.tracks,
                    playlists: b.playlists,
                    albums: b.albums,
                    artists: b.artists,
                };
            }
        }
    }
    // Automatic fallback so Home never stays blank if Muzo quota/network fails
    fetch_home_bundle()
}

pub fn muzo_search(query: &str, api_key: &str) -> SearchBundle {
    if query.trim().is_empty() || api_key.trim().is_empty() {
        return SearchBundle { tracks: Vec::new(), albums: Vec::new(), playlists: Vec::new(), artists: Vec::new() };
    }
    if let Some(v) = muzo_get(&format!("/api/v1/ytm/search?q={}", enc(query.trim())), api_key) {
        return parse_muzo_all(&v);
    }
    SearchBundle { tracks: Vec::new(), albums: Vec::new(), playlists: Vec::new(), artists: Vec::new() }
}

pub fn muzo_related(video_id: &str, api_key: &str) -> Vec<OnlineTrack> {
    if video_id.trim().is_empty() || api_key.trim().is_empty() {
        return Vec::new();
    }
    if let Some(v) = muzo_get(&format!("/api/v1/ytm/related?id={}", enc(video_id.trim())), api_key) {
        let b = parse_muzo_all(&v);
        if !b.tracks.is_empty() {
            return b.tracks;
        }
    }
    if let Some(v) = muzo_get(&format!("/api/v1/ytm/next?id={}", enc(video_id.trim())), api_key) {
        return parse_muzo_all(&v).tracks;
    }
    Vec::new()
}

pub fn muzo_collection_tracks(kind: &str, id: &str, api_key: &str) -> Vec<OnlineTrack> {
    let path = if kind == "album" {
        format!("/api/v1/ytm/album?id={}", enc(id))
    } else {
        format!("/api/v1/ytm/playlist?id={}", enc(id))
    };
    let Some(v) = muzo_get(&path, api_key) else { return Vec::new(); };
    let album_name = v.get("title").and_then(|t| t.as_str()).unwrap_or("Album").to_string();
    let album_cover = v
        .get("thumbnails")
        .and_then(|t| t.as_array())
        .and_then(|a| a.last())
        .and_then(|x| x.get("url"))
        .and_then(|u| u.as_str())
        .unwrap_or("")
        .to_string();
    let mut out = Vec::new();
    let items = v.get("tracks").or_else(|| v.get("items")).and_then(|x| x.as_array());
    if let Some(arr) = items {
        for it in arr {
            let Some(tid) = it.get("id").or_else(|| it.get("videoId")).and_then(|x| x.as_str()) else { continue; };
            let Some(title) = it.get("title").and_then(|x| x.as_str()) else { continue; };
            let artist = it
                .get("artists")
                .and_then(|a| a.as_array())
                .and_then(|arr| arr.first())
                .and_then(|a| a.get("name"))
                .and_then(|n| n.as_str())
                .unwrap_or("Muzo")
                .to_string();
            let cover = it
                .get("thumbnails")
                .and_then(|t| t.as_array())
                .and_then(|a| a.last())
                .and_then(|x| x.get("url"))
                .and_then(|u| u.as_str())
                .unwrap_or(&album_cover)
                .to_string();
            out.push(OnlineTrack {
                id: format!("muzo:{tid}"),
                title: title.to_string(),
                artist,
                album: album_name.clone(),
                cover,
                duration_secs: it.get("durationSeconds").and_then(|d| d.as_f64()).unwrap_or(200.0),
                stream_url: format!("muzo:{tid}"),
                source: "Muzo Lossless".to_string(),
                quality_label: "Lossless FLAC (Muzo)".to_string(),
                badge: "FLAC".to_string(),
            });
        }
    }
    out
}

/// Parse real sample rate and bit depth from a FLAC STREAMINFO header (`fLaC` magic)
pub fn parse_flac_streaminfo(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 26 || &bytes[0..4] != b"fLaC" {
        return None;
    }
    let b0 = bytes[18] as u32;
    let b1 = bytes[19] as u32;
    let b2 = bytes[20] as u32;
    let b3 = bytes[21] as u32;
    let sample_rate = (b0 << 12) | (b1 << 4) | (b2 >> 4);
    let bit_depth = (((b2 & 0x01) << 4) | (b3 >> 4)) + 1;
    if sample_rate == 0 { None } else { Some((sample_rate, bit_depth)) }
}

pub fn muzo_resolve_stream_url(video_id: &str, api_key: &str) -> Option<(String, String)> {
    // Resolve signed ?exp=...&sig=... lossless FLAC URL
    if let Some(v) = muzo_get(&format!("/api/v1/stream/lossless?id={}", enc(video_id)), api_key) {
        if v.get("available").and_then(|a| a.as_bool()).unwrap_or(false) {
            if let Some(u) = v.get("url").and_then(|x| x.as_str()) {
                return Some((u.to_string(), "Lossless FLAC".to_string()));
            }
        }
    }
    // Fallback to /api/v1/stream (losslessUrl or m4aUrl)
    if let Some(v) = muzo_get(&format!("/api/v1/stream?id={}", enc(video_id)), api_key) {
        if let Some(u) = v.get("losslessUrl").and_then(|x| x.as_str()) {
            return Some((u.to_string(), "Lossless FLAC".to_string()));
        }
        if let Some(u) = v.get("m4aUrl").and_then(|x| x.as_str()) {
            return Some((u.to_string(), "AAC / M4A".to_string()));
        }
    }
    None
}

pub fn fetch_itunes_charts() -> Vec<OnlineTrack> {
    let mut out = Vec::new();
    if let Some(v) = get_json("https://itunes.apple.com/search?term=top+hits&entity=song&limit=16") {
        if let Some(arr) = v.get("results").and_then(|r| r.as_array()) {
            for t in arr {
                let Some(title) = t.get("trackName").and_then(|x| x.as_str()) else { continue };
                let Some(preview) = t.get("previewUrl").and_then(|x| x.as_str()) else { continue };
                let id = t.get("trackId").map(|x| x.to_string()).unwrap_or_default();
                let cover = t
                    .get("artworkUrl100")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .replace("100x100", "600x600");
                let genre = t.get("primaryGenreName").and_then(|x| x.as_str()).unwrap_or("Music");
                out.push(OnlineTrack {
                    id: format!("it:{id}"),
                    title: title.to_string(),
                    artist: t.get("artistName").and_then(|x| x.as_str()).unwrap_or("Apple Music").to_string(),
                    album: t.get("collectionName").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                    cover,
                    duration_secs: t.get("trackTimeMillis").and_then(|m| m.as_f64()).unwrap_or(30000.0) / 1000.0,
                    stream_url: preview.to_string(),
                    source: "Apple Catalog".to_string(),
                    quality_label: format!("{genre} · Auto-Resolve (Addon / Muzo / Preview)"),
                    badge: "APPLE".to_string(),
                });
            }
        }
    }
    out
}

pub fn apple_home() -> HomeBundle {
    let mut tracks = Vec::new();
    let mut albums = Vec::new();
    let mut artists = Vec::new();
    std::thread::scope(|s| {
        let h_t = s.spawn(fetch_itunes_charts);
        let h_a = s.spawn(|| {
            let mut list = Vec::new();
            if let Some(v) = get_json("https://itunes.apple.com/search?term=2025+hits&entity=album&limit=10") {
                if let Some(arr) = v.get("results").and_then(|r| r.as_array()) {
                    for a in arr {
                        let Some(id) = a.get("collectionId") else { continue };
                        let Some(title) = a.get("collectionName").and_then(|x| x.as_str()) else { continue };
                        let cover = a.get("artworkUrl100").and_then(|x| x.as_str()).unwrap_or("").replace("100x100", "600x600");
                        list.push(OnlinePlaylist {
                            id: format!("apple_album:{id}"),
                            title: title.to_string(),
                            creator: a.get("artistName").and_then(|x| x.as_str()).unwrap_or("Artist").to_string(),
                            cover,
                            nb_tracks: a.get("trackCount").and_then(|n| n.as_u64()).unwrap_or(0),
                        });
                    }
                }
            }
            list
        });
        tracks = h_t.join().unwrap_or_default();
        albums = h_a.join().unwrap_or_default();
    });
    let mut seen = std::collections::HashSet::new();
    for t in &tracks {
        if seen.insert(t.artist.clone()) {
            artists.push(OnlineArtist { id: t.id.clone(), name: t.artist.clone(), picture: t.cover.clone() });
            if artists.len() >= 10 { break; }
        }
    }
    HomeBundle { tracks, playlists: Vec::new(), albums, artists }
}

pub fn apple_search(query: &str) -> SearchBundle {
    let q = enc(query.trim());
    let mut tracks = Vec::new();
    let mut albums = Vec::new();
    if q.is_empty() {
        return SearchBundle { tracks, albums, playlists: Vec::new(), artists: Vec::new() };
    }
    std::thread::scope(|s| {
        let h_t = s.spawn(|| {
            let mut list = Vec::new();
            if let Some(v) = get_json(&format!("https://itunes.apple.com/search?term={q}&entity=song&limit=18")) {
                if let Some(arr) = v.get("results").and_then(|r| r.as_array()) {
                    for t in arr {
                        let Some(title) = t.get("trackName").and_then(|x| x.as_str()) else { continue };
                        let Some(preview) = t.get("previewUrl").and_then(|x| x.as_str()) else { continue };
                        let id = t.get("trackId").map(|x| x.to_string()).unwrap_or_default();
                        let cover = t.get("artworkUrl100").and_then(|x| x.as_str()).unwrap_or("").replace("100x100", "600x600");
                        let genre = t.get("primaryGenreName").and_then(|x| x.as_str()).unwrap_or("Music");
                        list.push(OnlineTrack {
                            id: format!("it:{id}"),
                            title: title.to_string(),
                            artist: t.get("artistName").and_then(|x| x.as_str()).unwrap_or("Artist").to_string(),
                            album: t.get("collectionName").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                            cover,
                            duration_secs: t.get("trackTimeMillis").and_then(|m| m.as_f64()).unwrap_or(30000.0) / 1000.0,
                            stream_url: preview.to_string(),
                            source: "Apple Catalog".to_string(),
                            quality_label: format!("{genre} · Auto-Resolve"),
                            badge: "APPLE".to_string(),
                        });
                    }
                }
            }
            list
        });
        let h_a = s.spawn(|| {
            let mut list = Vec::new();
            if let Some(v) = get_json(&format!("https://itunes.apple.com/search?term={q}&entity=album&limit=10")) {
                if let Some(arr) = v.get("results").and_then(|r| r.as_array()) {
                    for a in arr {
                        let Some(id) = a.get("collectionId") else { continue };
                        let Some(title) = a.get("collectionName").and_then(|x| x.as_str()) else { continue };
                        let cover = a.get("artworkUrl100").and_then(|x| x.as_str()).unwrap_or("").replace("100x100", "600x600");
                        list.push(OnlinePlaylist {
                            id: format!("apple_album:{id}"),
                            title: title.to_string(),
                            creator: a.get("artistName").and_then(|x| x.as_str()).unwrap_or("Artist").to_string(),
                            cover,
                            nb_tracks: a.get("trackCount").and_then(|n| n.as_u64()).unwrap_or(0),
                        });
                    }
                }
            }
            list
        });
        tracks = h_t.join().unwrap_or_default();
        albums = h_a.join().unwrap_or_default();
    });
    let mut artists = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for t in &tracks {
        if seen.insert(t.artist.clone()) {
            artists.push(OnlineArtist { id: t.id.clone(), name: t.artist.clone(), picture: t.cover.clone() });
            if artists.len() >= 10 { break; }
        }
    }
    SearchBundle { tracks, albums, playlists: Vec::new(), artists }
}

pub fn apple_album_tracks(collection_id: &str) -> Vec<OnlineTrack> {
    let cid = collection_id.trim_start_matches("apple_album:");
    let mut out = Vec::new();
    if let Some(v) = get_json(&format!("https://itunes.apple.com/lookup?id={}&entity=song", enc(cid))) {
        if let Some(arr) = v.get("results").and_then(|r| r.as_array()) {
            for t in arr {
                if t.get("wrapperType").and_then(|w| w.as_str()) != Some("track") { continue; }
                let Some(title) = t.get("trackName").and_then(|x| x.as_str()) else { continue };
                let preview = t.get("previewUrl").and_then(|x| x.as_str()).unwrap_or("");
                let id = t.get("trackId").map(|x| x.to_string()).unwrap_or_default();
                let cover = t.get("artworkUrl100").and_then(|x| x.as_str()).unwrap_or("").replace("100x100", "600x600");
                let genre = t.get("primaryGenreName").and_then(|x| x.as_str()).unwrap_or("Music");
                out.push(OnlineTrack {
                    id: format!("it:{id}"),
                    title: title.to_string(),
                    artist: t.get("artistName").and_then(|x| x.as_str()).unwrap_or("Artist").to_string(),
                    album: t.get("collectionName").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                    cover,
                    duration_secs: t.get("trackTimeMillis").and_then(|m| m.as_f64()).unwrap_or(30000.0) / 1000.0,
                    stream_url: preview.to_string(),
                    source: "Apple Album".to_string(),
                    quality_label: format!("{genre} · Auto-Resolve"),
                    badge: "APPLE".to_string(),
                });
            }
        }
    }
    out
}

pub fn resolve_track_playback(
    title: &str,
    artist: &str,
    bitchord_url: &str,
    muzo_key: &str,
    fallback_url: &str,
    proxy_port: u16,
) -> Value {
    let q = format!("{artist} {title}");
    // 1. Try self-hosted BitChord Addon
    if !bitchord_url.trim().is_empty() {
        let hits = bitchord_search(bitchord_url, &q);
        if let Some(hit) = hits.first() {
            if let Some(vid) = hit.stream_url.strip_prefix("bitchord:") {
                if let Some((base, tid)) = vid.split_once('|') {
                    if let Some(u) = bitchord_resolve_stream(base, tid) {
                        return serde_json::json!({
                            "url": u, "source": "BitChord Addon", "quality": hit.quality_label, "badge": hit.badge
                        });
                    }
                }
            } else if !hit.stream_url.is_empty() {
                return serde_json::json!({
                    "url": hit.stream_url, "source": "BitChord Addon", "quality": hit.quality_label, "badge": hit.badge
                });
            }
        }
    }
    // 2. Try Muzo Lossless FLAC (via local proxy)
    if !muzo_key.trim().is_empty() && proxy_port > 0 {
        let m = muzo_search(&q, muzo_key);
        if let Some(hit) = m.tracks.first() {
            if let Some(vid) = hit.stream_url.strip_prefix("muzo:") {
                let url = format!("http://127.0.0.1:{proxy_port}/muzo/{}?k={}", enc(vid), enc(muzo_key.trim()));
                return serde_json::json!({
                    "url": url, "source": "Muzo Lossless", "quality": "Lossless FLAC (Muzo)", "badge": "FLAC"
                });
            }
        }
    }
    // 3. Try Audius full-length 320 kbps
    if let Some(v) = get_json(&format!("https://api.audius.co/v1/tracks/search?query={}&app_name=AuraMusic&limit=1", enc(&q))) {
        if let Some(arr) = v.get("data").and_then(|d| d.as_array()) {
            if let Some(t) = parse_audius_tracks(arr).first() {
                return serde_json::json!({
                    "url": t.stream_url, "source": "Audius", "quality": "320 kbps Full Stream", "badge": "320K"
                });
            }
        }
    }
    // 4. Fallback to Apple preview
    serde_json::json!({
        "url": fallback_url, "source": "Apple Preview", "quality": "Apple AAC · 30s Preview", "badge": "PREVIEW"
    })
}

pub fn jamendo_home(client_id: &str) -> HomeBundle {
    let cid = enc(client_id.trim());
    let mut tracks = Vec::new();
    let mut albums = Vec::new();
    let mut artists = Vec::new();
    let mut seen = std::collections::HashSet::new();

    if let Some(v) = get_json(&format!(
        "https://api.jamendo.com/v3.0/tracks/?client_id={cid}&format=json&limit=16&order=popularity_total&audioformat=flac"
    )) {
        if let Some(arr) = v.get("results").and_then(|r| r.as_array()) {
            for t in arr {
                let Some(id) = t.get("id").and_then(|x| x.as_str()) else { continue };
                let Some(title) = t.get("name").and_then(|x| x.as_str()) else { continue };
                let Some(audio) = t.get("audio").and_then(|x| x.as_str()) else { continue };
                let artist = t.get("artist_name").and_then(|x| x.as_str()).unwrap_or("Jamendo").to_string();
                let cover = t.get("album_image").or_else(|| t.get("image")).and_then(|x| x.as_str()).unwrap_or("").to_string();
                if seen.insert(artist.clone()) && artists.len() < 10 {
                    artists.push(OnlineArtist { id: id.to_string(), name: artist.clone(), picture: cover.clone() });
                }
                tracks.push(OnlineTrack {
                    id: format!("jam:{id}"),
                    title: title.to_string(),
                    artist,
                    album: t.get("album_name").and_then(|x| x.as_str()).unwrap_or("Jamendo").to_string(),
                    cover,
                    duration_secs: t.get("duration").and_then(|d| d.as_f64()).unwrap_or(180.0),
                    stream_url: audio.to_string(),
                    source: "Jamendo FLAC".to_string(),
                    quality_label: "Lossless FLAC (Jamendo)".to_string(),
                    badge: "JAMENDO FLAC".to_string(),
                });
            }
        }
    }

    if let Some(v) = get_json(&format!(
        "https://api.jamendo.com/v3.0/albums/?client_id={cid}&format=json&limit=8&order=popularity_total"
    )) {
        if let Some(arr) = v.get("results").and_then(|r| r.as_array()) {
            for a in arr {
                let Some(id) = a.get("id").and_then(|x| x.as_str()) else { continue };
                let Some(title) = a.get("name").and_then(|x| x.as_str()) else { continue };
                albums.push(OnlinePlaylist {
                    id: format!("jam_album:{id}"),
                    title: title.to_string(),
                    creator: a.get("artist_name").and_then(|x| x.as_str()).unwrap_or("Jamendo").to_string(),
                    cover: a.get("image").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                    nb_tracks: 0,
                });
            }
        }
    }

    HomeBundle { tracks, playlists: Vec::new(), albums, artists }
}

pub fn fetch_theaudiodb_artist(artist: &str) -> Option<Value> {
    if artist.trim().is_empty() {
        return None;
    }
    let url = format!(
        "https://www.theaudiodb.com/api/v1/json/123/search.php?s={}",
        enc(artist.trim())
    );
    get_json(&url)
}

pub fn fetch_musicbrainz_credits(artist: &str, title: &str) -> Option<Value> {
    if title.trim().is_empty() {
        return None;
    }
    let q = if artist.trim().is_empty() {
        format!("recording:\"{}\"", title.trim())
    } else {
        format!("recording:\"{}\" AND artist:\"{}\"", title.trim(), artist.trim())
    };
    let url = format!(
        "https://musicbrainz.org/ws/2/recording/?query={}&fmt=json&limit=1",
        enc(&q)
    );
    ureq::get(&url)
        .set("User-Agent", "AuraMusic/1.0 (contact@auramusic.local)")
        .call()
        .ok()?
        .into_json::<Value>()
        .ok()
}

pub fn fetch_audiometa(query: &str, api_key: &str) -> Option<Value> {
    if query.trim().is_empty() || api_key.trim().is_empty() {
        return None;
    }
    let url = format!("https://api.audiometa.io/v1/search?q={}", enc(query.trim()));
    ureq::get(&url)
        .set("User-Agent", "AuraMusic/1.0")
        .set("Authorization", &format!("Bearer {}", api_key.trim()))
        .set("x-api-key", api_key.trim())
        .call()
        .ok()?
        .into_json::<Value>()
        .ok()
}

pub fn jamendo_search(query: &str, client_id: &str) -> Vec<OnlineTrack> {
    let cid = enc(client_id.trim());
    let mut out = Vec::new();
    if let Some(v) = get_json(&format!(
        "https://api.jamendo.com/v3.0/tracks/?client_id={cid}&format=json&limit=18&search={}&audioformat=flac",
        enc(query.trim())
    )) {
        if let Some(arr) = v.get("results").and_then(|r| r.as_array()) {
            for t in arr {
                let Some(id) = t.get("id").and_then(|x| x.as_str()) else { continue };
                let Some(title) = t.get("name").and_then(|x| x.as_str()) else { continue };
                let Some(audio) = t.get("audio").and_then(|x| x.as_str()) else { continue };
                out.push(OnlineTrack {
                    id: format!("jam:{id}"),
                    title: title.to_string(),
                    artist: t.get("artist_name").and_then(|x| x.as_str()).unwrap_or("Jamendo").to_string(),
                    album: t.get("album_name").and_then(|x| x.as_str()).unwrap_or("Jamendo").to_string(),
                    cover: t.get("album_image").or_else(|| t.get("image")).and_then(|x| x.as_str()).unwrap_or("").to_string(),
                    duration_secs: t.get("duration").and_then(|d| d.as_f64()).unwrap_or(180.0),
                    stream_url: audio.to_string(),
                    source: "Jamendo FLAC".to_string(),
                    quality_label: "Lossless FLAC (Jamendo)".to_string(),
                    badge: "JAMENDO FLAC".to_string(),
                });
            }
        }
    }
    out
}

pub fn qobuz_search(query: &str, app_id: &str, user_token: &str) -> Vec<OnlineTrack> {
    let mut out = Vec::new();
    if app_id.trim().is_empty() || query.trim().is_empty() {
        return out;
    }
    let url = format!(
        "https://www.qobuz.com/api.json/0.2/track/search?query={}&limit=16&app_id={}",
        enc(query),
        enc(app_id.trim())
    );
    let mut req = ureq::get(&url)
        .set("User-Agent", "AuraMusic/0.1")
        .set("X-App-Id", app_id.trim());
    if !user_token.trim().is_empty() {
        req = req.set("X-User-Auth-Token", user_token.trim());
    }
    let Ok(resp) = req.call() else { return out; };
    let Ok(v) = resp.into_json::<Value>() else { return out; };
    let Some(items) = v.get("tracks").and_then(|t| t.get("items")).and_then(|i| i.as_array()) else {
        return out;
    };
    for t in items {
        let Some(id) = t.get("id") else { continue };
        let title = t.get("title").and_then(|x| x.as_str()).unwrap_or("Unknown").to_string();
        let artist = t.get("performer").and_then(|p| p.get("name")).and_then(|n| n.as_str()).unwrap_or("Qobuz").to_string();
        let album = t.get("album").and_then(|a| a.get("title")).and_then(|n| n.as_str()).unwrap_or("").to_string();
        let cover = t.get("album").and_then(|a| a.get("image")).and_then(|im| im.get("large")).and_then(|c| c.as_str()).unwrap_or("").to_string();
        let hires = t.get("hires").and_then(|h| h.as_bool()).unwrap_or(false);
        let max_bd = t.get("maximum_bit_depth").and_then(|b| b.as_u64()).unwrap_or(16);
        let max_sr = t.get("maximum_sampling_rate").and_then(|s| s.as_f64()).unwrap_or(44.1);
        out.push(OnlineTrack {
            id: format!("qobuz:{id}"),
            title,
            artist,
            album,
            cover,
            duration_secs: t.get("duration").and_then(|d| d.as_f64()).unwrap_or(200.0),
            stream_url: format!("qobuz-track:{id}"),
            source: "Qobuz".to_string(),
            quality_label: format!("{max_bd}-bit / {max_sr} kHz FLAC"),
            badge: if hires { "24-BIT QOBUZ".to_string() } else { "FLAC QOBUZ".to_string() },
        });
    }
    out
}

pub fn fetch_lyrics(artist: &str, title: &str) -> Option<Value> {
    let url = format!(
        "https://lrclib.net/api/get?artist_name={}&track_name={}",
        enc(artist),
        enc(title)
    );
    get_json(&url)
}
