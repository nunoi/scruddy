use clap::Parser;
use serde::Serialize;
use std::{env, process::exit};

pub mod conf;
pub mod fileengine;
pub mod ui;
pub mod widgets;

#[derive(Parser, Default, Debug, Serialize)]
#[command(
    author = "egsoft",
    version,
    about = "A friendly scruffy script linking buddy"
)]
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
    #[arg(long)]
    pub ignore: Option<Vec<String>>,

    // CLI only options
    /// Print basic summary without launching the text interface
    #[arg(short, long)]
    print: bool,
    /// Print basic info without launching the text interface
    #[arg(short, long)]
    info: bool,
}

static APPNAME: &str = env!("CARGO_PKG_NAME");

fn main() {
    let args = Arguments::parse();

    // if config file does not exist print sample config and exit
    let p = conf::get_config_filename();
    let config_path = p.as_path();
    if !config_path.is_file() {
        conf::print_sample_config();
        exit(0);
    }

    let conf = conf::init_config(&args).unwrap();

    // Logs are only available in debug versions (configured in Cargo.toml)
    env_logger::init();

    if args.print {
        let fengine = fileengine::FileEngine::new();
        ui::pretty_print(fengine);
        exit(0);
    }
    if args.info {
        println!(
            "Configuration file: {}",
            conf::get_config_filename().display()
        );
        let path = env::current_dir().unwrap();
        println!("Config file options: {:?}", conf);
        println!("Command line arguments: {:?}", args);
        println!("Current directory: {}", path.display());
        println!("The scripts directory is {}", conf.inner.dscripts);
        println!("The links directory is {}", conf.inner.dlinks);
        exit(0);
    }
    println!("MODE: Ratatui mode.");
    let app = ui::App::new();
    let _ = ratatui::run(|terminal| app.run(terminal));
}
