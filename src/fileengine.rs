use std::fs;
use std::os::unix::fs as unix_fs;
use std::path::Path;
use std::path::PathBuf;

use ignore::gitignore::Gitignore;
use ignore::gitignore::GitignoreBuilder;
use is_executable::IsExecutable;
use log::debug;
use log::error;
use log::trace;
use walkdir::WalkDir;

use crate::conf::{self, AppConf};

pub struct FileEngine {
    pub conf: AppConf,
    gitignore: Gitignore,
}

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
    ERRFILE, // error: file with same name exists
    ERRLINK, // error: link with same name to diff target exists
}

impl Default for FileEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl FileEngine {
    pub fn new() -> Self {
        Self {
            conf: conf::get().clone(),
            gitignore: FileEngine::get_gitignore(),
        }
    }

    fn get_gitignore() -> Gitignore {
        let mut builder = GitignoreBuilder::new(&conf::get().dscripts);
        for pattern in &conf::get().ignore {
            builder.add_line(None, pattern).unwrap();
        }
        builder.build().unwrap()
    }

    pub fn get_file_list(&self) -> Vec<FileData> {
        debug!("get_file_list >> getting file list");
        let mut fdata = Vec::with_capacity(64);
        let flist: Vec<walkdir::DirEntry> = WalkDir::new(&self.conf.dscripts)
            .max_depth(self.conf.max_depth)
            .into_iter()
            .filter_map(|file| file.ok())
            .filter(|file| file.path().is_executable())
            .collect();
        for file in flist {
            let p = PathBuf::from(file.path());
            trace!("get_file_list >> file: {}", p.display());
            match self.is_ignored(p.to_str().unwrap()) {
                Ok(_f) => {
                    let fname = p.file_name().unwrap().display().to_string();
                    let fpath = p.parent().unwrap().display().to_string();
                    let fd = FileData {
                        filename: fname.clone(),
                        parent: fpath,
                        path_buf: p.clone(),
                        islinked: self.check_link(&p),
                    };
                    fdata.push(fd);
                }
                Err(e) => panic!("{e}"),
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

    fn get_tentative_link_file(&self, script: &Path) -> PathBuf {
        let sname = script.file_name().unwrap().display().to_string();
        Path::new(&self.conf.dlinks).join(&sname)
    }

    fn get_actual_link_file(&self, script: &Path) -> Option<PathBuf> {
        let l = self.get_tentative_link_file(script);
        match l.try_exists() {
            Ok(_lnk) => Some(l),
            Err(_e) => None,
        }
    }

    pub fn get_actual_link_filename(&self, script: &Path) -> String {
        match self.get_actual_link_file(script) {
            Some(f) => f.display().to_string(),
            None => "".to_string(),
        }
    }

    pub fn get_actual_link_target_filename(&self, script: &Path) -> Option<String> {
        if let Some(lnk) = self.get_actual_link_file(script) {
            match fs::read_link(lnk) {
                Ok(lt) => Some(lt.display().to_string()),
                Err(_e) => None,
            }
        } else {
            None
        }
    }

    pub fn check_link(&self, script: &PathBuf) -> LinkStatus {
        let link_file = self.get_tentative_link_file(script);
        debug!(
            "check_link >> checking for link with filename: {:?}",
            link_file
        );
        match fs::read_link(&link_file) {
            Ok(l) => {
                if l == *script {
                    debug!(
                        "check_link >> script file {:?} has a link with matching target",
                        script
                    );
                    LinkStatus::LINKED
                } else {
                    debug!(
                        "check_link >> error: script file {:?} has a link with different target",
                        script
                    );
                    LinkStatus::ERRLINK
                }
            }
            Err(e) => {
                debug!(
                    "check_link >> error reading symlink '{}' : {}",
                    link_file.display(),
                    e
                );
                match e.raw_os_error() {
                    Some(2) => LinkStatus::NOTLINKED, // file does not exist
                    _ => LinkStatus::ERRFILE,         // file exists but not symlink
                }
            }
        }
    }

    fn is_ignored(&self, fname: &str) -> Result<bool, ignore::Error> {
        let path = Path::new(fname);
        Ok(self
            .gitignore
            .matched_path_or_any_parents(path, false)
            .is_ignore())
        // for i in ignore.iter() {
        //     if fname.contains(i) {
        //         return true;
        //     }
        // }
        // false
    }

    pub fn make_link(target: &Path, lfile: &PathBuf) -> Result<(), String> {
        let t = target.to_str().unwrap();
        match unix_fs::symlink(t, lfile) {
            std::result::Result::Ok(_a) => {
                debug!("Created symbolic link: {} -> {}", lfile.display(), t);
                Ok(())
            }
            Err(e) => {
                error!("{}", e);
                Err(e.to_string())
            }
        }
    }

    pub fn remove_link(lfile: &PathBuf) -> Result<(), String> {
        match fs::remove_file(lfile) {
            std::result::Result::Ok(_a) => {
                debug!("Removed symbolic link: {}", lfile.display());
                Ok(())
            }
            Err(e) => {
                error!("{}", e);
                Err(e.to_string())
            }
        }
    }
}

/*

#[cfg(test)]
mod tests {
    use super::FileEngine;

    fn setup() -> Vec<String> {
        let gi = FileEngine::get_gitignore();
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
        assert!(FileEngine::is_ignored("/src/legacy/tvtime.sh", &ignore));
        assert!(FileEngine::is_ignored("/src/samba/README.md", &ignore));
        assert!(FileEngine::is_ignored(
            "/home/user/src/bash-scripts/src/legacy/irexec.sh",
            &ignore
        ));
        assert!(FileEngine::is_ignored(
            "/home/user/src/bash-scripts/src/samba/README.md",
            &ignore
        ));
    }


    #[test]
    fn test_ignore_should_be_false() {
        let ignore = setup();
        assert!(!FileEngine::is_ignored("/src/legacy.sh", &ignore));
        assert!(!FileEngine::is_ignored("/src/samba", &ignore));
    }

    #[test]
    fn test_ignore_file() {
        let mut ignore = setup();
        ignore.push("konsole/layouts/".to_string());
        ignore.push("alacritty".to_string());
        assert!(FileEngine::is_ignored(
            "/home/user/src/bash-scripts/src/alacritty.sh",
            &ignore
        ));
    }

    #[test]
    #[ignore = "not working yet"]
    fn test_ignore_file_not_directory() {
        let mut ignore = setup();
        ignore.push("konsole/layouts/".to_string());
        ignore.push("alacritty".to_string());
        assert!(!FileEngine::is_ignored(
            "/home/user/src/bash-scripts/src/alacritty/somescript",
            &ignore
        ));
        assert!(FileEngine::is_ignored(
            "/home/user/src/bash-scripts/src/alacritty/alacritty",
            &ignore
        ));
    }
}
*/
