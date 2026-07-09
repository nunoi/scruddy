use std::{cmp::Ordering, collections::BTreeSet, path::PathBuf};

use is_executable::IsExecutable;
use walkdir::WalkDir;

use crate::utils::{LinkData, LinkStatus::*};
use crate::{
    conf::Conf,
    utils::{self},
};

#[derive(Debug, Clone)]
pub struct FileData {
    pub filename: String,
    pub parent: String,
    pub vparent: String,
    pub path_buf: PathBuf,
    pub is_dir: bool,
    // pub islink: bool,
    pub link: Option<LinkData>,
    pub in_scripts: bool,
    pub in_links: bool,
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

pub fn load_files(conf: &Conf) -> BTreeSet<FileData> {
    let mut fdata = BTreeSet::new();
    // let mut last_path = "".to_string();
    for file in WalkDir::new(&conf.dscripts)
        .sort_by_file_name()
        .min_depth(conf.min_depth)
        .max_depth(conf.max_depth)
        .into_iter()
        .filter_map(|file| file.ok())
    {
        let p = PathBuf::from(file.path());
        if !p.is_executable() {
            continue;
        }
        if !is_ignored(&p.to_str().unwrap(), &conf.ignore) {
            let fname = p.file_name().unwrap().to_str().unwrap().to_string();
            let fpath = p.parent().unwrap().to_str().unwrap().to_string();
            // Hack: for every file, add its parent folder
            // duplicates are eliminated by the Set
            fdata.insert(FileData {
                filename: "".to_string(),
                parent: fpath.clone(),
                vparent: fpath.clone(),
                path_buf: PathBuf::default(),
                is_dir: true,
                in_links: false,
                in_scripts: true,
                link: None,
            });
            let mut fd = FileData {
                filename: fname,
                parent: fpath.clone(),
                vparent: fpath.clone(),
                path_buf: p.clone(),
                is_dir: false,
                in_links: false,
                in_scripts: true,
                link: None,
            };
            let lnk = utils::get_link(&p, &conf.dlinks);
            match lnk.status {
                ValidLink | InvalidLink => {
                    fd.in_links = true;
                    fd.link = Some(lnk);
                }
                NoLink => {
                    fd.in_links = true;
                    fd.in_scripts = false;
                    fd.link = Some(lnk);
                }
                // file does not exist or some error occurred
                _ => (),
            }
            fdata.insert(fd);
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

pub fn pretty_print(fdata: BTreeSet<FileData>, dest: String, full_paths: bool) {
    let mut last_path = "".to_string();
    for file in fdata {
        if file.parent != last_path {
            println!("{}", file.parent);
            last_path = file.parent.clone();
            continue;
        }
        if !file.path_buf.is_dir() {
            // let lnk = utils::get_link(&file.path_buf, &dest);
            // println!("{:?}", lnk);
            let origin_str = file.filename;
            let mut status_str = "".to_string();
            let mut target_str = "".to_string();
            if let Some(lnk) = file.link {
                match lnk.status {
                    utils::LinkStatus::ValidLink => {
                        status_str = "✓ ".to_string();
                        if full_paths {
                            target_str = lnk.target.unwrap();
                        } else {
                            target_str = lnk.target_filename.unwrap();
                        }
                    }
                    utils::LinkStatus::InvalidLink => {
                        status_str = "✗ ".to_string();
                        target_str = lnk.target.unwrap();
                    }
                    utils::LinkStatus::NoLink => {
                        status_str = "✗ ".to_string();
                        // origin_str = lnk.origin;
                        target_str = "[NO LINK]".to_string();
                    }
                    _ => (),
                };
            }
            // if lnk.status == ValidLink || lnk.status == InvalidLink || lnk.status == NoLink {
            let txt = status_str + &origin_str + " -> " + &target_str;
            println!("\t{}", txt);
            //}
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
