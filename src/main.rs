use anyhow::Result;
use clap::Parser;
use crossterm::{
    event::Event,
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use leaf::renderer::detection::{detect_graphics_support, detect_terminal_name};
use leaf::ui::{app::AppState, navigation, reader};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Parser, Debug)]
#[command(name = "leaf")]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Path to the ebook file
    #[arg(value_name = "FILE")]
    file: PathBuf,

    /// Enable debug logging
    #[arg(short, long)]
    debug: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Detect terminal capabilities
    let graphics_protocol = detect_graphics_support();
    if args.debug {
        println!("🍃 Leaf - Terminal Ebook Viewer");
        println!("Opening: {}", args.file.display());

        if let Some(terminal) = detect_terminal_name() {
            println!("\n📺 Terminal: {}", terminal);
        }
        println!("🎨 Graphics Support: {}", graphics_protocol.name());
        println!("🌈 Color Images: {}", if graphics_protocol.supports_color() { "Yes" } else { "No" });
        println!("\nPress Enter to start reading...");

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
    }

    // Check if file exists
    if !args.file.exists() {
        eprintln!("Error: File not found: {}", args.file.display());
        std::process::exit(1);
    }

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app state (auto-detects format from extension)
    let app_result = AppState::from_file(args.file);
    let mut app = match app_result {
        Ok(app) => app,
        Err(e) => {
            // Cleanup terminal before showing error
            disable_raw_mode()?;
            execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
            eprintln!("Error loading ebook: {}", e);
            std::process::exit(1);
        }
    };

    // Run the app
    let result = run_app(&mut terminal, &mut app).await;

    // Restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    if let Err(err) = result {
        eprintln!("Error: {}", err);
        std::process::exit(1);
    }

    Ok(())
}

async fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut AppState,
) -> Result<()> {
    loop {
        // Render UI
        terminal.draw(|frame| {
            reader::render(frame, app);
        })?;

        // Handle events with timeout
        if let Some(event) = navigation::poll_event(Duration::from_millis(100))? {
            if let Event::Key(key) = event {
                navigation::handle_key_event(app, key)?;
            }
        }

        // Check if should quit
        if app.should_quit {
            break;
        }
    }

    Ok(())
}
