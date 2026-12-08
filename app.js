const iconPaths = {
  home: '<path d="m3 10.7 9-7.5 9 7.5"/><path d="M5.5 9.7V20a1 1 0 0 0 1 1h11a1 1 0 0 0 1-1V9.7M9.2 21v-6.2h5.6V21"/>',
  compass: '<circle cx="12" cy="12" r="9"/><path d="m15.8 8.2-2.5 5.1-5.1 2.5 2.5-5.1 5.1-2.5Z"/>',
  radio: '<path d="M4 9.5h16a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2Z"/><path d="m6 9 12-6M7.5 13.2h.01M11.5 13.2h.01M7 16.5h9"/><circle cx="18" cy="16" r="1"/>',
  sparkles: '<path d="m12 3 1.5 5.5L19 10l-5.5 1.5L12 17l-1.5-5.5L5 10l5.5-1.5L12 3Z"/><path d="m19 15 .9 2.1L22 18l-2.1.9L19 21l-.9-2.1L16 18l2.1-.9L19 15ZM5 2l.7 1.8L7.5 4.5l-1.8.7L5 7l-.7-1.8-1.8-.7 1.8-.7L5 2Z"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  library: '<path d="M5 4.5A2.5 2.5 0 0 1 7.5 2H20v17H7.5A2.5 2.5 0 0 0 5 21.5v-17Z"/><path d="M5 4.5v17M9 6h7M9 10h7"/>',
  sliders: '<path d="M4 21v-7M4 10V3M12 21v-9M12 8V3M20 21v-5M20 12V3"/><path d="M2 14h4M10 8h4M18 16h4"/>',
  devices: '<rect x="3" y="4" width="13" height="11" rx="2"/><path d="M7 20h5M9.5 15v5M19 8h2v12h-7v-2"/>',
  check: '<path d="m5 12 4.2 4.2L19 6.5"/>',
  info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 7.8h.01"/>',
  search: '<circle cx="10.8" cy="10.8" r="6.8"/><path d="m16 16 4.6 4.6"/>',
  'arrow-left': '<path d="M19 12H5M12 19l-7-7 7-7"/>',
  'arrow-right': '<path d="M5 12h14M12 5l7 7-7 7"/>',
  bell: '<path d="M18 9a6 6 0 0 0-12 0c0 7-3 7-3 9h18c0-2-3-2-3-9ZM10 21h4"/>',
  headphones: '<path d="M3 14v-3a9 9 0 0 1 18 0v3"/><path d="M3 14h4v6H5a2 2 0 0 1-2-2v-4ZM21 14h-4v6h2a2 2 0 0 0 2-2v-4Z"/>',
  'list-music': '<path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/><path d="M3 5h3M3 9h3"/>',
  expand: '<path d="M8 3H5a2 2 0 0 0-2 2v3M16 3h3a2 2 0 0 1 2 2v3M3 16v3a2 2 0 0 0 2 2h3M21 16v3a2 2 0 0 1-2 2h-3"/><path d="m8 8-5-5M16 8l5-5M8 16l-5 5M16 16l5 5"/>',
  heart: '<path d="M20.8 8.8c0 5.2-8.8 11-8.8 11s-8.8-5.8-8.8-11A4.8 4.8 0 0 1 12 6.1a4.8 4.8 0 0 1 8.8 2.7Z"/>',
  play: '<path d="m8 5 11 7-11 7V5Z" fill="currentColor" stroke="currentColor" stroke-linejoin="round"/>',
  pause: '<path d="M8 5h3v14H8zM15 5h3v14h-3z" fill="currentColor" stroke="currentColor"/>',
  'skip-back': '<path d="M6 5v14M19 6v12l-9-6 9-6Z" fill="currentColor" stroke="currentColor" stroke-linejoin="round"/>',
  'skip-forward': '<path d="M18 5v14M5 6v12l9-6-9-6Z" fill="currentColor" stroke="currentColor" stroke-linejoin="round"/>',
  shuffle: '<path d="m18 14 3 3-3 3M3 7h2.5c5.5 0 7.5 10 13 10H21M18 4l3 3-3 3M3 17h2.5c1.6 0 2.8-.9 3.8-2.2M14.7 8.2c1.1-.8 2.2-1.2 3.3-1.2H21"/>',
  repeat: '<path d="m17 2 4 4-4 4M3 11V9a3 3 0 0 1 3-3h15M7 22l-4-4 4-4M21 13v2a3 3 0 0 1-3 3H3"/>',
  volume: '<path d="M4 10v4h4l5 4V6l-5 4H4Z"/><path d="M17 9a5 5 0 0 1 0 6M19 6a9 9 0 0 1 0 12"/>',
  'volume-off': '<path d="M4 10v4h4l5 4V6l-5 4H4ZM18 9l4 6M22 9l-4 6"/>',
  'chevron-down': '<path d="m6 9 6 6 6-6"/>',
  x: '<path d="m18 6-12 12M6 6l12 12"/>',
  upload: '<path d="M12 16V4M7 9l5-5 5 5"/><path d="M4 15v4a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-4"/>',
  download: '<path d="M12 4v12M7 11l5 5 5-5"/><path d="M4 20h16"/>',
  send: '<path d="m22 2-7 20-4-9-9-4 20-7ZM22 2 11 13"/>',
  clock: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>',
  waveform: '<path d="M2 12h2l2-6 4 12 4-15 4 18 3-9h1"/>',
  mic: '<rect x="9" y="2" width="6" height="12" rx="3"/><path d="M5 10a7 7 0 0 0 14 0M12 17v5M8 22h8"/>',
  copy: '<rect x="8" y="8" width="12" height="13" rx="2"/><path d="M16 8V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h3"/>',
  moon: '<path d="M20.8 14.1A8.5 8.5 0 0 1 9.9 3.2a8.6 8.6 0 1 0 10.9 10.9Z"/>',
  sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4m11.4 11.4 1.4 1.4M2 12h2m16 0h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/>',
  car: '<path d="m5 11 1.5-5h11L19 11M3 11h18v7H3zM5 18v2M19 18v2"/><circle cx="7" cy="15" r="1"/><circle cx="17" cy="15" r="1"/>',
  tv: '<rect x="3" y="5" width="18" height="13" rx="2"/><path d="m8 21 4-3 4 3M8 2l4 3 4-3"/>',
  cassette: '<rect x="3" y="5" width="18" height="14" rx="3"/><path d="M7 9h10v5H7zM8 16h.01M16 16h.01"/>',
  disc: '<circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="2"/><path d="M12 3v7M21 12h-7M12 21v-7M3 12h7"/>',
  more: '<circle cx="5" cy="12" r="1" fill="currentColor"/><circle cx="12" cy="12" r="1" fill="currentColor"/><circle cx="19" cy="12" r="1" fill="currentColor"/>',
  'radio-wave': '<path d="M3 12a9 9 0 0 1 18 0M6.5 12a5.5 5.5 0 0 1 11 0M10 12a2 2 0 0 1 4 0"/><circle cx="12" cy="17" r="1" fill="currentColor"/>',
};

const icon = (name) => `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${iconPaths[name] || iconPaths.disc}</svg>`;
function hydrateIcons(root = document) {
  root.querySelectorAll('[data-icon]').forEach((node) => {
    const name = node.dataset.icon;
    if (name) node.innerHTML = icon(name);
  });
}

const demoTracks = [
  { id: 'afterglow', title: 'Afterglow', artist: 'Nora Vale', album: 'Soft Hours', duration: 208, art: 'art-afterglow', image: 'public/afterglow-art.jpg', tags: ['R&B', 'Evening', 'Soft'] },
  { id: 'blue-hour', title: 'Blue Hour', artist: 'Miles & Main', album: 'Quiet Motion', duration: 224, art: 'art-bluehour', tags: ['Indie', 'Calm', 'Evening'] },
  { id: 'slow-burn', title: 'Slow Burn', artist: 'Arlo June', album: 'The Quiet Between', duration: 196, art: 'art-amber', tags: ['Soul', 'Warm', 'R&B'] },
  { id: 'golden', title: 'Golden', artist: 'Asha Grey', album: 'Golden Hour', duration: 231, art: 'art-orchid', tags: ['Pop', 'Bright', 'Focus'] },
  { id: 'little-light', title: 'Little Light', artist: 'Freya Vale', album: 'Small Light', duration: 187, art: 'art-moss', tags: ['Folk', 'Calm', 'Acoustic'] },
  { id: 'paper-moons', title: 'Paper Moons', artist: 'Cora Min', album: 'Night Letters', duration: 243, art: 'art-carbon', tags: ['Dream pop', 'Night', 'Focus'] },
];
const tracks = [...demoTracks];
const collections = [
  { title: 'Soft Hours', sub: 'A slower kind of evening', track: 'afterglow', count: '18 tracks' },
  { title: 'Blue Hour Drive', sub: 'Windows down, world quiet', track: 'blue-hour', count: '26 tracks' },
  { title: 'Warm Frequencies', sub: 'Soul with a little sunlight', track: 'slow-burn', count: '21 tracks' },
  { title: 'New Light', sub: 'Fresh finds for your day', track: 'golden', count: '32 tracks' },
];
const genres = [
  { name: 'Soft R&B', detail: 'Silky vocals · unhurried', art: 'art-orchid' },
  { name: 'Dream pop', detail: 'Hazy guitars · slow glow', art: 'art-bluehour' },
  { name: 'Lo-fi focus', detail: 'Warm loops · low distraction', art: 'art-carbon' },
  { name: 'Soul classics', detail: 'Deep grooves · golden era', art: 'art-amber' },
  { name: 'Acoustic calm', detail: 'Close voices · open space', art: 'art-moss' },
  { name: 'Late night jazz', detail: 'Small rooms · long notes', art: 'art-afterglow' },
  { name: 'Indie slowdance', detail: 'Gentle drums · soft edges', art: 'art-bluehour' },
  { name: 'Ambient drift', detail: 'Wide skies · no rush', art: 'art-carbon' },
];
const frequencies = [20, 25, 31.5, 40, 50, 63, 80, 100, 125, 160, 200, 250, 315, 400, 500, 630, 800, 1000, 1250, 1600, 2000, 2500, 3150, 4000, 5000, 6300, 8000, 10000, 12500, 16000, 20000];

function safeStorageGet(key, fallback) {
  try { const value = localStorage.getItem(key); return value ? JSON.parse(value) : fallback; } catch { return fallback; }
}
const state = {
  view: 'home',
  history: [],
  future: [],
  searchQuery: '',
  exploreFilter: 'For you',
  libraryTab: 'All',
  liked: safeStorageGet('smooth-liked', ['blue-hour']),
  currentTrackId: 'afterglow',
  playing: false,
  elapsed: 0,
  volume: 0.72,
  shuffle: false,
  repeat: false,
  localTracks: [],
  selectedGenre: 'Soft R&B',
  radioStarted: false,
  djOnAir: false,
  djMessages: [
    { who: 'Pulse', text: 'Hey Alex. I’m keeping the lights low and the tempo easy. Want to stay in this mood, or wander somewhere new?' },
    { who: 'You', text: 'Keep it warm, but surprise me.' },
    { who: 'Pulse', text: 'Got you. A little soul, a little haze — nothing that asks too much of your evening.' },
  ],
  createDraft: '',
  eqEnabled: true,
  eqValues: Array(frequencies.length).fill(0),
  eqPreset: 'Flat',
  spatialEnabled: false,
  playerStyle: 'Pocket',
};

const audio = document.getElementById('audio-element');
let audioContext = null;
let audioSource = null;
let eqFilters = [];
let eqGain = null;
let toastTimer = null;
let importedFileCount = 0;

function allTracks() { return [...demoTracks, ...state.localTracks]; }
function getTrack(id) { return allTracks().find((track) => track.id === id) || demoTracks[0]; }
function currentTrack() { return getTrack(state.currentTrackId); }
function escapeHTML(value = '') {
  return String(value).replace(/[&<>"']/g, (char) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[char]);
}
function formatTime(seconds) {
  const value = Number.isFinite(seconds) && seconds >= 0 ? Math.floor(seconds) : 0;
  return `${Math.floor(value / 60)}:${String(value % 60).padStart(2, '0')}`;
}
function formatFreq(freq) {
  if (freq >= 1000) return `${Number.isInteger(freq / 1000) ? freq / 1000 : (freq / 1000).toFixed(1)}k`;
  return String(freq);
}
function coverMarkup(track, extraClass = '') {
  const image = track.image ? `<img src="${escapeHTML(track.image)}" alt="" />` : '';
  return `<span class="cover-art ${escapeHTML(track.art || 'art-carbon')} ${extraClass}">${image}</span>`;
}
function featureCard(iconName, title, detail, tag = '') {
  return `<div class="feature-card"><span class="feature-icon" data-icon="${iconName}"></span><span class="feature-copy"><strong>${title}</strong><small>${detail}</small></span>${tag ? `<span class="feature-tag">${tag}</span>` : ''}</div>`;
}
function collectionCard(collection) {
  const track = getTrack(collection.track);
  return `<button class="mix-card" type="button" data-action="play-track" data-track="${escapeHTML(track.id)}" aria-label="Play ${escapeHTML(collection.title)}">
    <span class="mix-card-art">${coverMarkup(track)}<span class="card-play" data-icon="play"></span></span>
    <h3>${escapeHTML(collection.title)}</h3><p>${escapeHTML(collection.sub || `${collection.count} · ${track.artist}`)}</p>
  </button>`;
}
function trackRow(track, index = 0) {
  const isLiked = state.liked.includes(track.id);
  const localLabel = track.isLocal ? 'LOCAL' : 'DEMO';
  const subline = track.isLocal ? `On this device · ${track.fileType || 'Local audio'}` : `${track.artist} · ${track.album}`;
  return `<div class="track-row" role="listitem">
    <span class="track-row-cover">${coverMarkup(track)}</span>
    <button class="track-main" type="button" data-action="play-track" data-track="${escapeHTML(track.id)}"><strong>${escapeHTML(track.title)}</strong><small>${escapeHTML(subline)}</small></button>
    <span class="track-album">${escapeHTML(track.isLocal ? 'On device' : track.album)}</span>
    <span class="track-quality">${localLabel}</span>
    <span class="track-actions"><button class="icon-button heart-button ${isLiked ? 'is-liked' : ''}" type="button" data-action="like-track" data-track="${escapeHTML(track.id)}" aria-label="${isLiked ? 'Unlike' : 'Like'} ${escapeHTML(track.title)}"><span data-icon="heart"></span></button></span>
  </div>`;
}
function sectionHeading(title, subtitle = '', view = '') {
  return `<div class="section-heading"><div><h2>${title}</h2>${subtitle ? `<p>${subtitle}</p>` : ''}</div>${view ? `<button type="button" class="text-link" data-view="${view}">See all <span data-icon="arrow-right"></span></button>` : ''}</div>`;
}
function pageHeading(title, subtitle, eyebrow = 'YOUR LISTENING SPACE', action = '') {
  return `<div class="page-heading"><div><span class="eyebrow">${eyebrow}</span><h1>${title}</h1><p>${subtitle}</p></div>${action ? `<div class="page-heading-actions">${action}</div>` : ''}</div>`;
}

function renderHome() {
  const recent = [getTrack('blue-hour'), getTrack('slow-burn'), getTrack('little-light')];
  return `<div class="welcome-line"><div><span class="eyebrow">A LITTLE ROOM TO BREATHE</span><h1>Good evening, Alex<span>✦</span></h1><p>Here’s a softer place to land.</p></div><button class="mood-indicator" type="button" data-view="radio"><span data-icon="moon"></span><span>Evening listening</span></button></div>
    <section class="hero-card">
      <div class="hero-copy"><div class="hero-badges"><span class="hero-label"><i class="small-dot"></i> MADE FOR YOUR EVENING</span><span class="hero-label neutral">18 TRACKS</span></div>
        <h2>Stay a little<br><em>longer.</em></h2>
        <p>Warm vocals, soft edges, and just enough rhythm to let the day go.</p>
        <div class="hero-actions"><button class="btn-primary" type="button" data-action="play-track" data-track="afterglow"><span data-icon="play"></span>Listen to the mix</button><button class="btn-secondary" type="button" data-view="radio"><span data-icon="radio"></span>Build a station</button></div>
        <div class="hero-note"><span data-icon="headphones"></span>Local-first listening · you’re in control</div>
      </div>
      <div class="hero-visual"><span class="cover-art art-afterglow hero-main-art"><img src="public/afterglow-art.jpg" alt="Afterglow cover art" /></span><div class="hero-art-sticker"><span class="sticker-icon" data-icon="waveform"></span><span><strong>Soft Hours</strong><small>slow R&amp;B · 18 tracks</small></span></div></div>
    </section>
    <div class="feature-strip">${featureCard('disc', 'Hi-Res audio path', 'Up to 24-bit FLAC · source/device dependent', '24-BIT')}${featureCard('radio-wave', 'Spatial listening', 'Dolby Atmos · compatible source required', 'READY')}${featureCard('sliders', 'Shape your sound', '31-band EQ · local audio demo', '31 BANDS')}</div>
    <section class="content-section">${sectionHeading('Made for this moment', 'A few mixes to meet you where you are.', 'explore')}<div class="mix-grid">${collections.map(collectionCard).join('')}</div></section>
    <section class="content-section">${sectionHeading('Recently in your orbit', 'Sample tracks are visual placeholders until you import audio.', 'library')}<div class="track-list-header"><span></span><span>TRACK</span><span>ALBUM</span><span>SOURCE</span><span></span></div><div class="track-list" role="list">${recent.map(trackRow).join('')}</div></section>
    <div class="home-disclaimer"><span data-icon="info"></span><span>This preview has no streaming catalogue attached. Import your own audio in <button type="button" data-view="library">Library</button> to hear real playback.</span></div>`;
}

function renderExplore() {
  const query = state.searchQuery.trim().toLowerCase();
  const matches = allTracks().filter((track) => `${track.title} ${track.artist} ${track.album} ${(track.tags || []).join(' ')}`.toLowerCase().includes(query));
  const filters = ['For you', 'New', 'Moods', 'Genres', 'Artists'];
  const cards = state.exploreFilter === 'Moods' ? collections.slice(0, 3) : state.exploreFilter === 'New' ? collections.slice(1) : collections;
  return `${pageHeading(query ? `Results for “${escapeHTML(state.searchQuery.trim())}”` : 'Explore your next feeling', query ? `${matches.length} ${matches.length === 1 ? 'match' : 'matches'} in this demo library.` : 'Fresh finds, familiar favorites, and a mood for every hour.', 'CURATED FOR YOUR EARS', `<button class="btn-quiet" type="button" data-action="about-audio"><span data-icon="info"></span>Sources</button>`)}
    <div class="chip-row">${filters.map((filter) => `<button type="button" class="filter-chip ${state.exploreFilter === filter ? 'is-selected' : ''}" data-action="explore-filter" data-filter="${filter}">${filter}</button>`).join('')}</div>
    ${query ? (matches.length ? `<p class="results-note">Demo items are examples only. Import a local file to play supported audio.</p><div class="track-list-header" style="margin-top:16px"><span></span><span>TRACK</span><span>ALBUM</span><span>SOURCE</span><span></span></div><div class="track-list" role="list">${matches.map(trackRow).join('')}</div>` : `<div class="empty-state" style="margin-top:18px"><span class="empty-state-icon" data-icon="search"></span><h3>No matches yet</h3><p>Try another title or artist, or import a local audio file into your library.</p><button class="btn-secondary" type="button" data-view="library"><span data-icon="upload"></span>Open library</button></div>`) : `<div class="explore-top"><div class="explore-banner"><span class="eyebrow">SLOW DOWN, TUNE IN</span><h2>Sound that finds your pace.</h2><p>Pick a mood, and let your next listening session unfold gently.</p><button class="btn-primary" type="button" data-view="radio"><span data-icon="radio"></span>Find a station</button></div><div class="explore-mini-card"><span class="eyebrow">A NOTE FROM PULSE</span><h3>“No need to skip ahead.”</h3><p>Try a live DJ set tuned to your mood.</p><button type="button" class="text-link" data-view="dj" style="padding:0;margin-top:13px">Meet Pulse <span data-icon="arrow-right"></span></button></div></div>
      <section class="content-section">${sectionHeading(state.exploreFilter === 'New' ? 'Recently added' : state.exploreFilter === 'Moods' ? 'Choose a mood' : 'Made for slow listening', 'Everything here is a design sample — connect a licensed source in a native build.', '')}<div class="mix-grid">${cards.map(collectionCard).join('')}</div></section>
      <section class="content-section">${sectionHeading('A track to start with', 'Play your own files after importing them in Library.', '')}<div class="track-list-header"><span></span><span>TRACK</span><span>ALBUM</span><span>SOURCE</span><span></span></div><div class="track-list" role="list">${demoTracks.slice(0, 4).map(trackRow).join('')}</div></section>`}`;
}

function renderLibrary() {
  const tabs = ['All', 'Playlists', 'Liked songs', 'On this device', 'Downloads'];
  const localCount = state.localTracks.length;
  let body = '';
  if (state.libraryTab === 'Playlists') {
    body = `<div class="mix-grid">${collections.map(collectionCard).join('')}</div>`;
  } else if (state.libraryTab === 'Liked songs') {
    const likedTracks = allTracks().filter((track) => state.liked.includes(track.id));
    body = likedTracks.length ? `<div class="track-list-header"><span></span><span>TRACK</span><span>ALBUM</span><span>SOURCE</span><span></span></div><div class="track-list" role="list">${likedTracks.map(trackRow).join('')}</div>` : `<div class="empty-state"><span class="empty-state-icon" data-icon="heart"></span><h3>Your favorites start here</h3><p>Tap the heart on a track to keep it close. Demo items still need a real audio source to play.</p></div>`;
  } else if (state.libraryTab === 'On this device') {
    body = localCount ? `<div class="track-list-header"><span></span><span>TRACK</span><span>ALBUM</span><span>SOURCE</span><span></span></div><div class="track-list" role="list">${state.localTracks.map(trackRow).join('')}</div>` : `<div class="empty-state"><span class="empty-state-icon" data-icon="upload"></span><h3>No local tracks yet</h3><p>Choose audio files on this device. Playback stays in this browser session.</p><button type="button" class="btn-primary" data-action="import"><span data-icon="upload"></span>Import audio</button></div>`;
  } else if (state.libraryTab === 'Downloads') {
    body = `<div class="empty-state"><span class="empty-state-icon" data-icon="download"></span><h3>Offline listening</h3><p>Offline downloads need a native app and a licensed catalog connection. This web prototype does not download music.</p><button type="button" class="btn-secondary" data-action="about-audio"><span data-icon="info"></span>Why?</button></div>`;
  } else {
    const list = localCount ? [...state.localTracks, ...demoTracks] : demoTracks;
    body = `<div class="track-list-header"><span></span><span>TRACK</span><span>ALBUM</span><span>SOURCE</span><span></span></div><div class="track-list" role="list">${list.map(trackRow).join('')}</div>`;
  }
  return `${pageHeading('Your library', 'The things you bring with you, in one quiet place.', 'YOUR COLLECTION', `<button class="btn-primary" type="button" data-action="import"><span data-icon="plus"></span>Add audio</button>`)}
    <div class="import-banner"><span class="import-icon" data-icon="upload"></span><div class="import-banner-copy"><strong>${localCount ? `${localCount} local ${localCount === 1 ? 'track' : 'tracks'} in this session` : 'Bring a little music of your own'}</strong><p>${localCount ? 'Imported files play locally when your browser supports their format. Nothing is uploaded.' : 'Choose supported audio files from your device. No upload, account, or stream catalog is involved.'}</p></div><button class="btn-quiet" type="button" data-action="import"><span data-icon="plus"></span>Browse files</button></div>
    <div class="library-tabs" role="tablist">${tabs.map((tab) => `<button class="library-tab ${state.libraryTab === tab ? 'is-selected' : ''}" type="button" role="tab" aria-selected="${state.libraryTab === tab}" data-action="library-tab" data-tab="${tab}">${tab}${tab === 'On this device' && localCount ? ` <span>(${localCount})</span>` : ''}</button>`).join('')}</div>
    ${body}<div class="home-disclaimer"><span data-icon="info"></span><span>Demo catalogue items are not playable. This prototype does not connect to Spotify, Apple Music, or a streaming service.</span></div>`;
}

function renderRadio() {
  return `${pageHeading('Radio for the in-between', 'A station that stays close to the feeling you picked.', 'FIND YOUR FREQUENCY')}
    <section class="radio-hero"><div class="radio-hero-copy"><span class="hero-label"><i class="small-dot"></i> ${state.radioStarted ? 'STATION READY' : 'MOOD-LED RADIO'}</span><h2>${state.radioStarted ? escapeHTML(state.selectedGenre) : 'Where do you want to drift?'}</h2><p>${state.radioStarted ? `Your ${escapeHTML(state.selectedGenre.toLowerCase())} station is ready to go. Thumbs-up and down can shape the next set.` : 'Choose a mood to shape a continuous station. A connected licensed source is required for real streaming.'}</p><button class="btn-primary" type="button" data-action="start-radio"><span data-icon="${state.radioStarted ? 'play' : 'radio'}"></span>${state.radioStarted ? 'Start this station' : 'Build my station'}</button></div><div class="radio-orbit" aria-hidden="true"><div class="radio-core"><span data-icon="radio-wave"></span></div><div class="radio-bars"><i></i><i></i><i></i><i></i><i></i></div></div></section>
    <section class="content-section">${sectionHeading('Pick a lane', 'Choose a starting point. You can switch whenever the mood does.')}
      <div class="genre-grid">${genres.map((genre) => `<button type="button" class="genre-card ${state.selectedGenre === genre.name ? 'is-selected' : ''}" data-action="select-genre" data-genre="${escapeHTML(genre.name)}"><strong>${escapeHTML(genre.name)}</strong><small>${escapeHTML(genre.detail)}</small></button>`).join('')}</div>
      <div class="feedback-row"><span>${state.radioStarted ? 'How does this station feel so far?' : 'Your feedback will shape a future set in a connected build.'}</span><span class="feedback-actions"><button class="icon-button" type="button" data-action="radio-feedback" data-feedback="up" aria-label="More like this"><span data-icon="heart"></span></button><button class="icon-button" type="button" data-action="radio-feedback" data-feedback="down" aria-label="Less like this"><span data-icon="x"></span></button></span></div>
    </section><p class="demo-footnote">Radio controls are a front-end concept here. No station stream or licensed music provider is connected.</p>`;
}

function renderDJ() {
  const messages = state.djMessages.map((message) => `<div class="chat-bubble ${message.who === 'You' ? 'user' : ''}"><span class="chat-speaker">${escapeHTML(message.who.toUpperCase())}</span>${escapeHTML(message.text)}</div>`).join('');
  return `${pageHeading('Your DJ, in the moment', 'Ask for a feeling, an artist direction, or a softer next track.', 'PULSE · LIVE DJ CONCEPT', `<button class="btn-quiet" type="button" data-action="speak-dj"><span data-icon="volume"></span>Hear sample</button>`)}
    <div class="dj-layout"><section class="dj-stage"><div class="dj-stage-top"><span class="dj-onair"><i></i>${state.djOnAir ? 'ON AIR · DEMO SET' : 'PULSE IS HERE'}</span></div><div class="dj-orb" aria-hidden="true"><span class="dj-wave"><i></i><i></i><i></i><i></i><i></i><i></i><i></i></span></div><div class="dj-stage-bottom"><h2>${state.djOnAir ? 'Let it roll.' : 'Music with a voice.'}</h2><p>${state.djOnAir ? 'A locally scripted set is ready. Connect a licensed catalog to play real tracks.' : 'A conversational DJ that can set the scene between tracks.'}</p><button type="button" class="btn-secondary" style="margin-top:14px" data-action="toggle-dj"><span data-icon="${state.djOnAir ? 'pause' : 'play'}"></span>${state.djOnAir ? 'End demo set' : 'Start a demo set'}</button></div></section>
      <section class="dj-chat"><div class="dj-chat-head"><span class="dj-chat-avatar" data-icon="sparkles"></span><span><strong>Pulse · your listening guide</strong><small>Local conversation demo · no account needed</small></span><span class="live-dot" style="margin-left:auto"></span></div><div class="dj-chat-log" id="dj-chat-log">${messages}</div><div class="dj-prompts"><button type="button" data-action="dj-prompt" data-prompt="Give me something warm with a little surprise.">Warm, with a surprise</button><button type="button" data-action="dj-prompt" data-prompt="Ease into late-night R&B, nothing too heavy.">Late-night R&amp;B</button><button type="button" data-action="dj-prompt" data-prompt="Make it instrumental and good for focus.">Instrumental focus</button></div><form class="dj-form" id="dj-form"><input name="message" autocomplete="off" placeholder="Tell Pulse how you want it to feel…" aria-label="Message Pulse" required /><button type="submit" aria-label="Send message"><span data-icon="send"></span></button></form></section></div>
    <p class="demo-footnote">Pulse responses are scripted in this design prototype. Live AI conversation, voice generation, and track selection need connected services.</p>`;
}

function renderCreate() {
  const result = state.createDraft ? `<div class="prompt-result"><strong>YOUR SONG BRIEF</strong>${escapeHTML(state.createDraft)}<div class="prompt-copy-row"><span>Prompt concept only · no audio generated</span><button type="button" class="text-link" data-action="copy-prompt"><span data-icon="copy"></span>Copy</button></div></div>` : '';
  return `${pageHeading('Make a feeling into a sound', 'Shape a music prompt from the scene in your head.', 'SONG SKETCH · CREATIVE STUDIO')}
    <section class="create-hero"><div><span class="hero-label"><i class="small-dot"></i> A SPARK IS ENOUGH</span><h2>Start with a mood.<br>Let it become music.</h2><p>Describe the scene, choose a texture, and keep the idea for later.</p></div><div class="create-sound-art" aria-hidden="true"><span class="sound-core" data-icon="waveform"></span></div></section>
    <div class="prompt-layout"><form class="prompt-card" id="create-form"><label for="song-prompt">What should it feel like?<small>0 / 280</small></label><textarea id="song-prompt" name="prompt" maxlength="280" placeholder="A rain-softened city window, one warm bass line, and a voice that sounds close…"></textarea><div class="prompt-options"><label>Style<select name="style"><option>Dreamy R&amp;B</option><option>Ambient pop</option><option>Indie soul</option><option>Lo-fi instrumental</option><option>Acoustic folk</option></select></label><label>Energy<select name="energy"><option>Unhurried</option><option>Still</option><option>Steady</option><option>Bright</option></select></label><label>Voice<select name="voice"><option>Soft lead vocal</option><option>Instrumental</option><option>Duet</option><option>Spoken textures</option></select></label></div><div class="prompt-submit-row"><small>Prompt drafting is local. Audio generation needs a connected model.</small><button class="btn-primary" type="submit"><span data-icon="sparkles"></span>Draft a song prompt</button></div>${result}</form>
      <aside class="prompt-side-card"><div><span class="eyebrow">A LITTLE INSPIRATION</span><h3>Begin with one detail.</h3><p>A place, a light, a memory, or a tempo. The rest can stay open.</p></div><div class="chip-row" style="flex-wrap:wrap;margin-top:20px;overflow:visible"><button class="filter-chip" type="button" data-action="fill-prompt" data-prompt="A quiet train ride after midnight, muted drums, warm tape, and a distant piano.">Midnight train</button><button class="filter-chip" type="button" data-action="fill-prompt" data-prompt="Sunlight across a small kitchen, brushed percussion, soft guitar, and a hopeful melody.">Kitchen sunlight</button><button class="filter-chip" type="button" data-action="fill-prompt" data-prompt="Fog over a lakeside at dawn, low strings, slow breathing synths, no rush.">Morning fog</button></div></aside></div>
    <div class="home-disclaimer"><span data-icon="info"></span><span>This creates a structured prompt brief only. It does not generate, stream, or download a song.</span></div>`;
}

function renderEqualizer() {
  const presets = ['Flat', 'Warm', 'Vocal', 'Night', 'Bass lift'];
  const bands = frequencies.map((freq, index) => `<label class="eq-band"><output data-eq-output="${index}">${state.eqValues[index].toFixed(1)}</output><input type="range" min="-12" max="12" step="0.5" value="${state.eqValues[index]}" aria-label="${formatFreq(freq)} hertz band" data-eq-band="${index}" /><span>${formatFreq(freq)}</span></label>`).join('');
  return `${pageHeading('Make it sound like yours', 'Fine-tune a local file, then choose how you like to listen.', 'SOUND STUDIO', `<button type="button" class="btn-quiet" data-action="import"><span data-icon="upload"></span>Load local audio</button>`)}
    <div class="sound-status"><span class="sound-status-dot"></span><p><strong>${state.localTracks.length ? 'Local audio loaded.' : 'Ready for a local track.'}</strong> The 31-band browser EQ is applied only to audio you import here. No streaming service is connected.</p></div>
    <section class="eq-card"><div class="eq-card-top"><div><h2>31-band equalizer</h2><p>Move one band at a time, or start with a listening preset.</p></div><div class="eq-toggle-wrap"><span>EQ</span><label class="switch"><input type="checkbox" data-eq-toggle ${state.eqEnabled ? 'checked' : ''} aria-label="Enable equalizer"><span class="switch-track"></span></label></div></div>
      <div class="preset-row">${presets.map((preset) => `<button type="button" class="preset-chip ${state.eqPreset === preset ? 'is-selected' : ''}" data-action="eq-preset" data-preset="${preset}">${preset}</button>`).join('')}<button type="button" class="text-link" style="margin-left:auto;flex:0 0 auto" data-action="eq-reset">Reset</button></div>
      <div class="eq-scroll"><div class="eq-bands">${bands}</div></div><div class="eq-foot"><span>20 Hz <span aria-hidden="true">←</span> Low frequencies</span><span>Move bands with a mouse, touch, or keyboard</span><span>High frequencies <span aria-hidden="true">→</span> 20 kHz</span></div></section>
    <section class="content-section">${sectionHeading('More room in the sound', 'Immersive formats need a compatible source and audio route.')}
      <div class="sound-feature-grid"><div class="sound-feature-card"><span class="feature-icon" data-icon="disc"></span><div><h3>Hi-Res · up to 24-bit FLAC</h3><p>Local file playback only in this preview. The browser does not report or guarantee a file’s true bit depth.</p></div></div>
      <div class="sound-feature-card"><span class="feature-icon" data-icon="radio-wave"></span><div><h3>Dolby Atmos &amp; spatial audio</h3><p>UI concept only. True Atmos requires an authorized immersive source, a platform decoder, and compatible output hardware.</p></div><label class="switch sound-switch"><input type="checkbox" data-spatial-toggle ${state.spatialEnabled ? 'checked' : ''} aria-label="Toggle spatial audio concept"><span class="switch-track"></span></label></div>
      <div class="sound-feature-card"><span class="feature-icon" data-icon="waveform"></span><div><h3>10-band parametric</h3><p>Additional control surface planned for a native audio engine; not active in this browser build.</p></div></div>
      <div class="sound-feature-card"><span class="feature-icon" data-icon="headphones"></span><div><h3>Output &amp; head tracking</h3><p>Output selection and head tracking need operating-system and device integrations.</p></div></div></div>
    </section>`;
}

function renderDevices() {
  const deviceCards = [
    ['devices', 'Windows desktop', 'This responsive preview is the desktop design. Native window controls and packaged EXE are not part of this build.', 'Current preview'],
    ['car', 'Android Auto', 'A driver-safe browse and playback surface for a future Android companion app.', 'Native integration'],
    ['tv', 'Android TV', 'A remote-first listening room with large artwork, queue, and synced lyrics.', 'Native integration'],
    ['headphones', 'Audio devices', 'Route audio to your DAC or headphones when platform audio APIs are connected.', 'Device dependent'],
  ];
  const styles = [
    ['Pocket', 'pocket'], ['Cassette', 'cassette'], ['CD', 'cd'], ['Turntable', 'turntable'], ['Reel-to-reel', 'reel'],
  ];
  return `${pageHeading('Your music, in every room', 'A desktop-first listening space with a mobile layout that travels.', 'DEVICES &amp; PLAYERS')}
    <section class="content-section">${sectionHeading('Continue on a screen you love', 'Native device integrations are design concepts here.')}
      <div class="device-grid">${deviceCards.map(([iconName, title, copy, status]) => `<article class="device-card"><span class="device-icon" data-icon="${iconName}"></span><h3>${title}</h3><p>${copy}</p><button class="text-link" type="button" data-action="device-info" data-device="${title}">${status} <span data-icon="arrow-right"></span></button></article>`).join('')}</div>
    </section>
    <section class="content-section">${sectionHeading('Choose a player skin', 'Hardware-inspired controls for the full player and home-screen widgets.')}
      <div class="style-grid">${styles.map(([name, style]) => `<button type="button" class="style-card ${state.playerStyle === name ? 'is-selected' : ''}" data-action="select-style" data-style="${name}"><span class="retro-player ${style}"><i class="retro-wheel"></i></span><small>${name}</small></button>`).join('')}</div>
    </section>
    <div class="home-disclaimer"><span data-icon="info"></span><span>Android Auto, Android TV, downloadable widgets, and a Windows EXE require native builds and are not installed by this web preview.</span></div>`;
}

function renderPage() {
  const content = document.getElementById('page-content');
  const views = { home: renderHome, explore: renderExplore, library: renderLibrary, radio: renderRadio, dj: renderDJ, create: renderCreate, equalizer: renderEqualizer, devices: renderDevices };
  content.innerHTML = (views[state.view] || renderHome)();
  hydrateIcons(content);
  updateNavigation();
  updatePlayer();
  if (state.view === 'dj') requestAnimationFrame(() => { const log = document.getElementById('dj-chat-log'); if (log) log.scrollTop = log.scrollHeight; });
}

function updateNavigation() {
  document.querySelectorAll('[data-view]').forEach((node) => {
    const isActive = node.dataset.view === state.view;
    if (node.classList.contains('nav-item') || node.classList.contains('mobile-nav-item')) node.classList.toggle('is-active', isActive);
    if (node.classList.contains('mobile-nav-create')) node.classList.toggle('is-active', isActive);
  });
}

function setView(view, remember = true) {
  if (!['home', 'explore', 'library', 'radio', 'dj', 'create', 'equalizer', 'devices'].includes(view)) return;
  if (remember && state.view !== view) {
    state.history.push(state.view);
    if (state.history.length > 20) state.history.shift();
    state.future = [];
  }
  state.view = view;
  const scroll = document.getElementById('page-scroll');
  if (scroll) scroll.scrollTop = 0;
  renderPage();
}

function updateCover(slot, track, className) {
  if (!slot) return;
  slot.classList.remove('art-afterglow', 'art-bluehour', 'art-amber', 'art-orchid', 'art-moss', 'art-carbon');
  slot.classList.add(track.art || 'art-carbon');
  slot.className = `cover-art ${track.art || 'art-carbon'} ${className}`;
  slot.innerHTML = track.image ? `<img src="${escapeHTML(track.image)}" alt="${escapeHTML(track.title)} artwork" />` : '';
}
function updatePlayer() {
  const track = currentTrack();
  document.querySelectorAll('[data-current-title]').forEach((node) => { node.textContent = track.title; });
  document.querySelectorAll('[data-current-artist]').forEach((node) => { node.textContent = track.isLocal ? `On this device · ${track.fileType || 'Local file'}` : `${track.artist} · ${track.album}`; });
  document.querySelectorAll('[data-source-label]').forEach((node) => { node.textContent = track.isLocal ? `LOCAL FILE · ${track.fileType || 'BROWSER AUDIO'}` : 'DEMO TRACK · NO STREAM ATTACHED'; });
  document.querySelectorAll('.source-note').forEach((node) => node.classList.toggle('is-local', Boolean(track.isLocal)));
  document.querySelectorAll('.player-cover').forEach((node) => updateCover(node, track, 'player-cover'));
  document.querySelectorAll('.mini-cover').forEach((node) => updateCover(node, track, 'mini-cover'));
  document.querySelectorAll('.sheet-cover').forEach((node) => updateCover(node, track, 'sheet-cover'));
  document.querySelectorAll('.heart-button').forEach((node) => node.classList.toggle('is-liked', state.liked.includes(track.id)));
  document.querySelectorAll('[data-action="toggle-play"]').forEach((node) => {
    node.innerHTML = icon(state.playing ? 'pause' : 'play');
    node.setAttribute('aria-label', state.playing ? 'Pause' : 'Play');
  });
  document.querySelectorAll('[data-action="shuffle"]').forEach((node) => node.classList.toggle('is-on', state.shuffle));
  document.querySelectorAll('[data-action="repeat"]').forEach((node) => node.classList.toggle('is-on', state.repeat));
  const duration = track.isLocal && Number.isFinite(audio.duration) ? audio.duration : track.duration;
  const elapsed = track.isLocal && Number.isFinite(audio.currentTime) ? audio.currentTime : state.elapsed;
  const percent = duration > 0 ? Math.min(100, Math.max(0, (elapsed / duration) * 100)) : 0;
  document.querySelectorAll('[data-progress]').forEach((node) => {
    node.value = percent;
    node.style.setProperty('--seek-progress', `${percent}%`);
  });
  document.querySelectorAll('[data-time-current]').forEach((node) => { node.textContent = formatTime(elapsed); });
  document.querySelectorAll('[data-time-total]').forEach((node) => { node.textContent = formatTime(duration); });
  document.querySelectorAll('[data-mini-progress]').forEach((node) => { node.style.width = `${percent}%`; });
  const volume = document.querySelector('[data-volume]');
  if (volume) volume.value = state.volume;
}

function showToast(message, duration = 3200) {
  const toast = document.getElementById('toast');
  toast.querySelector('.toast-message').textContent = message;
  toast.classList.add('is-visible');
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => toast.classList.remove('is-visible'), duration);
}
function showDialog(content) {
  const layer = document.getElementById('dialog-layer');
  document.getElementById('dialog-content').innerHTML = content;
  hydrateIcons(document.getElementById('dialog-content'));
  layer.classList.add('is-open');
  layer.setAttribute('aria-hidden', 'false');
  document.body.style.overflow = 'hidden';
}
function closeDialog() {
  const layer = document.getElementById('dialog-layer');
  layer.classList.remove('is-open');
  layer.setAttribute('aria-hidden', 'true');
  document.body.style.overflow = '';
}
function showAudioInfo() {
  showDialog(`<span class="eyebrow">A NOTE ON SOUND</span><h2 id="dialog-title">No mystery streams.</h2><p>This browser prototype has no streaming catalogue or music-service connection. The track cards are sample interface data, not playable songs.</p><div class="dialog-info-grid"><div class="dialog-info-row"><span data-icon="disc"></span><span><strong>Hi-Res / lossless</strong><small>You can import audio files from your device if this browser supports their format. The prototype cannot verify true bit depth or guarantee 24-bit output.</small></span></div><div class="dialog-info-row"><span data-icon="radio-wave"></span><span><strong>Dolby Atmos / spatial audio</strong><small>The switch is a UI concept. Real Atmos needs an authorized immersive source, a platform decoder, and compatible output hardware; this browser build does not decode or pass Atmos through.</small></span></div><div class="dialog-info-row"><span data-icon="headphones"></span><span><strong>Local playback</strong><small>Imported files stay in the current browser session and are not uploaded. Audio support depends on browser codecs and device capabilities.</small></span></div></div>`);
}
function openPlayer() {
  const modal = document.getElementById('player-modal');
  modal.classList.add('is-open');
  modal.setAttribute('aria-hidden', 'false');
  document.body.style.overflow = 'hidden';
  updatePlayer();
}
function closePlayer() {
  const modal = document.getElementById('player-modal');
  modal.classList.remove('is-open');
  modal.setAttribute('aria-hidden', 'true');
  document.body.style.overflow = '';
}

function ensureAudioGraph() {
  if (audioSource) return;
  const AudioContextClass = window.AudioContext || window.webkitAudioContext;
  if (!AudioContextClass) return;
  try {
    audioContext = new AudioContextClass();
    audioSource = audioContext.createMediaElementSource(audio);
    let previous = audioSource;
    eqFilters = frequencies.map((frequency, index) => {
      const filter = audioContext.createBiquadFilter();
      filter.type = 'peaking';
      filter.frequency.value = frequency;
      filter.Q.value = 1.05;
      filter.gain.value = state.eqEnabled ? state.eqValues[index] : 0;
      previous.connect(filter);
      previous = filter;
      return filter;
    });
    eqGain = audioContext.createGain();
    previous.connect(eqGain);
    eqGain.connect(audioContext.destination);
  } catch (error) {
    audioContext = null;
    audioSource = null;
    eqFilters = [];
  }
}
function applyEq() {
  if (!eqFilters.length) return;
  eqFilters.forEach((filter, index) => {
    filter.gain.setTargetAtTime(state.eqEnabled ? state.eqValues[index] : 0, audioContext.currentTime, .025);
  });
}
function playCurrentTrack() {
  const track = currentTrack();
  if (!track.isLocal || !track.url) {
    state.playing = false;
    updatePlayer();
    showToast('No stream is connected. Import a local audio file to hear playback.');
    return;
  }
  ensureAudioGraph();
  if (audioContext && audioContext.state === 'suspended') audioContext.resume().catch(() => {});
  audio.volume = state.volume;
  audio.play().then(() => {
    state.playing = true;
    updatePlayer();
  }).catch(() => {
    state.playing = false;
    updatePlayer();
    showToast('This browser could not decode that file. Try another audio format.');
  });
}
function togglePlayback() {
  if (state.playing) {
    audio.pause();
    state.playing = false;
    updatePlayer();
  } else {
    playCurrentTrack();
  }
}
function selectTrack(id, autoplay = true) {
  const track = getTrack(id);
  state.currentTrackId = track.id;
  state.elapsed = 0;
  state.playing = false;
  audio.pause();
  if (track.isLocal && track.url) {
    audio.src = track.url;
    audio.load();
  } else {
    audio.removeAttribute('src');
    audio.load();
  }
  updatePlayer();
  if (autoplay) playCurrentTrack();
}
function moveTrack(direction) {
  const queue = state.localTracks.length ? state.localTracks : demoTracks;
  if (!queue.length) return;
  let index = queue.findIndex((track) => track.id === state.currentTrackId);
  if (index < 0) index = 0;
  if (state.shuffle && queue.length > 1) {
    let random = index;
    while (random === index) random = Math.floor(Math.random() * queue.length);
    index = random;
  } else {
    index = (index + direction + queue.length) % queue.length;
  }
  selectTrack(queue[index].id, true);
}
function toggleLiked(id = state.currentTrackId) {
  if (!id) return;
  if (state.liked.includes(id)) state.liked = state.liked.filter((item) => item !== id);
  else state.liked = [...state.liked, id];
  try { localStorage.setItem('smooth-liked', JSON.stringify(state.liked)); } catch {}
  updatePlayer();
  if (state.view === 'library' && state.libraryTab === 'Liked songs') renderPage();
  else if (state.view === 'home' || state.view === 'explore') {
    const button = document.querySelector(`[data-action="like-track"][data-track="${CSS.escape(id)}"]`);
    if (button) { button.classList.toggle('is-liked', state.liked.includes(id)); button.setAttribute('aria-label', `${state.liked.includes(id) ? 'Unlike' : 'Like'} ${getTrack(id).title}`); }
  }
  showToast(state.liked.includes(id) ? 'Saved to your liked songs.' : 'Removed from liked songs.');
}
function importFiles(files) {
  const chosen = [...files];
  if (!chosen.length) return;
  const valid = chosen.filter((file) => file.type.startsWith('audio/') || /\.(flac|wav|m4a|aac|ogg|opus|mp3)$/i.test(file.name));
  if (!valid.length) { showToast('Choose an audio file your browser can open.'); return; }
  valid.forEach((file) => {
    importedFileCount += 1;
    const url = URL.createObjectURL(file);
    const extension = (file.name.split('.').pop() || 'audio').toUpperCase();
    const name = file.name.replace(/\.[^/.]+$/, '').replace(/[_-]+/g, ' ').trim() || 'Untitled audio';
    const track = {
      id: `local-${Date.now()}-${importedFileCount}`,
      title: name,
      artist: 'On this device',
      album: 'Local audio',
      duration: 0,
      art: ['art-bluehour', 'art-amber', 'art-orchid', 'art-moss', 'art-carbon'][importedFileCount % 5],
      tags: ['Local'],
      isLocal: true,
      fileType: extension,
      url,
      fileName: file.name,
    };
    state.localTracks.unshift(track);
  });
  state.libraryTab = 'On this device';
  setView('library');
  selectTrack(state.localTracks[0].id, true);
  showToast(`${valid.length} ${valid.length === 1 ? 'file' : 'files'} added to this session. Playback stays local.`);
}

function applyPreset(preset) {
  const values = {
    Flat: Array(31).fill(0),
    Warm: frequencies.map((freq) => freq < 125 ? 3 : freq < 500 ? 1.4 : freq > 6500 ? -1.5 : 0),
    Vocal: frequencies.map((freq) => freq < 160 ? -1 : freq >= 800 && freq <= 5000 ? 2.1 : freq > 10000 ? .5 : 0),
    Night: frequencies.map((freq) => freq < 100 ? 1.8 : freq > 4000 ? -2.3 : .4),
    'Bass lift': frequencies.map((freq) => freq < 160 ? 4 : freq < 500 ? 1.6 : freq > 8000 ? .7 : 0),
  };
  state.eqPreset = preset;
  state.eqValues = [...(values[preset] || values.Flat)];
  applyEq();
  if (state.view === 'equalizer') renderPage();
  showToast(`${preset} EQ preset selected${state.localTracks.length ? '.' : ' — it applies to imported audio.'}`);
}
function resetEq() {
  state.eqPreset = 'Flat';
  state.eqValues = Array(frequencies.length).fill(0);
  applyEq();
  if (state.view === 'equalizer') renderPage();
  showToast('Equalizer reset to flat.');
}

function getDjReply(message) {
  const value = message.toLowerCase();
  if (value.includes('focus') || value.includes('instrumental')) return 'I’ll pull the vocals back and keep the arrangement spacious — warm keys, soft percussion, nothing too insistent.';
  if (value.includes('bright') || value.includes('upbeat') || value.includes('energy')) return 'Let’s lift the room gently: a brighter groove, a little more motion, and enough space to keep it easy.';
  if (value.includes('r&b') || value.includes('soul') || value.includes('warm')) return 'Warm it is. I’m thinking close vocals, rounded bass, and a slow-blooming groove with a small surprise around the corner.';
  if (value.includes('sad') || value.includes('heavy') || value.includes('quiet')) return 'We can keep it tender without letting it sink. I’ll leave the edges soft and give the melody somewhere to rest.';
  return 'I hear you. I’ll keep the mix close to that feeling, then let one unexpected texture find its way in.';
}
function sendDjMessage(message) {
  const text = String(message || '').trim();
  if (!text) return;
  const reply = getDjReply(text);
  state.djMessages.push({ who: 'You', text });
  state.djMessages.push({ who: 'Pulse', text: reply });
  if (state.djMessages.length > 16) state.djMessages = state.djMessages.slice(-16);
  renderPage();
}
function speakDj() {
  const lastPulse = [...state.djMessages].reverse().find((message) => message.who === 'Pulse');
  const speech = window.speechSynthesis;
  if (!speech || typeof SpeechSynthesisUtterance === 'undefined') {
    showToast('Speech playback is not available in this browser.');
    return;
  }
  speech.cancel();
  const utterance = new SpeechSynthesisUtterance(lastPulse ? lastPulse.text : 'Hey Alex, let’s find a softer place to land.');
  utterance.rate = .94;
  utterance.pitch = 1.02;
  speech.speak(utterance);
  showToast('Playing a browser-generated voice sample.');
}
function draftPrompt(form) {
  const values = new FormData(form);
  const scene = String(values.get('prompt') || '').trim() || 'A hazy late-night walk, warm bass, and a melody that leaves room to breathe';
  const style = String(values.get('style') || 'Dreamy R&B');
  const energy = String(values.get('energy') || 'Unhurried');
  const voice = String(values.get('voice') || 'Soft lead vocal');
  state.createDraft = `${style}, ${energy.toLowerCase()} energy. ${voice}. Scene: ${scene} Gentle dynamic movement, detailed but uncluttered production, and a soft landing at the end.`;
  renderPage();
  showToast('Your song brief is ready. This does not generate audio.');
}
function copyDraft() {
  const value = state.createDraft;
  if (!value) return;
  if (navigator.clipboard?.writeText) {
    navigator.clipboard.writeText(value).then(() => showToast('Song brief copied.')).catch(() => showToast('Copy is unavailable in this browser.'));
  } else {
    showToast('Select and copy the prompt brief.');
  }
}
function showQueue() {
  const queue = (state.localTracks.length ? [...state.localTracks, ...demoTracks] : demoTracks).slice(0, 8);
  showDialog(`<span class="eyebrow">UP NEXT · SAMPLE QUEUE</span><h2 id="dialog-title">Your listening queue</h2><p>Sample entries are interface placeholders. Add local audio to play a real queue.</p><div class="track-list" role="list" style="margin-top:12px">${queue.map((track, index) => `<div class="track-row" role="listitem"><span class="track-row-cover">${coverMarkup(track)}</span><button class="track-main" type="button" data-action="queue-track" data-track="${escapeHTML(track.id)}"><strong>${index + 1}. ${escapeHTML(track.title)}</strong><small>${escapeHTML(track.isLocal ? 'Local file' : `${track.artist} · demo`)}</small></button><span class="track-time">${track.isLocal ? 'LOCAL' : 'DEMO'}</span></div>`).join('')}</div>`);
}

// Event delegation keeps page changes lightweight and touch-friendly.
document.addEventListener('click', (event) => {
  const viewButton = event.target.closest('[data-view]');
  if (viewButton) {
    event.preventDefault();
    setView(viewButton.dataset.view);
    return;
  }
  const actionButton = event.target.closest('[data-action]');
  if (!actionButton) {
    if (event.target.id === 'dialog-layer') closeDialog();
    if (event.target.id === 'player-modal') closePlayer();
    return;
  }
  const action = actionButton.dataset.action;
  switch (action) {
    case 'play-track': selectTrack(actionButton.dataset.track, true); break;
    case 'toggle-play': togglePlayback(); break;
    case 'next': moveTrack(1); break;
    case 'previous': moveTrack(-1); break;
    case 'shuffle': state.shuffle = !state.shuffle; updatePlayer(); showToast(state.shuffle ? 'Shuffle is on.' : 'Shuffle is off.'); break;
    case 'repeat': state.repeat = !state.repeat; updatePlayer(); showToast(state.repeat ? 'Repeat is on.' : 'Repeat is off.'); break;
    case 'favorite': toggleLiked(); break;
    case 'like-track': toggleLiked(actionButton.dataset.track); break;
    case 'open-player': openPlayer(); break;
    case 'close-player': closePlayer(); break;
    case 'queue': showQueue(); break;
    case 'close-dialog': closeDialog(); break;
    case 'about-audio': showAudioInfo(); break;
    case 'import': document.getElementById('audio-import').click(); break;
    case 'library-tab': state.libraryTab = actionButton.dataset.tab; renderPage(); break;
    case 'explore-filter': state.exploreFilter = actionButton.dataset.filter; renderPage(); break;
    case 'select-genre': state.selectedGenre = actionButton.dataset.genre; state.radioStarted = false; renderPage(); break;
    case 'start-radio': state.radioStarted = true; renderPage(); showToast('Station concept ready — connect a licensed catalog to play music.'); break;
    case 'radio-feedback': showToast(actionButton.dataset.feedback === 'up' ? 'More like this noted for the demo.' : 'Less like this noted for the demo.'); break;
    case 'toggle-dj': state.djOnAir = !state.djOnAir; renderPage(); showToast(state.djOnAir ? 'Pulse has prepared a local demo set.' : 'Demo set ended.'); break;
    case 'dj-prompt': sendDjMessage(actionButton.dataset.prompt); break;
    case 'speak-dj': speakDj(); break;
    case 'fill-prompt': {
      const input = document.getElementById('song-prompt');
      if (input) { input.value = actionButton.dataset.prompt || ''; input.focus(); }
      break;
    }
    case 'copy-prompt': copyDraft(); break;
    case 'eq-preset': applyPreset(actionButton.dataset.preset); break;
    case 'eq-reset': resetEq(); break;
    case 'select-style': state.playerStyle = actionButton.dataset.style; renderPage(); showToast(`${state.playerStyle} player style selected. Native widgets need an installed app.`); break;
    case 'device-info': showToast(`${actionButton.dataset.device} support needs a native app integration.`); break;
    case 'profile': showToast('Profile controls are a visual placeholder in this prototype.'); break;
    case 'notifications': showToast('You’re all caught up.'); break;
    case 'window-minimize':
      if (window.smoothWindow) window.smoothWindow.minimize();
      else showToast('Window controls are visual only in the browser preview.');
      break;
    case 'window-maximize':
      if (window.smoothWindow) window.smoothWindow.toggleMaximize();
      else showToast('Window controls are visual only in the browser preview.');
      break;
    case 'window-close':
      if (window.smoothWindow) window.smoothWindow.close();
      else showToast('Window controls are visual only in the browser preview.');
      break;
    case 'go-back': {
      const previous = state.history.pop();
      if (previous) { state.future.push(state.view); state.view = previous; renderPage(); }
      else showToast('You’re at the start of this session.');
      break;
    }
    case 'go-forward': {
      const next = state.future.pop();
      if (next) { state.history.push(state.view); state.view = next; renderPage(); }
      else showToast('There’s nowhere further ahead yet.');
      break;
    }
    case 'queue-track': closeDialog(); selectTrack(actionButton.dataset.track, true); break;
    default: break;
  }
});

document.addEventListener('submit', (event) => {
  if (event.target.id === 'dj-form') {
    event.preventDefault();
    const input = event.target.elements.message;
    const message = input.value;
    sendDjMessage(message);
  }
  if (event.target.id === 'create-form') {
    event.preventDefault();
    draftPrompt(event.target);
  }
});

document.addEventListener('input', (event) => {
  const target = event.target;
  if (target.id === 'global-search') {
    state.searchQuery = target.value;
    if (state.view !== 'explore') {
      state.view = 'explore';
      state.history.push('home');
    }
    renderPage();
    target.focus();
    target.setSelectionRange(target.value.length, target.value.length);
    return;
  }
  if (target.matches('[data-eq-band]')) {
    const index = Number(target.dataset.eqBand);
    state.eqValues[index] = Number(target.value);
    const output = document.querySelector(`[data-eq-output="${index}"]`);
    if (output) output.value = Number(target.value).toFixed(1);
    state.eqPreset = 'Custom';
    document.querySelectorAll('.preset-chip').forEach((chip) => chip.classList.remove('is-selected'));
    applyEq();
    return;
  }
  if (target.matches('[data-volume]')) {
    state.volume = Number(target.value);
    audio.volume = state.volume;
    return;
  }
  if (target.matches('[data-progress]')) {
    const track = currentTrack();
    if (track.isLocal && Number.isFinite(audio.duration) && audio.duration > 0) {
      audio.currentTime = (Number(target.value) / 100) * audio.duration;
    }
    return;
  }
  if (target.matches('#song-prompt')) {
    const count = document.querySelector('.prompt-card label small');
    if (count) count.textContent = `${target.value.length} / 280`;
  }
});

document.addEventListener('change', (event) => {
  const target = event.target;
  if (target.id === 'audio-import') {
    importFiles(target.files);
    target.value = '';
  }
  if (target.matches('[data-eq-toggle]')) {
    state.eqEnabled = target.checked;
    applyEq();
    showToast(state.eqEnabled ? 'EQ enabled for imported local audio.' : 'EQ bypassed.');
  }
  if (target.matches('[data-spatial-toggle]')) {
    state.spatialEnabled = target.checked;
    showToast('Spatial mode is a UI concept here; Atmos needs a native decoder and compatible source.');
  }
});

audio.addEventListener('play', () => { state.playing = true; updatePlayer(); });
audio.addEventListener('pause', () => { state.playing = false; updatePlayer(); });
audio.addEventListener('timeupdate', () => { state.elapsed = audio.currentTime || 0; updatePlayer(); });
audio.addEventListener('loadedmetadata', () => { updatePlayer(); });
audio.addEventListener('ended', () => {
  if (state.repeat) { audio.currentTime = 0; audio.play().catch(() => {}); }
  else moveTrack(1);
});
audio.addEventListener('error', () => {
  if (currentTrack().isLocal) { state.playing = false; updatePlayer(); showToast('Could not decode this file in the current browser.'); }
});

window.addEventListener('keydown', (event) => {
  if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
    event.preventDefault();
    const search = document.getElementById('global-search');
    if (search) search.focus();
  }
  if (event.code === 'Space' && !['INPUT', 'TEXTAREA', 'SELECT', 'BUTTON'].includes(document.activeElement?.tagName)) {
    event.preventDefault();
    togglePlayback();
  }
  if (event.key === 'Escape') { closeDialog(); closePlayer(); }
});

if (window.smoothWindow) document.body.classList.add('electron-app');
hydrateIcons();
renderPage();
