use std::os::unix::fs as unix_fs;
use std::{fs, path::PathBuf};

use clap::Error;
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

pub fn make_link(target: PathBuf, lfile: PathBuf) -> Result<(), String> {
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

pub fn remove_link(lfile: PathBuf) -> Result<(), String> {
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
