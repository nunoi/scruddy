use std::os::unix::fs as unix_fs;
use std::{fs, path::PathBuf};

use log::error;

#[derive(Debug)]
pub enum LinkStatus {
    NoExist, // File does not exist
    Valid,   // File exists and is a link to target
    Invalid, // File exists but is not a link to target (or not a link at all)
}

#[derive(Debug)]
pub struct LinkData {
    pub status: LinkStatus,
    pub symlink: Option<String>,
}

pub fn get_link(orig: &PathBuf, dest: &str) -> LinkData {
    let mut ld = LinkData {
        status: LinkStatus::NoExist,
        symlink: None,
    };
    let paths = std::fs::read_dir(dest).unwrap();
    for p in paths {
        let pp = p.unwrap();
        let f: String = pp.file_name().to_str().unwrap().into();
        if orig.file_name().unwrap().to_str().unwrap() == f {
            // println!("Found file with same name in {}: {}", dest, f);
            // println!("pp.path: {:?}", pp.path());
            match fs::read_link(pp.path()) {
                Ok(r) => {
                    if r.file_name().unwrap().to_str() == orig.file_name().unwrap().to_str() {
                        ld.status = LinkStatus::Valid;
                        ld.symlink = Some(r.to_str().unwrap().to_string());
                    } else {
                        ld.status = LinkStatus::Invalid;
                    }
                }
                Err(_e) => {
                    ld.status = LinkStatus::Invalid;
                }
            };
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
