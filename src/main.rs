use std::collections::{BTreeSet, HashMap};
use std::env;
use std::path::Path;

mod conf;
mod filedata;

extern crate walkdir;
use config::ValueKind::I64;
use walkdir::WalkDir;

use crate::filedata::filedata::FileData;

// fn main() -> io::Result<()> {
fn main() {
    let path = env::current_dir().unwrap();
    println!("The current directory is {}", path.display());
    // Ok(());

    let conf = conf::conf::get_conf();
    println!("{:?}", conf);

    let src = load_file_data(conf.source);

    let dest = load_file_data(conf.dest);

    let mut fdata: BTreeSet<filedata::filedata::FileData> = BTreeSet::new();
    for (k, v) in src {
        if !is_ignored(&v) {
            let fd = FileData {
                filename: k,
                path: v,
                insrc: true,
                indest: false,
                isdir: false,
            };
            fdata.insert(fd);
        } else {
            println!("Ignoring: {} - {}", k, v);
        }
    }
    // println!("{:?}", fdata);
}

fn is_ignored(s: &String) -> bool {
    for i in ["/classdojo", "/legacy", "/konsole/layouts", "/samba"] {
        if s.contains(i) {
            return true;
        }
    }
    false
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
