// Search page — Library (full) + Web (muted, Request CTA).

function Search({ query, navigate, watchlist, watched, toggleWatchlist, hover, openExternal }) {
  const lib = window.LIBRARY;
  const [loading, setLoading] = React.useState(false);

  // Simulate web fetch latency when query changes
  React.useEffect(() => {
    if (!query) return;
    setLoading(true);
    const t = setTimeout(() => setLoading(false), 700);
    return () => clearTimeout(t);
  }, [query]);

  // Match query
  const norm = (s) => s.toLowerCase().trim();
  const q = norm(query);
  const matches = (item) => {
    if (!q) return false;
    return norm(item.title).includes(q) ||
           (item.genres||[]).some(g => norm(g).includes(q)) ||
           norm(item.director || '').includes(q) ||
           (item.cast||[]).some(c => norm(c.actor).includes(q));
  };
  const localResults = q ? lib.all.filter(matches) : [];
  const webResults = q ? lib.web.filter(m => norm(m.title).includes(q)) : [];

  if (!q) {
    return (
      <div className="page-wide">
        <div className="empty-state">
          <div className="glyph">⌕</div>
          <h3>Search your library</h3>
          <p>Find anything you've ripped, indexed, or are about to. Try a title, actor, director, or genre.</p>
          <div style={{display:'flex', gap:8, justifyContent:'center', marginTop:24, flexWrap:'wrap'}}>
            {['Coppola','Sci-Fi','Tilda Swinton','True Detective','Pearl','Crime'].map(s =>
              <span key={s} className="chip ghost">{s}</span>
            )}
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="page-wide" style={{paddingTop:28, paddingBottom: 40}}>
      <div className="eyebrow" style={{marginBottom: 6}}>Search</div>
      <h1 style={{fontFamily:'var(--serif)', fontSize: 48, letterSpacing:'-0.02em', margin: 0, lineHeight: 1}}>
        "{query}"
      </h1>
      <div className="mono muted" style={{fontSize: 12, marginTop: 10, letterSpacing:'0.04em'}}>
        {loading ? 'Searching local index, then querying TMDB…' :
          `${localResults.length} in library · ${webResults.length} on the web`}
      </div>

      {/* Library section */}
      <div className="section-group">
        <div className="section-group-head">
          <span className="label local">In your library</span>
          <span className="count">{localResults.length} result{localResults.length === 1 ? '' : 's'}</span>
        </div>
        {localResults.length > 0 && (
          <div className="results-grid">
            {localResults.map(it =>
              <PosterCard key={it.id} item={it}
                          hover={hover} watchlist={watchlist} watched={watched}
                          toggleWatchlist={toggleWatchlist}
                          onOpen={(i) => navigate({page:'detail', id:i.id})}/>
            )}
          </div>
        )}
      </div>

      {/* Web section */}
      <div className="section-group">
        <div className="section-group-head">
          <span className="label web">On the web</span>
          <span className="count">{loading ? 'Searching TMDB…' : `${webResults.length} result${webResults.length === 1 ? '' : 's'}`}</span>
        </div>
        {loading ? (
          <div className="results-grid">
            {Array.from({length: 6}).map((_,i) => <SkeletonCard key={i}/>)}
          </div>
        ) : webResults.length > 0 && (
          <div className="results-grid">
            {webResults.map(it => (
              <div key={it.id} className="poster-card web-card" data-hover={hover}>
                <div className="poster" style={{position:'relative'}}>
                  <PosterArt item={it}/>
                  <div className="poster-badges">
                    <span className="q-badge" style={{borderColor:'color-mix(in oklch, var(--ember) 40%, transparent)', color:'var(--ember)'}}>NOT IN LIBRARY</span>
                  </div>
                  <button className="request-cta" onClick={() => openExternal(it, 'request')}>
                    <span>Request</span>
                    <Icon.External/>
                  </button>
                </div>
                <div className="poster-card-meta">
                  <div className="poster-card-title">{it.title}</div>
                  <div className="poster-card-sub">
                    {it.year} · {it.type === 'show' ? 'Series' : `${it.runtime || '—'}m`} · TMDB {it.ratings?.tmdb || '—'}
                  </div>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>

      <Footer/>
    </div>
  );
}

window.Search = Search;
