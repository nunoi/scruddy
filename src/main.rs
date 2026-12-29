use clap::Parser;
use crossterm::style::Stylize;
use serde::Serialize;
use std::env;

pub mod conf;
pub mod fileengine;
pub mod ui;
pub mod widgets;

#[derive(Parser, Default, Debug, Serialize)]
#[command(author = "egsoft", version, about = "Script linking buddy")]
pub struct Arguments {
    /// directory where scripts are located
    #[arg(long)]
    pub dscripts: Option<String>,
    /// directory where links are located
    #[arg(long)]
    pub dlinks: Option<String>,
    /// theme
    #[arg(long)]
    pub theme: Option<String>,
    /// maximum depth to follow subdirs - using 1 will not enter subdirs
    #[arg(long)]
    pub max_depth: Option<usize>,
    /// list of directories to ignore
    #[arg(long, value_delimiter = ',')]
    pub ignore: Option<Vec<String>>,

    // CLI only options
    /// Print basic summary without launching the text interface.
    #[arg(short, long, conflicts_with = "info")]
    print: bool,

    /// Print basic information without launching the text interface.
    #[arg(short, long, conflicts_with = "print")]
    info: bool,
}

impl Arguments {
    fn pretty_print(args: Arguments) {
        println!(
            "    {}\t\t{}",
            "scripts directory".yellow(),
            args.dscripts.as_deref().unwrap_or("none").green()
        );
        println!(
            "    {}\t\t{}",
            "links directory".yellow(),
            args.dlinks.as_deref().unwrap_or("none").green()
        );
        println!(
            "    {}\t\t\t{}",
            "max depth".yellow(),
            args.max_depth
                .map_or_else(|| "none".to_string(), |d| d.to_string())
                .green()
        );
        println!(
            "    {}\t\t\t{}",
            "ignore list".yellow(),
            args.ignore
                .as_deref()
                .map_or_else(|| "none".to_string(), |list| list.join(", "))
                .green()
        );
        println!(
            "    {}\t\t\t{}",
            "theme".yellow(),
            args.theme.as_deref().unwrap_or("none").green()
        );
        println!(
            "    {}\t\t\t{}",
            "print".yellow(),
            args.print.to_string().green()
        );
        println!(
            "    {}\t\t\t{}",
            "info".yellow(),
            args.info.to_string().green()
        );
    }
}

static APPNAME: &str = env!("CARGO_PKG_NAME");

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Arguments::parse();

    // Logs are only available in debug versions (configured in Cargo.toml)
    env_logger::init();

    // if config file does not exist print sample config and exit
    let config_path = conf::get_config_filename().map_err(std::io::Error::other)?;

    if !config_path.is_file() {
        conf::print_sample_config();
        return Ok(());
    }

    let runtime_conf = conf::init_config(&args)?;

    if args.print {
        let fengine = fileengine::FileEngine::new();
        ui::pretty_print(fengine);
        return Ok(());
    }
    if args.info {
        let path = env::current_dir()?;
        println!(
            "{}\t\t{}",
            "Current directory".cyan().bold(),
            path.to_string_lossy().green()
        );
        println!(
            "{}\t\t{}",
            "Configuration file".cyan().bold(),
            config_path.to_string_lossy().green()
        );
        println!("{}", "Command line arguments".cyan().bold(),);
        Arguments::pretty_print(args);
        println!(
            "{}\n{}",
            "Consolidated configuration".cyan().bold(),
            runtime_conf
        );
        return Ok(());
    }

    log::info!("MODE: Ratatui mode.");
    let app = ui::App::new();
    let watch_dirs = [&runtime_conf.dscripts, &runtime_conf.dlinks];

    let mut terminal = ratatui::init();
    let result = app.run(&mut terminal, &watch_dirs).await;
    ratatui::restore();
    result
}
