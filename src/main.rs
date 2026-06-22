// use std::collections::{BTreeSet, HashMap};
use std::{env, process::exit};

pub mod conf;
pub mod filedata;
pub mod ui;

// fn main() -> io::Result<()> {
fn main() {
    let args: Vec<String> = env::args().collect();
    let conf = conf::get_conf(None);
    let fdata = filedata::load_files(&conf);

    if args.len() > 1 {
        println!("MODE: no TUI mode.");
        let path = env::current_dir().unwrap();
        println!("The current directory is {}", path.display());
        println!("The source directory is {}", conf.source);
        println!("The destination directory is {}", conf.dest);
        filedata::pretty_print(fdata);
        exit(0);
    }
    println!("MODE: Ratatui mode.");
    ratatui::run(|terminal| ui::App::default().run(terminal));
}
