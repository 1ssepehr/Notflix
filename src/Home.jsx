import React from 'react';
import { Icon, PosterArt, BackdropArt, Shelf, FilterBar } from './components.jsx';
import { Footer } from './MovieDetail.jsx';

export default function Home({ lib, navigate, watchlist, watched, toggleWatchlist, hover, filters, setFilters, openExternal, startScan, scanStatus }) {
  // Daily rotating pick: deterministic by date, from well-rated items that have a backdrop.
  const heroItem = React.useMemo(() => {
    let pool = lib.all.filter((m) => m.backdrop && ((m.ratings?.imdb || 0) >= 7 || (m.ratings?.tmdb || 0) >= 7));
    if (pool.length === 0) pool = lib.all.filter((m) => m.backdrop);
    if (pool.length === 0) pool = lib.all;
    if (pool.length === 0) return null;
    const today = new Date();
    const seed = today.getFullYear() * 10000 + (today.getMonth() + 1) * 100 + today.getDate();
    return pool[seed % pool.length];
  }, [lib]);

  const allGenres = Array.from(new Set(lib.all.flatMap((m) => m.genres || []))).sort();

  const applyFilters = (items) => {
    let r = [...items];
    if (filters.genres?.length) r = r.filter((m) => filters.genres.every((g) => (m.genres || []).includes(g)));
    if (filters.rating) {
      const min = parseInt(filters.rating);
      r = r.filter((m) => (m.ratings?.imdb || 0) >= min);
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

  const recentlyAdded = [...lib.all].sort((a, b) => (b.dateAdded || '').localeCompare(a.dateAdded || '')).slice(0, 12);
  const topRated      = [...lib.all].sort((a, b) => (b.ratings?.imdb || 0) - (a.ratings?.imdb || 0)).slice(0, 12);
  const crimeDrama    = lib.all.filter((m) => m.genres?.includes('Crime') && m.genres?.includes('Drama'));
  const sciFi         = lib.all.filter((m) => m.genres?.includes('Science Fiction') || m.genres?.includes('Sci-Fi & Fantasy'));
  const cinephile     = lib.all.filter((m) => m.genres?.includes('Drama') && (m.ratings?.rt || 0) >= 90 && m.year >= 2020);
  const tv            = lib.shows;

  // Empty library state
  if (!heroItem) {
    const scanning = scanStatus?.running;
    return (
      <>
        <div className="page-wide" style={{ paddingTop: 80, paddingBottom: 40 }}>
          <div className="empty-state">
            <div className="glyph" style={{ animation: scanning ? 'pulse 1.4s ease-in-out infinite' : 'none' }}>⏃</div>
            <h3>{scanning ? 'Scanning your library…' : 'Your library is empty'}</h3>
            <p>
              {scanning
                ? `${scanStatus.processed} of ${scanStatus.total || '?'} files processed`
                : 'Add your media folders and a TMDB key in Settings, then scan.'}
            </p>
            {scanning && scanStatus.currentFile && (
              <div className="mono muted" style={{ fontSize: 11, marginTop: 6, color: 'var(--fg-4)', maxWidth: 480, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                {scanStatus.currentFile}
              </div>
            )}
            {!scanning && (
              <div style={{ display: 'flex', gap: 8, justifyContent: 'center', marginTop: 24 }}>
                <button className="btn" onClick={startScan}>⊕ Scan library</button>
                <button className="btn secondary" onClick={() => navigate({ page: 'settings' })}>Settings</button>
              </div>
            )}
          </div>
        </div>
        <Footer lib={lib} />
      </>
    );
  }

  const isShow = heroItem.type === 'show';
  const lastSeason = isShow ? heroItem.seasons?.[heroItem.seasons.length - 1] : null;
  const heroCtaLabel = isShow
    ? `Play · S${lastSeason?.number || 1}`
    : 'Play';

  return (
    <>
      <section className="hero">
        <BackdropArt item={heroItem} />
        <div className="hero-body">
          <div className="hero-inner">
            <div className="hero-eyebrow">
              <span className="eyebrow" style={{ color: 'var(--accent)' }}>
                Editorial Pick · {isShow ? 'Series' : 'Film'}
              </span>
              <span className="eyebrow" style={{ color: 'var(--fg-3)' }}>Today's pick</span>
            </div>
            <h1 className="hero-title">{heroItem.title}</h1>
            <div className="hero-meta">
              <span>{heroItem.yearRange || heroItem.year}</span>
              <span className="sep">·</span>
              <span>{heroItem.cert}</span>
              {isShow && (
                <>
                  <span className="sep">·</span>
                  <span>{heroItem.seasons?.length || 0} Seasons</span>
                </>
              )}
              <span className="sep">·</span>
              <span>{heroItem.genres.slice(0, 3).join(' · ')}</span>
              {heroItem.ratings?.imdb && (
                <>
                  <span className="sep">·</span>
                  <span><Icon.Star style={{ color: 'var(--accent)', transform: 'translateY(1px)' }} /> {heroItem.ratings.imdb} IMDb</span>
                </>
              )}
            </div>
            <p className="hero-synopsis">{heroItem.synopsis}</p>
            <div className="hero-cta">
              <button className="btn" onClick={() => {
                // For shows, pass the first episode of the last season so the
                // play endpoint knows which S/E to open (not just the show slug).
                const ep = isShow ? lastSeason?.episodes?.[0] : undefined;
                openExternal(heroItem, 'play', ep);
              }}>
                <Icon.Play /> {heroCtaLabel}
              </button>
              <button className="btn secondary" onClick={() => navigate({ page: 'detail', id: heroItem.id })}>
                More details
              </button>
              <button className="btn ghost" onClick={() => toggleWatchlist(heroItem.id)}>
                {watchlist.has(heroItem.id) ? <><Icon.Check /> On watchlist</> : <><Icon.Plus /> Watchlist</>}
              </button>
            </div>
          </div>
        </div>
      </section>

      <div className="page-wide">
        <FilterBar filters={filters} setFilters={setFilters} allGenres={allGenres} />
      </div>

      <Shelf title="Recently added" subtitle={`${recentlyAdded.length} new`}
        items={applyFilters(recentlyAdded)} hover={hover} watchlist={watchlist} watched={watched}
        toggleWatchlist={toggleWatchlist} onOpen={(it) => navigate({ page: 'detail', id: it.id })}
        onAction={() => navigate({ page: 'movies' })} />

      <Shelf title="Top rated" subtitle="9.0+ on IMDb"
        items={applyFilters(topRated)} hover={hover} watchlist={watchlist} watched={watched}
        toggleWatchlist={toggleWatchlist} onOpen={(it) => navigate({ page: 'detail', id: it.id })} />

      {crimeDrama.length > 0 && (
        <Shelf title="Crime & Drama" items={applyFilters(crimeDrama)}
          hover={hover} watchlist={watchlist} watched={watched}
          toggleWatchlist={toggleWatchlist} onOpen={(it) => navigate({ page: 'detail', id: it.id })} />
      )}

      {sciFi.length > 0 && (
        <Shelf title="Science fiction" subtitle={`${sciFi.length} titles`}
          items={applyFilters(sciFi)} hover={hover} watchlist={watchlist} watched={watched}
          toggleWatchlist={toggleWatchlist} onOpen={(it) => navigate({ page: 'detail', id: it.id })} />
      )}

      {cinephile.length > 0 && (
        <Shelf title="A24 era & arthouse" subtitle="critically acclaimed, post-2020"
          items={applyFilters(cinephile)} hover={hover} watchlist={watchlist} watched={watched}
          toggleWatchlist={toggleWatchlist} onOpen={(it) => navigate({ page: 'detail', id: it.id })} />
      )}

      {tv.length > 0 && (
        <Shelf title="Prestige television" items={applyFilters(tv)}
          hover={hover} watchlist={watchlist} watched={watched}
          toggleWatchlist={toggleWatchlist} onOpen={(it) => navigate({ page: 'detail', id: it.id })} />
      )}

      <Footer lib={lib} />
    </>
  );
}
