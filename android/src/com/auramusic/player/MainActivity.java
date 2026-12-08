package com.auramusic.player;

import android.app.Activity;
import android.graphics.Color;
import android.media.MediaPlayer;
import android.net.Uri;
import android.os.Bundle;
import android.webkit.JavascriptInterface;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.net.HttpURLConnection;
import java.net.URL;
import java.net.URLEncoder;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.Map;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

public class MainActivity extends Activity {
    private WebView webView;
    private MediaPlayer mediaPlayer;
    private final ExecutorService executor = Executors.newCachedThreadPool();

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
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
        webView.setWebViewClient(new WebViewClient() {
            @Override
            public void onPageFinished(WebView view, String url) {
                view.evaluateJavascript(
                    "document.querySelector('.top-bar').style.display='none';" +
                    "document.querySelector('.desktop-shell').style.padding='0';" +
                    "var pf=document.querySelector('.phone-frame'); if(pf){pf.style.width='100vw';pf.style.height='100vh';pf.style.borderRadius='0';pf.style.border='none';}",
                    null
                );
            }
        });
        setContentView(webView);
        webView.loadUrl("file:///android_asset/index.html");
    }

    private void eval(final String js) {
        runOnUiThread(() -> webView.evaluateJavascript(js, null));
    }

    private String httpGet(String urlStr, String bearer, String apiKey) {
        try {
            HttpURLConnection conn = (HttpURLConnection) new URL(urlStr).openConnection();
            conn.setRequestProperty("User-Agent", "AuraMusic-Android/1.0");
            if (bearer != null && !bearer.isEmpty()) {
                conn.setRequestProperty("Authorization", "Bearer " + bearer);
            }
            if (apiKey != null && !apiKey.isEmpty()) {
                conn.setRequestProperty("x-api-key", apiKey);
            }
            conn.setConnectTimeout(10000);
            conn.setReadTimeout(12000);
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

    private String httpGet(String urlStr, String bearer) {
        return httpGet(urlStr, bearer, null);
    }

    private JSONArray parseMuzoSections(String raw) {
        JSONArray out = new JSONArray();
        if (raw == null) return out;
        try {
            JSONArray sections = new JSONObject(raw).optJSONArray("sections");
            if (sections == null) return out;
            for (int s = 0; s < sections.length(); s++) {
                JSONObject sec = sections.getJSONObject(s);
                JSONArray items = sec.optJSONArray("items");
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
                    o.put("quality_label", "24-bit Lossless FLAC");
                    o.put("badge", "24-BIT FLAC");
                    out.put(o);
                }
            }
        } catch (Exception ignored) {}
        return out;
    }

    private static String enc(String s) {
        try { return URLEncoder.encode(s, "UTF-8").replace("+", "%20"); }
        catch (Exception e) { return s; }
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
                o.put("stream_url", "https://discoveryprovider.audius.co/v1/tracks/" + id + "/stream?app_name=AuraMusic");
                o.put("quality_label", "320 kbps Full Stream");
                o.put("badge", "FULL 320K");
                out.put(o);
            }
        } catch (Exception ignored) {}
        return out;
    }

    private JSONArray parseDeezerTracks(String raw) {
        JSONArray out = new JSONArray();
        if (raw == null) return out;
        try {
            JSONArray data = new JSONObject(raw).optJSONArray("data");
            if (data == null) return out;
            for (int i = 0; i < data.length(); i++) {
                JSONObject t = data.getJSONObject(i);
                String prev = t.optString("preview", "");
                if (prev.isEmpty()) continue;
                JSONObject o = new JSONObject();
                o.put("id", "dz:" + t.optString("id"));
                o.put("title", t.optString("title", "Track"));
                JSONObject a = t.optJSONObject("artist");
                o.put("artist", a != null ? a.optString("name", "Artist") : "Artist");
                JSONObject alb = t.optJSONObject("album");
                o.put("cover", alb != null ? alb.optString("cover_medium", "") : "");
                o.put("duration_secs", t.optDouble("duration", 30));
                o.put("stream_url", prev);
                o.put("quality_label", "Deezer · 30s Preview");
                o.put("badge", "PREVIEW");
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
                    if ("fetch_home".equals(cmd)) {
                        JSONArray tracks = parseAudius(httpGet("https://discoveryprovider.audius.co/v1/tracks/trending?app_name=AuraMusic&limit=12", null));
                        JSONArray dz = parseDeezerTracks(httpGet("https://api.deezer.com/chart/0/tracks?limit=12", null));
                        for (int i = 0; i < dz.length(); i++) tracks.put(dz.get(i));
                        JSONObject bundle = new JSONObject();
                        bundle.put("tracks", tracks);
                        bundle.put("playlists", new JSONArray());
                        bundle.put("artists", new JSONArray());
                        eval("window.__onHomeLoaded && window.__onHomeLoaded(" + bundle.toString() + ");");
                    } else if ("search_online".equals(cmd)) {
                        String q = enc(obj.optString("query", ""));
                        JSONArray tracks = parseAudius(httpGet("https://discoveryprovider.audius.co/v1/tracks/search?query=" + q + "&app_name=AuraMusic&limit=10", null));
                        JSONArray dz = parseDeezerTracks(httpGet("https://api.deezer.com/search?q=" + q + "&limit=12", null));
                        for (int i = 0; i < dz.length(); i++) tracks.put(dz.get(i));
                        eval("window.__onSearchLoaded && window.__onSearchLoaded(" + tracks.toString() + ");");
                    } else if ("fetch_radio".equals(cmd)) {
                        String tag = obj.optString("tag", "lofi");
                        String u = "flac".equalsIgnoreCase(tag)
                            ? "https://de1.api.radio-browser.info/json/stations/search?codec=FLAC&limit=20&order=votes&reverse=true&hidebroken=true"
                            : "https://de1.api.radio-browser.info/json/stations/bytag/" + enc(tag) + "?limit=15&order=votes&reverse=true&hidebroken=true";
                        String raw = httpGet(u, null);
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
                        String raw = httpGet(u, null);
                        if (raw != null) eval("window.__onLyricsLoaded && window.__onLyricsLoaded(" + raw + ");");
                    } else if ("custom_get".equals(cmd)) {
                        String raw = httpGet(obj.optString("url", ""), obj.optString("token", ""));
                        String cb = obj.optString("cb", "__onCustomHome");
                        eval("window['" + cb + "'] && window['" + cb + "'](" + (raw != null ? raw : "null") + ");");
                    } else if ("muzo_home".equals(cmd)) {
                        String key = obj.optString("api_key", "");
                        JSONArray tracks = parseMuzoSections(httpGet("https://data.kouzu.in/api/v1/ytm/home", null, key));
                        JSONObject bundle = new JSONObject();
                        bundle.put("tracks", tracks);
                        bundle.put("playlists", new JSONArray());
                        bundle.put("artists", new JSONArray());
                        eval("window.__onHomeLoaded && window.__onHomeLoaded(" + bundle.toString() + ");");
                    } else if ("muzo_search".equals(cmd)) {
                        String key = obj.optString("api_key", "");
                        String q = enc(obj.optString("query", ""));
                        JSONArray tracks = parseMuzoSections(httpGet("https://data.kouzu.in/api/v1/ytm/search?q=" + q, null, key));
                        eval("window.__onSearchLoaded && window.__onSearchLoaded(" + tracks.toString() + ");");
                    } else if ("play_muzo".equals(cmd)) {
                        String key = obj.optString("api_key", "");
                        String vid = enc(obj.optString("video_id", ""));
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
                                streamUrl = r2.optString("losslessUrl", null);
                                if (streamUrl == null) streamUrl = r2.optString("m4aUrl", null);
                            }
                        }
                        if (streamUrl != null) {
                            final String finalUrl = streamUrl;
                            runOnUiThread(() -> {
                                try {
                                    if (mediaPlayer != null) { mediaPlayer.release(); }
                                    mediaPlayer = new MediaPlayer();
                                    Map<String, String> hdr = new HashMap<>();
                                    hdr.put("Authorization", "Bearer " + key);
                                    mediaPlayer.setDataSource(MainActivity.this, Uri.parse(finalUrl), hdr);
                                    mediaPlayer.prepareAsync();
                                    mediaPlayer.setOnPreparedListener(MediaPlayer::start);
                                } catch (Exception ignored) {}
                            });
                        }
                    } else if ("pause".equals(cmd)) {
                        runOnUiThread(() -> { if (mediaPlayer != null && mediaPlayer.isPlaying()) mediaPlayer.pause(); });
                    } else if ("resume".equals(cmd)) {
                        runOnUiThread(() -> { if (mediaPlayer != null && !mediaPlayer.isPlaying()) mediaPlayer.start(); });
                    } else if ("jamendo_home".equals(cmd)) {
                        String cid = enc(obj.optString("client_id", "7f64b0b1"));
                        String raw = httpGet("https://api.jamendo.com/v3.0/tracks/?client_id=" + cid + "&format=json&limit=16&order=popularity_total&audioformat=flac", null, null);
                        JSONArray tracks = new JSONArray();
                        if (raw != null) {
                            JSONArray res = new JSONObject(raw).optJSONArray("results");
                            if (res != null) {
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
                                    o.put("quality_label", "Lossless FLAC (Jamendo)");
                                    o.put("badge", "JAMENDO FLAC");
                                    tracks.put(o);
                                }
                            }
                        }
                        JSONObject bundle = new JSONObject();
                        bundle.put("tracks", tracks);
                        bundle.put("playlists", new JSONArray());
                        bundle.put("albums", new JSONArray());
                        bundle.put("artists", new JSONArray());
                        eval("window.__onHomeLoaded && window.__onHomeLoaded(" + bundle.toString() + ");");
                    } else if ("seek".equals(cmd)) {
                        int ms = (int)(obj.optDouble("secs", 0) * 1000);
                        runOnUiThread(() -> { if (mediaPlayer != null) mediaPlayer.seekTo(ms); });
                    }
                } catch (Exception ignored) {}
            });
        }
    }
}
