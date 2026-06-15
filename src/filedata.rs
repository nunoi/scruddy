use std::{
    cmp::Ordering,
    collections::{BTreeSet, HashMap},
    path::PathBuf,
};

use is_executable::IsExecutable;
use walkdir::WalkDir;

use crate::conf::Conf;

#[derive(Debug)]
pub struct FileData {
    pub filename: String,
    pub path: String,
    pub insrc: bool,
    pub indest: bool,
    pub isdir: bool,
    pub islink: bool,
    pub isexe: bool,
}

impl Ord for FileData {
    fn cmp(&self, other: &Self) -> Ordering {
        self.path
            .cmp(&other.path)
            .then(self.filename.cmp(&other.filename))
    }
}

impl PartialOrd for FileData {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for FileData {
    fn eq(&self, other: &Self) -> bool {
        self.filename == other.filename
    }
}

impl Eq for FileData {}

pub fn get_file_data(conf: Conf) -> BTreeSet<FileData> {
    let src = load_files(&conf.source, &conf.ignore);
    let dest = load_files(&conf.dest, &conf.ignore);
    let fdata = merge(src, dest);
    fdata
}

pub fn merge(src: HashMap<String, String>, dest: HashMap<String, String>) -> BTreeSet<FileData> {
    let mut fdata: BTreeSet<FileData> = BTreeSet::new();
    for (k, v) in &src {
        if dest.contains_key(k) {
            fdata.insert(fill_file_data(k, v, true, true));
        } else {
            fdata.insert(fill_file_data(k, v, true, false));
        }
    }
    for (k, v) in &dest {
        if !src.contains_key(k) {
            fdata.insert(fill_file_data(k, v, false, true));
        }
    }
    fdata
}

fn fill_file_data(name: &String, path: &String, src: bool, dst: bool) -> FileData {
    let f = PathBuf::from(path).join(name);
    let fd = FileData {
        filename: name.to_string(),
        path: path.to_string(),
        insrc: src,
        indest: dst,
        isdir: f.is_dir(),
        islink: f.is_symlink(),
        isexe: f.is_executable(),
    };
    fd
}

fn load_files(path: &String, ignore: &Vec<String>) -> HashMap<String, String> {
    let mut hs = HashMap::new();
    for file in WalkDir::new(path).into_iter().filter_map(|file| file.ok()) {
        let p = PathBuf::from(file.path());
        let fname = p.file_name().unwrap().to_str().unwrap().into();
        let fpath = p.parent().unwrap().to_str().unwrap().into();
        // println!("{:?}", file.path().display());
        if !is_ignored(&p.to_str().unwrap(), ignore) {
            hs.insert(fname, fpath);
        } else {
            println!("Ignoring: {} - {}", fname, fpath);
        }
    }
    hs
}

fn is_ignored(s: &str, ignore: &Vec<String>) -> bool {
    for i in ignore.iter() {
        if s.contains(i) {
            return true;
        }
    }
    false
}

pub fn pretty_print(fdata: BTreeSet<FileData>) {
    let mut last_path = "".to_string();
    for file in &fdata {
        if file.path != last_path {
            println!("{}", file.path);
            last_path = file.path.clone();
        }
        if !file.isdir {
            println!(
                "\t{}\t\t{}-{}-{}",
                file.filename, file.insrc, file.indest, file.isexe
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conf;

    #[test]
    fn test_ignore() {
        let s = r#"
title = "scruddy configuration file"

source = "~/src/bash-scripts/src"

dest = "~/bin"

ignore = [ "classdojo/", "legacy/", "konsole/layouts/", "samba/" ]
                "#;

        let conf = conf::get_conf(Some(s));
        assert_eq!(
            true,
            is_ignored(&"/src/legacy/tvtime.sh".to_string(), &conf.ignore)
        );
        assert_eq!(
            true,
            is_ignored(&"/src/samba/README.md".to_string(), &conf.ignore)
        );
        assert_eq!(
            true,
            is_ignored(
                &"/home/nuno/src/bash-scripts/src/legacy/irexec.sh".to_string(),
                &conf.ignore
            )
        );
        assert_eq!(
            true,
            is_ignored(
                &"/home/nuno/src/bash-scripts/src/samba/README.md".to_string(),
                &conf.ignore
            )
        );
    }

    #[test]
    fn test_ignore_should_be_false() {
        let s = r#"
title = "scruddy configuration file"

source = "~/src/bash-scripts/src"

dest = "~/bin"

ignore = [ "classdojo/", "legacy/", "konsole/layouts/", "samba/" ]
                "#;

        let conf = conf::get_conf(Some(s));
        assert_eq!(
            false,
            is_ignored(&"/src/legacy.sh".to_string(), &conf.ignore)
        );
        assert_eq!(false, is_ignored(&"/src/samba".to_string(), &conf.ignore));
    }

    #[test]
    fn test_ignore_file() {
        let s = r#"
title = "scruddy configuration file"

source = "~/src/bash-scripts/src"

dest = "~/bin"

ignore = [ "classdojo/", "legacy/", "konsole/layouts/", "samba/", "alacritty.sh" ]
                "#;

        let conf = conf::get_conf(Some(s));
        assert_eq!(
            true,
            is_ignored(
                &"/home/nuno/src/bash-scripts/src/alacritty.sh".to_string(),
                &conf.ignore
            )
        );
    }

    #[test]
    #[ignore = "not working yet"]
    fn test_ignore_file_not_directory() {
        let s = r#"
title = "scruddy configuration file"

source = "~/src/bash-scripts/src"

dest = "~/bin"

ignore = [ "classdojo/", "legacy/", "konsole/layouts/", "samba/", "alacritty" ]
                "#;

        let conf = conf::get_conf(Some(s));
        assert_eq!(
            false,
            is_ignored(
                &"/home/nuno/src/bash-scripts/src/alacritty/somescript".to_string(),
                &conf.ignore
            )
        );
        assert_eq!(
            true,
            is_ignored(
                &"/home/nuno/src/bash-scripts/src/alacritty/alacritty".to_string(),
                &conf.ignore
            )
        );
    }
}
