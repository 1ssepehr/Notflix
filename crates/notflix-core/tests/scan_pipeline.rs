//! End-to-end scan tests with an in-memory metadata service and real files on
//! disk. They exercise the whole pipeline without touching the network.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use notflix_core::metadata::{
    CastEntry, CollectionRef, EpisodeDetails, ExternalRatings, MetadataProvider, Providers,
    RatingsProvider, SeasonStub, TitleDetails,
};
use notflix_core::model::{MediaKind, PlayRequest, ScanStatus, WebResult};
use notflix_core::{Core, CoreConfig, Error, Result, Settings};

#[derive(Default)]
struct FakeTmdb {
    finds: AtomicUsize,
    downloads: Mutex<Vec<String>>,
}

fn id_for(kind: MediaKind, title: &str) -> Option<i64> {
    match (kind, title) {
        // The same id on purpose: TMDB ids only mean something within a kind.
        (MediaKind::Movie, "The Dark Knight") => Some(155),
        (MediaKind::Show, "Chernobyl") => Some(155),
        (MediaKind::Movie, "Batman Begins") => Some(272),
        (MediaKind::Show, "Dota Dragon's Blood") => Some(99),
        _ => None,
    }
}

#[async_trait]
impl MetadataProvider for FakeTmdb {
    async fn find(&self, kind: MediaKind, title: &str, _year: Option<i32>) -> Result<Option<i64>> {
        self.finds.fetch_add(1, Ordering::SeqCst);
        Ok(id_for(kind, title))
    }

    async fn details(&self, kind: MediaKind, tmdb_id: i64) -> Result<Option<TitleDetails>> {
        let title = match (kind, tmdb_id) {
            (MediaKind::Movie, 155) => "The Dark Knight",
            (MediaKind::Movie, _) => "Batman Begins",
            (MediaKind::Show, 155) => "Chernobyl",
            (MediaKind::Show, _) => "Dota: Dragon's Blood",
        };
        Ok(Some(TitleDetails {
            kind,
            tmdb_id,
            imdb_id: Some(format!("tt{tmdb_id}")),
            title: title.to_string(),
            year: Some(2008),
            year_end: None,
            cert: Some("R".into()),
            runtime: Some(100),
            tagline: None,
            synopsis: Some("A synopsis about Gotham.".into()),
            genres: vec!["Drama".into()],
            tmdb_rating: Some(8.5),
            director: Some("Christopher Nolan".into()),
            creator: None,
            writers: vec![],
            composer: None,
            studio: None,
            cast: vec![CastEntry {
                actor: "Christian Bale".into(),
                character: "Bruce".into(),
                person_id: 3894,
                profile_path: Some("/bale.jpg".into()),
            }],
            collection: (kind == MediaKind::Movie).then(|| CollectionRef {
                tmdb_id: 263,
                name: "The Dark Knight Collection".into(),
                overview: None,
            }),
            similar_tmdb_ids: vec![155, 272],
            trailer_url: None,
            poster_path: Some("/poster.jpg".into()),
            backdrop_path: Some("/backdrop.jpg".into()),
            seasons: if kind == MediaKind::Show {
                vec![SeasonStub { tmdb_id: Some(1), number: 1, year: Some(2019), episode_count: 5, overview: None }]
            } else {
                vec![]
            },
        }))
    }

    async fn season_episodes(&self, _show: i64, _season: i32) -> Result<Option<Vec<EpisodeDetails>>> {
        Ok(Some(
            (1..=5)
                .map(|number| EpisodeDetails {
                    tmdb_id: Some(number as i64),
                    number,
                    title: Some(format!("Episode {number}")),
                    synopsis: None,
                    runtime: Some(60),
                    air_date: Some("May 6, 2019".into()),
                })
                .collect(),
        ))
    }

    async fn search(&self, _query: &str) -> Result<Vec<WebResult>> {
        let hit = |id: &str, kind| WebResult {
            id: id.to_string(),
            kind,
            title: "Hit".into(),
            year: None,
            ratings: Default::default(),
            palette: vec![],
        };
        Ok(vec![hit("w-movie-155", MediaKind::Movie), hit("w-movie-1", MediaKind::Movie)])
    }

    async fn download_image(&self, remote_path: &str, _size: &str, dest: &Path) -> Result<()> {
        self.downloads.lock().unwrap().push(remote_path.to_string());
        std::fs::create_dir_all(dest.parent().unwrap())?;
        std::fs::write(dest, b"jpg")?;
        Ok(())
    }
}

struct FakeOmdb;

#[async_trait]
impl RatingsProvider for FakeOmdb {
    async fn ratings(&self, _imdb_id: &str) -> Result<Option<ExternalRatings>> {
        Ok(Some(ExternalRatings { imdb: Some(9.0), rt: Some(94) }))
    }
}

struct Fixture {
    core: Arc<Core>,
    tmdb: Arc<FakeTmdb>,
    movies: std::path::PathBuf,
    shows: std::path::PathBuf,
    _dir: tempfile::TempDir,
}

fn touch(path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, b"video").unwrap();
}

async fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let movies = dir.path().join("Movies");
    let shows = dir.path().join("TV Shows");
    touch(&movies.join("The_Dark_Knight_2008_1080p_BluRay.mkv"));
    touch(&movies.join("Watchlist/The.Dark.Knight.2008.720p.mkv"));
    touch(&movies.join("Batman_Begins_2005_4K_REMASTERED_10bit_1080p.mkv"));
    touch(&movies.join("._The_Dark_Knight_2008_1080p_BluRay.mkv"));
    touch(&movies.join("Unknown_Film_1999_720p.mkv"));
    touch(&shows.join("Chernobyl (2019)/Chernobyl_S01E01_1080p.mkv"));
    touch(&shows.join("Chernobyl (2019)/Chernobyl_S01E02_1080p.mkv"));
    touch(&shows.join("Dota Dragon's Blood (2021-2022)/S1/Dota_Dragons_Blood_S01E01_1080p.mkv"));

    let tmdb = Arc::new(FakeTmdb::default());
    let providers = Providers { metadata: tmdb.clone(), ratings: Some(Arc::new(FakeOmdb)) };
    let core = Core::open_with_providers(
        CoreConfig { data_dir: dir.path().join("data"), image_base_url: "img://x".into() },
        providers,
    )
    .await
    .unwrap();
    core.update_settings(Settings {
        movie_dirs: vec![movies.to_str().unwrap().into()],
        tv_dirs: vec![shows.to_str().unwrap().into()],
        ..Default::default()
    })
    .unwrap();
    Fixture { core, tmdb, movies, shows, _dir: dir }
}

async fn scan(core: &Arc<Core>) -> ScanStatus {
    let mut updates = core.subscribe_scan();
    core.start_scan().unwrap();
    tokio::time::timeout(Duration::from_secs(30), async {
        loop {
            let status = updates.borrow_and_update().clone();
            if !status.running && status.finished_at.is_some() {
                return status;
            }
            updates.changed().await.unwrap();
        }
    })
    .await
    .expect("scan finished")
}

#[tokio::test]
async fn scans_a_library_end_to_end() {
    let f = fixture().await;
    let status = scan(&f.core).await;
    assert!(status.errors.is_empty(), "{:?}", status.errors);
    assert_eq!(status.unmatched, vec!["Unknown_Film_1999_720p.mkv"]);

    let library = f.core.library().await.unwrap();
    let titles: Vec<_> = library.items.iter().map(|i| i.title.as_str()).collect();
    assert_eq!(titles, vec!["Batman Begins", "Chernobyl", "Dota: Dragon's Blood", "The Dark Knight"]);

    let movie = library.items.iter().find(|i| i.id == "the-dark-knight").unwrap();
    assert_eq!(movie.versions.len(), 2, "both files, no ._ junk");
    assert_eq!(movie.versions[0].quality, "1080p", "best quality is listed first");
    assert_eq!(movie.ratings.imdb, Some(9.0));
    assert_eq!(movie.ratings.tmdb, Some(8.5));
    assert_eq!(movie.poster.as_deref(), Some("img://x/movies/155/poster.jpg"));
    assert_eq!(movie.similar, vec!["the-dark-knight", "batman-begins"]);
    assert_eq!(movie.cast[0].photo.as_deref(), Some("img://x/cast/3894/photo.jpg"));

    let collection = &library.collections["263"];
    assert_eq!(collection.items.len(), 2);
    assert!(collection.sub.starts_with("2 films"), "{}", collection.sub);

    // Same TMDB id as the movie above, but a separate title.
    let show = library.items.iter().find(|i| i.id == "chernobyl").unwrap();
    assert_eq!(show.poster.as_deref(), Some("img://x/shows/155/poster.jpg"));
    assert_eq!(show.year_range.as_deref(), Some("2008–"));
    let season = &show.seasons[0];
    assert_eq!(season.episode_count, 5);
    assert_eq!(season.episodes.len(), 2, "only episodes with files are listed");
    assert_eq!(season.episodes[1].title.as_deref(), Some("Episode 2"));

    // The filename lost its apostrophe; the folder name found the show.
    assert!(library.items.iter().any(|i| i.id == "dota-dragons-blood"));

    let downloads = f.tmdb.downloads.lock().unwrap();
    assert_eq!(downloads.iter().filter(|p| *p == "/bale.jpg").count(), 1, "shared cast photo fetched once");
}

#[tokio::test]
async fn rescans_do_no_redundant_work() {
    let f = fixture().await;
    scan(&f.core).await;
    let finds = f.tmdb.finds.load(Ordering::SeqCst);
    let downloads = f.tmdb.downloads.lock().unwrap().len();

    let status = scan(&f.core).await;
    assert!(status.errors.is_empty(), "{:?}", status.errors);
    assert_eq!(f.tmdb.finds.load(Ordering::SeqCst), finds, "unchanged and failed files are skipped");
    assert_eq!(f.tmdb.downloads.lock().unwrap().len(), downloads);
}

#[tokio::test]
async fn deleted_files_are_forgotten_but_an_unplugged_drive_changes_nothing() {
    let f = fixture().await;
    scan(&f.core).await;
    f.core.set_watchlist("batman-begins", true).await.unwrap();

    std::fs::remove_file(f.movies.join("Batman_Begins_2005_4K_REMASTERED_10bit_1080p.mkv")).unwrap();
    std::fs::remove_file(f.movies.join("The_Dark_Knight_2008_1080p_BluRay.mkv")).unwrap();
    std::fs::remove_file(f.shows.join("Chernobyl (2019)/Chernobyl_S01E02_1080p.mkv")).unwrap();
    scan(&f.core).await;

    let library = f.core.library().await.unwrap();
    assert!(library.items.iter().all(|i| i.id != "batman-begins"), "no files left, so hidden");
    let movie = library.items.iter().find(|i| i.id == "the-dark-knight").unwrap();
    assert_eq!(movie.versions.len(), 1);
    assert_eq!(movie.versions[0].quality, "720p", "the remaining file becomes primary");
    let show = library.items.iter().find(|i| i.id == "chernobyl").unwrap();
    assert_eq!(show.seasons[0].episodes.len(), 1);

    // Restoring the file brings the title back with its watchlist state.
    touch(&f.movies.join("Batman_Begins_2005_4K_REMASTERED_10bit_1080p.mkv"));
    scan(&f.core).await;
    let library = f.core.library().await.unwrap();
    assert!(library.items.iter().find(|i| i.id == "batman-begins").unwrap().watchlist);

    // Simulate unplugging the drive: both roots vanish.
    let before = library.items.len();
    std::fs::rename(&f.movies, f.movies.with_extension("gone")).unwrap();
    std::fs::rename(&f.shows, f.shows.with_extension("gone")).unwrap();
    let status = scan(&f.core).await;
    assert_eq!(status.errors.len(), 2, "{:?}", status.errors);
    assert_eq!(f.core.library().await.unwrap().items.len(), before);

    let err = f.core.play("the-dark-knight", PlayRequest::default()).await.unwrap_err();
    assert!(matches!(err, Error::FileUnavailable(_)), "{err}");
    assert_eq!(err.code(), "file_unavailable");
}

#[tokio::test]
async fn search_and_watchlist() {
    let f = fixture().await;
    scan(&f.core).await;

    let found = f.core.search_library("Goth").await.unwrap();
    assert!(!found.is_empty(), "prefix match on the synopsis");
    let found = f.core.search_library("batman").await.unwrap();
    assert_eq!(found[0].id, "batman-begins");
    for odd in ["\"", "-", "*", "AND", "a\"b OR"] {
        f.core.search_library(odd).await.unwrap_or_else(|e| panic!("{odd}: {e}"));
    }
    assert!(f.core.search_library("   ").await.unwrap().is_empty());

    let web = f.core.search_web("anything").await.unwrap();
    assert_eq!(web.len(), 1, "titles in the library are excluded");
    assert_eq!(web[0].id, "w-movie-1");

    f.core.set_watchlist("chernobyl", true).await.unwrap();
    let library = f.core.library().await.unwrap();
    assert!(library.items.iter().find(|i| i.id == "chernobyl").unwrap().watchlist);
    assert_eq!(f.core.set_watchlist("nope", true).await.unwrap_err().code(), "not_found");
}

#[tokio::test]
async fn serialized_item_matches_the_ui_contract() {
    let f = fixture().await;
    scan(&f.core).await;
    let library = f.core.library().await.unwrap();
    let json = serde_json::to_value(&library).unwrap();

    let show = json["items"].as_array().unwrap().iter().find(|i| i["id"] == "chernobyl").unwrap();
    for key in ["type", "yearRange", "dateAdded", "inLibrary", "watchlist", "seasons", "palette"] {
        assert!(show.get(key).is_some(), "missing {key}");
    }
    assert_eq!(show["type"], "show");
    let episode = &show["seasons"][0]["episodes"][0];
    assert_eq!(episode["seasonNum"], 1);
    assert_eq!(episode["airDate"], "May 6, 2019");
    assert_eq!(show["seasons"][0]["episodeCount"], 5);

    let error = serde_json::to_value(Error::NotFound("gone".into())).unwrap();
    assert_eq!(error, serde_json::json!({ "code": "not_found", "message": "gone" }));
}
