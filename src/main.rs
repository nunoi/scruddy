// use std::collections::{BTreeSet, HashMap};
use std::env;

pub mod conf;
pub mod filedata;

// fn main() -> io::Result<()> {
fn main() {
    let path = env::current_dir().unwrap();
    println!("The current directory is {}", path.display());
    // Ok(());

    let conf = conf::get_conf(None);
    // println!("{:?}", conf);

    let fdata = filedata::get_file_data(conf);

    // println!("{:?}", fdata);

    filedata::pretty_print(fdata);
}
