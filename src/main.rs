use clap::Parser;
use clapfig::Clapfig;
use serde::Serialize;
use std::{env, path::Path, process::exit};

use crate::conf::AppConf;

pub mod conf;
pub mod fileengine;
pub mod ui;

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

fn main() {
    let args = Arguments::parse();

    let p = conf::get_config_filename();
    let config_path = p.as_path();
    if !config_path.is_file() {
        conf::print_sample_config();
        exit(0);
    }

    let conf: AppConf = Clapfig::typed::<AppConf>()
        .app_name("scruddy")
        .cli_overrides_from(&args)
        .load()
        .unwrap();

    // println!("config: {:?}", conf);

    // conf.print_sample_config();

    // Logs are only available in debug versions (configured in Cargo.toml)
    env_logger::init();

    if args.print {
        let fengine = fileengine::FileEngine::new(conf.clone());
        ui::pretty_print(fengine);
        exit(0);
    }
    if args.info {
        println!(
            "Configuration file: {}",
            conf::get_config_filename().display()
        );
        let path = env::current_dir().unwrap();
        println!("Arguments: {:?}", args);
        println!("Current directory: {}", path.display());
        println!("The scripts directory is {}", conf.dscripts);
        println!("The links directory is {}", conf.dlinks);
        exit(0);
    }
    println!("MODE: Ratatui mode.");
    let app = ui::App::new(conf.clone());
    let _ = ratatui::run(|terminal| app.run(terminal));
}
