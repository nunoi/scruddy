use clap::Parser;
use std::{env, process::exit};

use crate::conf::AppConf;

pub mod conf;
pub mod filedata;
pub mod message;
pub mod ui;
pub mod utils;

#[derive(Parser, Default, Debug)]
#[command(
    author = "egsoft",
    version,
    about = "A friendly, scruffy script linking buddy"
)]
pub struct Arguments {
    #[arg(short, long)]
    /// Print basic summary without launching the text interface
    print: bool,
    #[arg(short, long)]
    /// Print basic info without launching the text interface
    info: bool,
}

fn main() {
    let args = Arguments::parse();

    let verbose_level = 3; // Typically retrieved from argument parsers like `clap`
    let be_quiet = false;

    // Logs are only available in debug versions
    stderrlog::new()
        .module(module_path!())
        .quiet(be_quiet)
        .verbosity(verbose_level)
        .init()
        .unwrap();

    let mut configuration: AppConf = AppConf::new();
    configuration.load_conf(None);
    let conf = configuration.get_conf();
    let fdata = filedata::load_files(&conf);

    if args.print {
        filedata::pretty_print(fdata);
        exit(0);
    }
    if args.info {
        println!(
            "Configuration file: {}",
            AppConf::get_config_filename().display().to_string()
        );
        println!("Arguments: {:?}", args);
        let path = env::current_dir().unwrap();
        println!("Current directory: {}", path.display());
        println!("The scripts directory is {}", conf.dscripts);
        println!("The links directory is {}", conf.dlinks);
        exit(0);
    }
    println!("MODE: Ratatui mode.");
    let app = ui::App::new(conf.clone());
    let _ = ratatui::run(|terminal| app.run(terminal));
}
