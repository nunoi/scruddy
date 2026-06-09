use std::collections::{BTreeSet, HashMap};
use std::env;
use std::fs::File;
use std::path::Path;
use std::sync::OnceLock;

mod conf;
mod filedata;

extern crate walkdir;
use walkdir::WalkDir;

use crate::filedata::filedata::FileData;

// fn main() -> io::Result<()> {
fn main() {
    let path = env::current_dir().unwrap();
    println!("The current directory is {}", path.display());
    // Ok(());

    let conf = conf::conf::get_conf();
    println!("{:?}", conf);

    let src = load_file_data(&conf.source);

    let dest = load_file_data(&conf.dest);

    let mut fdata: BTreeSet<filedata::filedata::FileData> = BTreeSet::new();
    for (k, v) in src {
        if !is_ignored(&v) {
            let fd = fill_file_data(&v, &k);
            fdata.insert(fd);
        } else {
            println!("Ignoring: {} - {}", k, v);
        }
    }
    println!("{:?}", fdata);
}

fn fill_file_data(path: &String, name: &String) -> FileData {
    let f = Path::new(path).join(name);
    let fd = FileData {
        filename: name.to_string(),
        path: path.to_string(),
        insrc: true,
        indest: false,
        isdir: f.is_dir(),
        islink: f.is_symlink(),
    };
    fd
}

fn is_ignored(s: &String) -> bool {
    let conf = conf::conf::get_conf();
    for i in &conf.ignore {
        if s.contains(i) {
            return true;
        }
    }
    false
}

fn load_file_data(path: &String) -> HashMap<String, String> {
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
