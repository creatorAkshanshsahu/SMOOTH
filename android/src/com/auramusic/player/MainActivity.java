package com.auramusic.player;

import android.app.Activity;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.media.AudioAttributes;
import android.media.AudioDeviceInfo;
import android.media.AudioManager;
import android.media.MediaPlayer;
import android.media.audiofx.Equalizer;
import android.media.session.MediaSession;
import android.media.session.PlaybackState;
import android.os.Bundle;
import android.os.Environment;
import android.os.Handler;
import android.os.Looper;
import android.os.PowerManager;
import android.webkit.JavascriptInterface;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.BufferedReader;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.InetAddress;
import java.net.ServerSocket;
import java.net.Socket;
import java.net.URL;
import java.net.URLEncoder;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicInteger;

public class MainActivity extends Activity {
    private WebView webView;
    private MediaPlayer mediaPlayer;
    private Equalizer equalizer;
    private final int[] eqBands = new int[]{0, 0, 0, 0, 0};
    private final ExecutorService executor = Executors.newCachedThreadPool();
    private final AtomicInteger playGen = new AtomicInteger(0);
    private final Handler handler = new Handler(Looper.getMainLooper());
    private SharedPreferences prefs;
    private volatile int proxyPort = 0;
    private final ConcurrentHashMap<String, String> cdnCache = new ConcurrentHashMap<>();

    private volatile boolean playerPrepared = false;
    private volatile int crossfadeSecs = 0;
    private volatile boolean fadeTriggered = false;
    private MediaSession mediaSession;
    private PowerManager.WakeLock wakeLock;

    private final Runnable ticker = new Runnable() {
        @Override
        public void run() {
            try {
                if (mediaPlayer != null && playerPrepared) {
                    boolean playing = mediaPlayer.isPlaying();
                    double pos = mediaPlayer.getCurrentPosition() / 1000.0;
                    double dur = mediaPlayer.getDuration() / 1000.0;
                    // Equal-power crossfade ramp near end of track
                    if (playing && crossfadeSecs > 0 && dur > crossfadeSecs + 2) {
                        double rem = dur - pos;
                        if (rem <= crossfadeSecs && rem > 0) {
                            float g = (float) Math.sin((rem / crossfadeSecs) * (Math.PI / 2.0));
                            mediaPlayer.setVolume(g, g);
                            if (rem <= 0.6 && !fadeTriggered) {
                                fadeTriggered = true;
                                eval("window.__onEnded && window.__onEnded()");
                            }
                        } else {
                            mediaPlayer.setVolume(1f, 1f);
                        }
                    }
                    JSONObject st = new JSONObject();
                    st.put("paused", !playing);
                    st.put("position", pos);
                    st.put("duration", dur > 0 ? dur : 0);
                    eval("window.__onState && window.__onState(" + st.toString() + ");");
                }
            } catch (Exception ignored) {}
            handler.postDelayed(this, 500);
        }
    };

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        prefs = getSharedPreferences("aura_cache", MODE_PRIVATE);
        getWindow().setStatusBarColor(Color.parseColor("#0B0B0F"));
        getWindow().setNavigationBarColor(Color.parseColor("#0B0B0F"));

        webView = new WebView(this);
        WebSettings ws = webView.getSettings();
        ws.setJavaScriptEnabled(true);
        ws.setDomStorageEnabled(true);
        ws.setMediaPlaybackRequiresUserGesture(false);
        ws.setAllowFileAccess(true);
        ws.setMixedContentMode(WebSettings.MIXED_CONTENT_ALWAYS_ALLOW);

        webView.setBackgroundColor(Color.parseColor("#0B0B0F"));
        webView.addJavascriptInterface(new AuraBridge(), "AuraBridge");
        webView.setWebViewClient(new WebViewClient());
        setContentView(webView);
        initMediaSession();
        startLocalProxy();
        webView.loadUrl("file:///android_asset/index.html");
        handler.postDelayed(ticker, 500);
    }

    private void initMediaSession() {
        try {
            mediaSession = new MediaSession(this, "AuraMusicSession");
            mediaSession.setCallback(new MediaSession.Callback() {
                @Override public void onPlay() { if (mediaPlayer != null && playerPrepared) mediaPlayer.start(); }
                @Override public void onPause() { if (mediaPlayer != null && playerPrepared) mediaPlayer.pause(); }
                @Override public void onSkipToNext() { eval("window.__onEnded && window.__onEnded()"); }
                @Override public void onSkipToPrevious() { eval("prevTrack && prevTrack()"); }
            });
            mediaSession.setActive(true);
            PowerManager pm = (PowerManager) getSystemService(POWER_SERVICE);
            wakeLock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "AuraMusic::Playback");
        } catch (Exception ignored) {}
    }

    private void startLocalProxy() {
        executor.execute(() -> {
            try (ServerSocket server = new ServerSocket(0, 16, InetAddress.getByName("127.0.0.1"))) {
                proxyPort = server.getLocalPort();
                while (!isDestroyed()) {
                    final Socket client = server.accept();
                    executor.execute(() -> handleProxySocket(client));
                }
            } catch (Exception ignored) {}
        });
    }

    private void handleProxySocket(Socket client) {
        try (Socket s = client) {
            s.setTcpNoDelay(true);
            s.setSendBufferSize(131072);
            BufferedReader br = new BufferedReader(new InputStreamReader(s.getInputStream(), StandardCharsets.US_ASCII));
            String reqLine = br.readLine();
            if (reqLine == null) return;
            String rangeHdr = null;
            String line;
            while ((line = br.readLine()) != null && !line.isEmpty()) {
                if (line.toLowerCase().startsWith("range:")) rangeHdr = line.substring(6).trim();
            }
            String[] parts = reqLine.split(" ");
            if (parts.length < 2 || !parts[1].startsWith("/muzo/")) return;
            String rest = parts[1].substring(6);
            String vid = rest;
            String key = "";
            int qIdx = rest.indexOf("?k=");
            if (qIdx >= 0) { vid = rest.substring(0, qIdx); key = rest.substring(qIdx + 3); }

            String cdnUrl = cdnCache.get(vid);
            if (cdnUrl == null) {
                String raw = httpGet("https://data.kouzu.in/api/v1/stream/lossless?id=" + enc(vid), null, key);
                if (raw != null) {
                    JSONObject r = new JSONObject(raw);
                    if (r.optBoolean("available", false)) cdnUrl = r.optString("url", null);
                }
                if (cdnUrl == null) {
                    String raw2 = httpGet("https://data.kouzu.in/api/v1/stream?id=" + enc(vid), null, key);
                    if (raw2 != null) {
                        JSONObject r2 = new JSONObject(raw2);
                        cdnUrl = r2.optString("losslessUrl", r2.optString("m4aUrl", null));
                    }
                }
                if (cdnUrl != null) cdnCache.put(vid, cdnUrl);
            }
            OutputStream out = s.getOutputStream();
            if (cdnUrl == null) {
                out.write("HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n".getBytes(StandardCharsets.US_ASCII));
                return;
            }
            HttpURLConnection conn = (HttpURLConnection) new URL(cdnUrl).openConnection();
            conn.setRequestProperty("User-Agent", "AuraMusic-Android/1.0");
            conn.setRequestProperty("Authorization", "Bearer " + key);
            if (rangeHdr != null) conn.setRequestProperty("Range", rangeHdr);
            conn.setConnectTimeout(10000);
            conn.setReadTimeout(20000);
            int code = conn.getResponseCode();
            String statusText = (code == 206) ? "206 Partial Content" : "200 OK";
            String ct = conn.getContentType() != null ? conn.getContentType() : "audio/flac";
            StringBuilder hdr = new StringBuilder();
            hdr.append("HTTP/1.1 ").append(statusText).append("\r\nContent-Type: ").append(ct).append("\r\nAccept-Ranges: bytes\r\n");
            if (conn.getHeaderField("Content-Length") != null) hdr.append("Content-Length: ").append(conn.getHeaderField("Content-Length")).append("\r\n");
            if (conn.getHeaderField("Content-Range") != null) hdr.append("Content-Range: ").append(conn.getHeaderField("Content-Range")).append("\r\n");
            hdr.append("Connection: close\r\n\r\n");
            out.write(hdr.toString().getBytes(StandardCharsets.US_ASCII));
            try (InputStream is = conn.getInputStream()) {
                byte[] buf = new byte[131072];
                int n;
                while ((n = is.read(buf)) != -1) { out.write(buf, 0, n); }
                out.flush();
            }
        } catch (Exception ignored) {}
    }

    @Override
    protected void onDestroy() {
        handler.removeCallbacks(ticker);
        releasePlayer();
        super.onDestroy();
    }

    private void releasePlayer() {
        playerPrepared = false;
        fadeTriggered = false;
        try { if (wakeLock != null && wakeLock.isHeld()) wakeLock.release(); } catch (Exception ignored) {}
        try { if (equalizer != null) { equalizer.release(); equalizer = null; } } catch (Exception ignored) {}
        try { if (mediaPlayer != null) { mediaPlayer.release(); mediaPlayer = null; } } catch (Exception ignored) {}
    }

    private MediaPlayer newMusicPlayer() {
        try { if (wakeLock != null && !wakeLock.isHeld()) wakeLock.acquire(60 * 60 * 1000L); } catch (Exception ignored) {}
        MediaPlayer mp = new MediaPlayer();
        mp.setWakeMode(this, PowerManager.PARTIAL_WAKE_LOCK);
        mp.setAudioAttributes(new AudioAttributes.Builder()
            .setUsage(AudioAttributes.USAGE_MEDIA)
            .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
            .build());
        return mp;
    }

    private void applyEqToPlayer() {
        try {
            if (mediaPlayer == null) return;
            if (equalizer != null) equalizer.release();
            equalizer = new Equalizer(0, mediaPlayer.getAudioSessionId());
            equalizer.setEnabled(true);
            short n = equalizer.getNumberOfBands();
            for (short i = 0; i < n && i < eqBands.length; i++) {
                equalizer.setBandLevel(i, (short) (eqBands[i] * 100));
            }
        } catch (Exception ignored) {}
    }

    private void eval(final String js) {
        runOnUiThread(() -> webView.evaluateJavascript(js, null));
    }

    private String httpGet(String urlStr, String bearer, String apiKey) {
        try {
            HttpURLConnection conn = (HttpURLConnection) new URL(urlStr).openConnection();
            conn.setRequestProperty("User-Agent", "AuraMusic-Android/1.0");
            if (bearer != null && !bearer.isEmpty()) conn.setRequestProperty("Authorization", "Bearer " + bearer);
            if (apiKey != null && !apiKey.isEmpty()) conn.setRequestProperty("x-api-key", apiKey);
            conn.setConnectTimeout(8000);
            conn.setReadTimeout(10000);
            if (conn.getResponseCode() >= 400) return null;
            BufferedReader br = new BufferedReader(new InputStreamReader(conn.getInputStream(), StandardCharsets.UTF_8));
            StringBuilder sb = new StringBuilder();
            String line;
            while ((line = br.readLine()) != null) sb.append(line);
            br.close();
            return sb.toString();
        } catch (Exception e) {
            return null;
        }
    }

    private static String enc(String s) {
        try { return URLEncoder.encode(s, "UTF-8").replace("+", "%20"); }
        catch (Exception e) { return s; }
    }

    private JSONObject parseMuzoBundle(String raw) {
        JSONObject bundle = new JSONObject();
        JSONArray tracks = new JSONArray();
        JSONArray albums = new JSONArray();
        JSONArray playlists = new JSONArray();
        try {
            if (raw != null) {
                JSONArray sections = new JSONObject(raw).optJSONArray("sections");
                if (sections != null) {
                    for (int s = 0; s < sections.length(); s++) {
                        JSONArray items = sections.getJSONObject(s).optJSONArray("items");
                        if (items == null) continue;
                        for (int i = 0; i < items.length(); i++) {
                            JSONObject it = items.getJSONObject(i);
                            String typ = it.optString("type", "song");
                            String id = it.optString("id", it.optString("videoId", ""));
                            if (id.isEmpty()) continue;
                            JSONArray arts = it.optJSONArray("artists");
                            String artist = (arts != null && arts.length() > 0) ? arts.getJSONObject(0).optString("name", "Muzo") : it.optString("subtitle", "Muzo");
                            JSONArray thumbs = it.optJSONArray("thumbnails");
                            String cover = (thumbs != null && thumbs.length() > 0) ? thumbs.getJSONObject(thumbs.length() - 1).optString("url", "") : "";
                            if ("song".equals(typ) || "video".equals(typ)) {
                                JSONObject o = new JSONObject();
                                o.put("id", "muzo:" + id);
                                o.put("title", it.optString("title", "Track"));
                                o.put("artist", artist);
                                o.put("cover", cover);
                                o.put("duration_secs", it.optDouble("durationSeconds", 200));
                                o.put("stream_url", "muzo:" + id);
                                o.put("badge", "FLAC");
                                tracks.put(o);
                            } else if ("album".equals(typ) || "playlist".equals(typ)) {
                                JSONObject col = new JSONObject();
                                col.put("id", id);
                                col.put("title", it.optString("title", typ));
                                col.put("creator", artist);
                                col.put("cover", cover);
                                if ("album".equals(typ)) albums.put(col); else playlists.put(col);
                            }
                        }
                    }
                }
            }
            bundle.put("tracks", tracks);
            bundle.put("albums", albums);
            bundle.put("playlists", playlists);
        } catch (Exception ignored) {}
        return bundle;
    }

    private JSONArray parseMuzoCollection(String raw) {
        JSONArray out = new JSONArray();
        if (raw == null) return out;
        try {
            JSONObject root = new JSONObject(raw);
            JSONArray thumbs = root.optJSONArray("thumbnails");
            String albumCover = (thumbs != null && thumbs.length() > 0) ? thumbs.getJSONObject(thumbs.length() - 1).optString("url", "") : "";
            JSONArray arr = root.optJSONArray("tracks");
            if (arr == null) arr = root.optJSONArray("items");
            if (arr == null) return out;
            for (int i = 0; i < arr.length(); i++) {
                JSONObject it = arr.getJSONObject(i);
                String id = it.optString("videoId", it.optString("id", ""));
                if (id.isEmpty()) continue;
                JSONArray arts = it.optJSONArray("artists");
                String artist = (arts != null && arts.length() > 0) ? arts.getJSONObject(0).optString("name", "Muzo") : "Muzo";
                JSONArray t2 = it.optJSONArray("thumbnails");
                String cover = (t2 != null && t2.length() > 0) ? t2.getJSONObject(t2.length() - 1).optString("url", albumCover) : albumCover;
                JSONObject o = new JSONObject();
                o.put("id", "muzo:" + id);
                o.put("title", it.optString("title", "Track"));
                o.put("artist", artist);
                o.put("cover", cover);
                o.put("duration_secs", it.optDouble("durationSeconds", 200));
                o.put("stream_url", "muzo:" + id);
                o.put("badge", "FLAC");
                out.put(o);
            }
        } catch (Exception ignored) {}
        return out;
    }

    private JSONArray parseJamendo(String raw) {
        JSONArray tracks = new JSONArray();
        if (raw == null) return tracks;
        try {
            JSONArray res = new JSONObject(raw).optJSONArray("results");
            if (res == null) return tracks;
            for (int i = 0; i < res.length(); i++) {
                JSONObject t = res.getJSONObject(i);
                String audio = t.optString("audio", "");
                if (audio.isEmpty()) continue;
                JSONObject o = new JSONObject();
                o.put("id", "jam:" + t.optString("id"));
                o.put("title", t.optString("name", "Track"));
                o.put("artist", t.optString("artist_name", "Jamendo"));
                o.put("cover", t.optString("album_image", t.optString("image", "")));
                o.put("duration_secs", t.optDouble("duration", 180));
                o.put("stream_url", audio);
                o.put("badge", "JAMENDO FLAC");
                tracks.put(o);
            }
        } catch (Exception ignored) {}
        return tracks;
    }

    private JSONArray parseAppleTracks(String raw) {
        JSONArray out = new JSONArray();
        if (raw == null) return out;
        try {
            JSONArray res = new JSONObject(raw).optJSONArray("results");
            if (res == null) return out;
            for (int i = 0; i < res.length(); i++) {
                JSONObject t = res.getJSONObject(i);
                if (t.has("wrapperType") && !"track".equals(t.optString("wrapperType"))) continue;
                String title = t.optString("trackName", "");
                if (title.isEmpty()) continue;
                JSONObject o = new JSONObject();
                o.put("id", "it:" + t.optString("trackId", "" + i));
                o.put("title", title);
                o.put("artist", t.optString("artistName", "Artist"));
                o.put("album", t.optString("collectionName", ""));
                o.put("cover", t.optString("artworkUrl100", "").replace("100x100", "600x600"));
                o.put("duration_secs", t.optDouble("trackTimeMillis", 30000) / 1000.0);
                o.put("stream_url", t.optString("previewUrl", ""));
                o.put("quality_label", t.optString("primaryGenreName", "Music") + " · Auto-Resolve");
                o.put("badge", "APPLE");
                out.put(o);
            }
        } catch (Exception ignored) {}
        return out;
    }

    private JSONArray parseAppleAlbums(String raw) {
        JSONArray out = new JSONArray();
        if (raw == null) return out;
        try {
            JSONArray res = new JSONObject(raw).optJSONArray("results");
            if (res == null) return out;
            for (int i = 0; i < res.length(); i++) {
                JSONObject a = res.getJSONObject(i);
                String title = a.optString("collectionName", "");
                if (title.isEmpty()) continue;
                JSONObject o = new JSONObject();
                o.put("id", "apple_album:" + a.optString("collectionId", ""));
                o.put("title", title);
                o.put("creator", a.optString("artistName", "Artist"));
                o.put("cover", a.optString("artworkUrl100", "").replace("100x100", "600x600"));
                out.put(o);
            }
        } catch (Exception ignored) {}
        return out;
    }

    private JSONArray parseAudius(String raw) {
        JSONArray out = new JSONArray();
        if (raw == null) return out;
        try {
            JSONArray data = new JSONObject(raw).optJSONArray("data");
            if (data == null) return out;
            for (int i = 0; i < data.length(); i++) {
                JSONObject t = data.getJSONObject(i);
                String id = t.optString("id", "");
                if (id.isEmpty()) continue;
                JSONObject o = new JSONObject();
                o.put("id", "au:" + id);
                o.put("title", t.optString("title", "Track"));
                JSONObject u = t.optJSONObject("user");
                o.put("artist", u != null ? u.optString("name", "Artist") : "Artist");
                JSONObject art = t.optJSONObject("artwork");
                o.put("cover", art != null ? art.optString("480x480", art.optString("150x150", "")) : "");
                o.put("duration_secs", t.optDouble("duration", 180));
                o.put("stream_url", "https://api.audius.co/v1/tracks/" + id + "/stream?app_name=AuraMusic");
                o.put("badge", "320K");
                out.put(o);
            }
        } catch (Exception ignored) {}
        return out;
    }

    private boolean losslessOutput() {
        for (AudioDeviceInfo d : ((AudioManager) getSystemService(AUDIO_SERVICE)).getDevices(AudioManager.GET_DEVICES_OUTPUTS)) {
            int t = d.getType();
            if (t == 3 || t == 4 || t == 5 || t == 6 || t == 9 || t == 11 || t == 13 || t == 22) return true; // wired, line, HDMI, USB, dock
        }
        return false;
    }

    /** Stages: 0 addon, 1 direct/Muzo, 2 Audius, 3 preview. A playback error moves to the next. */
    private void resolveAndPlay(JSONObject o, int gen, int stage) {
        String id = o.optString("id"), title = o.optString("title"), artist = o.optString("artist"),
            src = o.optString("stream_url"), mk = o.optString("muzo_key"), q = enc((artist + " " + title).trim());
        double secs = o.optDouble("duration", 0);
        boolean catalog = id.startsWith("it:"), muzo = id.startsWith("muzo:");
        Resolver.Result r = null;
        int at = stage;
        for (; at < 4 && r == null && playGen.get() == gen; at++) {
            try {
                if (at == 0 && (catalog || muzo) && !o.optString("addon").isEmpty()) {
                    r = Resolver.addon(o.optString("addon"), losslessOutput(), o.optString("quality", "lossless"), title, artist, secs);
                } else if (at == 1) {
                    String vid = muzo ? id.substring(5) : "";
                    if (catalog && !mk.isEmpty()) vid = firstMatch(parseMuzoBundle(httpGet("https://data.kouzu.in/api/v1/ytm/search?q=" + q, null, mk)).optJSONArray("tracks"), title, artist, secs, "stream_url").replace("muzo:", "");
                    if (!vid.isEmpty() && proxyPort > 0) r = new Resolver.Result("http://127.0.0.1:" + proxyPort + "/muzo/" + enc(vid) + "?k=" + enc(mk), "Muzo", "Lossless");
                    else if (!catalog && !muzo) r = new Resolver.Result(src, "Direct", o.optString("badge"));
                } else if (at == 2 && (catalog || muzo)) {
                    String u = firstMatch(parseAudius(httpGet("https://api.audius.co/v1/tracks/search?query=" + q + "&app_name=AuraMusic&limit=5", null, null)), title, artist, secs, "stream_url");
                    if (!u.isEmpty()) r = new Resolver.Result(u, "Audius", "320 kbps");
                } else if (at == 3 && catalog && !src.isEmpty()) {
                    r = new Resolver.Result(src, "Apple", "30 s preview");
                }
            } catch (Exception e) {
                if (at == 0) eval("showToast(" + JSONObject.quote("Addon skipped: " + e.getMessage()) + ")");
            }
        }
        if (playGen.get() != gen) return;
        if (r == null) { eval("window.__onError('No playable source found')"); return; }
        final Resolver.Result found = r;
        final int next = at;
        eval("window.__onResolved(" + JSONObject.quote(found.source + " · " + found.quality) + ")");
        runOnUiThread(() -> {
            if (playGen.get() != gen) return;
            try {
                releasePlayer();
                mediaPlayer = newMusicPlayer();
                mediaPlayer.setDataSource(found.url);
                mediaPlayer.setOnPreparedListener(mp -> { playerPrepared = true; applyEqToPlayer(); mp.start(); });
                mediaPlayer.setOnCompletionListener(mp -> eval("window.__onEnded()"));
                mediaPlayer.setOnErrorListener((mp, w, x) -> {
                    playerPrepared = false;
                    executor.execute(() -> resolveAndPlay(o, gen, next));
                    return true;
                });
                mediaPlayer.prepareAsync();
            } catch (Exception e) { executor.execute(() -> resolveAndPlay(o, gen, next)); }
        });
    }

    private String firstMatch(JSONArray a, String title, String artist, double secs, String key) {
        for (int i = 0; a != null && i < a.length(); i++) {
            JSONObject t = a.optJSONObject(i);
            if (Resolver.matches(title, artist, secs, t.optString("title"), t.optString("artist"), t.optDouble("duration_secs", 0))) return t.optString(key);
        }
        return "";
    }

    @Override
    public void onBackPressed() {
        webView.evaluateJavascript("window.__back()", v -> { if (!"true".equals(v)) finish(); });
    }

    public class AuraBridge {
        @JavascriptInterface
        public void postMessage(final String jsonStr) {
            executor.execute(() -> {
                try {
                    JSONObject obj = new JSONObject(jsonStr);
                    String cmd = obj.optString("cmd", "");

                    if ("muzo_home".equals(cmd)) {
                        String cached = prefs.getString("muzo_home_v2", null);
                        if (cached != null) {
                            eval("window.__onHomeLoaded && window.__onHomeLoaded(" + cached + ");");
                        }
                        String key = obj.optString("api_key", "");
                        JSONObject bundle = parseMuzoBundle(httpGet("https://data.kouzu.in/api/v1/ytm/home", null, key));
                        if (bundle.optJSONArray("tracks") != null && bundle.optJSONArray("tracks").length() > 0) {
                            String out = bundle.toString();
                            prefs.edit().putString("muzo_home_v2", out).apply();
                            eval("window.__onHomeLoaded && window.__onHomeLoaded(" + out + ");");
                        } else if (cached == null) {
                            JSONArray aud = parseAudius(httpGet("https://api.audius.co/v1/tracks/trending?app_name=AuraMusic&limit=16", null, null));
                            JSONObject fb = new JSONObject();
                            fb.put("tracks", aud);
                            eval("window.__onHomeLoaded && window.__onHomeLoaded(" + fb.toString() + ");");
                        }
                    } else if ("custom_get".equals(cmd)) {
                        String base = obj.optString("url", "").trim().replaceAll("/+$", "");
                        String tok = obj.optString("token", "");
                        String cb = obj.optString("cb", "__onCustomHome");
                        JSONObject res = new JSONObject();
                        if (base.isEmpty()) {
                            res.put("ok", false); res.put("error", "URL is empty");
                        } else {
                            String[] suffixes = new String[]{"/api/home", "/manifest.json", "/status", ""};
                            boolean ok = false;
                            for (String suf : suffixes) {
                                String raw = httpGet(base + suf, tok, null);
                                if (raw != null && raw.trim().startsWith("{")) {
                                    res.put("ok", true);
                                    res.put("endpoint", base + suf);
                                    res.put("data", new JSONObject(raw));
                                    ok = true;
                                    break;
                                }
                            }
                            if (!ok) { res.put("ok", false); res.put("error", "Could not reach server or invalid JSON"); }
                        }
                        eval("window['" + cb + "'] && window['" + cb + "'](" + res.toString() + ");");
                    } else if ("apple_home".equals(cmd)) {
                        JSONObject b = new JSONObject();
                        b.put("tracks", parseAppleTracks(httpGet("https://itunes.apple.com/search?term=top+hits&entity=song&limit=16", null, null)));
                        b.put("albums", parseAppleAlbums(httpGet("https://itunes.apple.com/search?term=2025+hits&entity=album&limit=10", null, null)));
                        b.put("playlists", new JSONArray());
                        eval("window.__onHomeLoaded && window.__onHomeLoaded(" + b.toString() + ");");
                    } else if ("apple_search".equals(cmd)) {
                        String q = enc(obj.optString("query", ""));
                        JSONObject b = new JSONObject();
                        b.put("tracks", parseAppleTracks(httpGet("https://itunes.apple.com/search?term=" + q + "&entity=song&limit=18", null, null)));
                        b.put("albums", parseAppleAlbums(httpGet("https://itunes.apple.com/search?term=" + q + "&entity=album&limit=10", null, null)));
                        b.put("playlists", new JSONArray());
                        eval("window.__onSearchBundle && window.__onSearchBundle(" + b.toString() + ");");
                    } else if ("apple_album".equals(cmd)) {
                        String cid = enc(obj.optString("id", "").replace("apple_album:", ""));
                        JSONArray tracks = parseAppleTracks(httpGet("https://itunes.apple.com/lookup?id=" + cid + "&entity=song", null, null));
                        eval("window.__onPlaylistLoaded && window.__onPlaylistLoaded(" + tracks.toString() + ");");
                    } else if ("play".equals(cmd)) {
                        resolveAndPlay(obj, playGen.incrementAndGet(), 0);
                    } else if ("addon_check".equals(cmd)) {
                        String msg;
                        try { msg = "Connected: " + Resolver.manifest(obj.optString("url"), losslessOutput()).optString("name", "addon"); }
                        catch (Exception e) { msg = "Addon not usable: " + e.getMessage(); }
                        eval("showToast(" + JSONObject.quote(msg) + ")");
                    } else if ("muzo_search".equals(cmd)) {
                        String key = obj.optString("api_key", "");
                        String q = enc(obj.optString("query", ""));
                        JSONObject bundle = parseMuzoBundle(httpGet("https://data.kouzu.in/api/v1/ytm/search?q=" + q, null, key));
                        eval("window.__onSearchBundle && window.__onSearchBundle(" + bundle.toString() + ");");
                    } else if ("muzo_collection".equals(cmd)) {
                        String key = obj.optString("api_key", "");
                        String kind = obj.optString("kind", "playlist");
                        String id = enc(obj.optString("id", ""));
                        String ep = "album".equals(kind) ? "/api/v1/ytm/album?id=" : "/api/v1/ytm/playlist?id=";
                        JSONArray tracks = parseMuzoCollection(httpGet("https://data.kouzu.in" + ep + id, null, key));
                        eval("window.__onPlaylistLoaded && window.__onPlaylistLoaded(" + tracks.toString() + ");");
                    } else if ("muzo_related".equals(cmd)) {
                        String key = obj.optString("api_key", "");
                        String vid = enc(obj.optString("video_id", ""));
                        JSONObject b = parseMuzoBundle(httpGet("https://data.kouzu.in/api/v1/ytm/related?id=" + vid, null, key));
                        JSONArray rel = b.optJSONArray("tracks");
                        if (rel == null || rel.length() == 0) {
                            rel = parseMuzoBundle(httpGet("https://data.kouzu.in/api/v1/ytm/next?id=" + vid, null, key)).optJSONArray("tracks");
                        }
                        if (rel != null) eval("window.__onRelatedLoaded && window.__onRelatedLoaded(" + rel.toString() + ");");
                    } else if ("jamendo_home".equals(cmd)) {
                        String cid = enc(obj.optString("client_id", "7f64b0b1"));
                        JSONArray tracks = parseJamendo(httpGet("https://api.jamendo.com/v3.0/tracks/?client_id=" + cid + "&format=json&limit=20&order=popularity_total&audioformat=flac", null, null));
                        JSONObject bundle = new JSONObject();
                        bundle.put("tracks", tracks);
                        eval("window.__onHomeLoaded && window.__onHomeLoaded(" + bundle.toString() + ");");
                    } else if ("jamendo_search".equals(cmd)) {
                        String cid = enc(obj.optString("client_id", "7f64b0b1"));
                        String q = enc(obj.optString("query", ""));
                        JSONArray tracks = parseJamendo(httpGet("https://api.jamendo.com/v3.0/tracks/?client_id=" + cid + "&format=json&limit=20&search=" + q + "&audioformat=flac", null, null));
                        eval("window.__onSearchLoaded && window.__onSearchLoaded(" + tracks.toString() + ");");
                    } else if ("fetch_home".equals(cmd)) {
                        JSONArray tracks = parseAudius(httpGet("https://api.audius.co/v1/tracks/trending?app_name=AuraMusic&limit=16", null, null));
                        JSONObject bundle = new JSONObject();
                        bundle.put("tracks", tracks);
                        eval("window.__onHomeLoaded && window.__onHomeLoaded(" + bundle.toString() + ");");
                    } else if ("fetch_radio".equals(cmd)) {
                        String tag = obj.optString("tag", "flac");
                        String u = "flac".equalsIgnoreCase(tag)
                            ? "https://de1.api.radio-browser.info/json/stations/search?codec=FLAC&limit=20&order=votes&reverse=true&hidebroken=true"
                            : "https://de1.api.radio-browser.info/json/stations/bytag/" + enc(tag) + "?limit=15&order=votes&reverse=true&hidebroken=true";
                        String raw = httpGet(u, null, null);
                        JSONArray out = new JSONArray();
                        if (raw != null) {
                            JSONArray arr = new JSONArray(raw);
                            for (int i = 0; i < arr.length(); i++) {
                                JSONObject s = arr.getJSONObject(i);
                                String stream = s.optString("url_resolved", "");
                                if (stream.isEmpty()) continue;
                                JSONObject o = new JSONObject();
                                o.put("id", "radio:" + s.optString("stationuuid", "" + i));
                                o.put("title", s.optString("name", "Radio").trim());
                                o.put("artist", s.optString("country", "Live Radio"));
                                o.put("cover", s.optString("favicon", ""));
                                o.put("stream_url", stream);
                                String codec = s.optString("codec", "MP3");
                                o.put("quality_label", "FLAC".equalsIgnoreCase(codec) ? "Live Lossless FLAC" : "Live " + codec);
                                o.put("badge", "FLAC".equalsIgnoreCase(codec) ? "FLAC LIVE" : "LIVE");
                                out.put(o);
                            }
                        }
                        eval("window.__onRadioLoaded && window.__onRadioLoaded(" + out.toString() + ");");
                    } else if ("fetch_lyrics".equals(cmd)) {
                        String u = "https://lrclib.net/api/get?artist_name=" + enc(obj.optString("artist", "")) + "&track_name=" + enc(obj.optString("title", ""));
                        String raw = httpGet(u, null, null);
                        if (raw != null) eval("window.__onLyricsLoaded && window.__onLyricsLoaded(" + raw + ");");
                    } else if ("pause".equals(cmd)) {
                        runOnUiThread(() -> { if (mediaPlayer != null && playerPrepared) mediaPlayer.pause(); });
                    } else if ("resume".equals(cmd)) {
                        runOnUiThread(() -> { if (mediaPlayer != null && playerPrepared) mediaPlayer.start(); });
                    } else if ("seek".equals(cmd)) {
                        final int ms = (int)(obj.optDouble("secs", 0) * 1000);
                        runOnUiThread(() -> { if (mediaPlayer != null && playerPrepared) mediaPlayer.seekTo(ms); });
                    } else if ("set_crossfade".equals(cmd)) {
                        crossfadeSecs = Math.max(0, Math.min(12, obj.optInt("secs", 0)));
                    } else if ("set_eq".equals(cmd)) {
                        JSONArray b = obj.optJSONArray("bands");
                        if (b != null) {
                            for (int i = 0; i < 5 && i < b.length(); i++) eqBands[i] = b.optInt(i, 0);
                            runOnUiThread(() -> applyEqToPlayer());
                        }
                    }
                } catch (Exception ignored) {}
            });
        }
    }
}
