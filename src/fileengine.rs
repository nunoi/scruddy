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

use crate::conf;
use crate::conf::RuntimeConf;

pub struct FileEngine {
    pub conf: RuntimeConf,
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
        let mut builder = GitignoreBuilder::new(&conf::get().inner.dscripts);
        for pattern in &conf::get().inner.ignore {
            builder.add_line(None, pattern).unwrap();
        }
        builder.build().unwrap()
    }

    pub fn get_file_list(&self) -> Vec<FileData> {
        debug!("get_file_list >> getting file list");
        let mut fdata = Vec::with_capacity(64);
        let flist: Vec<walkdir::DirEntry> = WalkDir::new(&self.conf.inner.dscripts)
            .max_depth(self.conf.inner.max_depth)
            .into_iter()
            .filter_map(|entry| match entry {
                Ok(entry) => Some(entry),
                Err(err) => {
                    error!("Directory traversal error: {}", err);
                    None
                }
            })
            .filter(|entry| entry.file_type().is_file() && entry.path().is_executable())
            .collect();
        for file in flist {
            let path = file.path();

            trace!("get_file_list >> file: {}", path.display());

            if self.is_ignored(path) {
                debug!("get_file_list >> ignoring file {}", path.display());
                continue;
            }

            let (Some(filename), Some(parent)) = (path.file_name(), path.parent()) else {
                continue;
            };

            let islinked = self.check_link(path);

            fdata.push(FileData {
                filename: filename.to_string_lossy().into_owned(),
                parent: parent.to_string_lossy().into_owned(),
                path_buf: path.to_path_buf(),
                islinked,
            });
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

    fn is_ignored(&self, path: &Path) -> bool {
        self.gitignore
            .matched_path_or_any_parents(path, false)
            .is_ignore()
    }

    pub fn check_link(&self, script: &PathBuf) -> LinkStatus {
        let link_file = get_tentative_link_file(script);
        debug!(
            "check_link >> checking for link with filename: {:?}",
            link_file
        );
        match fs::read_link(&link_file) {
            Ok(target) => {
                if target == *script {
                    LinkStatus::LINKED
                } else {
                    LinkStatus::ERRLINK
                }
            }

            Err(err) if err.kind() == std::io::ErrorKind::NotFound => LinkStatus::NOTLINKED,

            Err(err) if err.kind() == std::io::ErrorKind::InvalidInput => LinkStatus::ERRFILE,

            Err(err) => {
                error!("Unable to inspect link {}: {}", link_file.display(), err);
                LinkStatus::ERRFILE
            }
        }
    }

    pub fn make_link(target: &Path, lfile: &Path) -> Result<(), String> {
        unix_fs::symlink(target, lfile).map_err(|err| {
            error!("Unable to create symbolic link: {}", err);
            err.to_string()
        })?;

        debug!(
            "Created symbolic link: {} -> {}",
            lfile.display(),
            target.display()
        );

        Ok(())
    }

    pub fn remove_link(lfile: &Path) -> Result<(), String> {
        fs::remove_file(lfile).map_err(|err| {
            error!("Unable to remove symbolic link: {}", err);
            err.to_string()
        })?;

        debug!("Removed symbolic link: {}", lfile.display());

        Ok(())
    }
}

fn get_tentative_link_file(script: &Path) -> PathBuf {
    let sname = script.file_name().unwrap().display().to_string();
    Path::new(&conf::get().inner.dlinks).join(&sname)
}

fn get_actual_link_file(script: &Path) -> Option<PathBuf> {
    let link = get_tentative_link_file(script);

    fs::symlink_metadata(&link).ok().map(|_| link)
}

pub fn get_actual_link_filename(script: &Path) -> String {
    match get_actual_link_file(script) {
        Some(f) => f.display().to_string(),
        None => "".to_string(),
    }
}

pub fn get_actual_link_target_filename(script: &Path) -> Option<String> {
    if let Some(lnk) = get_actual_link_file(script) {
        match fs::read_link(lnk) {
            Ok(lt) => Some(lt.display().to_string()),
            Err(_e) => None,
        }
    } else {
        None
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
