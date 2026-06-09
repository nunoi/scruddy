use std::collections::{HashMap, HashSet};
use std::env;
use std::path::Path;

mod conf;

extern crate walkdir;
use walkdir::WalkDir;

// fn main() -> io::Result<()> {
fn main() {
    let path = env::current_dir().unwrap();
    println!("The current directory is {}", path.display());
    // Ok(());

    let conf = conf::conf::get_conf();
    println!("{:?}", conf);

    let src = load_file_data(conf.source);

    let dest = load_file_data(conf.dest);

    println!("{:?}", src);
}

fn load_file_data(path: String) -> HashMap<String, String> {
    let mut hs = HashMap::new();
    for file in WalkDir::new(path).into_iter().filter_map(|file| file.ok()) {
        let path = Path::new(file.path());
        hs.insert(
            path.file_name().unwrap().to_str().unwrap().into(),
            path.parent().unwrap().to_str().unwrap().into(),
        );
    }
    hs
}
