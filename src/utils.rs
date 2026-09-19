use std::os::unix::fs as unix_fs;
use std::{fs, path::PathBuf};

use log::*;

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub enum LinkStatus {
    Error,        // Some error
    ENoFile,      // File does not exist
    EInvalidFile, // File exists but is not a link
    EInvalidLink, // Link exists but not to target
    ValidLink,    // Link to target
    ValidNoLink,  // No link exists to script but can be created
}

#[derive(Debug, Clone)]
pub struct LinkData {
    pub status: LinkStatus,
    pub origin: String,
    pub origin_filename: String,
    pub target: Option<String>,
    pub target_filename: Option<String>,
}

impl LinkData {
    pub fn default() -> Self {
        Self {
            status: LinkStatus::ENoFile,
            origin: "".to_string(),
            origin_filename: "".to_string(),
            target: None,
            target_filename: None,
        }
    }
}

pub fn make_link(target: PathBuf, lname: String) -> Option<String> {
    let t = target.to_str().unwrap();
    match unix_fs::symlink(t, &lname) {
        std::result::Result::Ok(_a) => {
            debug!("Created symbolic link: {} -> {}", lname, t);
            Some(lname)
        }
        Err(e) => {
            error!("{}", e.to_string());
            return None;
        }
    }
}

pub fn remove_link(lname: String) {
    match fs::remove_file(&lname) {
        std::result::Result::Ok(_a) => debug!("Removed symbolic link: {}", lname),
        Err(e) => error!("{}", e.to_string()),
    }
}
