// use std::collections::{BTreeSet, HashMap};
use clap::Parser;
use std::{env, process::exit};

use crate::conf::AppConf;

pub mod conf;
pub mod filedata;
pub mod ui;
pub mod utils;

#[derive(Parser, Default, Debug)]
#[command(author = "egsoft", version, about = "A scruffy script buddy")]
pub struct Arguments {
    #[arg(short, long)]
    /// Show absolute path for each file in source (affects basic summary only)
    full_paths: bool,
    #[arg(short, long)]
    /// Print basic summary without launching the text interface
    print: bool,
    #[arg(short, long)]
    /// Print basic info without launching the text interface
    info: bool,
}

// fn main() -> io::Result<()> {
fn main() {
    let args = Arguments::parse();
    println!("{:?}", args);
    // exit(0);

    let verbose_level = 3; // Typically retrieved from argument parsers like `clap`
    let be_quiet = true;

    stderrlog::new()
        .module(module_path!())
        .quiet(be_quiet)
        .verbosity(verbose_level)
        .init()
        .unwrap();

    let mut configuration: AppConf;
    configuration = AppConf::new();
    configuration.load_conf(None);
    let conf = configuration.get_conf();
    // println!("{:?}", conf);
    let fdata = filedata::load_files(&conf);

    if args.print {
        // let path = env::current_dir().unwrap();
        // println!("The current directory is {}", path.display());
        println!("The source directory is {}", conf.source);
        println!("The destination directory is {}", conf.dest);
        filedata::pretty_print(fdata, conf.dest, args.full_paths);
        exit(0);
    }
    if args.info {
        let path = env::current_dir().unwrap();
        println!("The current directory is {}", path.display());
        println!("The source directory is {}", conf.source);
        println!("The destination directory is {}", conf.dest);
        exit(0);
    }
    println!("MODE: Ratatui mode.");
    let app = ui::App::new(conf.clone());
    let _ = ratatui::run(|terminal| app.run(terminal));
}
