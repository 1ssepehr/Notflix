// App shell — routing, watchlist + watched state, tweaks integration.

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

const ACCENT_PRESETS = [
  '#ece9e1',  // cream (default)
  '#e8c66b',  // amber
  '#7cb2f0',  // sky
  '#c2b6e8',  // lavender
  '#e88e6b',  // coral
  '#9ad8a8',  // jade
];

const SERIF_OPTIONS = [
  'Instrument Serif',
  'Crimson Text',
  'Cormorant Garamond',
  'EB Garamond',
  'Playfair Display',
];
const SANS_OPTIONS = [
  'Geist',
  'Space Grotesk',
  'Inter Tight',
  'DM Sans',
];
const MONO_OPTIONS = [
  'Geist Mono',
  'JetBrains Mono',
  'IBM Plex Mono',
];

function App() {
  const [t, setTweak] = useTweaks(TWEAK_DEFAULTS);
  const [route, setRoute] = React.useState({ page: 'home' });
  const prevRouteRef = React.useRef({ page: 'home' });
  const [query, setQuery] = React.useState('');
  const [filters, setFilters] = React.useState({ genres: [], rating: null, sort: 'added' });

  const [watchlist, setWatchlist] = React.useState(() => {
    const seed = new Set();
    window.LIBRARY.all.forEach(it => { if (it.watchlist) seed.add(it.id); });
    return seed;
  });
  // Seed a handful of already-watched titles so the "Already watched" section
  // is meaningful on first load — feels like a returning user's library.
  const [watched, setWatched] = React.useState(() => new Set([
    'godfather', 'goodfellas', 'breaking-bad', 'chernobyl',
    'arrival', 'interstellar', 'mad-men', 'fleabag',
  ]));
  const [toast, setToast] = React.useState(null);

  const navigate = (next) => {
    setRoute(prev => {
      // Track previous page (skip if same page-id; skip search → search)
      if (next.page !== prev.page || next.id !== prev.id) {
        if (prev.page !== 'search') prevRouteRef.current = prev;
      }
      return next;
    });
    window.scrollTo({ top: 0, behavior: 'instant' });
  };

  const toggleWatchlist = (id) => {
    setWatchlist(prev => {
      const next = new Set(prev);
      next.has(id) ? next.delete(id) : next.add(id);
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

  // On search input blur: if query is empty, restore the page the user was on
  // before they focused search. (If they typed something they probably want to
  // stay on results — clear via Esc to also restore.)
  const onSearchBlur = () => {
    if (!query.trim() && route.page === 'search') {
      setRoute(prevRouteRef.current || { page: 'home' });
    }
  };

  const openExternal = (item, mode = 'play', ver) => {
    const verb = mode === 'request' ? 'Opening request page'
              : mode === 'trailer' ? 'Opening YouTube trailer'
              : 'Launching mpv';
    const tail = mode === 'request' ? '· web' :
                 mode === 'trailer' ? '· youtube.com' :
                 ver?.title ? `· "${ver.title}"` :
                 ver?.quality ? `· ${ver.quality}` : '';
    setToast(`${verb} for ${item.title} ${tail}`);
  };

  // Apply theme tokens & font vars
  React.useEffect(() => {
    const r = document.documentElement.style;
    r.setProperty('--accent', t.accent);
    const c = t.accent.replace('#','');
    const x = c.length === 3 ? c.replace(/./g,d=>d+d) : c;
    const n = parseInt(x, 16);
    const lum = ((n>>16&255)*299 + (n>>8&255)*587 + (n&255)*114) / 1000;
    r.setProperty('--accent-ink', lum > 130 ? '#1a1814' : '#ece9e1');
    r.setProperty('--poster-w', t.posterWidth + 'px');
    r.setProperty('--bd-mix', (t.backdropIntensity/100).toString());
    r.setProperty('--bd-grain', ((t.grain || 7)/100).toString());

    // Fonts — wrap each in quotes so multi-word names work; keep fallbacks
    r.setProperty('--serif', `"${t.serif}", Georgia, serif`);
    r.setProperty('--sans',  `"${t.sans}", ui-sans-serif, system-ui, sans-serif`);
    r.setProperty('--mono',  `"${t.mono}", ui-monospace, Menlo, monospace`);

    document.body.dataset.corners = t.corners;
  }, [t.accent, t.posterWidth, t.backdropIntensity, t.corners, t.grain, t.serif, t.sans, t.mono]);

  const renderPage = () => {
    const lib = window.LIBRARY;
    const props = { navigate, watchlist, watched, toggleWatchlist, toggleWatched,
                    hover: t.hoverStyle, openExternal };
    switch (route.page) {
      case 'home':
        return <Home {...props} filters={filters} setFilters={setFilters}/>;
      case 'search':
        return <Search {...props} query={query}/>;
      case 'movies':
        return <CatalogPage {...props} title="Films"
                            items={lib.movies}
                            filters={filters} setFilters={setFilters}/>;
      case 'shows':
        return <CatalogPage {...props} title="Series"
                            items={lib.shows}
                            filters={filters} setFilters={setFilters}/>;
      case 'watchlist':
        return <WatchlistPage {...props}/>;
      case 'detail': {
        const item = lib.byId[route.id];
        if (!item) return <div className="page-wide" style={{padding:60}}>Not found.</div>;
        return item.type === 'show'
          ? <TVDetail {...props} item={item}/>
          : <MovieDetail {...props} item={item}/>;
      }
      default:
        return null;
    }
  };

  return (
    <>
      <Nav route={route} navigate={navigate}
           query={query} setQuery={setQuery} search={search}
           onSearchBlur={onSearchBlur}
           watchlistCount={watchlist.size}/>
      <main key={route.page + (route.id || '')}>
        {renderPage()}
      </main>
      {toast && <Toast message={toast} onDismiss={() => setToast(null)}/>}

      <TweaksPanel title="Notflix · Tweaks">
        <TweakSection label="Type"/>
        <TweakSelect label="Display (serif)" value={t.serif}
                     options={SERIF_OPTIONS}
                     onChange={(v) => setTweak('serif', v)}/>
        <TweakSelect label="Interface" value={t.sans}
                     options={SANS_OPTIONS}
                     onChange={(v) => setTweak('sans', v)}/>
        <TweakSelect label="Mono" value={t.mono}
                     options={MONO_OPTIONS}
                     onChange={(v) => setTweak('mono', v)}/>

        <TweakSection label="Theme"/>
        <TweakColor label="Accent" value={t.accent} options={ACCENT_PRESETS}
                    onChange={(v) => setTweak('accent', v)}/>
        <TweakRadio label="Corners" value={t.corners}
                    options={['soft', 'sharp']}
                    onChange={(v) => setTweak('corners', v)}/>

        <TweakSection label="Posters"/>
        <TweakSlider label="Poster width" value={t.posterWidth}
                     min={120} max={240} step={4} unit="px"
                     onChange={(v) => setTweak('posterWidth', v)}/>
        <TweakSelect label="Hover" value={t.hoverStyle}
                     options={[
                       {value:'lift',   label:'Lift'},
                       {value:'scale',  label:'Scale'},
                       {value:'glow',   label:'Accent glow'},
                       {value:'reveal', label:'Reveal play & meta'},
                     ]}
                     onChange={(v) => setTweak('hoverStyle', v)}/>

        <TweakSection label="Cinematography"/>
        <TweakSlider label="Backdrop darkness" value={t.backdropIntensity}
                     min={20} max={100} step={2} unit="%"
                     onChange={(v) => setTweak('backdropIntensity', v)}/>
        <TweakSlider label="Film grain" value={t.grain}
                     min={0} max={20} step={1} unit="%"
                     onChange={(v) => setTweak('grain', v)}/>
      </TweaksPanel>
    </>
  );
}

/* ─── Catalog (Movies / Shows tabs) ────────────────────────────────────── */
function CatalogPage({ title, items, navigate, watchlist, watched, toggleWatchlist, hover, filters, setFilters }) {
  const allGenres = Array.from(new Set(items.flatMap(m => m.genres || []))).sort();
  const applyFilters = (xs) => {
    let r = [...xs];
    if (filters.genres?.length) r = r.filter(m => filters.genres.every(g => (m.genres||[]).includes(g)));
    if (filters.rating) {
      const min = parseInt(filters.rating);
      r = r.filter(m => (m.ratings?.imdb || 0) >= min);
    }
    switch (filters.sort) {
      case 'title':     r.sort((a,b) => a.title.localeCompare(b.title)); break;
      case 'year-desc': r.sort((a,b) => b.year - a.year); break;
      case 'year-asc':  r.sort((a,b) => a.year - b.year); break;
      case 'rating':    r.sort((a,b) => (b.ratings?.imdb||0) - (a.ratings?.imdb||0)); break;
      case 'added':     r.sort((a,b) => (b.dateAdded||'').localeCompare(a.dateAdded||'')); break;
    }
    return r;
  };
  const filtered = applyFilters(items);
  return (
    <div className="page-wide" style={{paddingTop: 36, paddingBottom: 40}}>
      <div className="wl-header">
        <div>
          <div className="eyebrow" style={{marginBottom: 10}}>Local library</div>
          <h1>{title}</h1>
        </div>
        <span className="count">{filtered.length} of {items.length}</span>
      </div>
      <FilterBar filters={filters} setFilters={setFilters} allGenres={allGenres}/>
      <div style={{height: 24}}/>
      <div className="results-grid">
        {filtered.map(it =>
          <PosterCard key={it.id} item={it}
                      hover={hover} watchlist={watchlist} watched={watched}
                      toggleWatchlist={toggleWatchlist}
                      onOpen={(i) => navigate({page:'detail', id: i.id})}/>
        )}
      </div>
      <Footer/>
    </div>
  );
}

/* ─── Watchlist (Up next / Already watched) ───────────────────────────── */
function WatchlistPage({ navigate, watchlist, watched, toggleWatchlist, hover }) {
  const lib = window.LIBRARY;
  // Up next: in watchlist AND not yet watched.
  // Already watched: anything in watched set (with or without watchlist).
  const upNext = lib.all.filter(it => watchlist.has(it.id) && !watched.has(it.id));
  const watchedItems = lib.all.filter(it => watched.has(it.id));

  if (upNext.length === 0 && watchedItems.length === 0) {
    return (
      <div className="page-wide" style={{paddingTop: 36, paddingBottom: 40}}>
        <div className="wl-header">
          <div>
            <div className="eyebrow" style={{marginBottom: 10}}>Saved for later</div>
            <h1>Watchlist</h1>
          </div>
        </div>
        <div className="empty-state">
          <div className="glyph">⏃</div>
          <h3>Nothing here yet</h3>
          <p>Add anything you want to circle back to, and we'll keep a record of what you've finished.</p>
        </div>
        <Footer/>
      </div>
    );
  }

  return (
    <div className="page-wide" style={{paddingTop: 36, paddingBottom: 40}}>
      <div className="wl-header">
        <div>
          <div className="eyebrow" style={{marginBottom: 10}}>Saved &amp; finished</div>
          <h1>Watchlist</h1>
        </div>
        <span className="count">
          {upNext.length} to watch · {watchedItems.length} watched
        </span>
      </div>

      {/* Up next */}
      <div className="wl-section-head upnext">
        <h2><span className="dot"/>Up next</h2>
        <span className="count">{upNext.length} title{upNext.length === 1 ? '' : 's'}</span>
      </div>
      {upNext.length > 0 ? (
        <div className="results-grid">
          {upNext.map(it =>
            <PosterCard key={it.id} item={it}
                        hover={hover} watchlist={watchlist} watched={watched}
                        toggleWatchlist={toggleWatchlist}
                        onOpen={(i) => navigate({page:'detail', id: i.id})}/>
          )}
        </div>
      ) : (
        <div className="empty-state" style={{margin:'24px 0 8px', textAlign:'left'}}>
          <p style={{color:'var(--fg-3)'}}>Nothing queued. Tap the bookmark on any poster to save it here.</p>
        </div>
      )}

      {/* Already watched */}
      <div className="wl-section-head watched">
        <h2><span className="dot"/>Already watched</h2>
        <span className="count">{watchedItems.length} title{watchedItems.length === 1 ? '' : 's'}</span>
      </div>
      {watchedItems.length > 0 ? (
        <div className="results-grid">
          {watchedItems.map(it =>
            <PosterCard key={it.id} item={it}
                        hover={hover} watchlist={watchlist} watched={watched}
                        toggleWatchlist={toggleWatchlist}
                        onOpen={(i) => navigate({page:'detail', id: i.id})}/>
          )}
        </div>
      ) : (
        <div className="empty-state" style={{margin:'24px 0 8px', textAlign:'left'}}>
          <p style={{color:'var(--fg-3)'}}>Mark something watched from its detail page to build a history.</p>
        </div>
      )}

      <Footer/>
    </div>
  );
}

window.App = App;
window.CatalogPage = CatalogPage;
window.WatchlistPage = WatchlistPage;

const root = ReactDOM.createRoot(document.getElementById('root'));
root.render(<App/>);
