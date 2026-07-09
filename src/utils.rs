use std::os::unix::fs as unix_fs;
use std::{fs, path::PathBuf};

use log::error;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum LinkStatus {
    Error,        // Some error
    ENoFile,      // File does not exist
    ENotLink,     // File exists but is not a link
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

// TODO: remove this function and replace callers as appropriate (ui.rs)
pub fn get_link(orig: &PathBuf, dest: &str) -> LinkData {
    let mut ld = LinkData::default();
    let paths = std::fs::read_dir(dest).unwrap();
    for p in paths {
        if let Ok(filepath) = p {
            let f: String = filepath.file_name().to_str().unwrap().into();
            if orig.file_name().unwrap().display().to_string() == f {
                // println!("Found file with same name in {}: {}", dest, f);
                // println!("pp.path: {:?}", pp.path());
                match fs::read_link(filepath.path()) {
                    Ok(r) => {
                        ld.target = Some(r.to_str().unwrap().to_string());
                        ld.target_filename =
                            Some(r.file_name().unwrap().to_str().unwrap().to_string());
                        ld.origin = filepath.path().display().to_string();
                        ld.origin_filename = filepath.file_name().display().to_string();
                        if r.file_name().unwrap().to_str() == orig.file_name().unwrap().to_str() {
                            ld.status = LinkStatus::ValidLink;
                        } else {
                            ld.status = LinkStatus::EInvalidLink;
                        }
                    }
                    Err(_e) => {
                        if filepath.path().is_file() {
                            ld.origin = filepath.path().display().to_string();
                            ld.origin_filename = filepath.file_name().display().to_string();
                            ld.status = LinkStatus::ENotLink;
                        } else if !filepath.path().exists() {
                            ld.origin = filepath.path().display().to_string();
                            ld.origin_filename = filepath.file_name().display().to_string();
                            ld.status = LinkStatus::ValidNoLink;
                        } else {
                            ld.status = LinkStatus::Error;
                        }
                    }
                };
            }
        }
    }
    // println!("symlink: {:?}", ld);
    ld
}

pub fn make_link(target: PathBuf, lname: String) -> Option<String> {
    let t = target.to_str().unwrap();
    match unix_fs::symlink(t, &lname) {
        std::result::Result::Ok(_a) => Some(lname),
        Err(e) => {
            error!("{}", e.to_string());
            return None;
        }
    }
}

pub fn remove_link(lname: String) {
    match fs::remove_file(&lname) {
        std::result::Result::Ok(_a) => (),
        Err(e) => error!("{}", e.to_string()),
    }
}
