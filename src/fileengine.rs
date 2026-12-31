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
    ERRLINK, // error: link with same name but to different target exists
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

        sort_file_data(&mut fdata);
        fdata
    }

    fn is_ignored(&self, path: &Path) -> bool {
        self.gitignore
            .matched_path_or_any_parents(path, false)
            .is_ignore()
    }

    pub fn check_link(&self, script: &Path) -> LinkStatus {
        let link_file = get_tentative_link_file(script);
        debug!(
            "check_link >> checking for link with filename: {:?}",
            link_file
        );

        determine_link_status(fs::read_link(&link_file), script)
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
    Path::new(&conf::get().dlinks).join(&sname)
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

fn sort_file_data(files: &mut [FileData]) {
    files.sort_by(|a, b| {
        let depth_a = a.path_buf.components().count();
        let depth_b = b.path_buf.components().count();

        depth_a.cmp(&depth_b).then_with(|| a.cmp(b))
    });
}

fn determine_link_status(result: std::io::Result<PathBuf>, script: &Path) -> LinkStatus {
    match result {
        Ok(target) if target == script => LinkStatus::LINKED,
        Ok(_) => LinkStatus::ERRLINK,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => LinkStatus::NOTLINKED,
        Err(_) => LinkStatus::ERRFILE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    // --------------------------------------------------
    // LinkStatus tests
    // --------------------------------------------------

    #[test]
    fn test_link_status_equality() {
        assert_eq!(LinkStatus::LINKED, LinkStatus::LINKED);
        assert_eq!(LinkStatus::NOTLINKED, LinkStatus::NOTLINKED);
        assert_eq!(LinkStatus::ERRFILE, LinkStatus::ERRFILE);
        assert_eq!(LinkStatus::ERRLINK, LinkStatus::ERRLINK);
    }

    #[test]
    fn test_link_status_inequality() {
        assert_ne!(LinkStatus::LINKED, LinkStatus::NOTLINKED);
        assert_ne!(LinkStatus::LINKED, LinkStatus::ERRFILE);
        assert_ne!(LinkStatus::LINKED, LinkStatus::ERRLINK);
        assert_ne!(LinkStatus::ERRFILE, LinkStatus::ERRLINK);
    }

    // --------------------------------------------------
    // FileData tests
    // --------------------------------------------------

    fn make_file_data(filename: &str, parent: &str, status: LinkStatus) -> FileData {
        FileData {
            filename: filename.into(),
            parent: parent.into(),
            path_buf: PathBuf::from(parent).join(filename),
            islinked: status,
        }
    }

    #[test]
    fn test_file_data_clone() {
        let file = make_file_data("script.sh", "/scripts", LinkStatus::LINKED);

        assert_eq!(file, file.clone());
    }

    #[test]
    fn test_file_data_equality() {
        let a = make_file_data("script.sh", "/scripts", LinkStatus::LINKED);

        let b = make_file_data("script.sh", "/scripts", LinkStatus::LINKED);

        assert_eq!(a, b);
    }

    #[test]
    fn test_file_data_inequality() {
        let a = make_file_data("script.sh", "/scripts", LinkStatus::LINKED);

        let b = make_file_data("other.sh", "/scripts", LinkStatus::LINKED);

        assert_ne!(a, b);
    }

    // --------------------------------------------------
    // FileData sorting tests
    // --------------------------------------------------

    #[test]
    fn test_file_data_sorting_by_depth() {
        let mut files = vec![
            make_file_data("deep.sh", "/scripts/sub/deep", LinkStatus::NOTLINKED),
            make_file_data("root.sh", "/scripts", LinkStatus::NOTLINKED),
            make_file_data("sub.sh", "/scripts/sub", LinkStatus::NOTLINKED),
        ];

        sort_file_data(&mut files);

        assert_eq!(files[0].filename, "root.sh");
        assert_eq!(files[1].filename, "sub.sh");
        assert_eq!(files[2].filename, "deep.sh");
    }

    #[test]
    fn test_file_data_sorting_same_depth() {
        let mut files = vec![
            make_file_data("z.sh", "/scripts", LinkStatus::NOTLINKED),
            make_file_data("a.sh", "/scripts", LinkStatus::NOTLINKED),
            make_file_data("m.sh", "/scripts", LinkStatus::NOTLINKED),
        ];

        sort_file_data(&mut files);

        assert_eq!(
            files
                .iter()
                .map(|f| f.filename.as_str())
                .collect::<Vec<_>>(),
            vec!["a.sh", "m.sh", "z.sh"]
        );
    }

    #[test]
    fn test_file_data_sorting_empty() {
        let mut files = Vec::new();

        sort_file_data(&mut files);

        assert!(files.is_empty());
    }

    // --------------------------------------------------
    // Link status decision tests
    // --------------------------------------------------

    #[test]
    fn test_determine_link_status_correct_target() {
        let script = Path::new("/scripts/test.sh");

        assert_eq!(
            determine_link_status(Ok(script.to_path_buf()), script),
            LinkStatus::LINKED
        );
    }

    #[test]
    fn test_determine_link_status_wrong_target() {
        let script = Path::new("/scripts/test.sh");

        assert_eq!(
            determine_link_status(Ok(PathBuf::from("/scripts/other.sh")), script),
            LinkStatus::ERRLINK
        );
    }

    #[test]
    fn test_determine_link_status_not_found() {
        let script = Path::new("/scripts/test.sh");

        assert_eq!(
            determine_link_status(Err(io::Error::from(io::ErrorKind::NotFound)), script),
            LinkStatus::NOTLINKED
        );
    }

    #[test]
    fn test_determine_link_status_invalid_input() {
        let script = Path::new("/scripts/test.sh");

        assert_eq!(
            determine_link_status(Err(io::Error::from(io::ErrorKind::InvalidInput)), script),
            LinkStatus::ERRFILE
        );
    }

    #[test]
    fn test_determine_link_status_permission_denied() {
        let script = Path::new("/scripts/test.sh");

        assert_eq!(
            determine_link_status(
                Err(io::Error::from(io::ErrorKind::PermissionDenied)),
                script
            ),
            LinkStatus::ERRFILE
        );
    }
}
