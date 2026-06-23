use std::os::unix::fs;
use std::{cmp::Ordering, collections::BTreeSet, path::PathBuf};
use std::{default, result};

use color_eyre::eyre::{Error, Ok};
use is_executable::IsExecutable;
use log::error;
use walkdir::WalkDir;

use crate::conf::Conf;

#[derive(Debug)]
pub struct FileData {
    pub filename: String,
    pub parent: String,
    pub path_buf: PathBuf,
    pub link: Option<String>,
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
        .min_depth(1)
        .max_depth(2)
        .into_iter()
        .filter_map(|file| file.ok())
    {
        let p = PathBuf::from(file.path());
        if !p.is_executable() {
            continue;
        }
        let mut last_path = "".to_string();
        let lnk = get_link(&p.to_str().unwrap(), &conf.dest);
        let fname = p.file_name().unwrap().to_str().unwrap();
        let fpath = p.parent().unwrap().to_str().unwrap();
        let d = p.to_str().unwrap();
        let fd = FileData {
            filename: fname.to_string(),
            parent: fpath.to_string(),
            path_buf: p.clone(),
            link: lnk,
            is_dir: false,
        };
        // println!("{:?}", fd);
        if !is_ignored(&fd.path_buf.to_str().unwrap(), &conf.ignore) {
            if last_path != d {
                last_path = d.to_string();
                fdata.insert(FileData {
                    filename: "".to_string(),
                    parent: fpath.to_string(),
                    path_buf: PathBuf::default(),
                    link: None,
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

fn get_link(fname: &str, dest: &str) -> Option<String> {
    for file in WalkDir::new(dest)
        .sort_by_file_name()
        .min_depth(1)
        .max_depth(1)
        .follow_links(false)
        .into_iter()
        .filter_map(|file| file.ok())
    {
        // println!("{:?}", file.path().display());
        if file.path_is_symlink() {
            let symlink: String = std::fs::read_link(file.path().to_str().unwrap())
                .unwrap()
                .to_str()
                .unwrap()
                .into();
            if &fname == &symlink {
                // println!("src: {:?} - dest: {:?}", &s, &ss);
                return Some(symlink);
            }
        }
    }
    return None;
}

fn is_ignored(fname: &str, ignore: &Vec<String>) -> bool {
    for i in ignore.iter() {
        if fname.contains(i) {
            return true;
        }
    }
    false
}

pub fn make_link(target: PathBuf, lname: String) -> Option<String> {
    let t = target.to_str().unwrap();
    match fs::symlink(t, &lname) {
        std::result::Result::Ok(_a) => Some(lname),
        Err(e) => {
            error!("{}", e.to_string());
            return None;
        }
    }
}

pub fn remove_link(lname: String) {
    match std::fs::remove_file(&lname) {
        std::result::Result::Ok(_a) => (),
        Err(e) => error!("{}", e.to_string()),
    }
}

pub fn pretty_print(fdata: BTreeSet<FileData>) {
    let mut last_path = "".to_string();
    for file in &fdata {
        if file.parent != last_path {
            println!("{}", file.parent);
            last_path = file.parent.clone();
        }
        if !file.path_buf.is_dir() {
            println!("\t{} -> {:?}", file.filename, file.link);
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

/*
/home/nuno/bin/polychromatic-tray-applet.sh
/home/nuno/src/bash-scripts/src/polychromatic/polychromatic-tray-applet.sh
*/

/*

"/home/nuno/src/bash-scripts/src/legacy"
"/home/nuno/src/bash-scripts/src/legacy/weather.sh"
"/home/nuno/src/bash-scripts/src/legacy/kwallet"
"/home/nuno/src/bash-scripts/src/legacy/kwallet/ssh-agent-shutdown.sh"
"/home/nuno/src/bash-scripts/src/legacy/kwallet/xprofile"
"/home/nuno/src/bash-scripts/src/legacy/kwallet/ssh-agent-startup.sh"
"/home/nuno/src/bash-scripts/src/legacy/kwallet/kwallet.sh"
"/home/nuno/src/bash-scripts/src/legacy/kwallet/README.md"
"/home/nuno/src/bash-scripts/src/legacy/tvtime.sh"
"/home/nuno/src/bash-scripts/src/legacy/irexec.sh"
"/home/nuno/src/bash-scripts/src/legacy/vimrc_old"
"/home/nuno/src/bash-scripts/src/legacy/smart_hdd_temp.sh"
"/home/nuno/src/bash-scripts/src/legacy/et-sound.sh"
"/home/nuno/src/bash-scripts/src/legacy/vimrc_python"
"/home/nuno/src/bash-scripts/src/legacy/mplayer-tv.sh"
"/home/nuno/src/bash-scripts/src/legacy/README.md"
"/home/nuno/src/bash-scripts/src/legacy/wget_kdialog.sh"
"/home/nuno/src/bash-scripts/src/legacy/mybooklive_confs"
"/home/nuno/src/bash-scripts/src/legacy/mybooklive_confs/check-load-cycle.txt"
"/home/nuno/src/bash-scripts/src/legacy/mybooklive_confs/versions.txt"
"/home/nuno/src/bash-scripts/src/legacy/mybooklive_confs/root.config.transmission-daemon.settings.json.txt"
"/home/nuno/src/bash-scripts/src/legacy/mybooklive_confs/etc.default.transmission-daemon.txt"
"/home/nuno/src/bash-scripts/src/legacy/code-update.py"
"/home/nuno/src/bash-scripts/src/legacy/rfcomm.sh"
"/home/nuno/src/bash-scripts/src/legacy/tv-reset.sh"
"/home/nuno/src/bash-scripts/src/legacy/fusesmb.sh"
"/home/nuno/src/bash-scripts/src/legacy/noexec_fatfiles.sh"
"/home/nuno/src/bash-scripts/src/legacy/code-update.sh"
"/home/nuno/src/bash-scripts/src/legacy/starcraft.sh"
"/home/nuno/src/bash-scripts/src/legacy/noblank.sh"
"/home/nuno/src/bash-scripts/src/legacy/xbmc.sh"
"/home/nuno/src/bash-scripts/src/alacritty.sh"
"/home/nuno/src/bash-scripts/src/razerd.sh"
"/home/nuno/src/bash-scripts/src/git-check.sh"
"/home/nuno/src/bash-scripts/src/bashrc.sh"
"/home/nuno/src/bash-scripts/src/dotstow.sh"
"/home/nuno/src/bash-scripts/src/polychromatic"
"/home/nuno/src/bash-scripts/src/polychromatic/README.md"
"/home/nuno/src/bash-scripts/src/polychromatic/polychromatic-controller.sh"
"/home/nuno/src/bash-scripts/src/polychromatic/polychromatic-tray-applet.sh"
"/home/nuno/src/bash-scripts/src/code.sh"
"/home/nuno/src/bash-scripts/src/samba"
"/home/nuno/src/bash-scripts/src/samba/README.md"
"/home/nuno/src/bash-scripts/src/samba/old"
"/home/nuno/src/bash-scripts/src/samba/old/mount_nuno.sh"
"/home/nuno/src/bash-scripts/src/samba/old/umount_nuno.sh"
"/home/nuno/src/bash-scripts/src/samba/old/umount_public.sh"
"/home/nuno/src/bash-scripts/src/samba/old/mount_public.sh"
"/home/nuno/src/bash-scripts/src/samba/fstab.txt"
"/home/nuno/src/bash-scripts/src/classdojo"
"/home/nuno/src/bash-scripts/src/classdojo/rename.py"
"/home/nuno/src/bash-scripts/src/konsole"
"/home/nuno/src/bash-scripts/src/konsole/konsole-base-2x2.sh"
"/home/nuno/src/bash-scripts/src/konsole/konsole-base-1x2.sh"
"/home/nuno/src/bash-scripts/src/konsole/layouts"
"/home/nuno/src/bash-scripts/src/konsole/layouts/base-2x2-4k.json"
"/home/nuno/src/bash-scripts/src/konsole/layouts/base-1x1-4k.json"
"/home/nuno/src/bash-scripts/src/konsole/layouts/base-1x1.json"
"/home/nuno/src/bash-scripts/src/konsole/layouts/base-2x2.json"
"/home/nuno/src/bash-scripts/src/konsole/layouts/base-1x2-4k.json"
"/home/nuno/src/bash-scripts/src/konsole/layouts/base-1x2.json"
"/home/nuno/src/bash-scripts/src/konsole/konsole-base-1x1.sh"
"/home/nuno/src/bash-scripts/src/update-code.sh"
"/home/nuno/src/bash-scripts/src/install-scripts.sh"
"/home/nuno/src/bash-scripts/src/keychain.sh"
"/home/nuno/bin"
"/home/nuno/bin/konsole-base-2x2.sh"
"/home/nuno/bin/alacritty.sh"
"/home/nuno/bin/exercism"
"/home/nuno/bin/konsole-base-1x2.sh"
"/home/nuno/bin/git-check.sh"
"/home/nuno/bin/bashrc.sh"
"/home/nuno/bin/code.sh"
"/home/nuno/bin/batman"
"/home/nuno/bin/polychromatic-controller.sh"
"/home/nuno/bin/polychromatic-tray-applet.sh"
"/home/nuno/bin/konsole-base-1x1.sh"

*/
