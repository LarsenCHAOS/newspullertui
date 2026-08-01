mod anim;
mod app;
mod fetch;
mod sources;
mod types;
mod ui;

use app::{App, REFRESH_SECS};
use crossterm::cursor::{Hide, Show};
use crossterm::event::{self, Event, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use sources::SOURCES;
use std::io;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;
use types::Msg;

const FRAME: Duration = Duration::from_millis(33);

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().any(|a| a == "--check") {
        return check_mode().await;
    }

    let orig_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = restore_terminal();
        orig_hook(info);
    }));

    enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen, Hide)?;
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;

    let result = run(&mut terminal).await;
    restore_terminal()?;
    result
}

fn restore_terminal() -> io::Result<()> {
    disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen, Show)
}

async fn run(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let client = fetch::build_client();
    let (tx, mut rx) = mpsc::unbounded_channel::<Msg>();
    let mut app = App::new();

    fetch::spawn_fetch_all(&client, &tx);
    app.mark_sync_started();

    loop {
        while let Ok(msg) = rx.try_recv() {
            app.on_msg(msg);
        }

        let refresh_due =
            app.pending == 0 && app.sync_started.elapsed() >= Duration::from_secs(REFRESH_SECS);
        if app.want_refresh || refresh_due {
            app.want_refresh = false;
            fetch::spawn_fetch_all(&client, &tx);
            app.mark_sync_started();
        }

        app.maybe_advance_phase();
        terminal.draw(|f| ui::draw(f, &app))?;

        let frame_start = Instant::now();
        while frame_start.elapsed() < FRAME {
            let timeout = FRAME.saturating_sub(frame_start.elapsed());
            if event::poll(timeout)? {
                match event::read()? {
                    Event::Key(key) if key.kind == KeyEventKind::Press => app.on_key(key),
                    _ => {}
                }
            }
            if app.should_quit {
                return Ok(());
            }
        }
    }
}

/// Headless smoke test: fetch every source once and report counts.
async fn check_mode() -> Result<(), Box<dyn std::error::Error>> {
    println!("checking {} sources…\n", SOURCES.len());
    let client = fetch::build_client();
    let (tx, mut rx) = mpsc::unbounded_channel::<Msg>();
    fetch::spawn_fetch_all(&client, &tx);
    drop(tx);

    let mut ok = 0usize;
    let mut failed = 0usize;
    while let Some(msg) = rx.recv().await {
        match msg {
            Msg::Fetched { source_id, articles } => {
                ok += 1;
                let gundo = articles.iter().filter(|a| a.gundo).count();
                println!(
                    "  ok    {:<10} {:>3} items ({} gundo-flagged)",
                    source_id,
                    articles.len(),
                    gundo
                );
            }
            Msg::Failed { source_id, error } => {
                failed += 1;
                println!("  FAIL  {:<10} {}", source_id, error);
            }
        }
    }
    println!("\n{ok} ok, {failed} failed");
    if failed > 0 {
        std::process::exit(1);
    }
    Ok(())
}
