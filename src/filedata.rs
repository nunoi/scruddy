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
    for file in WalkDir::new(path)
        .sort_by_file_name()
        .min_depth(1)
        .into_iter()
        .filter_map(|file| file.ok())
    {
        let p = PathBuf::from(file.path());
        let fname = p.file_name().unwrap().to_str().unwrap().into();
        let fpath = p.parent().unwrap().to_str().unwrap().into();
        println!("{:?}", file.path().display());
        if !is_ignored(&p.to_str().unwrap(), ignore) {
            hs.insert(fname, fpath);
        } else {
            // println!("Ignoring: {} - {}", fname, fpath);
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
