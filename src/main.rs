// use std::collections::{BTreeSet, HashMap};
use std::{env, path::PathBuf, process::exit};

pub mod conf;
pub mod filedata;
pub mod ui;
pub mod utils;

// fn main() -> io::Result<()> {
fn main() {
    let verbose_level = 3; // Typically retrieved from argument parsers like `clap`
    let be_quiet = true;

    stderrlog::new()
        .module(module_path!())
        .quiet(be_quiet)
        .verbosity(verbose_level)
        .init()
        .unwrap();

    let args: Vec<String> = env::args().collect();
    let conf = conf::get_conf(None);
    let fdata = filedata::load_files(&conf);

    if args.len() > 1 {
        println!("MODE: no TUI mode.");
        let path = env::current_dir().unwrap();
        println!("The current directory is {}", path.display());
        println!("The source directory is {}", conf.source);
        println!("The destination directory is {}", conf.dest);
        // filedata::pretty_print(fdata);
        println!("---------------------------------------------------");
        utils::get_link(
            &PathBuf::from("/home/nuno/src/bash-scripts/src/bashrc.sh"),
            &conf.dest,
        );
        exit(0);
    }
    println!("MODE: Ratatui mode.");
    let _ = ratatui::run(|terminal| ui::App::default().run(terminal));
}
