import React from 'react';
import { Nav, PosterCard, FilterBar, Toast } from './components.jsx';
import {
  useTweaks, TweaksPanel, TweakSection,
  TweakSlider, TweakToggle, TweakRadio, TweakSelect, TweakColor,
} from './TweaksPanel.jsx';
import Home from './Home.jsx';
import Search from './Search.jsx';
import MovieDetail, { Footer } from './MovieDetail.jsx';
import TVDetail from './TVDetail.jsx';
import Settings from './Settings.jsx';
import {
  fetchLibrary, setWatchlist as saveWatchlist, playItem, startScan as requestScan,
  getScanStatus, onScanStatus, getSettings, openExternalUrl,
} from './api.js';

const TWEAK_DEFAULTS = /*EDITMODE-BEGIN*/{
  "accent": "#ece9e1",
  "posterWidth": 176,
  "backdropIntensity": 62,
  "hoverStyle": "reveal",
  "corners": "soft",
  "grain": 7,
  "serif": "Crimson Text",
  "sans": "Space Grotesk",
  "mono": "Geist Mono"
}/*EDITMODE-END*/;

const ACCENT_PRESETS = ['#ece9e1', '#e8c66b', '#7cb2f0', '#c2b6e8', '#e88e6b', '#9ad8a8'];
const SERIF_OPTIONS = ['Instrument Serif', 'Crimson Text', 'Cormorant Garamond', 'EB Garamond', 'Playfair Display'];
const SANS_OPTIONS = ['Geist', 'Space Grotesk', 'Inter Tight', 'DM Sans'];
const MONO_OPTIONS = ['Geist Mono', 'JetBrains Mono', 'IBM Plex Mono'];

function LoadingScreen() {
  return (
    <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'center', height: '100vh', flexDirection: 'column', gap: 16, color: 'var(--fg-3)' }}>
      <div className="mono" style={{ fontSize: 11, letterSpacing: '0.14em' }}>NOTFLIX</div>
      <div style={{ width: 32, height: 1, background: 'var(--fg-4)' }} />
      <div className="mono" style={{ fontSize: 10, letterSpacing: '0.06em', color: 'var(--fg-4)' }}>Loading library…</div>
    </div>
  );
}

function ErrorScreen({ error }) {
  return (
    <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'center', height: '100vh', flexDirection: 'column', gap: 16, color: 'var(--fg-2)' }}>
      <div style={{ fontSize: 36, opacity: 0.5 }}>⚠</div>
      <h2 style={{ margin: 0, fontFamily: 'var(--serif)' }}>Couldn't load your library</h2>
      <code style={{ fontSize: 11, color: 'var(--fg-4)', marginTop: 8 }}>{error}</code>
    </div>
  );
}

export default function App() {
  const [t, setTweak] = useTweaks(TWEAK_DEFAULTS);
  const [library, setLibrary] = React.useState(null);
  const [libError, setLibError] = React.useState(null);
  const [route, setRoute] = React.useState({ page: 'home' });
  const [historyStack, setHistoryStack] = React.useState([]);
  const navDirRef = React.useRef('forward');
  const [query, setQuery] = React.useState('');
  const [filters, setFilters] = React.useState({ genres: [], rating: null, sort: 'added' });
  const [watchlist, setWatchlist] = React.useState(() => new Set());
  const [watched, setWatched] = React.useState(() => new Set());
  const [toast, setToast] = React.useState(null);
  const [playerName, setPlayerName] = React.useState('player');
  const [scanStatus, setScanStatus] = React.useState({ running: false, phase: 'idle', processed: 0, total: 0, currentFile: '', errors: [], unmatched: [] });
  const lastPhaseRef = React.useRef('idle');

  const refreshLibrary = React.useCallback(() => {
    return fetchLibrary().then((data) => {
      setLibrary(data);
      const initial = new Set();
      data.all.forEach(it => { if (it.watchlist) initial.add(it.id); });
      setWatchlist(initial);
    });
  }, []);

  const startScan = React.useCallback(async () => {
    try {
      await requestScan();
    } catch (e) {
      setToast(`⚠ ${e.message}`);
    }
  }, []);

  // Fetch the library on mount, and again each time a scan phase completes so
  // new titles appear during a long first scan.
  React.useEffect(() => {
    refreshLibrary().catch((err) => setLibError(err.message));
    getScanStatus().then(setScanStatus).catch(() => {});
    getSettings().then((s) => setPlayerName(s.mediaPlayer)).catch(() => {});
    return onScanStatus((status) => {
      setScanStatus(status);
      if (status.phase !== lastPhaseRef.current) {
        lastPhaseRef.current = status.phase;
        refreshLibrary().catch(() => {});
      }
    });
  }, [refreshLibrary]);

  const navigate = (next) => {
    if (route.page === 'settings') getSettings().then((s) => setPlayerName(s.mediaPlayer)).catch(() => {});
    const scrollY = window.scrollY;
    const shelfScrolls = Array.from(document.querySelectorAll('.shelf-rail')).map(el => el.scrollLeft);
    navDirRef.current = 'forward';
    setRoute(prev => {
      if (next.page !== prev.page || next.id !== prev.id) {
        setHistoryStack(s => [...s, { ...prev, scrollY, shelfScrolls }]);
        window.history.pushState(null, '');
      }
      return next;
    });
    window.scrollTo({ top: 0, behavior: 'instant' });
  };

  const goBack = React.useCallback(() => {
    navDirRef.current = 'back';
    setHistoryStack(prev => {
      if (!prev.length) return prev;
      const next = [...prev];
      const { scrollY, shelfScrolls, ...dest } = next.pop();
      setRoute(dest);
      requestAnimationFrame(() => {
        window.scrollTo({ top: scrollY ?? 0, behavior: 'instant' });
        if (shelfScrolls) {
          document.querySelectorAll('.shelf-rail').forEach((el, i) => {
            if (shelfScrolls[i] != null) el.scrollLeft = shelfScrolls[i];
          });
        }
      });
      return next;
    });
  }, []);

  React.useEffect(() => {
    const onPop = () => goBack();
    window.addEventListener('popstate', onPop);
    return () => window.removeEventListener('popstate', onPop);
  }, [goBack]);

  const toggleWatchlist = (id) => {
    setWatchlist(prev => {
      const next = new Set(prev);
      const adding = !next.has(id);
      adding ? next.add(id) : next.delete(id);
      saveWatchlist(id, adding).catch(() => {});
      return next;
    });
  };

  const toggleWatched = (id) => {
    setWatched(prev => {
      const next = new Set(prev);
      next.has(id) ? next.delete(id) : next.add(id);
      return next;
    });
  };

  const search = () => navigate({ page: 'search' });

  const onSearchBlur = () => {
    if (!query.trim() && route.page === 'search') {
      goBack();
    }
  };

  const openExternal = async (item, mode = 'play', ver) => {
    const verb = mode === 'request' ? 'Opening request page'
               : mode === 'trailer' ? 'Opening YouTube trailer'
               : `Opening ${playerName}`;
    const tail = mode === 'request' ? '· web'
               : mode === 'trailer' ? '· youtube.com'
               : ver?.title ? `· "${ver.title}"`
               : ver?.quality ? `· ${ver.quality}` : '';
    setToast(`${verb} for ${item.title} ${tail}`);

    if (mode === 'play') {
      try {
        const opts = item.type === 'show'
          ? { season: ver?.seasonNum, episode: ver?.num }    // episode object from TVDetail
          : { versionIdx: ver?.idx ?? 0 };                  // version object from MovieDetail
        await playItem(item.id, opts);
      } catch (e) {
        setToast(`⚠ ${e.message}`);
      }
    } else if (mode === 'trailer' && item.trailer) {
      openExternalUrl(item.trailer).catch((e) => setToast(`⚠ ${e.message}`));
    }
  };

  React.useEffect(() => {
    const r = document.documentElement.style;
    r.setProperty('--accent', t.accent);
    const c = t.accent.replace('#', '');
    const x = c.length === 3 ? c.replace(/./g, d => d + d) : c;
    const n = parseInt(x, 16);
    const lum = ((n >> 16 & 255) * 299 + (n >> 8 & 255) * 587 + (n & 255) * 114) / 1000;
    r.setProperty('--accent-ink', lum > 130 ? '#1a1814' : '#ece9e1');
    r.setProperty('--poster-w', t.posterWidth + 'px');
    r.setProperty('--bd-mix', (t.backdropIntensity / 100).toString());
    r.setProperty('--bd-grain', ((t.grain || 7) / 100).toString());
    r.setProperty('--serif', `"${t.serif}", Georgia, serif`);
    r.setProperty('--sans', `"${t.sans}", ui-sans-serif, system-ui, sans-serif`);
    r.setProperty('--mono', `"${t.mono}", ui-monospace, Menlo, monospace`);
    document.body.dataset.corners = t.corners;
  }, [t.accent, t.posterWidth, t.backdropIntensity, t.corners, t.grain, t.serif, t.sans, t.mono]);

  if (libError) return <ErrorScreen error={libError} />;
  if (!library)  return <LoadingScreen />;

  const canGoBack = historyStack.length > 0;
  const sharedProps = { navigate, goBack, canGoBack, watchlist, watched, toggleWatchlist, toggleWatched, hover: t.hoverStyle, openExternal, startScan, scanStatus };

  const renderPage = () => {
    switch (route.page) {
      case 'home':
        return <Home lib={library} {...sharedProps} filters={filters} setFilters={setFilters} />;
      case 'search':
        return <Search {...sharedProps} query={query} />;
      case 'movies':
        return <CatalogPage lib={library} {...sharedProps} title="Films"
                            items={library.movies} filters={filters} setFilters={setFilters} />;
      case 'shows':
        return <CatalogPage lib={library} {...sharedProps} title="Series"
                            items={library.shows} filters={filters} setFilters={setFilters} />;
      case 'watchlist':
        return <WatchlistPage lib={library} {...sharedProps} />;
      case 'settings':
        return <Settings {...sharedProps} />;
      case 'detail': {
        const item = library.byId[route.id];
        if (!item) return <div className="page-wide" style={{ padding: 60 }}>Not found.</div>;
        return item.type === 'show'
          ? <TVDetail lib={library} {...sharedProps} item={item} />
          : <MovieDetail lib={library} {...sharedProps} item={item} />;
      }
      default:
        return null;
    }
  };

  return (
    <>
      <Nav route={route} navigate={navigate} goBack={goBack} canGoBack={canGoBack}
           query={query} setQuery={setQuery} search={search}
           onSearchBlur={onSearchBlur}
           watchlistCount={watchlist.size}
           scanStatus={scanStatus} onScan={startScan} />
      <main key={route.page + (route.id || '')} data-nav-dir={navDirRef.current}>
        {renderPage()}
      </main>
      {toast && <Toast message={toast} onDismiss={() => setToast(null)} />}

      <TweaksPanel title="Notflix · Tweaks">
        <TweakSection label="Type" />
        <TweakSelect label="Display (serif)" value={t.serif} options={SERIF_OPTIONS} onChange={(v) => setTweak('serif', v)} />
        <TweakSelect label="Interface" value={t.sans} options={SANS_OPTIONS} onChange={(v) => setTweak('sans', v)} />
        <TweakSelect label="Mono" value={t.mono} options={MONO_OPTIONS} onChange={(v) => setTweak('mono', v)} />
        <TweakSection label="Theme" />
        <TweakColor label="Accent" value={t.accent} options={ACCENT_PRESETS} onChange={(v) => setTweak('accent', v)} />
        <TweakRadio label="Corners" value={t.corners} options={['soft', 'sharp']} onChange={(v) => setTweak('corners', v)} />
        <TweakSection label="Posters" />
        <TweakSlider label="Poster width" value={t.posterWidth} min={120} max={240} step={4} unit="px" onChange={(v) => setTweak('posterWidth', v)} />
        <TweakSelect label="Hover" value={t.hoverStyle}
          options={[{ value: 'lift', label: 'Lift' }, { value: 'scale', label: 'Scale' }, { value: 'glow', label: 'Accent glow' }, { value: 'reveal', label: 'Reveal play & meta' }]}
          onChange={(v) => setTweak('hoverStyle', v)} />
        <TweakSection label="Cinematography" />
        <TweakSlider label="Backdrop darkness" value={t.backdropIntensity} min={20} max={100} step={2} unit="%" onChange={(v) => setTweak('backdropIntensity', v)} />
        <TweakSlider label="Film grain" value={t.grain} min={0} max={20} step={1} unit="%" onChange={(v) => setTweak('grain', v)} />
      </TweaksPanel>
    </>
  );
}

/* ─── Catalog ────────────────────────────────────────────────────────────── */
function CatalogPage({ lib, title, items, navigate, watchlist, watched, toggleWatchlist, hover, filters, setFilters }) {
  const allGenres = Array.from(new Set(items.flatMap(m => m.genres || []))).sort();
  const applyFilters = (xs) => {
    let r = [...xs];
    if (filters.genres?.length) r = r.filter(m => filters.genres.every(g => (m.genres || []).includes(g)));
    if (filters.rating) {
      const min = parseInt(filters.rating);
      r = r.filter(m => (m.ratings?.imdb || 0) >= min);
    }
    switch (filters.sort) {
      case 'title':     r.sort((a, b) => a.title.localeCompare(b.title)); break;
      case 'year-desc': r.sort((a, b) => b.year - a.year); break;
      case 'year-asc':  r.sort((a, b) => a.year - b.year); break;
      case 'rating':    r.sort((a, b) => (b.ratings?.imdb || 0) - (a.ratings?.imdb || 0)); break;
      case 'added':     r.sort((a, b) => (b.dateAdded || '').localeCompare(a.dateAdded || '')); break;
    }
    return r;
  };
  const filtered = applyFilters(items);
  return (
    <div className="page-wide" style={{ paddingTop: 36, paddingBottom: 40 }}>
      <div className="wl-header">
        <div>
          <div className="eyebrow" style={{ marginBottom: 10 }}>Local library</div>
          <h1>{title}</h1>
        </div>
        <span className="count">{filtered.length} of {items.length}</span>
      </div>
      <FilterBar filters={filters} setFilters={setFilters} allGenres={allGenres} />
      <div style={{ height: 24 }} />
      <div className="results-grid">
        {filtered.map(it =>
          <PosterCard key={it.id} item={it}
            hover={hover} watchlist={watchlist} watched={watched}
            toggleWatchlist={toggleWatchlist}
            onOpen={(i) => navigate({ page: 'detail', id: i.id })} />
        )}
      </div>
      <Footer lib={lib} />
    </div>
  );
}

/* ─── Watchlist ──────────────────────────────────────────────────────────── */
function WatchlistPage({ lib, navigate, watchlist, watched, toggleWatchlist, hover }) {
  const upNext      = lib.all.filter(it => watchlist.has(it.id) && !watched.has(it.id));
  const watchedItems = lib.all.filter(it => watched.has(it.id));

  if (upNext.length === 0 && watchedItems.length === 0) {
    return (
      <div className="page-wide" style={{ paddingTop: 36, paddingBottom: 40 }}>
        <div className="wl-header"><div>
          <div className="eyebrow" style={{ marginBottom: 10 }}>Saved for later</div>
          <h1>Watchlist</h1>
        </div></div>
        <div className="empty-state">
          <div className="glyph">⏃</div>
          <h3>Nothing here yet</h3>
          <p>Add anything you want to circle back to, and we'll keep a record of what you've finished.</p>
        </div>
        <Footer lib={lib} />
      </div>
    );
  }

  return (
    <div className="page-wide" style={{ paddingTop: 36, paddingBottom: 40 }}>
      <div className="wl-header">
        <div>
          <div className="eyebrow" style={{ marginBottom: 10 }}>Saved &amp; finished</div>
          <h1>Watchlist</h1>
        </div>
        <span className="count">{upNext.length} to watch · {watchedItems.length} watched</span>
      </div>

      <div className="wl-section-head upnext">
        <h2><span className="dot" />Up next</h2>
        <span className="count">{upNext.length} title{upNext.length === 1 ? '' : 's'}</span>
      </div>
      {upNext.length > 0 ? (
        <div className="results-grid">
          {upNext.map(it =>
            <PosterCard key={it.id} item={it} hover={hover} watchlist={watchlist} watched={watched}
              toggleWatchlist={toggleWatchlist} onOpen={(i) => navigate({ page: 'detail', id: i.id })} />
          )}
        </div>
      ) : (
        <div className="empty-state" style={{ margin: '24px 0 8px', textAlign: 'left' }}>
          <p style={{ color: 'var(--fg-3)' }}>Nothing queued. Tap the bookmark on any poster to save it here.</p>
        </div>
      )}

      <div className="wl-section-head watched">
        <h2><span className="dot" />Already watched</h2>
        <span className="count">{watchedItems.length} title{watchedItems.length === 1 ? '' : 's'}</span>
      </div>
      {watchedItems.length > 0 ? (
        <div className="results-grid">
          {watchedItems.map(it =>
            <PosterCard key={it.id} item={it} hover={hover} watchlist={watchlist} watched={watched}
              toggleWatchlist={toggleWatchlist} onOpen={(i) => navigate({ page: 'detail', id: i.id })} />
          )}
        </div>
      ) : (
        <div className="empty-state" style={{ margin: '24px 0 8px', textAlign: 'left' }}>
          <p style={{ color: 'var(--fg-3)' }}>Mark something watched from its detail page to build a history.</p>
        </div>
      )}

      <Footer lib={lib} />
    </div>
  );
}
