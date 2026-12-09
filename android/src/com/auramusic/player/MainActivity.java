package com.auramusic.player;

import android.app.Activity;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.media.MediaPlayer;
import android.media.audiofx.Equalizer;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.webkit.JavascriptInterface;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.BufferedReader;
import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.net.HttpURLConnection;
import java.net.URL;
import java.net.URLEncoder;
import java.nio.charset.StandardCharsets;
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

    private final Runnable ticker = new Runnable() {
        @Override
        public void run() {
            try {
                if (mediaPlayer != null) {
                    boolean playing = mediaPlayer.isPlaying();
                    double pos = mediaPlayer.getCurrentPosition() / 1000.0;
                    double dur = mediaPlayer.getDuration() / 1000.0;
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
        webView.loadUrl("file:///android_asset/index.html");
        handler.postDelayed(ticker, 500);
    }

    @Override
    protected void onDestroy() {
        handler.removeCallbacks(ticker);
        releasePlayer();
        super.onDestroy();
    }

    private void releasePlayer() {
        try { if (equalizer != null) { equalizer.release(); equalizer = null; } } catch (Exception ignored) {}
        try { if (mediaPlayer != null) { mediaPlayer.release(); mediaPlayer = null; } } catch (Exception ignored) {}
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

    private JSONArray parseMuzoSections(String raw) {
        JSONArray out = new JSONArray();
        if (raw == null) return out;
        try {
            JSONArray sections = new JSONObject(raw).optJSONArray("sections");
            if (sections == null) return out;
            for (int s = 0; s < sections.length(); s++) {
                JSONArray items = sections.getJSONObject(s).optJSONArray("items");
                if (items == null) continue;
                for (int i = 0; i < items.length(); i++) {
                    JSONObject it = items.getJSONObject(i);
                    String typ = it.optString("type", "song");
                    if (!"song".equals(typ) && !"video".equals(typ)) continue;
                    String id = it.optString("id", it.optString("videoId", ""));
                    if (id.isEmpty()) continue;
                    JSONObject o = new JSONObject();
                    o.put("id", "muzo:" + id);
                    o.put("title", it.optString("title", "Track"));
                    JSONArray arts = it.optJSONArray("artists");
                    String artist = (arts != null && arts.length() > 0) ? arts.getJSONObject(0).optString("name", "Muzo") : it.optString("subtitle", "Muzo");
                    o.put("artist", artist);
                    JSONArray thumbs = it.optJSONArray("thumbnails");
                    String cover = (thumbs != null && thumbs.length() > 0) ? thumbs.getJSONObject(thumbs.length() - 1).optString("url", "") : "";
                    o.put("cover", cover);
                    o.put("duration_secs", it.optDouble("durationSeconds", 200));
                    o.put("stream_url", "muzo:" + id);
                    o.put("badge", "FLAC");
                    out.put(o);
                }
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

    public class AuraBridge {
        @JavascriptInterface
        public void postMessage(final String jsonStr) {
            executor.execute(() -> {
                try {
                    JSONObject obj = new JSONObject(jsonStr);
                    String cmd = obj.optString("cmd", "");

                    if ("muzo_home".equals(cmd)) {
                        String cached = prefs.getString("muzo_home", null);
                        if (cached != null) {
                            eval("window.__onHomeLoaded && window.__onHomeLoaded(" + cached + ");");
                        }
                        String key = obj.optString("api_key", "");
                        JSONArray tracks = parseMuzoSections(httpGet("https://data.kouzu.in/api/v1/ytm/home", null, key));
                        if (tracks.length() > 0) {
                            JSONObject bundle = new JSONObject();
                            bundle.put("tracks", tracks);
                            String out = bundle.toString();
                            prefs.edit().putString("muzo_home", out).apply();
                            eval("window.__onHomeLoaded && window.__onHomeLoaded(" + out + ");");
                        }
                    } else if ("muzo_search".equals(cmd)) {
                        String key = obj.optString("api_key", "");
                        String q = enc(obj.optString("query", ""));
                        JSONArray tracks = parseMuzoSections(httpGet("https://data.kouzu.in/api/v1/ytm/search?q=" + q, null, key));
                        eval("window.__onSearchLoaded && window.__onSearchLoaded(" + tracks.toString() + ");");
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
                    } else if ("play_muzo".equals(cmd)) {
                        final int myGen = playGen.incrementAndGet();
                        final String key = obj.optString("api_key", "");
                        final String vid = enc(obj.optString("video_id", ""));
                        String raw = httpGet("https://data.kouzu.in/api/v1/stream/lossless?id=" + vid, null, key);
                        String streamUrl = null;
                        if (raw != null) {
                            JSONObject r = new JSONObject(raw);
                            if (r.optBoolean("available", false)) streamUrl = r.optString("url", null);
                        }
                        if (streamUrl == null) {
                            String raw2 = httpGet("https://data.kouzu.in/api/v1/stream?id=" + vid, null, key);
                            if (raw2 != null) {
                                JSONObject r2 = new JSONObject(raw2);
                                streamUrl = r2.optString("losslessUrl", r2.optString("m4aUrl", null));
                            }
                        }
                        if (streamUrl == null || playGen.get() != myGen) {
                            eval("window.__onError && window.__onError('Stream unavailable for this track');");
                            return;
                        }
                        File outFile = new File(getCacheDir(), "current_muzo.flac");
                        HttpURLConnection conn = (HttpURLConnection) new URL(streamUrl).openConnection();
                        conn.setRequestProperty("User-Agent", "AuraMusic-Android/1.0");
                        conn.setRequestProperty("Authorization", "Bearer " + key);
                        conn.setConnectTimeout(10000);
                        conn.setReadTimeout(20000);
                        if (conn.getResponseCode() >= 400) {
                            eval("window.__onError && window.__onError('CDN error: " + conn.getResponseCode() + "');");
                            return;
                        }
                        try (InputStream is = conn.getInputStream(); FileOutputStream fos = new FileOutputStream(outFile)) {
                            byte[] buf = new byte[32768];
                            int n;
                            while ((n = is.read(buf)) != -1) {
                                if (playGen.get() != myGen) return;
                                fos.write(buf, 0, n);
                            }
                        }
                        if (playGen.get() != myGen) return;
                        final String path = outFile.getAbsolutePath();
                        runOnUiThread(() -> {
                            try {
                                releasePlayer();
                                mediaPlayer = new MediaPlayer();
                                mediaPlayer.setDataSource(path);
                                mediaPlayer.setOnErrorListener((mp, what, extra) -> {
                                    eval("window.__onError && window.__onError('Playback error " + what + "');");
                                    return true;
                                });
                                mediaPlayer.prepare();
                                applyEqToPlayer();
                                mediaPlayer.start();
                            } catch (Exception e) {
                                eval("window.__onError && window.__onError('Audio error');");
                            }
                        });
                    } else if ("pause".equals(cmd)) {
                        playGen.incrementAndGet();
                        runOnUiThread(() -> { if (mediaPlayer != null && mediaPlayer.isPlaying()) mediaPlayer.pause(); });
                    } else if ("resume".equals(cmd)) {
                        runOnUiThread(() -> { if (mediaPlayer != null && !mediaPlayer.isPlaying()) mediaPlayer.start(); });
                    } else if ("seek".equals(cmd)) {
                        final int ms = (int)(obj.optDouble("secs", 0) * 1000);
                        runOnUiThread(() -> { if (mediaPlayer != null) mediaPlayer.seekTo(ms); });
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
