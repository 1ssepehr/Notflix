// Movie detail — backdrop hero + poster + metadata + cast + collection + similar.

function MovieDetail({ item, navigate, watchlist, watched, toggleWatchlist, toggleWatched, hover, openExternal }) {
  const lib = window.LIBRARY;
  const inWatchlist = watchlist.has(item.id);
  const isWatched = watched.has(item.id);
  const [selectedVersion, setSelectedVersion] = React.useState(0);
  const versions = item.versions || [];
  const v = versions[selectedVersion] || versions[0] || {};
  const hasSubs = item.subtitles && item.subtitles.length > 0;

  const collection = item.collection ? lib.collections[item.collection] : null;
  const similarItems = (item.similar || []).map((id) => lib.byId[id]).filter(Boolean);

  return (
    <>
      {/* Backdrop hero */}
      <section className="detail-hero">
        <BackdropArt item={item} />
      </section>

      <div className="detail-body">
        <div className="page-wide">
          <div className="detail-grid">
            {/* Poster column */}
            <div>
              <div className="detail-poster">
                <PosterArt item={item} />
              </div>
              {/* Quick action stack under poster */}
              <div style={{ display: 'flex', flexDirection: 'column', gap: 10, marginTop: 18 }}>
                <div className="mono" style={{ fontSize: 10.5, letterSpacing: '0.14em', color: 'var(--fg-3)', textTransform: 'uppercase', marginBottom: 4 }}>
                  File details
                </div>
                <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 12.5 }}>
                  <span className="muted">Source</span>
                  <span className="mono">{v.source || '—'}</span>
                </div>
                <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 12.5 }}>
                  <span className="muted">Codec</span>
                  <span className="mono">{v.codec || '—'}</span>
                </div>
                <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 12.5 }}>
                  <span className="muted">Size</span>
                  <span className="mono">{v.size || '—'}</span>
                </div>
                <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 12.5 }}>
                  <span className="muted">HDR</span>
                  <span className="mono" style={{ color: v.hdr ? 'oklch(0.85 0.10 80)' : 'var(--fg-3)' }}>{v.hdr || 'No'}</span>
                </div>
                <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 12.5 }}>
                  <span className="muted">Subtitles</span>
                  <span className="mono">{hasSubs ? `${item.subtitles.length} tracks` : 'None'}</span>
                </div>
                <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 12.5 }}>
                  <span className="muted">Added</span>
                  <span className="mono">{item.dateAdded || '—'}</span>
                </div>
              </div>
            </div>

            {/* Main column */}
            <div className="detail-main">
              <div className="eyebrow">
                <span onClick={() => navigate({ page: 'home' })} style={{ cursor: 'pointer' }}>Home</span>
                <span style={{ margin: '0 8px', color: 'var(--fg-4)' }}>›</span>
                <span onClick={() => navigate({ page: 'movies' })} style={{ cursor: 'pointer' }}>Films</span>
                <span style={{ margin: '0 8px', color: 'var(--fg-4)' }}>›</span>
                <span style={{ color: 'var(--fg-1)' }}>{item.title}</span>
              </div>
              <h1 className="detail-title">{item.title}</h1>
              <div className="detail-meta-row">
                <span>{item.year}</span>
                <span className="rating-cert">{item.cert}</span>
                <span>{item.runtime} min</span>
                <span className="sep">·</span>
                <span>Dir. {item.director}</span>
              </div>

              {item.tagline &&
              <div style={{ fontFamily: 'var(--serif)', fontStyle: 'italic', fontSize: 20, color: 'var(--fg-2)', marginBottom: 18, maxWidth: '50ch' }}>
                  "{item.tagline}"
                </div>
              }

              <p className="synopsis">{item.synopsis}</p>

              <div className="detail-genres">
                {item.genres.map((g) => <span key={g} className="chip ghost">{g}</span>)}
              </div>

              {/* Version picker + Play */}
              <div className="detail-action-row">
                <button className="btn" onClick={() => openExternal(item, 'play', v)}>
                  <Icon.Play /> Play in external player
                </button>
                <div className="qbox">
                  <div className="qbox-cell on">{v.quality || '1080p'}</div>
                  {v.hdr && <div className="qbox-cell on" style={{ color: 'oklch(0.85 0.10 80)' }}>{v.hdr}</div>}
                  <div className={'qbox-cell ' + (hasSubs ? 'on' : 'dim')}>
                    {hasSubs ? <Icon.Subs /> : <Icon.SubsOff />}
                    {hasSubs ? `Subs · ${item.subtitles.length}` : 'No subs'}
                  </div>
                </div>
                <button className={'btn ' + (inWatchlist ? 'secondary' : 'ghost')} onClick={() => toggleWatchlist(item.id)}>
                  {inWatchlist ? <><Icon.BookmarkFill /> On watchlist</> : <><Icon.Bookmark /> Add to watchlist</>}
                </button>
                <button className={'btn ' + (isWatched ? 'secondary' : 'ghost')} onClick={() => toggleWatched(item.id)}
                        style={isWatched ? {color: 'var(--jade)'} : null}>
                  {isWatched ? <><Icon.EyeCheck/> Watched</> : <><Icon.Eye/> Mark watched</>}
                </button>
                <button className="btn ghost" onClick={() => openExternal(item, 'trailer')}>
                  <Icon.PlayOutline /> Trailer
                </button>
                <button className="iconbtn" aria-label="More"><Icon.More /></button>
              </div>

              {/* Version picker (only when >1) */}
              {versions.length > 1 &&
              <div style={{ marginTop: 22 }}>
                  <div className="eyebrow" style={{ marginBottom: 10 }}>Version</div>
                  <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
                    {versions.map((ver, i) =>
                  <button key={i}
                  className={'chip' + (i === selectedVersion ? ' active' : '')}
                  onClick={() => setSelectedVersion(i)}>
                        <span className="mono" style={{ fontWeight: 500 }}>{ver.quality}</span>
                        {ver.hdr && <span className="muted">· {ver.hdr}</span>}
                        <span className="muted">· {ver.size || ver.source}</span>
                      </button>
                  )}
                  </div>
                </div>
              }

              {/* Ratings */}
              <div className="ratings">
                <div className="rating-item imdb">
                  <span className="src">
                    <span className="glyph"><RatingIcon.IMDb/></span>
                    IMDb
                  </span>
                  <span className="val">{item.ratings.imdb}<span className="denom">/10</span></span>
                </div>
                <div className="rating-item rt">
                  <span className="src">
                    <span className="glyph"><RatingIcon.RT/></span>
                    Rotten Tomatoes
                  </span>
                  <span className="val">{item.ratings.rt}<span className="denom">%</span></span>
                </div>
                <div className="rating-item tmdb">
                  <span className="src">
                    <span className="glyph"><RatingIcon.TMDB/></span>
                    TMDB
                  </span>
                  <span className="val">{item.ratings.tmdb}<span className="denom">/10</span></span>
                </div>
              </div>

              {/* Credits */}
              <div className="credits">
                <div className="credit"><span className="role">Director</span><span className="name">{item.director}</span></div>
                <div className="credit"><span className="role">Writers</span><span className="name">{item.writers?.join(', ') || '—'}</span></div>
                <div className="credit"><span className="role">Composer</span><span className="name">{item.composer || '—'}</span></div>
              </div>
            </div>
          </div>

          {/* Cast rail */}
          <div className="section-head">
            <h2 className="section-title">Cast</h2>
            <span className="shelf-action">See full credits →</span>
          </div>
        </div>
        <div className="cast-rail" style={{ paddingLeft: 'max(56px, calc((100vw - 1600px)/2 + 56px))', paddingRight: 'max(56px, calc((100vw - 1600px)/2 + 56px))', margin: 0 }}>
          {item.cast?.map((c, i) => <CastCard key={i} {...c} />)}
        </div>

        {/* Collection */}
        {collection &&
        <div className="page-wide">
            <div className="collection" style={{ marginTop: 24 }}>
              <div className="collection-stack">
                {collection.items.map((id, i) => {
                const m = lib.byId[id];
                if (!m) return null;
                return (
                  <div key={id} className="mini" onClick={() => navigate({ page: 'detail', id })} style={{ cursor: 'pointer' }}>
                      <PosterArt item={m} size="tiny" />
                    </div>);

              })}
              </div>
              <div className="collection-body">
                <div className="collection-eyebrow">Part of a collection</div>
                <div className="collection-title">{collection.name}</div>
                <div className="collection-sub">{collection.sub}</div>
              </div>
              <div style={{ display: 'flex', alignItems: 'center' }}>
                <button className="btn secondary">View collection <Icon.Chevron /></button>
              </div>
            </div>
          </div>
        }

        {/* Similar */}
        {similarItems.length > 0 &&
        <Shelf title="More like this"
        subtitle="Picked from your library"
        items={similarItems}
        hover={hover} watchlist={watchlist} watched={watched}
        toggleWatchlist={toggleWatchlist}
        onOpen={(it) => navigate({ page: 'detail', id: it.id })} />
        }

        <Footer />
      </div>
    </>);

}

window.MovieDetail = MovieDetail;
