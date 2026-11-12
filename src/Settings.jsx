import React from 'react';
import { getSettings, updateSettings, pickFolder } from './api.js';

function FolderList({ label, folders, onChange }) {
  const add = async () => {
    const folder = await pickFolder();
    if (folder && !folders.includes(folder)) onChange([...folders, folder]);
  };
  return (
    <div className="settings-row">
      <div className="settings-label">{label}</div>
      <div className="settings-folders">
        {folders.map((folder) => (
          <div key={folder} className="settings-folder">
            <span className="mono">{folder}</span>
            <button className="btn ghost" onClick={() => onChange(folders.filter((f) => f !== folder))}>Remove</button>
          </div>
        ))}
        <button className="btn secondary" onClick={add}>Add folder</button>
      </div>
    </div>
  );
}

function TextSetting({ label, hint, value, onChange, type = 'text' }) {
  return (
    <label className="settings-row">
      <div className="settings-label">{label}</div>
      <div>
        <input className="settings-input mono" type={type} spellCheck={false} autoComplete="off"
          value={value} onChange={(e) => onChange(e.target.value)} />
        {hint && <div className="settings-hint">{hint}</div>}
      </div>
    </label>
  );
}

function ScanReport({ status }) {
  const { errors = [], unmatched = [], finishedAt } = status;
  if (!finishedAt) return null;
  return (
    <section className="settings-section">
      <h2>Last scan</h2>
      <p className="settings-hint">
        Finished {new Date(finishedAt).toLocaleString()} · {errors.length} problem{errors.length === 1 ? '' : 's'} · {unmatched.length} unmatched
      </p>
      {errors.length > 0 && <ul className="settings-issues mono">{errors.map((e) => <li key={e}>{e}</li>)}</ul>}
      {unmatched.length > 0 && (
        <>
          <p className="settings-hint">No match on TMDB (retried after 7 days, or when the file changes):</p>
          <ul className="settings-issues mono">{unmatched.map((f) => <li key={f}>{f}</li>)}</ul>
        </>
      )}
    </section>
  );
}

export default function Settings({ scanStatus, startScan }) {
  const [settings, setSettings] = React.useState(null);
  const [message, setMessage] = React.useState(null);

  React.useEffect(() => {
    getSettings().then(setSettings).catch((e) => setMessage(e.message));
  }, []);

  if (!settings) return <div className="page-wide settings-page">{message}</div>;

  // Every edit saves immediately, as macOS settings windows do.
  const change = (key, value) => {
    const next = { ...settings, [key]: value };
    setSettings(next);
    updateSettings(next).then(() => setMessage(null)).catch((e) => setMessage(e.message));
  };

  const scanning = scanStatus?.running;
  return (
    <div className="page-wide settings-page">
      <div className="wl-header"><div>
        <div className="eyebrow" style={{ marginBottom: 10 }}>Preferences</div>
        <h1>Settings</h1>
      </div></div>

      <section className="settings-section">
        <h2>Library</h2>
        <FolderList label="Movie folders" folders={settings.movieDirs} onChange={(v) => change('movieDirs', v)} />
        <FolderList label="TV folders" folders={settings.tvDirs} onChange={(v) => change('tvDirs', v)} />
        <TextSetting label="Automatic scan" hint="Hours between scans. 0 turns this off."
          type="number" value={settings.autoScanIntervalHours}
          onChange={(v) => change('autoScanIntervalHours', Math.max(0, parseInt(v, 10) || 0))} />
        <div className="settings-row">
          <div className="settings-label" />
          <button className="btn" disabled={scanning} onClick={() => startScan()}>
            {scanning ? `Scanning ${scanStatus.phase}…` : 'Scan now'}
          </button>
        </div>
      </section>

      <section className="settings-section">
        <h2>Playback</h2>
        <TextSetting label="Player" hint="An app name such as IINA, or the path to a player."
          value={settings.mediaPlayer} onChange={(v) => change('mediaPlayer', v)} />
      </section>

      <section className="settings-section">
        <h2>Metadata</h2>
        <TextSetting label="TMDB API key" type="password" hint="Required for scanning. Free at themoviedb.org/settings/api."
          value={settings.tmdbApiKey} onChange={(v) => change('tmdbApiKey', v)} />
        <TextSetting label="OMDb API key" type="password" hint="Optional. Adds IMDb and Rotten Tomatoes scores. Free at omdbapi.com."
          value={settings.omdbApiKey} onChange={(v) => change('omdbApiKey', v)} />
      </section>

      {message && <p className="settings-hint" style={{ color: 'var(--ember)' }}>{message}</p>}
      <ScanReport status={scanStatus} />
    </div>
  );
}
