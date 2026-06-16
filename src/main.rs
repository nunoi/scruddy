// use std::collections::{BTreeSet, HashMap};
use std::{env, process::exit};

pub mod conf;
pub mod filedata;

// fn main() -> io::Result<()> {
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 {
        println!("MODE: TUI disabled.");
        let path = env::current_dir().unwrap();
        println!("The current directory is {}", path.display());
        // Ok(());

        let conf = conf::get_conf(None);
        // println!("{:?}", conf);

        let fdata = filedata::load_files(&conf);

        // println!("{:?}", fdata);

        // filedata::pretty_print(fdata);
        // filedata::is_linked(&fdata.last().unwrap().filename, &conf.dest);

        exit(0);
    }
    println!("MODE: Ratatui enabled.");
}

/*
/home/nuno/bin/polychromatic-tray-applet.sh
/home/nuno/src/bash-scripts/src/polychromatic/polychromatic-tray-applet.sh
*/
