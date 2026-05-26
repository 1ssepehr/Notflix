// TV show detail — same metadata block + season tabs + episode grid/list.

function TVDetail({ item, navigate, watchlist, watched, toggleWatchlist, toggleWatched, hover, openExternal }) {
  const lib = window.LIBRARY;
  const inWatchlist = watchlist.has(item.id);
  const isWatched = watched.has(item.id);
  const [activeSeasonNum, setActiveSeasonNum] = React.useState(item.seasons?.[item.seasons.length - 1]?.number || 1);
  const activeSeason = item.seasons?.find(s => s.number === activeSeasonNum) || item.seasons?.[0];
  const lastEp = activeSeason?.episodes?.[activeSeason.episodes.length - 1];
  const hasSubs = activeSeason?.episodes?.some(e => e.subs);
  const similarItems = (item.similar || []).map(id => lib.byId[id]).filter(Boolean);
  const totalEpisodes = item.seasons?.reduce((n,s) => n + (s.episodes?.length || s.episodeCount || 0), 0);

  return (
    <>
      <section className="detail-hero">
        <BackdropArt item={item}/>
      </section>

      <div className="detail-body">
        <div className="page-wide">
          <div className="detail-grid">
            <div>
              <div className="detail-poster">
                <PosterArt item={item}/>
              </div>
              <div style={{display:'flex', flexDirection:'column', gap:10, marginTop:18}}>
                <div className="mono" style={{fontSize:10.5, letterSpacing:'0.14em', color:'var(--fg-3)', textTransform:'uppercase', marginBottom: 4}}>
                  Series details
                </div>
                <div style={{display:'flex', justifyContent:'space-between', fontSize: 12.5}}>
                  <span className="muted">Seasons</span>
                  <span className="mono">{item.seasons?.length || '—'}</span>
                </div>
                <div style={{display:'flex', justifyContent:'space-between', fontSize: 12.5}}>
                  <span className="muted">Episodes</span>
                  <span className="mono">{totalEpisodes || '—'}</span>
                </div>
                <div style={{display:'flex', justifyContent:'space-between', fontSize: 12.5}}>
                  <span className="muted">Status</span>
                  <span className="mono" style={{color:'var(--jade)'}}>● Ongoing</span>
                </div>
                <div style={{display:'flex', justifyContent:'space-between', fontSize: 12.5}}>
                  <span className="muted">Network</span>
                  <span className="mono">{item.studio || 'Apple TV+'}</span>
                </div>
                <div style={{display:'flex', justifyContent:'space-between', fontSize: 12.5}}>
                  <span className="muted">Added</span>
                  <span className="mono">{item.dateAdded || '—'}</span>
                </div>
              </div>
            </div>

            <div className="detail-main">
              <div className="eyebrow">
                <span onClick={() => navigate({page:'home'})} style={{cursor:'pointer'}}>Home</span>
                <span style={{margin:'0 8px', color:'var(--fg-4)'}}>›</span>
                <span onClick={() => navigate({page:'shows'})} style={{cursor:'pointer'}}>Series</span>
                <span style={{margin:'0 8px', color:'var(--fg-4)'}}>›</span>
                <span style={{color:'var(--fg-1)'}}>{item.title}</span>
              </div>
              <h1 className="detail-title">{item.title}</h1>
              <div className="detail-meta-row">
                <span>{item.yearRange || item.year}</span>
                <span className="rating-cert">{item.cert}</span>
                <span>{item.seasons?.length} Seasons · {totalEpisodes} Episodes</span>
                <span className="sep">·</span>
                <span>Created by {item.creator}</span>
              </div>

              {item.tagline && (
                <div style={{fontFamily:'var(--serif)', fontStyle:'italic', fontSize: 20, color:'var(--fg-2)', marginBottom: 18, maxWidth: '50ch'}}>
                  "{item.tagline}"
                </div>
              )}

              <p className="synopsis">{item.synopsis}</p>

              <div className="detail-genres">
                {item.genres.map(g => <span key={g} className="chip ghost">{g}</span>)}
              </div>

              <div className="detail-action-row">
                <button className="btn" onClick={() => openExternal(item, 'play', lastEp)}>
                  <Icon.Play/> Resume · S{activeSeasonNum} · E{lastEp?.num || 1}
                </button>
                <div className="qbox">
                  <div className="qbox-cell on">{lastEp?.quality || '1080p'}</div>
                  {lastEp?.hdr && <div className="qbox-cell on" style={{color: 'oklch(0.85 0.10 80)'}}>{lastEp.hdr}</div>}
                  <div className={'qbox-cell ' + (hasSubs ? 'on' : 'dim')}>
                    {hasSubs ? <Icon.Subs/> : <Icon.SubsOff/>}
                    {hasSubs ? 'Subs available' : 'No subs'}
                  </div>
                </div>
                <button className={'btn ' + (inWatchlist ? 'secondary' : 'ghost')} onClick={() => toggleWatchlist(item.id)}>
                  {inWatchlist ? <><Icon.BookmarkFill/> On watchlist</> : <><Icon.Bookmark/> Add to watchlist</>}
                </button>
                <button className={'btn ' + (isWatched ? 'secondary' : 'ghost')} onClick={() => toggleWatched(item.id)}
                        style={isWatched ? {color: 'var(--jade)'} : null}>
                  {isWatched ? <><Icon.EyeCheck/> Watched</> : <><Icon.Eye/> Mark watched</>}
                </button>
                <button className="btn ghost" onClick={() => openExternal(item, 'trailer')}>
                  <Icon.PlayOutline/> Trailer
                </button>
              </div>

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

              <div className="credits">
                <div className="credit"><span className="role">Creator</span><span className="name">{item.creator}</span></div>
                <div className="credit"><span className="role">Writers</span><span className="name">{item.writers?.join(', ') || '—'}</span></div>
                <div className="credit"><span className="role">Composer</span><span className="name">{item.composer || '—'}</span></div>
              </div>
            </div>
          </div>

          {/* Cast */}
          <div className="section-head">
            <h2 className="section-title">Cast</h2>
            <span className="shelf-action">See full credits →</span>
          </div>
        </div>
        <div className="cast-rail" style={{paddingLeft: 'max(56px, calc((100vw - 1600px)/2 + 56px))', paddingRight: 'max(56px, calc((100vw - 1600px)/2 + 56px))', margin:0}}>
          {item.cast?.map((c,i) => <CastCard key={i} {...c}/>)}
        </div>

        {/* Episodes */}
        <div className="page-wide">
          <div className="section-head" style={{alignItems:'baseline'}}>
            <h2 className="section-title">Episodes</h2>
            <span className="mono muted" style={{fontSize: 11, letterSpacing:'0.06em'}}>
              {activeSeason?.episodes?.length || 0} of {activeSeason?.episodeCount || 0} downloaded
            </span>
          </div>

          <div className="season-tabs">
            {item.seasons?.map(s => (
              <div key={s.number}
                   className={'season-tab' + (s.number === activeSeasonNum ? ' active' : '')}
                   onClick={() => setActiveSeasonNum(s.number)}>
                <span>Season {s.number}</span>
                <span className="num">{s.year} · {s.episodeCount || s.episodes?.length} ep</span>
              </div>
            ))}
          </div>

          <div className="episodes">
            {activeSeason?.episodes?.map(ep => (
              <div key={ep.num} className="episode" onClick={() => openExternal(item, 'play', ep)}>
                <div className="episode-thumb">
                  <BackdropArt item={item}/>
                  <span className="episode-num">{String(ep.num).padStart(2,'0')}</span>
                  <div className="play-overlay">
                    <div className="play-icon"><Icon.Play/></div>
                  </div>
                </div>
                <div className="episode-body">
                  <div className="episode-title-row">
                    <span className="episode-title">{ep.title}</span>
                  </div>
                  <div className="episode-meta">
                    <span>{ep.airDate}</span>
                    <span>·</span>
                    <span>{ep.runtime} min</span>
                  </div>
                  <p className="episode-desc">{ep.desc}</p>
                </div>
                <div className="episode-tech">
                  <div className="qbox">
                    <div className="qbox-cell on">{ep.quality}</div>
                    {ep.hdr && <div className="qbox-cell on" style={{color: 'oklch(0.85 0.10 80)'}}>{ep.hdr}</div>}
                    <div className={'qbox-cell ' + (ep.subs ? 'on' : 'dim')}>
                      {ep.subs ? <Icon.Subs/> : <Icon.SubsOff/>}
                    </div>
                  </div>
                  <button className="iconbtn" aria-label="Episode menu" onClick={(e) => e.stopPropagation()}>
                    <Icon.More/>
                  </button>
                </div>
              </div>
            ))}
          </div>
        </div>

        {/* Similar */}
        {similarItems.length > 0 && (
          <Shelf title="More like this"
                 subtitle="Picked from your library"
                 items={similarItems}
                 hover={hover} watchlist={watchlist} watched={watched}
                 toggleWatchlist={toggleWatchlist}
                 onOpen={(it) => navigate({page:'detail', id: it.id})}/>
        )}

        <Footer/>
      </div>
    </>
  );
}

window.TVDetail = TVDetail;
