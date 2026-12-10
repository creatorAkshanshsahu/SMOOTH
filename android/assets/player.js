let queue = [], sync = [], pane = "art", open_ = false, via = "", seeking = false;
const esc = s => String(s ?? "").replace(/[&<>"']/g, c => `&#${c.charCodeAt(0)};`);
const addonUrl = () => { const u = sGet("bitchord_url", ""); return u === "off" ? "" : u; };
const $ = id => document.getElementById(id);

document.head.insertAdjacentHTML("beforeend", `<style>
#fp{position:fixed;inset:0;z-index:50;background:#141218;transform:translateY(100%);transition:transform .32s cubic-bezier(.2,.8,.2,1);visibility:hidden;overflow:hidden}
#fp.open{transform:none;visibility:visible}
#fpBg{position:absolute;inset:-80px;background-size:cover;background-position:center;filter:blur(60px) saturate(1.7) brightness(.5)}
#fpIn{position:relative;height:100%;display:flex;flex-direction:column;padding:10px 28px 24px;color:#fff}
#fp button{background:none;border:0;color:#fff}
.grab{align-self:center;padding:6px 20px 14px}.grab i{display:block;width:38px;height:5px;border-radius:3px;background:#fff6}
.stage{flex:1;min-height:0;overflow-y:auto;display:flex;flex-direction:column}
.cover{width:min(100%,46vh);aspect-ratio:1;border-radius:14px;margin:auto;object-fit:cover;background:#ffffff14;box-shadow:0 24px 60px #0008;transition:transform .35s}
.paused .cover{transform:scale(.82)}
.ln{font-size:26px;font-weight:800;line-height:1.3;margin:10px 0;opacity:.35}.ln.on{opacity:1}
.q{display:flex;gap:12px;align-items:center;padding:8px 0}.q img{width:44px;height:44px;border-radius:7px}
.tt{font-size:22px;font-weight:700;margin-top:18px}.ar{font-size:18px;opacity:.65}.tt,.ar{white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
#fpSeek{width:100%;accent-color:#fff;margin-top:18px}
.tm{display:flex;justify-content:space-between;font-size:11px;opacity:.65}.tm b{font-weight:600}
.row{display:flex;justify-content:space-around;align-items:center;margin-top:14px}.row svg{width:42px;height:42px;fill:#fff}
.tabs button{padding:8px 14px;border-radius:9px;font-size:13px}#fp .tabs button.on{background:#ffffff2e}
@media (prefers-reduced-motion:reduce){#fp,.cover{transition:none}}
</style>`);
document.body.insertAdjacentHTML("beforeend", `<div id="fp"><div id="fpBg"></div><div id="fpIn"></div></div>`);

const icon = d => `<svg viewBox="0 0 24 24"><path d="${d}"/></svg>`;
function paint() {
  const t = currentTrack; if (!open_ || !t) return;
  const art = esc(t.cover || "");
  $("fpBg").style.backgroundImage = t.cover ? `url("${encodeURI(t.cover)}")` : "none";
  const stage = pane === "lyrics"
    ? (sync.length ? sync.map((l, i) => `<div class="ln" onclick="seekSecs(${l.at})">${esc(l.text)}</div>`).join("") : lyrics.map(l => `<div class="ln on">${esc(l)}</div>`).join(""))
    : pane === "queue"
    ? queue.map((q, i) => `<div class="q" style="opacity:${q.id === t.id ? 1 : .65}" onclick="playTrack(queue[${i}])"><img src="${esc(q.cover)}" alt=""><div class="meta"><div class="t-name">${esc(q.title)}</div><div class="t-sub">${esc(q.artist)}</div></div></div>`).join("")
    : art ? `<img class="cover" src="${art}" alt="">` : `<div class="cover"></div>`;
  $("fpIn").innerHTML = `<button class="grab" aria-label="Close player" onclick="closePlayer()"><i></i></button>
    <div class="stage">${stage}</div>
    <div class="tt">${esc(t.title)}</div><div class="ar">${esc(t.artist)}</div>
    <input id="fpSeek" type="range" max="1000" aria-label="Seek" oninput="seeking=true" onchange="seeking=false;seekSecs(this.value/1000*duration)">
    <div class="tm"><span id="fpT1"></span><b>${esc(via)}</b><span id="fpT2"></span></div>
    <div class="row"><button aria-label="Previous" onclick="prevTrack()">${icon("M11 12 21 5v14zM2 12l10-7v14z")}</button>
      <button aria-label="Play or pause" onclick="togglePlay()">${icon(isPaused ? "M7 4l13 8-13 8z" : "M6 4h4v16H6zM14 4h4v16h-4z")}</button>
      <button aria-label="Next" onclick="nextTrack()">${icon("M13 12 3 19V5zM22 12l-10 7V5z")}</button></div>
    <div class="row tabs">${[["art","Playing"],["lyrics","Lyrics"],["queue","Up next"]].map(([k, n]) => `<button class="${pane === k ? "on" : ""}" onclick="pane='${k}';paint()">${n}</button>`).join("")}</div>`;
  $("fp").classList.toggle("paused", isPaused);
  tick();
}
let line = -1;
function tick() {
  if (!open_ || !$("fpSeek")) return;
  if (!seeking) $("fpSeek").value = duration ? position / duration * 1000 : 0;
  $("fpT1").textContent = fmt(position); $("fpT2").textContent = "-" + fmt(Math.max(0, duration - position));
  const els = document.querySelectorAll(".ln");
  if (pane !== "lyrics" || !sync.length) return;
  const i = sync.findLastIndex(l => l.at <= position + .2);
  els.forEach((e, k) => e.classList.toggle("on", k === i));
  if (i !== line && els[i]) els[i].scrollIntoView({ block: "center", behavior: "smooth" });
  line = i;
}
function openPlayer() { if (!currentTrack) return showToast("Pick a song first"); open_ = true; $("fp").classList.add("open"); paint(); }
function closePlayer() { open_ = false; $("fp").classList.remove("open"); }
window.__back = () => { if (!open_) return false; closePlayer(); return true; };

function playTrack(t) {
  if (!t) return;
  const list = [radioStations, recommended, tracks].find(l => l.includes(t));
  if (list) queue = list.slice();
  currentTrack = t; isPaused = false; position = 0; duration = t.duration_secs || 0;
  via = "Finding source…"; sync = []; lyrics = ["Loading lyrics…"];
  send({ cmd: "play", id: String(t.id), title: t.title, artist: t.artist, duration, stream_url: t.stream_url || "", badge: t.badge || "",
    addon: addonUrl(), quality: audioQuality, muzo_key: sGet("muzo_key", DEFAULT_MUZO) });
  send({ cmd: "fetch_lyrics", artist: t.artist, title: t.title });
  updateMini(); render(); paint();
}
function togglePlay() {
  if (!currentTrack) return playTrack(tracks[0]);
  send({ cmd: isPaused ? "resume" : "pause" }); isPaused = !isPaused; updateMini(); paint();
}
function step(n) { const i = queue.findIndex(x => x.id === currentTrack?.id); if (queue.length) playTrack(queue[(i + n + queue.length) % queue.length]); }
function nextTrack() { step(1); }
function prevTrack() { position > 3 ? seekSecs(0) : step(-1); }
function seekSecs(s) { position = s; send({ cmd: "seek", secs: s }); tick(); }

window.__onEnded = nextTrack;
window.__onResolved = v => { via = v; paint(); };
window.__onState = st => {
  const changed = isPaused !== !!st.paused;
  isPaused = !!st.paused; position = st.position; if (st.duration) duration = st.duration;
  updateMini(); changed ? paint() : tick();
};
window.__onLyricsLoaded = d => {
  sync = [...(d?.syncedLyrics || "").matchAll(/\[(\d+):(\d+(?:\.\d+)?)\](.*)/g)].map(m => ({ at: +m[1] * 60 + +m[2], text: m[3].trim() || "♪" }));
  lyrics = (d?.plainLyrics || "No lyrics found").split("\n");
  paint();
};

function updateMini() {
  $("miniPlayer").classList.toggle("hidden", !currentTrack);
  if (!currentTrack) return;
  $("miniTitle").textContent = currentTrack.title;
  $("miniSub").textContent = currentTrack.artist;
  const art = currentTrack.cover ? `<img src="${esc(currentTrack.cover)}" alt="">` : "♫";
  if ($("miniThumb").dataset.c !== art) { $("miniThumb").innerHTML = art; $("miniThumb").dataset.c = art; }
  $("miniPlayBtn").textContent = isPaused ? "▶" : "⏸";
}
