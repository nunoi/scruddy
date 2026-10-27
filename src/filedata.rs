use std::fs;
use std::{cmp::Ordering, collections::BTreeMap, path::PathBuf};

use is_executable::IsExecutable;
use log::debug;
use walkdir::WalkDir;

use crate::conf::Conf;
use crate::utils;
use crate::utils::LinkStatus::{self, *};

#[derive(Debug, Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct FileData {
    pub filename: String,
    pub parent: String,
    pub path_buf: PathBuf,
    pub islinked: bool,
}

pub fn load_files(conf: &Conf) -> Vec<FileData> {
    let mut fdata = Vec::new();
    // let mut last_path = "".to_string();
    let file_list: Vec<walkdir::DirEntry> = WalkDir::new(&conf.dscripts)
        // .contents_first(true)
        // .sort_by(|a, b| a.file_name().cmp(b.file_name()))
        .max_depth(conf.max_depth)
        .into_iter()
        .filter_map(|file| file.ok())
        .filter(|file| file.path().is_executable())
        .collect();
    for file in file_list {
        let p = PathBuf::from(file.path());
        debug!("file: {}", p.display());
        // debug!("Canonicalized: {:?}", p.canonicalize().unwrap());
        if !is_ignored(&p.to_str().unwrap(), &conf.ignore) {
            let fname = p.file_name().unwrap().display().to_string();
            // debug!("Filename: {}", fname);
            let canonical = p.canonicalize().unwrap();
            let fpath = canonical.parent().unwrap().display().to_string();
            // let fpath = p.parent().unwrap().to_str().unwrap().to_string();
            // debug!("fpath: {}", fpath);
            let fd = FileData {
                filename: fname.clone(),
                parent: fpath,
                path_buf: p.canonicalize().unwrap(),
                islinked: check_link(p, conf),
            };
            fdata.push(fd);
        }
    }
    // let paths = std::fs::read_dir(&conf.dlinks).unwrap();
    // for p in paths {
    //     debug!("p: {:?}", p);
    //     if let Ok(filepath) = p {
    //         debug!("filepath: {:?}", filepath.file_name());
    //         let fname: String = filepath.file_name().display().to_string();
    //         if let Some(script) = fdata.get_mut(&fname) {
    //             if script.filename == fname {
    //                 debug!(
    //                     "Found file with same name in {}: {}",
    //                     script.filename, fname
    //                 );
    //                 debug!("filepath.path: {:?}", filepath.path());
    //                 match fs::read_link(filepath.path()) {
    //                     Ok(r) => {}
    //                     Err(_e) => {}
    //                 };
    //             }
    //         } else {
    //             let mut fdlink = FileData {
    //                 filename: fname.clone(),
    //                 parent: "".to_string(),
    //                 path_buf: filepath.path(),
    //             };
    //             debug!("filepath: {:?}", filepath);
    //             match fs::read_link(filepath.path()) {
    //                 Ok(r) => {
    //                     debug!("read link: {:?}", r);
    //                 }
    //                 Err(_e) => {
    //                     debug!("read link error: {:?}", _e);
    //                 }
    //             };
    //             fdata.insert(format!("links_{}", fname), fdlink);
    //         }
    //     }
    // }

    fdata.sort_by(|a, b| {
        let depth_a = a.path_buf.components().count();
        let depth_b = b.path_buf.components().count();

        // 1. Compare by depth
        // 2. If depths are equal, fall back to comparing the entire path/name
        depth_a.cmp(&depth_b).then_with(|| a.cmp(b))
    });
    fdata
}

fn is_ignored(fname: &str, ignore: &Vec<String>) -> bool {
    for i in ignore.iter() {
        if fname.contains(i) {
            return true;
        }
    }
    false
}


pub fn check_link(filename: String, conf: Conf) -> bool {
    let link_origin = conf::
    return path.as_path().is_symlink();
}

pub fn pretty_print(fdata: Vec<FileData>) {
    for (file) in fdata {
        let mut status_str = "".to_string();
        let symbol_str = " -> ".to_string();
        let mut origin_str = "".to_string();
        let mut target_str = "".to_string();
        if !file.path_buf.is_dir() {
            status_str = "✓ ".to_string();
            origin_str = file.islinked.to_string();
            target_str = file.parent + "/" + &file.filename;
        }
        let txt = status_str + &origin_str + &symbol_str + &target_str;
        println!("{}", txt);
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
theme = "CatppuccinMocha"
dscripts = "/home/user/src/bash-scripts/src"
dlinks = "/home/user/tmp/scruddy"
min_depth = "1"
max_depth = "2"
ignore = [ "classdojo/",
           "legacy/",
           "samba/"
]
                "#;

        let mut appconf = conf::AppConf::new();
        appconf.load_conf(Some(s));
        let conf = appconf.get_conf();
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
                &"/home/user/src/bash-scripts/src/legacy/irexec.sh".to_string(),
                &conf.ignore
            )
        );
        assert_eq!(
            true,
            is_ignored(
                &"/home/user/src/bash-scripts/src/samba/README.md".to_string(),
                &conf.ignore
            )
        );
    }

    #[test]
    fn test_ignore_should_be_false() {
        let s = r#"
title = "scruddy configuration file"
theme = "CatppuccinMocha"
dscripts = "/home/user/src/bash-scripts/src"
dlinks = "/home/user/tmp/scruddy"
min_depth = "1"
max_depth = "2"
ignore = [ "classdojo/",
           "legacy/",
           "samba/"
]
                "#;

        let mut appconf = conf::AppConf::new();
        appconf.load_conf(Some(s));
        let conf = appconf.get_conf();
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
theme = "CatppuccinMocha"
dscripts = "/home/user/src/bash-scripts/src"
dlinks = "/home/user/tmp/scruddy"
min_depth = "1"
max_depth = "2"
ignore = [ "classdojo/", 
           "legacy/", 
           "konsole/layouts/", 
           "samba/", 
           "alacritty.sh" 
]
                "#;

        let mut appconf = conf::AppConf::new();
        appconf.load_conf(Some(s));
        let conf = appconf.get_conf();
        assert_eq!(
            true,
            is_ignored(
                &"/home/user/src/bash-scripts/src/alacritty.sh".to_string(),
                &conf.ignore
            )
        );
    }

    #[test]
    #[ignore = "not working yet"]
    fn test_ignore_file_not_directory() {
        let s = r#"
title = "scruddy configuration file"
theme = "CatppuccinMocha"
dscripts = "/home/user/src/bash-scripts/src"
dlinks = "/home/user//tmp/scruddy"
min_depth = "1"
max_depth = "2"
ignore = [ "classdojo/", "legacy/", "konsole/layouts/", "samba/", "alacritty" ]

                "#;

        let mut appconf = conf::AppConf::new();
        appconf.load_conf(Some(s));
        let conf = appconf.get_conf();
        assert_eq!(
            false,
            is_ignored(
                &"/home/user/src/bash-scripts/src/alacritty/somescript".to_string(),
                &conf.ignore
            )
        );
        assert_eq!(
            true,
            is_ignored(
                &"/home/user/src/bash-scripts/src/alacritty/alacritty".to_string(),
                &conf.ignore
            )
        );
    }
}
