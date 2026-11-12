//! `notflix parse <file names on stdin>`, `notflix scan`, `notflix library`,
//! `notflix status`. Uses the same data directory as the app unless
//! NOTFLIX_DATA_DIR is set.

use std::io::BufRead;
use std::path::PathBuf;
use std::sync::Arc;

use notflix_core::parser::parse_filename;
use notflix_core::{Core, CoreConfig};

fn data_dir() -> PathBuf {
    std::env::var_os("NOTFLIX_DATA_DIR").map(PathBuf::from).unwrap_or_else(|| {
        dirs::data_dir().expect("no data directory on this system").join("app.notflix.desktop")
    })
}

async fn open_core() -> notflix_core::Result<Arc<Core>> {
    Core::open(CoreConfig { data_dir: data_dir(), image_base_url: "notflix-image://localhost".into() }).await
}

fn parse_stdin() {
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let name = line.rsplit('/').next().unwrap_or(&line);
        let p = parse_filename(name);
        let position = match (p.season, p.episode) {
            (Some(s), Some(e)) => format!("S{s:02}E{e:02}"),
            _ => "-".to_string(),
        };
        println!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}",
            name,
            p.title,
            p.year.map_or("-".to_string(), |y| y.to_string()),
            position,
            p.quality.as_deref().unwrap_or("-"),
            p.codec.as_deref().unwrap_or("-"),
            p.source.as_deref().unwrap_or("-"),
        );
    }
}

async fn scan() -> notflix_core::Result<()> {
    let core = open_core().await?;
    let mut updates = core.subscribe_scan();
    core.start_scan()?;
    let mut last_phase = None;
    loop {
        let status = updates.borrow_and_update().clone();
        if last_phase != Some(status.phase) {
            eprintln!("phase: {:?} ({} items)", status.phase, status.total);
            last_phase = Some(status.phase);
        }
        if !status.running {
            println!("{}", serde_json::to_string_pretty(&status)?);
            return Ok(());
        }
        if updates.changed().await.is_err() {
            return Ok(());
        }
    }
}

async fn library() -> notflix_core::Result<()> {
    let core = open_core().await?;
    println!("{}", serde_json::to_string(&core.library().await?)?);
    Ok(())
}

#[tokio::main]
async fn main() -> std::process::ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "warn".into()),
        )
        .with_writer(std::io::stderr)
        .init();

    let command = std::env::args().nth(1).unwrap_or_default();
    let result = match command.as_str() {
        "parse" => {
            parse_stdin();
            Ok(())
        }
        "scan" => scan().await,
        "library" => library().await,
        _ => {
            eprintln!("usage: notflix <parse|scan|library>");
            return std::process::ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            std::process::ExitCode::FAILURE
        }
    }
}
