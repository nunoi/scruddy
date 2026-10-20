use std::fs;
use std::{cmp::Ordering, collections::BTreeMap, path::PathBuf};

use is_executable::IsExecutable;
use log::debug;
use walkdir::WalkDir;

use crate::conf::Conf;
use crate::utils::LinkStatus::{self, *};

#[derive(Debug, Clone)]
pub struct FileData {
    pub filename: String,
    pub parent: String,
    pub lnkparent: String,
    pub path_buf: PathBuf,
    pub is_dir: bool,
    pub in_scripts: bool,
    pub in_links: bool,
    pub link: String,
    pub status: LinkStatus,
}

impl Ord for FileData {
    fn cmp(&self, other: &Self) -> Ordering {
        self.parent
            .cmp(&other.parent)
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

pub fn load_files(conf: &Conf) -> BTreeMap<String, FileData> {
    let mut fdata = BTreeMap::new();
    // let mut last_path = "".to_string();
    for file in WalkDir::new(&conf.dscripts)
        .sort_by_file_name()
        .min_depth(conf.min_depth)
        .max_depth(conf.max_depth)
        .into_iter()
        .filter_map(|file| file.ok())
        .filter(|file| file.path().is_executable())
    {
        debug!("Filename: {}", file.path().display());
        let p = PathBuf::from(file.path());
        if !p.is_executable() {
            continue;
        }
        if !is_ignored(&p.to_str().unwrap(), &conf.ignore) {
            let fname = p.file_name().unwrap().to_str().unwrap().to_string();
            let fpath = p.parent().unwrap().to_str().unwrap().to_string();
            let fd = FileData {
                filename: fname.clone(),
                parent: fpath.clone(),
                lnkparent: "".to_string(),
                path_buf: p.clone(),
                is_dir: false,
                in_links: false,
                in_scripts: true,
                link: "".to_string(),
                status: ValidNoLink,
            };
            fdata.insert(fname.clone(), fd);
        }
    }
    let paths = std::fs::read_dir(&conf.dlinks).unwrap();
    for p in paths {
        debug!("p: {:?}", p);
        if let Ok(filepath) = p {
            debug!("filepath: {:?}", filepath.file_name());
            let fname: String = filepath.file_name().display().to_string();
            if let Some(script) = fdata.get_mut(&fname) {
                if script.filename == fname {
                    debug!(
                        "Found file with same name in {}: {}",
                        script.filename, fname
                    );
                    debug!("filepath.path: {:?}", filepath.path());
                    script.in_links = true;
                    script.lnkparent = filepath.path().parent().unwrap().display().to_string();
                    match fs::read_link(filepath.path()) {
                        Ok(r) => {
                            script.link = r.display().to_string();
                            if r.display().to_string() == script.path_buf.display().to_string() {
                                script.status = LinkStatus::ValidLink;
                            } else {
                                script.status = LinkStatus::EInvalidLink;
                            }
                        }
                        Err(_e) => {
                            if filepath.path().is_file() {
                                script.status = LinkStatus::EInvalidFile;
                            } else if !filepath.path().exists() {
                                script.status = LinkStatus::ValidNoLink;
                            } else {
                                script.status = LinkStatus::Error;
                            }
                        }
                    };
                }
            } else {
                let mut fdlink = FileData {
                    filename: fname.clone(),
                    parent: "".to_string(),
                    lnkparent: filepath.path().parent().unwrap().display().to_string(),
                    path_buf: filepath.path(),
                    is_dir: false,
                    in_links: true,
                    in_scripts: false,
                    link: "".to_string(),
                    status: ENoFile,
                };
                debug!("filepath: {:?}", filepath);
                match fs::read_link(filepath.path()) {
                    Ok(r) => {
                        debug!("read link: {:?}", r);
                        fdlink.in_links = true;
                        fdlink.link = r.display().to_string();
                        fdlink.status = LinkStatus::ENoFile;
                    }
                    Err(_e) => {
                        debug!("read link error: {:?}", _e);
                        if filepath.path().is_file() {
                            fdlink.status = LinkStatus::ENoFile;
                        } else if !filepath.path().exists() {
                            fdlink.status = LinkStatus::ENoFile;
                        } else {
                            fdlink.status = LinkStatus::Error;
                        }
                    }
                };
                fdata.insert(format!("links_{}", fname), fdlink);
            }
        }
    }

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

pub fn pretty_print(fdata: BTreeMap<String, FileData>) {
    for (_fname, file) in fdata {
        let mut status_str = "".to_string();
        let mut symbol_str = " -> ".to_string();
        let mut origin_str = "".to_string();
        let mut target_str = "".to_string();
        if !file.path_buf.is_dir() {
            // let lnk = utils::get_link(&file.path_buf, &dest);
            // println!("{:?}", lnk);
            match file.status {
                ValidLink => {
                    status_str = "✓ ".to_string();
                    origin_str = file.filename;
                    target_str = file.link;
                }
                EInvalidLink => {
                    status_str = "✗ ".to_string();
                    origin_str = file.filename.clone();
                    target_str = format!("{} [EXISTING LINK] ", file.link);
                }
                EInvalidFile => {
                    status_str = "✗ ".to_string();
                    origin_str = file.filename;
                    target_str = "[EXISTING FILE]".to_string();
                    symbol_str = "  ".to_string();
                }
                ValidNoLink => {
                    status_str = "[NO LINK]".to_string();
                    origin_str = "".to_string();
                    target_str = file.path_buf.display().to_string();
                }
                ENoFile => {
                    status_str = "✗ ".to_string();
                    origin_str = file.filename;
                    symbol_str = "  ".to_string();
                    target_str = "[NO FILE]".to_string();
                }
                Error => {
                    status_str = "✗ ".to_string();
                    origin_str = "[ERROR]".to_string();
                    target_str = file.path_buf.display().to_string();
                }
            };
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
