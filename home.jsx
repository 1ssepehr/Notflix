// Home page — hero + horizontal shelves.

function Home({ navigate, watchlist, watched, toggleWatchlist, hover, filters, setFilters, openExternal }) {
  const lib = window.LIBRARY;

  // Highlighted (editorial pick) — most recently added with a decent backdrop
  const heroItem = lib.byId['severance'];

  // Build genre list
  const allGenres = Array.from(new Set(lib.all.flatMap((m) => m.genres || []))).sort();

  // Sort/filter helper for shelves
  const applyFilters = (items) => {
    let r = [...items];
    if (filters.genres?.length) {
      r = r.filter((m) => filters.genres.every((g) => (m.genres || []).includes(g)));
    }
    if (filters.rating) {
      const min = parseInt(filters.rating);
      r = r.filter((m) => (m.ratings?.imdb || 0) >= min);
    }
    switch (filters.sort) {
      case 'title':r.sort((a, b) => a.title.localeCompare(b.title));break;
      case 'year-desc':r.sort((a, b) => b.year - a.year);break;
      case 'year-asc':r.sort((a, b) => a.year - b.year);break;
      case 'rating':r.sort((a, b) => (b.ratings?.imdb || 0) - (a.ratings?.imdb || 0));break;
      case 'added':r.sort((a, b) => (b.dateAdded || '').localeCompare(a.dateAdded || ''));break;
    }
    return r;
  };

  // Shelves
  const recentlyAdded = [...lib.all].sort((a, b) => (b.dateAdded || '').localeCompare(a.dateAdded || '')).slice(0, 12);
  const topRated = [...lib.all].sort((a, b) => (b.ratings?.imdb || 0) - (a.ratings?.imdb || 0)).slice(0, 12);
  const crimeDrama = lib.all.filter((m) => m.genres?.includes('Crime') && m.genres?.includes('Drama'));
  const sciFi = lib.all.filter((m) => m.genres?.includes('Sci-Fi'));
  const cinephile = lib.all.filter((m) => m.genres?.includes('Drama') && (m.ratings?.rt || 0) >= 90 && m.year >= 2020);
  const tv = lib.shows;

  const heroRatingRT = heroItem.ratings?.rt;
  return (
    <>
      <section className="hero">
        <BackdropArt item={heroItem} />
        <div className="hero-body">
          <div className="hero-inner">
            <div className="hero-eyebrow">
              <span className="eyebrow" style={{ color: 'var(--accent)' }}>Editorial Pick · Series</span>
              <span className="eyebrow" style={{ color: 'var(--fg-3)' }}>Recently added</span>
            </div>
            <h1 className="hero-title">{heroItem.title}</h1>
            <div className="hero-meta">
              <span>{heroItem.yearRange || heroItem.year}</span>
              <span className="sep">·</span>
              <span>{heroItem.cert}</span>
              <span className="sep">·</span>
              <span>{heroItem.seasons?.length || 0} Seasons</span>
              <span className="sep">·</span>
              <span>{heroItem.genres.slice(0, 3).join(' · ')}</span>
              {heroRatingRT && <>
                <span className="sep">·</span>
                <span><Icon.Star style={{ color: 'var(--accent)', transform: 'translateY(1px)' }} /> {heroItem.ratings.imdb} IMDb</span>
              </>}
            </div>
            <p className="hero-synopsis">{heroItem.synopsis}</p>
            <div className="hero-cta">
              <button className="btn" onClick={() => openExternal(heroItem)}>
                <Icon.Play /> Play S2 · E10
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
      items={applyFilters(recentlyAdded)}
      hover={hover} watchlist={watchlist} watched={watched}
      toggleWatchlist={toggleWatchlist}
      onOpen={(it) => navigate({ page: 'detail', id: it.id })}
      action="See all" />

      <Shelf title="Top rated" subtitle="9.0+ on IMDb"
      items={applyFilters(topRated)}
      hover={hover} watchlist={watchlist} watched={watched}
      toggleWatchlist={toggleWatchlist}
      onOpen={(it) => navigate({ page: 'detail', id: it.id })} />

      <Shelf title="Continue exploring — Crime & Drama"
      items={applyFilters(crimeDrama)}
      hover={hover} watchlist={watchlist} watched={watched}
      toggleWatchlist={toggleWatchlist}
      onOpen={(it) => navigate({ page: 'detail', id: it.id })} />

      <Shelf title="Science fiction" subtitle={`${sciFi.length} titles`}
      items={applyFilters(sciFi)}
      hover={hover} watchlist={watchlist} watched={watched}
      toggleWatchlist={toggleWatchlist}
      onOpen={(it) => navigate({ page: 'detail', id: it.id })} />

      <Shelf title="A24 era & arthouse"
      subtitle="critically acclaimed, post-2020"
      items={applyFilters(cinephile)}
      hover={hover} watchlist={watchlist} watched={watched}
      toggleWatchlist={toggleWatchlist}
      onOpen={(it) => navigate({ page: 'detail', id: it.id })} />

      <Shelf title="Prestige television" items={applyFilters(tv)}
      hover={hover} watchlist={watchlist} watched={watched}
      toggleWatchlist={toggleWatchlist}
      onOpen={(it) => navigate({ page: 'detail', id: it.id })} />

      <Footer />
    </>);

}

function Footer() {
  const lib = window.LIBRARY;
  return (
    <div className="page-wide">
      <footer className="footer">
        <div>NOTFLIX · local media · indexed {new Date().toLocaleDateString('en-US', { month: 'short', day: 'numeric', year: 'numeric' })}</div>
        <div className="footer-stats">
          <span>{lib.movies.length} films</span>
          <span>{lib.shows.length} series</span>
          <span>{lib.shows.reduce((n, s) => n + (s.seasons?.reduce((m, sn) => m + (sn.episodes?.length || sn.episodeCount || 0), 0) || 0), 0)} episodes</span>
          <span>3.6 TB · 92% indexed</span>
        </div>
      </footer>
    </div>);

}

window.Home = Home;
window.Footer = Footer;
