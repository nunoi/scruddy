use std::{
    // fs,
    path::PathBuf,
    // process::exit,
};

use clapfig::Schema;
// use log::debug;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Clone, Schema)]
pub struct AppConf {
    // directory where scripts are located
    #[clapfig(default = "/home/user/scripts_dir")]
    pub dscripts: String,
    // directory where links are located
    #[clapfig(default = "/home/user/bin")]
    pub dlinks: String,
    // theme
    #[clapfig(default = "CatppuccinMocha")]
    pub theme: String,
    // maximum depth to follow subdirs - using 1 will not enter subdirs
    #[clapfig(default = 2)]
    pub max_depth: usize,
    // list of directories to ignore
    #[clapfig(default = [])]
    pub ignore: Vec<String>,
}

impl AppConf {
    pub fn new() -> AppConf {
        Self {
            dscripts: String::from("/home/user/scripts_dir"),
            dlinks: String::from("/home/user/bin"),
            theme: String::from("CatppuccinMocha"),
            max_depth: 2,
            ignore: [].to_vec(),
        }
    }
    // pub fn load_conf(&mut self, cfg_str: Option<&str>) {
    // let config_str: String;

    // if let Some(s) = cfg_str {
    //     config_str = s.to_string();
    // } else {
    //     debug!("Loading config file: {:?}", self.config_file);
    //     config_str = match fs::read_to_string(&self.config_file) {
    //         Ok(s) => s,
    //         Err(_e) => {
    //             self.print_sample_config();
    //             exit(0);
    //         }
    //     };
    // }

    // let cfg = match Config::builder()
    //     .add_source(File::from_str(&config_str, FileFormat::Toml))
    //     .build()
    // {
    //     Ok(c) => c,
    //     Err(e) => {
    //         panic!("ERROR: {}", e);
    //     }
    // };

    // self.conf = match cfg.try_deserialize::<Conf>() {
    //     Ok(mut res) => {
    //         res.dlinks = Self::canonicalize(&res.dlinks);
    //         res.dscripts = Self::canonicalize(&res.dscripts);
    //         res
    //     }
    //     Err(e) => {
    //         panic!("ERROR: {}", e);
    //     }
    // };
    // }

    // pub fn normalize_paths(&mut self) {
    //     match Path::new(&self.dscripts).canonicalize() {
    //         Ok(p) => self.dscripts = p.display().to_string(),
    //         Err(e) => panic!("Error reading '{}'\n{}", self.dscripts, e),
    //     }
    //     // Ok(())
    // }

    // fn canonicalize(f: &String) -> String {
    //     match Path::new(f).canonicalize() {
    //         Ok(p) => p.display().to_string(),
    //         Err(e) => panic!("Error reading '{}'\n{}", f, e),
    //     }
    // }

    pub fn get_conf(&self) -> AppConf {
        self.clone()
    }
}

pub fn get_config_filename() -> PathBuf {
    let mut f = get_app_config_path();
    f.push("scruddy.toml");
    f
}

fn get_app_config_path() -> PathBuf {
    let mut path = match dirs_next::config_dir() {
        Some(p) => p,
        None => panic!("Configuration path not found"),
    };
    path.push("scruddy");
    path
}

pub fn print_sample_config() {
    let conf = AppConf::new();
    let toml = toml::to_string(&conf);
    match toml {
        Ok(s) => s,
        Err(ee) => panic!("ERROR: {}", ee),
    };
    println!(
        "Error: configuration file {:?} not found.",
        get_config_filename()
    );
    println!("\nPlease create it with the following format:");
    // print self default config
    let toml = toml::to_string_pretty(&conf).unwrap();
    println!("\n##### start example config\n");
    println!("{}", toml);
    println!("##### end example config");
    println!("\nExiting program due to lack of configuration file.");
}
/*
#[cfg(test)]
mod tests {
    use super::*;
    use config::FileFormat;

    #[test]
    fn test_file() {
        let c = Config::builder()
            .add_source(File::from_str(
                r#"
title = "scruddy configuration file"
theme = "CatppuccinMocha"
dscripts = "/home/user/src/bash-scripts/src"
dlinks = "/home/user/bin"
max_depth = "2"
ignore = [ "classdojo/",
           "legacy/",
           "samba/"
]
                "#,
                FileFormat::Toml,
            ))
            .build()
            .unwrap();

        let conf: Conf = c.try_deserialize().unwrap();
        println!("{:?}", conf);
        assert_eq!(conf.dscripts, "/home/user/src/bash-scripts/src");
        assert_eq!(conf.dlinks, "/home/user/bin");
        assert_eq!(conf.ignore[0], "classdojo/");
        assert_eq!(conf.theme, "CatppuccinMocha");
    }

    #[test]
    #[should_panic]
    fn test_file_error_parse() {
        let c = Config::builder()
            .add_source(File::from_str(
                r#"
title = "scruddy configuration file"

dscripts = "~/src/bash-scripts/src"

dlinks = "~/bin"

igno = ["classdojo"]

theme = "CatppuccinMocha"

                "#,
                FileFormat::Toml,
            ))
            .build()
            .unwrap();

        let _conf: Conf = c.try_deserialize().unwrap();
    }
}

    */

/*
let config_home =
var("XDG_CONFIG_HOME").or_else(|_| var("HOME").map(|home| format!("{}/.config", home)));
println!("{:?}", config_home);
 */
/*
use std::fs::File;
use std::io::ErrorKind;

fn main() {
    let greeting_file_result = File::open("hello.txt");

    let greeting_file = match greeting_file_result {
        Ok(file) => file,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => match File::create("hello.txt") {
                Ok(fc) => fc,
                Err(e) => panic!("Problem creating the file: {e:?}"),
            },
            _ => {
                panic!("Problem opening the file: {error:?}");
            }
        },
    };
}
     */
