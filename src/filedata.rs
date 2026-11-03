use std::fs;
use std::path::Path;
use std::path::PathBuf;

use is_executable::IsExecutable;
use log::debug;
use log::trace;
use walkdir::WalkDir;

use crate::conf::Conf;

#[derive(Debug, Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct FileData {
    pub filename: String,
    pub parent: String,
    pub path_buf: PathBuf,
    pub islinked: bool,
}

pub fn get_file_list(conf: &Conf) -> Vec<FileData> {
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
        trace!("get_file_list >> file: {}", p.display());
        if !is_ignored(&p.to_str().unwrap(), &conf.ignore) {
            let fname = p.file_name().unwrap().display().to_string();
            let fpath = p.parent().unwrap().display().to_string();
            let fd = FileData {
                filename: fname.clone(),
                parent: fpath,
                path_buf: p,
                islinked: check_link(&fname, conf),
            };
            fdata.push(fd);
        }
    }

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

pub fn check_file_exists(filename: &String, conf: &Conf) -> bool {
    let file = Path::new(&conf.dlinks).join(&filename);
    debug!("check_file_exists >> filename: {:?}", filename);
    return file.exists();
}

pub fn check_link(filename: &String, conf: &Conf) -> bool {
    let link_file = Path::new(&conf.dlinks).join(&filename);
    debug!("check_link >> filename: {:?}", filename);
    if link_file.is_symlink() {
        match fs::read_link(link_file) {
            Ok(l) => {
                debug!("check_link >> found link with target {:?}", l);
                let target = Path::new(&conf.dscripts)
                    .canonicalize()
                    .unwrap()
                    .join(&filename);
                if l == target {
                    debug!("check_link >> link target matches script {:?}", filename);
                    return true;
                } else {
                    return false;
                }
            }
            Err(_e) => return false,
        }
    } else {
        false
    }
}

pub fn pretty_print(fdata: Vec<FileData>) {
    for file in fdata {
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
