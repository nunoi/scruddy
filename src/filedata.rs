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
    let file_list: Vec<walkdir::DirEntry> = WalkDir::new(&conf.dscripts)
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
                path_buf: p.clone(),
                islinked: check_link(&p, conf),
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

pub fn get_expected_link_file(script: &PathBuf, conf: &Conf) -> PathBuf {
    let sname = script.file_name().unwrap().display().to_string();
    Path::new(&conf.dlinks).join(&sname)
}

pub fn get_actual_link_file(script: &PathBuf, conf: &Conf) -> Option<PathBuf> {
    let l = get_expected_link_file(script, conf);
    match l.exists() {
        true => Some(l),
        false => None,
    }
}

pub fn get_actual_link_file_name(script: &PathBuf, conf: &Conf) -> String {
    match get_actual_link_file(script, conf) {
        Some(f) => f.display().to_string(),
        None => "".to_string(),
    }
}

pub fn check_link(script: &PathBuf, conf: &Conf) -> bool {
    let link_file = get_expected_link_file(script, conf);
    debug!(
        "check_link >> checking for link with filename: {:?}",
        link_file
    );
    if link_file.is_symlink() {
        match fs::read_link(link_file) {
            Ok(l) => {
                if l == *script {
                    debug!(
                        "check_link >> script file {:?} has a link with matching target",
                        &script
                    );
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
