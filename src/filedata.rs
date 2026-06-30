use std::{cmp::Ordering, collections::BTreeSet, path::PathBuf};

use is_executable::IsExecutable;
use walkdir::WalkDir;

use crate::{conf::Conf, utils};

#[derive(Debug, Clone)]
pub struct FileData {
    pub filename: String,
    pub parent: String,
    pub path_buf: PathBuf,
    pub is_dir: bool,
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
    for file in WalkDir::new(&conf.source)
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
        let mut last_path = "".to_string();
        let fname = p.file_name().unwrap().to_str().unwrap();
        let fpath = p.parent().unwrap().to_str().unwrap();
        let dirname = p.to_str().unwrap();
        let fd = FileData {
            filename: fname.to_string(),
            parent: fpath.to_string(),
            path_buf: p.clone(),
            is_dir: false,
        };
        // println!("{:?}", fd);
        if !is_ignored(&fd.path_buf.to_str().unwrap(), &conf.ignore) {
            if last_path != dirname {
                last_path = dirname.to_string();
                fdata.insert(FileData {
                    filename: "".to_string(),
                    parent: fpath.to_string(),
                    path_buf: PathBuf::default(),
                    is_dir: true,
                });
            }
            fdata.insert(fd);
        } else {
            // println!("Ignoring: {} - {}", fname, fpath);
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
    // println!("{:?}", fdata);
    for file in &fdata {
        if file.parent != last_path {
            println!("{}", file.parent);
            last_path = file.parent.clone();
            continue;
        }
        if !file.path_buf.is_dir() {
            // println!("\t{} -> {:?}", file.filename, file.link);
            // println!("\t{}", file.filename);
            let lnk = utils::get_link(&file.path_buf, &dest);
            if lnk.target.is_some() {
                let txt = match full_paths {
                    true => lnk.origin + " -> " + &lnk.target.unwrap(),
                    _ => lnk.origin + " -> " + &lnk.target_filename.unwrap(),
                };
                println!("\t{}", txt);
            }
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
source = "/home/user/src/bash-scripts/src"
dest = "/home/user/tmp/scruddy"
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
source = "/home/user/src/bash-scripts/src"
dest = "/home/user/tmp/scruddy"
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
source = "/home/user/src/bash-scripts/src"
dest = "/home/user/tmp/scruddy"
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
source = "/home/user/src/bash-scripts/src"
dest = "/home/user//tmp/scruddy"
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
