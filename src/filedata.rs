use std::fs;
use std::os::unix::fs as unix_fs;
use std::path::Path;
use std::path::PathBuf;

use is_executable::IsExecutable;
use log::debug;
use log::error;
use log::trace;
use walkdir::WalkDir;

use crate::conf::Conf;

#[derive(Debug, Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct FileData {
    pub filename: String,
    pub parent: String,
    pub path_buf: PathBuf,
    pub islinked: LinkStatus,
}

#[derive(Debug, Clone, Eq, Ord, PartialEq, PartialOrd)]
pub enum LinkStatus {
    LINKED,
    NOTLINKED,
    UNLINKABLE,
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

pub fn get_tentative_link_file(script: &PathBuf, conf: &Conf) -> PathBuf {
    let sname = script.file_name().unwrap().display().to_string();
    Path::new(&conf.dlinks).join(&sname)
}

pub fn get_actual_link_file(script: &PathBuf, conf: &Conf) -> Option<PathBuf> {
    let l = get_tentative_link_file(script, conf);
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

pub fn get_actual_link_target_file_name(script: &PathBuf, conf: &Conf) -> Option<String> {
    if let Some(lnk) = get_actual_link_file(script, conf) {
        match fs::read_link(lnk) {
            Ok(lt) => Some(lt.display().to_string()),
            Err(_e) => None,
        }
    } else {
        None
    }
}

pub fn check_link(script: &PathBuf, conf: &Conf) -> LinkStatus {
    let link_file = get_tentative_link_file(script, conf);
    debug!(
        "check_link >> checking for link with filename: {:?}",
        link_file
    );
    match fs::read_link(&link_file) {
        Ok(l) => {
            if l == *script {
                debug!(
                    "check_link >> script file {:?} has a link with matching target",
                    &script
                );
                return LinkStatus::LINKED;
            } else {
                debug!(
                    "check_link >> error script file {:?} has a link with different target",
                    &script
                );
                return LinkStatus::UNLINKABLE;
            }
        }
        Err(e) => {
            debug!(
                "check_link >> error reading symlink '{}' : {}",
                link_file.display().to_string(),
                e.to_string()
            );
            match e.raw_os_error() {
                Some(2) => LinkStatus::NOTLINKED, // file does not exist
                _ => LinkStatus::UNLINKABLE,      // file exists but not symlink
            }
        }
    }
}

pub fn make_link(target: &PathBuf, lfile: &PathBuf) -> Result<(), String> {
    let t = target.to_str().unwrap();
    match unix_fs::symlink(t, &lfile) {
        std::result::Result::Ok(_a) => {
            debug!(
                "Created symbolic link: {} -> {}",
                lfile.display().to_string(),
                t
            );
            Ok(())
        }
        Err(e) => {
            error!("{}", e.to_string());
            return Err(e.to_string());
        }
    }
}

pub fn remove_link(lfile: &PathBuf) -> Result<(), String> {
    match fs::remove_file(&lfile) {
        std::result::Result::Ok(_a) => {
            debug!("Removed symbolic link: {}", lfile.display().to_string());
            Ok(())
        }
        Err(e) => {
            error!("{}", e.to_string());
            return Err(e.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> Vec<String> {
        let ignore = vec![
            "classdojo/".to_string(),
            "legacy/".to_string(),
            "samba/".to_string(),
        ];
        ignore
    }

    #[test]
    fn test_ignore() {
        let ignore = setup();
        assert_eq!(
            true,
            is_ignored(&"/src/legacy/tvtime.sh".to_string(), &ignore)
        );
        assert_eq!(
            true,
            is_ignored(&"/src/samba/README.md".to_string(), &ignore)
        );
        assert_eq!(
            true,
            is_ignored(
                &"/home/user/src/bash-scripts/src/legacy/irexec.sh".to_string(),
                &ignore
            )
        );
        assert_eq!(
            true,
            is_ignored(
                &"/home/user/src/bash-scripts/src/samba/README.md".to_string(),
                &ignore
            )
        );
    }

    #[test]
    fn test_ignore_should_be_false() {
        let ignore = setup();
        assert_eq!(false, is_ignored(&"/src/legacy.sh".to_string(), &ignore));
        assert_eq!(false, is_ignored(&"/src/samba".to_string(), &ignore));
    }

    #[test]
    fn test_ignore_file() {
        let mut ignore = setup();
        ignore.push("konsole/layouts/".to_string());
        ignore.push("alacritty".to_string());
        assert_eq!(
            true,
            is_ignored(
                &"/home/user/src/bash-scripts/src/alacritty.sh".to_string(),
                &ignore
            )
        );
    }

    #[test]
    #[ignore = "not working yet"]
    fn test_ignore_file_not_directory() {
        let mut ignore = setup();
        ignore.push("konsole/layouts/".to_string());
        ignore.push("alacritty".to_string());
        assert_eq!(
            false,
            is_ignored(
                &"/home/user/src/bash-scripts/src/alacritty/somescript".to_string(),
                &ignore
            )
        );
        assert_eq!(
            true,
            is_ignored(
                &"/home/user/src/bash-scripts/src/alacritty/alacritty".to_string(),
                &ignore
            )
        );
    }
}
