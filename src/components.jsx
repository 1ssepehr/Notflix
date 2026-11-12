import React from 'react';

/* ─── Icons ─────────────────────────────────────────────────────────────── */
export const Icon = {
  Gear: (p) => <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" {...p}><path d="M4 7h10M18 7h2M4 17h2M10 17h10" /><circle cx="16" cy="7" r="2" /><circle cx="8" cy="17" r="2" /></svg>,
  Search: (p) => <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" {...p}><circle cx="11" cy="11" r="7" /><path d="m20 20-3.5-3.5" /></svg>,
  Play: (p) => <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor" {...p}><path d="M6 4.5v15l13-7.5z" /></svg>,
  PlayOutline: (p) => <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" {...p}><path d="M7 5v14l11-7z" fill="currentColor" stroke="none" /></svg>,
  Plus: (p) => <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" {...p}><path d="M12 5v14M5 12h14" /></svg>,
  Check: (p) => <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.4" strokeLinecap="round" strokeLinejoin="round" {...p}><polyline points="4 12 10 18 20 6" /></svg>,
  Star: (p) => <svg width="12" height="12" viewBox="0 0 24 24" fill="currentColor" {...p}><path d="M12 2l2.9 6.9L22 10l-5.5 4.8L18.2 22 12 18l-6.2 4 1.7-7.2L2 10l7.1-1.1z" /></svg>,
  External: (p) => <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" {...p}><path d="M14 4h6v6" /><path d="M20 4 10 14" /><path d="M19 13v6a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1h6" /></svg>,
  Subs: (p) => <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" {...p}><rect x="3" y="5" width="18" height="14" rx="2" /><path d="M6 14h4M12 14h6M6 11h2M10 11h8" /></svg>,
  SubsOff: (p) => <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" {...p}><rect x="3" y="5" width="18" height="14" rx="2" /><path d="M6 14h4M12 14h6M6 11h2M10 11h8" /><path d="m3 5 18 14" strokeWidth="1.8" /></svg>,
  Bookmark: (p) => <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" {...p}><path d="M6 3h12v18l-6-4-6 4z" /></svg>,
  BookmarkFill: (p) => <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor" {...p}><path d="M6 3h12v18l-6-4-6 4z" /></svg>,
  Chevron: (p) => <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" {...p}><polyline points="9 18 15 12 9 6" /></svg>,
  Down: (p) => <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" {...p}><polyline points="6 9 12 15 18 9" /></svg>,
  Share: (p) => <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" {...p}><circle cx="18" cy="5" r="3" /><circle cx="6" cy="12" r="3" /><circle cx="18" cy="19" r="3" /><path d="m8.6 13.5 6.8 4M15.4 6.5l-6.8 4" /></svg>,
  More: (p) => <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" {...p}><circle cx="5" cy="12" r="1.6" /><circle cx="12" cy="12" r="1.6" /><circle cx="19" cy="12" r="1.6" /></svg>,
  Filter: (p) => <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" {...p}><path d="M3 5h18l-7 8v6l-4 2v-8z" /></svg>,
  Eye: (p) => <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" {...p}><path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="2.6" fill="currentColor" stroke="none"/></svg>,
  EyeCheck: (p) => <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round" strokeLinejoin="round" {...p}><circle cx="12" cy="12" r="9" fill="currentColor" stroke="none"/><polyline points="7.5 12.5 10.8 15.8 16.5 9.5" stroke="var(--bg)"/></svg>,
};

export const RatingIcon = {
  IMDb: (p) => <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor" {...p}><path d="M12 2.5l2.6 7.4 7.4.3-6 4.6 2.2 7.2L12 17.6 5.8 22l2.2-7.2-6-4.6 7.4-.3z"/></svg>,
  RT: (p) => <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor" {...p}><circle cx="12" cy="13" r="8.4"/><path d="M11.5 4.4c-.6-1.2-2-2-3.4-1.7.4 1.3 1.3 2.4 2.6 2.8.5.1 1 0 1.4-.3" fill="oklch(0.55 0.14 140)" stroke="none"/></svg>,
  TMDB: (p) => <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor" {...p}><rect x="2.5" y="5.5" width="19" height="3.2" rx="1"/><rect x="2.5" y="10.4" width="15" height="3.2" rx="1" opacity="0.68"/><rect x="2.5" y="15.3" width="10" height="3.2" rx="1" opacity="0.42"/></svg>,
};

/* ─── Poster art — real image when available, gradient placeholder fallback ─ */
export function PosterArt({ item, size = 'card' }) {
  const [imgError, setImgError] = React.useState(false);
  const [a, b] = item.palette || ['#1a1814', '#3a3024'];
  const isSmall = size === 'tiny';

  if (item.poster && !imgError) {
    return (
      <img
        className="poster-art"
        src={item.poster}
        alt={item.title}
        loading="lazy"
        onError={() => setImgError(true)}
        style={{ width: '100%', height: '100%', objectFit: 'cover', display: 'block' }}
      />
    );
  }

  return (
    <div className="poster-art" style={{
      background: `radial-gradient(120% 100% at 20% 10%, ${b} 0%, ${a} 70%, #0a0806 110%)`
    }}>
      <svg style={{ position: 'absolute', inset: '0 auto 0 0', width: 8, height: '100%', opacity: 0.35 }}
           viewBox="0 0 8 200" preserveAspectRatio="none" aria-hidden>
        {Array.from({ length: 12 }).map((_, i) =>
          <rect key={i} x="2" y={4 + i * 16.5} width="4" height="8" rx="1" fill="rgba(0,0,0,0.55)" />
        )}
      </svg>
      <div className="poster-art-label">{item.type === 'show' ? 'Series' : 'Film'} · {String(item.id).slice(0, 3).toUpperCase()}</div>
      <div>
        <div className="poster-art-title" style={isSmall ? { fontSize: 18 } : null}>{item.title}</div>
        <div className="poster-art-year">{item.yearRange || item.year}</div>
      </div>
    </div>
  );
}

/* ─── Backdrop art — real image when available, gradient fallback ─────────── */
export function BackdropArt({ item }) {
  const [imgError, setImgError] = React.useState(false);
  const [a, b] = item.palette || ['#1a1814', '#3a3024'];
  const hasImage = item.backdrop && !imgError;

  return (
    <div className="hero-bg" style={
      !hasImage ? { background: `radial-gradient(80% 120% at 80% 30%, ${b} 0%, ${a} 55%, #0a0806 100%)` } : {}
    }>
      {hasImage && (
        <img
          src={item.backdrop}
          alt=""
          loading="lazy"
          onError={() => setImgError(true)}
          style={{ width: '100%', height: '100%', objectFit: 'cover', display: 'block' }}
        />
      )}
    </div>
  );
}

/* ─── Poster card ──────────────────────────────────────────────────────────── */
export function PosterCard({ item, hover, watchlist, watched, toggleWatchlist, onOpen, showMeta = true, showBadges = true }) {
  if (!item) return null;
  const inWatchlist = watchlist.has(item.id);
  const isWatched = watched && watched.has(item.id);
  const topQuality = item.versions?.[0]?.quality ?? null;  // null = no badge, not a fake fallback
  const hasHDR = !!item.versions?.[0]?.hdr;
  return (
    <div className={'poster-card' + (isWatched ? ' is-watched' : '')} data-hover={hover}>
      <div className="poster" onClick={() => onOpen?.(item)}>
        <PosterArt item={item} />
        {showBadges && (hasHDR || topQuality) &&
          <div className="poster-badges">
            {hasHDR && <span className="q-badge hdr">HDR</span>}
            {topQuality && <span className="q-badge">{topQuality}</span>}
          </div>
        }
        <button
          className={'watchlist-corner' + (inWatchlist ? ' on' : '')}
          onClick={(e) => { e.stopPropagation(); toggleWatchlist(item.id); }}
          aria-label={inWatchlist ? 'Remove from watchlist' : 'Add to watchlist'}>
          {inWatchlist ? <Icon.Check /> : <Icon.Plus />}
        </button>
        {isWatched && (
          <span className="poster-watched-badge">
            <Icon.EyeCheck /> Watched
          </span>
        )}
        {hover === 'reveal' &&
          <div className="poster-overlay">
            <div style={{ display: 'flex', flexDirection: 'column', gap: 3 }}>
              <span style={{ fontSize: 12, color: '#fff', fontWeight: 500, textShadow: '0 1px 6px rgba(0,0,0,0.9)' }}>{item.title}</span>
              <span className="mono" style={{ fontSize: 10, color: 'rgba(255,255,255,0.65)', letterSpacing: '0.05em' }}>
                {item.yearRange || item.year} · {item.genres?.[0] || '—'}
              </span>
              {(item.ratings?.imdb || item.ratings?.rt) && (
                <div style={{ display: 'flex', gap: 10, marginTop: 1 }}>
                  {item.ratings?.imdb && (
                    <span className="mono" style={{ fontSize: 10, color: 'rgba(255,220,80,0.9)' }}>
                      ★ {item.ratings.imdb}
                    </span>
                  )}
                  {item.ratings?.rt && (
                    <span className="mono" style={{ fontSize: 10, color: item.ratings.rt >= 75 ? 'rgba(110,210,130,0.9)' : 'rgba(230,120,80,0.9)' }}>
                      {item.ratings.rt >= 75 ? '🍅' : '🥀'} {item.ratings.rt}%
                    </span>
                  )}
                </div>
              )}
            </div>
            <div className="play" aria-hidden><Icon.Play /></div>
          </div>
        }
      </div>
      {showMeta &&
        <div className="poster-card-meta">
          <div className="poster-card-title">{item.title}</div>
          <div className="poster-card-sub">{item.yearRange || item.year} · {item.type === 'show' ? `${item.seasons?.length || 'TV'} ${item.seasons?.length === 1 ? 'Season' : 'Seasons'}` : `${item.runtime || '—'}m`}</div>
        </div>
      }
    </div>
  );
}

export function SkeletonCard() {
  return (
    <div>
      <div className="skeleton" />
      <div className="skeleton" style={{ aspectRatio: 'auto', height: 12, marginTop: 10, width: '70%' }} />
      <div className="skeleton" style={{ aspectRatio: 'auto', height: 9, marginTop: 6, width: '40%' }} />
    </div>
  );
}

/* ─── Shelf ─────────────────────────────────────────────────────────────── */
export function Shelf({ title, subtitle, items, hover, watchlist, watched, toggleWatchlist, onOpen, onAction }) {
  const railRef = React.useRef(null);
  const drag = React.useRef({ active: false, startX: 0, scrollLeft: 0, moved: false });

  const scroll = (dir) => railRef.current?.scrollBy({ left: dir * 600, behavior: 'smooth' });

  const onMouseDown = (e) => {
    if (e.button !== 0) return;
    const rail = railRef.current;
    drag.current = { active: true, startX: e.clientX, scrollLeft: rail.scrollLeft, moved: false };
    rail.style.cursor = 'grabbing';
    rail.style.userSelect = 'none';

    const onMove = (ev) => {
      const delta = ev.clientX - drag.current.startX;
      if (Math.abs(delta) > 5) drag.current.moved = true;
      rail.scrollLeft = drag.current.scrollLeft - delta;
    };
    const onUp = () => {
      drag.current.active = false;
      rail.style.cursor = '';
      rail.style.userSelect = '';
      document.removeEventListener('mousemove', onMove);
      document.removeEventListener('mouseup', onUp);
    };
    document.addEventListener('mousemove', onMove);
    document.addEventListener('mouseup', onUp);
  };

  const onClickCapture = (e) => {
    if (drag.current.moved) {
      e.stopPropagation();
      drag.current.moved = false;
    }
  };

  return (
    <section className="shelf">
      <div className="page-wide">
        <div className="shelf-head">
          <div style={{ display: 'flex', alignItems: 'baseline', gap: 14 }}>
            <h2 className={'shelf-title' + (onAction ? ' shelf-title-link' : '')} onClick={onAction}>
              {title}
            </h2>
            {subtitle && <span className="shelf-sub">{subtitle}</span>}
          </div>
          <div className="shelf-actions">
            <button className="iconbtn" onClick={() => scroll(-1)} aria-label="Scroll left"><Icon.Chevron style={{ transform: 'rotate(180deg)' }} /></button>
            <button className="iconbtn" onClick={() => scroll(1)} aria-label="Scroll right"><Icon.Chevron /></button>
          </div>
        </div>
      </div>
      <div ref={railRef} className="shelf-rail"
           style={{ paddingLeft: 'max(56px, calc((100vw - 1600px)/2 + 56px))', paddingRight: 'max(56px, calc((100vw - 1600px)/2 + 56px))', marginLeft: 0, marginRight: 0, cursor: 'grab' }}
           onMouseDown={onMouseDown}
           onDragStart={e => e.preventDefault()}
           onClickCapture={onClickCapture}>
        {items.map((it) =>
          <PosterCard key={it.id} item={it}
            hover={hover} watchlist={watchlist} watched={watched}
            toggleWatchlist={toggleWatchlist} onOpen={onOpen} />
        )}
      </div>
    </section>
  );
}

/* ─── Nav ───────────────────────────────────────────────────────────────── */
export function Nav({ route, navigate, goBack, canGoBack, query, setQuery, search, watchlistCount, onSearchBlur, scanStatus, onScan }) {
  const inputRef = React.useRef(null);
  React.useEffect(() => {
    const h = (e) => {
      if ((e.metaKey || e.ctrlKey) && e.key === 'k') {
        e.preventDefault();
        inputRef.current?.focus();
      }
    };
    window.addEventListener('keydown', h);
    return () => window.removeEventListener('keydown', h);
  }, []);
  return (
    <header className="nav" data-tauri-drag-region>
      <div className="nav-inner" data-tauri-drag-region>
        <div className="nav-brand-group">
          {canGoBack && (
            <button className="iconbtn nav-back" onClick={goBack} aria-label="Go back" title="Go back">
              <Icon.Chevron style={{ transform: 'rotate(180deg)' }} />
            </button>
          )}
          <div className="brand" onClick={() => navigate({ page: 'home' })}>
            <span className="dot" />
            <span>Notflix</span>
          </div>
        </div>
        <nav className="nav-links">
          <span className={'nav-link' + (route.page === 'home' ? ' active' : '')} onClick={() => navigate({ page: 'home' })}>Home</span>
          <span className={'nav-link' + (route.page === 'movies' ? ' active' : '')} onClick={() => navigate({ page: 'movies' })}>Movies</span>
          <span className={'nav-link' + (route.page === 'shows' ? ' active' : '')} onClick={() => navigate({ page: 'shows' })}>Shows</span>
          <span className={'nav-link' + (route.page === 'watchlist' ? ' active' : '')} onClick={() => navigate({ page: 'watchlist' })}>
            <span>Watchlist</span>
            {watchlistCount > 0 && <span className="count-pip">{watchlistCount}</span>}
          </span>
        </nav>
        <div className="nav-right">
          <label className="search-bar" onClick={() => inputRef.current?.focus()}>
            <Icon.Search style={{ color: 'var(--fg-2)' }} />
            <input ref={inputRef}
              placeholder="Search your library and the web…"
              value={query}
              onChange={(e) => { setQuery(e.target.value); if (e.target.value && route.page !== 'search') navigate({ page: 'search' }); }}
              onFocus={() => { if (query) navigate({ page: 'search' }); }}
              onBlur={() => onSearchBlur?.()}
              onKeyDown={(e) => { if (e.key === 'Enter') search(); if (e.key === 'Escape') { setQuery(''); e.target.blur(); } }} />
            <kbd className="kbd">⌘K</kbd>
          </label>
          <button
            className="iconbtn"
            aria-label={scanStatus?.running ? 'Scan in progress…' : 'Scan library'}
            title={scanStatus?.running
              ? (scanStatus.total > 0 ? `Scanning… ${scanStatus.processed}/${scanStatus.total} files` : 'Scanning… starting')
              : 'Scan library for new media'}
            onClick={onScan}
            disabled={scanStatus?.running}
            style={{ display: 'flex', alignItems: 'center', gap: 5 }}>
            <span style={{
              display: 'inline-block', width: 8, height: 8, borderRadius: 4, flexShrink: 0,
              background: scanStatus?.running ? 'var(--amber, #e8c66b)' : 'var(--jade)',
              animation: scanStatus?.running ? 'pulse 1.4s ease-in-out infinite' : 'none',
            }} />
            {scanStatus?.running && scanStatus.total > 0 && (
              <span className="mono" style={{ fontSize: 10, letterSpacing: '0.04em', color: 'var(--fg-3)' }}>
                {scanStatus.processed}/{scanStatus.total}
              </span>
            )}
          </button>
          <button className={'iconbtn' + (route.page === 'settings' ? ' active' : '')}
            aria-label="Settings" title="Settings"
            onClick={() => navigate({ page: 'settings' })}>
            <Icon.Gear />
          </button>
        </div>
      </div>
    </header>
  );
}

/* ─── Chips + FilterBar ─────────────────────────────────────────────────── */
export function ChipGroup({ options, value, onChange, multi = true }) {
  const set = new Set(Array.isArray(value) ? value : value ? [value] : []);
  const toggle = (v) => {
    if (multi) {
      const next = new Set(set);
      next.has(v) ? next.delete(v) : next.add(v);
      onChange([...next]);
    } else {
      onChange(value === v ? null : v);
    }
  };
  return (
    <>
      {options.map((o) =>
        <span key={o} className={'chip' + (set.has(o) ? ' active' : '')} onClick={() => toggle(o)}>{o}</span>
      )}
    </>
  );
}

export function FilterBar({ filters, setFilters, allGenres }) {
  const sortOpts = [
    ['title', 'Title (A–Z)'], ['year-desc', 'Year (newest)'], ['year-asc', 'Year (oldest)'],
    ['rating', 'Rating'], ['added', 'Date added'],
  ];
  const ratings = ['9+', '8+', '7+', '6+'];
  return (
    <div className="filterbar">
      <div className="filterbar-section">
        <span className="filterbar-label">Genre</span>
        <ChipGroup options={allGenres} value={filters.genres}
          onChange={(v) => setFilters({ ...filters, genres: v })} />
      </div>
      <div className="filterbar-divider" />
      <div className="filterbar-section">
        <span className="filterbar-label">Rating</span>
        <ChipGroup options={ratings} value={filters.rating}
          onChange={(v) => setFilters({ ...filters, rating: v })} multi={false} />
      </div>
      <div className="filterbar-sort">
        <span className="filterbar-label">Sort</span>
        <select className="sort-select" value={filters.sort}
          onChange={(e) => setFilters({ ...filters, sort: e.target.value })}>
          {sortOpts.map(([v, l]) => <option key={v} value={v}>{l}</option>)}
        </select>
      </div>
    </div>
  );
}

/* ─── Toast ─────────────────────────────────────────────────────────────── */
export function Toast({ message, onDismiss }) {
  React.useEffect(() => {
    const id = setTimeout(() => onDismiss?.(), 2600);
    return () => clearTimeout(id);
  }, [message]);
  if (!message) return null;
  return (
    <div className="toast">
      <Icon.External style={{ color: 'var(--accent)' }} />
      <span>{message}</span>
    </div>
  );
}

/* ─── Cast card ─────────────────────────────────────────────────────────── */
export function CastCard({ actor, character, photo }) {
  const initials = actor.split(' ').map((s) => s[0]).slice(0, 2).join('');
  const hue = (actor.charCodeAt(0) * 47 + actor.length * 13) % 360;
  return (
    <div className="cast-card">
      <div className="cast-head" style={{
        background: `radial-gradient(120% 100% at 30% 25%, oklch(0.35 0.04 ${hue}) 0%, oklch(0.18 0.02 ${hue}) 80%)`
      }}>
        <span className="initials">{initials}</span>
        {photo && <img src={photo} alt={actor} className="cast-photo" onError={e => e.currentTarget.remove()} />}
      </div>
      <div className="cast-name">{actor}</div>
      <div className="cast-char">{character}</div>
    </div>
  );
}
