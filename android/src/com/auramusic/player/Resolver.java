package com.auramusic.player;

import org.json.*;
import java.io.*;
import java.net.*;
import java.util.*;

/** BitChord-protocol addon client: manifest -> search -> match -> stream. */
final class Resolver {
    static final class Result {
        final String url, source, quality;
        Result(String u, String s, String q) { url = u; source = s; quality = q; }
    }
    static String enc(String s) {
        try { return URLEncoder.encode(s, "UTF-8").replace("+", "%20"); } catch (Exception e) { return s; }
    }
    private static JSONObject get(String url) throws Exception {
        HttpURLConnection c = (HttpURLConnection) new URL(url).openConnection();
        c.setConnectTimeout(8000); c.setReadTimeout(10000);
        c.setRequestProperty("User-Agent", "AuraMusic-Android/1.0");
        int code = c.getResponseCode();
        String auth = c.getHeaderField("WWW-Authenticate");
        if (code == 401 && auth != null && auth.startsWith("BitChord")) throw new IOException("only accepts the official BitChord app");
        if (code >= 400) throw new IOException("HTTP " + code);
        try (BufferedReader r = new BufferedReader(new InputStreamReader(c.getInputStream(), "UTF-8"))) {
            StringBuilder b = new StringBuilder(); String l;
            while ((l = r.readLine()) != null) b.append(l);
            return new JSONObject(b.toString());
        }
    }
    static String root(String u) {
        return u.trim().replaceAll("/manifest\\.json$", "").replaceAll("/+$", "");
    }
    private static boolean on(JSONObject o, String k) {
        String v = o.optString(k); return v.equals("1") || v.equals("true");
    }
    /** Throws with a readable reason if this app may not use the addon. */
    static JSONObject manifest(String base, boolean losslessOutput) throws Exception {
        JSONObject m = get(root(base) + "/manifest.json");
        if (m.optString("id").isEmpty()) throw new IOException("not an addon manifest");
        if (on(m, "bitchordAuth")) throw new IOException("only accepts the official BitChord app");
        if (on(m, "checkValidLossless") && !losslessOutput) throw new IOException("needs wired or USB audio");
        return m;
    }
    private static String quality(JSONObject m, String pick) {
        JSONArray s = m.optJSONArray("settings");
        for (int i = 0; s != null && i < s.length(); i++) {
            JSONObject o = s.optJSONObject(i);
            JSONArray opts = o == null ? null : o.optJSONArray("options");
            if (opts == null || !"quality".equals(o.optString("key"))) continue;
            for (int j = 0; j < opts.length(); j++) {
                String v = opts.optJSONObject(j).optString("value");
                if (v.equalsIgnoreCase(pick)) return v;
            }
            return opts.optJSONObject(0).optString("value");
        }
        return pick.equals("high") ? "HIGH" : pick.equals("low") ? "LOW" : "LOSSLESS";
    }
    private static String norm(String s) {
        return s.toLowerCase(Locale.ROOT).replaceAll("\\(.*?\\)|\\[.*?\\]", "").replaceAll("[^\\p{L}\\p{M}\\p{N}]", "");
    }
    static boolean matches(String title, String artist, double secs, String t, String a, double d) {
        for (String w : new String[]{"live", "remix", "instrumental", "karaoke", "cover", "sped up", "slowed"}) {
            String re = "(?s).*\\b" + w + "\\b.*";
            if (title.toLowerCase().matches(re) != t.toLowerCase().matches(re)) return false;
        }
        String x = norm(title), y = norm(t);
        if (x.isEmpty() || !x.equals(y)) return false;
        boolean close = secs > 0 && d > 0 && Math.abs(secs - d) <= 8;
        if (secs > 0 && d > 0 && !close) return false;
        String first = norm(artist.split("(?i),|&| feat\\.? | x ")[0]);
        return a.isEmpty() ? close : norm(a).contains(first);
    }
    static Result addon(String base, boolean lossless, String pick, String title, String artist, double secs) throws Exception {
        String b = root(base);
        JSONObject m = manifest(b, lossless);
        String q = enc(quality(m, pick));
        JSONArray rows = get(b + "/search?q=" + enc(title + " " + artist) + "&quality=" + q).optJSONArray("tracks");
        for (int i = 0; rows != null && i < rows.length(); i++) {
            JSONObject h = rows.getJSONObject(i);
            if (!matches(title, artist, secs, h.optString("title"), h.optString("artist"), h.optDouble("duration", 0))) continue;
            String url = h.optString("streamURL"), label = h.optString("audioQuality", "Addon");
            try {
                JSONObject s = get(b + "/stream/" + enc(h.getString("id")) + "?quality=" + q);
                // Protected streams are refused; DASH is not playable by MediaPlayer.
                if (s.optBoolean("encrypted") || "dash".equals(s.optString("manifest"))) continue;
                url = s.optString("url", url);
                label = s.optString("quality", label);
            } catch (IOException e) { if (url.isEmpty()) continue; }
            if (url.startsWith("http")) return new Result(url, m.optString("name", "Addon"), label);
        }
        return null;
    }
}
