use std::os::unix::fs as unix_fs;
use std::{fs, path::PathBuf};

use log::*;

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
