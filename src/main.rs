use std::collections::{BTreeSet, HashMap};
use std::env;
use std::path::Path;

pub mod conf;
pub mod filedata;

extern crate walkdir;
use walkdir::WalkDir;

use crate::filedata::FileData;

// fn main() -> io::Result<()> {
fn main() {
    let path = env::current_dir().unwrap();
    println!("The current directory is {}", path.display());
    // Ok(());

    let conf = conf::get_conf(None);
    println!("{:?}", conf);

    let src = load_file_data(&conf, &conf.source);

    let dest = load_file_data(&conf, &conf.dest);

    let fdata = merge(&conf, src, dest);

    // println!("{:?}", fdata);
}

fn merge(
    conf: &conf::Conf,
    src: HashMap<String, String>,
    dest: HashMap<String, String>,
) -> BTreeSet<FileData> {
    let mut fdata: BTreeSet<filedata::FileData> = BTreeSet::new();
    for hm in [src, dest] {
        for (k, v) in hm {
            let fd = fill_file_data(conf, &v, &k);
            fdata.insert(fd);
        }
    }
    fdata
}

fn fill_file_data(conf: &conf::Conf, path: &String, name: &String) -> FileData {
    let mut src: bool = false;
    let mut dst: bool = false;
    if path.to_string() == conf.source {
        src = true;
    } else {
        dst = true;
    }
    let f = Path::new(path).join(name);
    let fd = FileData {
        filename: name.to_string(),
        path: path.to_string(),
        insrc: src,
        indest: dst,
        isdir: f.is_dir(),
        islink: f.is_symlink(),
    };
    fd
}

fn is_ignored(conf: &conf::Conf, s: &String) -> bool {
    for i in conf.ignore.iter() {
        if s.contains(i) {
            return true;
        }
    }
    false
}

fn load_file_data(conf: &conf::Conf, path: &String) -> HashMap<String, String> {
    let mut hs = HashMap::new();
    for file in WalkDir::new(path).into_iter().filter_map(|file| file.ok()) {
        let p = Path::new(file.path());
        let fname: String = p.file_name().unwrap().to_str().unwrap().into();
        let fpath: String = p.parent().unwrap().to_str().unwrap().into();
        if !is_ignored(&conf, &fpath) {
            hs.insert(fname, fpath);
        } else {
            println!("Ignoring: {} - {}", fname, fpath);
        }
    }
    hs
}

#[test]
fn test_ignore() {
    let s = r#"
title = "scruddy configuration file"

source = "~/src/bash-scripts/src"

dest = "~/bin"

ignore = [ "classdojo", "legacy", "konsole/layouts", "samba" ]
                "#;

    let conf = conf::get_conf(Some(s));
    assert_eq!(true, is_ignored(&conf, &"legacy".to_string()));
}
