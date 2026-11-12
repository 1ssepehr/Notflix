import React from 'react';
import { Icon, PosterArt, PosterCard, SkeletonCard } from './components.jsx';
import { searchLibrary, searchWeb } from './api.js';

export default function Search({ query, navigate, watchlist, watched, toggleWatchlist, hover, openExternal }) {
  const [localResults, setLocalResults] = React.useState([]);
  const [webResults, setWebResults] = React.useState([]);
  const [loading, setLoading] = React.useState(false);

  React.useEffect(() => {
    if (!query.trim()) {
      setLocalResults([]);
      setWebResults([]);
      setLoading(false);
      return;
    }

    setLoading(true);
    setLocalResults([]);
    setWebResults([]);

    const controller = new AbortController();
    const { signal } = controller;

    Promise.all([
      searchLibrary(query, signal),
      // Web results are extra: being offline shouldn't hide what's in the library.
      searchWeb(query, signal).catch((err) => {
        if (err.name === 'AbortError') throw err;
        return [];
      }),
    ])
      .then(([local, web]) => {
        setLocalResults(local);
        setWebResults(web);
        setLoading(false);
      })
      .catch((err) => {
        if (err.name !== 'AbortError') setLoading(false);
      });

    return () => controller.abort();
  }, [query]);

  if (!query.trim()) {
    return (
      <div className="page-wide">
        <div className="empty-state">
          <div className="glyph">⌕</div>
          <h3>Search your library</h3>
          <p>Find anything you've ripped, indexed, or are about to. Try a title, actor, director, or genre.</p>
          <div style={{ display: 'flex', gap: 8, justifyContent: 'center', marginTop: 24, flexWrap: 'wrap' }}>
            {['Coppola', 'Sci-Fi', 'Tilda Swinton', 'True Detective', 'Pearl', 'Crime'].map(s =>
              <span key={s} className="chip ghost">{s}</span>
            )}
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="page-wide" style={{ paddingTop: 28, paddingBottom: 40 }}>
      <div className="eyebrow" style={{ marginBottom: 6 }}>Search</div>
      <h1 style={{ fontFamily: 'var(--serif)', fontSize: 48, letterSpacing: '-0.02em', margin: 0, lineHeight: 1 }}>
        "{query}"
      </h1>
      <div className="mono muted" style={{ fontSize: 12, marginTop: 10, letterSpacing: '0.04em' }}>
        {loading
          ? 'Searching local index, then querying TMDB…'
          : `${localResults.length} in library · ${webResults.length} on the web`}
      </div>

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
                onOpen={(i) => navigate({ page: 'detail', id: i.id })} />
            )}
          </div>
        )}
      </div>

      <div className="section-group">
        <div className="section-group-head">
          <span className="label web">On the web</span>
          <span className="count">{loading ? 'Searching TMDB…' : `${webResults.length} result${webResults.length === 1 ? '' : 's'}`}</span>
        </div>
        {loading ? (
          <div className="results-grid">
            {Array.from({ length: 6 }).map((_, i) => <SkeletonCard key={i} />)}
          </div>
        ) : webResults.length > 0 && (
          <div className="results-grid">
            {webResults.map(it => (
              <div key={it.id} className="poster-card web-card" data-hover={hover}>
                <div className="poster" style={{ position: 'relative' }}>
                  <PosterArt item={it} />
                  <div className="poster-badges">
                    <span className="q-badge" style={{ borderColor: 'color-mix(in oklch, var(--ember) 40%, transparent)', color: 'var(--ember)' }}>NOT IN LIBRARY</span>
                  </div>
                  <button className="request-cta" onClick={() => openExternal(it, 'request')}>
                    <span>Request</span>
                    <Icon.External />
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
    </div>
  );
}
